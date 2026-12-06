# Conception : références non contenantes

## Context

Voir `proposal.md` pour la motivation. État actuel, utile à l'approche :

- **`ortelia-model`** : `metamodel/file.rs` lit les fichiers de modèle (serde) ; `ReferenceDef` n'a pas de genre, toute référence est une contenance ; `AttributeDef::refers_to` et `identifier` sont lus mais inutilisés. Le Store (`store/mod.rs`) garde un bloc de cases (`Slot`) par objet : valeurs d'attributs, puis `One(Option<ObjectId>)` ou `Many(Option<u32>)` (numéro de liste) par référence. Un test fixe `size_of::<Slot>()` à 16 octets (mémoire de l'essai S1). Le `Document` est seul à modifier le Store et journalise chaque transaction ; `Builder` construit un `Fragment` en lisant un fichier, intégré dans une branche par `Edit::replace`.
- **`ortelia-service`** : `AppContext::open` crée le squelette des cibles, puis lit les sources une à une (`load_source`), chacune dans sa transaction ; `saved_at` de chaque source est la révision de son intégration. `modified_sources` cherche dans le journal un changement qui touche la branche de la source (`touches`, `in_branch`). `json.rs` lit en flux (visiteurs serde), `json/write.rs` écrit.
- **`ortelia-config`** : les chemins des présentations (libellé, gabarit, colonnes, champs, conditions) se résolvent en `AttrId` ; les cibles, données, enfants d'arbre et créations en `RefId`.
- **`ortelia-presentation`** : les libellés de l'arbre sont calculés au dessin, les index de la table à chaque révision : un renommage se voit sans mécanisme nouveau.

## Goals / Non-Goals

**Goals :**
- Aucun coût pour une application sans référence non contenante : l'annuaire de 100 000 personnes garde ses mesures (`table-bench`, essai S1), et `Slot` reste à 16 octets.
- Le Store reste un arbre de contenance : les liens sont des valeurs, jamais des arêtes de l'arbre (suppression, parcours, intégration d'un fragment inchangés).
- Rien n'est perdu entre la lecture et l'écriture, même pour une référence non résolue.

**Non-Goals :**
- Index inverse permanent des liens (qui désigne cet objet ?) : un parcours suffit pour la suppression ; à reconsidérer avec `suppression-designee` si les mesures le demandent.
- Modification d'un lien par l'utilisateur (`Edit::set_link`) : changement `choix-reference`.

## Decisions

### D1 — Format 0.3 : `containment`, identifiant de la cible (`ortelia-model`)

`ReferenceDef` reçoit `containment: bool`, `#[serde(default = "yes")]` (comme `one()` pour `upperBound`) ; `AttributeDef::refers_to` disparaît, `deny_unknown_fields` refuse alors la clé. La compilation (`compile.rs`) :
- donne `Reference::is_containment()` ;
- pour une référence non contenante, cherche l'attribut identifiant de la classe cible, hérités compris (`Class::identifier() -> Option<AttrId>`, calculé une fois) : absent, double, ou d'un type non stocké comme `String`, c'est une `ModelError` (nouvelles variantes, avec leur message dans `model.ftl` des deux langues et leur exemple dans `message::samples()`).

Une référence non contenante peut être multiple ; un attribut, lui, reste monovalué (« Attributs multivalués refusés »).

*Alternative écartée* : `containment` à `false` par défaut, comme Ecore : il faudrait réécrire toutes les références existantes, et un oubli transformerait un arbre en liens (décision de l'utilisateur).

### D2 — Cases du Store : lien et référence non résolue (`ortelia-model`)

Pour garder `Slot` à 16 octets, une référence non contenante simple n'emboîte pas d'enum : trois cases distinctes, chacune d'au plus 8 octets de charge utile :

```
Slot::Unset                 // référence vide
Slot::Link(ObjectId)        // lien résolu (4 octets)
Slot::Unresolved(StrRef)    // identifiant gardé, dans l'arène des textes (8 octets)
```

Une liste non contenante reprend `Slot::Many(Option<u32>)`, mais le numéro désigne une table à part, `link_lists: Vec<Vec<Link>>`, avec `enum Link { Object(ObjectId), Unresolved(StrRef) }` (16 octets par élément : seulement dans les listes de liens, rares). Les gabarits de classe (`templates`) choisissent la case initiale selon `is_containment()`.

Lecture publique : `Store::link(obj, r) -> Option<LinkRef<'_>>` et `Store::links(obj, r) -> impl Iterator<Item = LinkRef<'_>>`, avec `enum LinkRef<'a> { Object(ObjectId), Unresolved(&'a str) }` (le texte emprunté au Store, comme `Value::Str`). `children`, `container`, `descendants`, `clear_reference`, `attach` et `absorb` paniquent sur une référence non contenante, ou l'ignorent pour les parcours : comme un `ClassCastException`, c'est une erreur de programmation, la configuration ayant refusé ces usages (D8).

*En C++/Java* : `LinkRef` joue le rôle d'un `std::variant<ObjectId, std::string_view>` ; la durée de vie `'a` garantit, à la compilation, que le texte n'est pas lu après une modification du Store.

### D3 — Lecture : identifiants gardés, résolus plus tard (`ortelia-model`, `ortelia-service`)

`Builder::set_unresolved(r, text)` et `Builder::push_unresolved(r, text)` posent des `Unresolved` dans le fragment ; `absorb` recopie leurs textes dans l'arène du Store qui l'intègre. Dans `json.rs`, `Key::Reference` distingue la contenance (visiteur actuel) du lien : un visiteur accepte un texte (simple), un tableau de textes (multiple) ou `null`, et refuse le reste avec l'erreur de structure existante (`Structure::Text`, nouvelle valeur, « un texte était attendu »).

### D4 — Résolution à l'ouverture, hors journal (`ortelia-model`, `ortelia-service`)

`Document::resolve_links(&mut self) -> Vec<Unresolved>` (`Unresolved { obj, reference, position, identifier, kind: NotFound | Ambiguous }`) :
1. ne fait rien si le modèle n'a aucune référence non contenante (annuaire : aucun coût) ;
2. construit un index `HashMap<(ClassId, String), Candidates>` : pour chaque objet vivant, et pour chaque classe cible d'une référence non contenante dont sa classe est sous-classe (ou elle-même), son identifiant, s'il en a un ; `Candidates` retient un objet, ou « plusieurs » ;
3. remplace chaque `Unresolved` dont l'identifiant a un seul candidat par un `Link`.

Elle modifie les cases sans transaction ni nouvelle révision : du point de vue des fichiers, rien n'a changé (le texte écrit est le même). C'est la seule écriture du Store hors d'une `Edit`, documentée comme telle, appelée une fois par `AppContext::open` après la dernière source. `open` range chaque `Unresolved` dans les diagnostics de la source dont la branche contient `obj` (`in_branch`), avec le chemin de la donnée calculé depuis les conteneurs (`DataPath` de l'objet, plus la référence et la position) : nouvelles variantes `DiagnosticKind::UnresolvedReference` et `AmbiguousReference`. Leur `Display` (journal) cite le chemin et la classe cible, jamais l'identifiant ; leur message pour l'utilisateur (`data.ftl`) le cite.

*Alternative écartée* : résoudre à chaque transaction (une référence non résolue retrouverait une cible créée ou renommée) : il faudrait surveiller tous les changements d'identifiant ; reporté à la validation de l'incrément 11 (décision de l'utilisateur).

### D5 — Suppression d'une cible (`ortelia-model`)

Dans `Edit::delete` et `delete_many`, avant de retirer le sous-arbre : si une classe d'un objet supprimé est cible (ou sous-classe d'une cible) d'une référence non contenante — ensemble précalculé dans le `Model` —, le Store parcourt les cases de liens des objets vivants hors du sous-arbre et remplace chaque `Link` vers un objet supprimé par `Unresolved` avec son identifiant courant (ou rien s'il n'en a pas). Sans telle classe, aucun parcours : la suppression de personnes ne coûte rien de plus. Pas de `Change` supplémentaire : le texte écrit ne change pas, et la suppression a déjà sa transaction (donc une nouvelle révision pour les caches de la présentation).

Le changement `suppression-designee` réutilisera ce parcours pour nommer les objets qui désignent la cible.

### D6 — Écriture et sources modifiées (`ortelia-service`)

`json/write.rs` écrit un `Link` par la valeur actuelle de l'attribut identifiant de la cible (omis si elle n'en a pas), un `Unresolved` par son texte, une liste par un tableau. L'ordre des clés reste celui de la classe : attributs, puis références, dans l'ordre de déclaration. Dans `metamodel.model.json`, `superClass` est donc la première référence de `Class`, pour être écrite entre `abstract` et `attributes`.

`touches` (sources modifiées) : un `Change::Set` sur l'attribut identifiant de la classe de `obj` touche aussi toute source dont la branche contient un `Link` vers `obj` (parcours des cases de liens de la branche, seulement pour un changement d'identifiant).

### D7 — Sources en lecture seule (`ortelia-config`, `ortelia-service`, `ortelia-presentation`)

`SourceDef::read_only` (`#[serde(default)]`), reporté dans `CheckedSource`. `AppContext` :
- ne compte jamais une source en lecture seule dans `modified_sources`, et `save` ne l'écrit pas ;
- `is_read_only(obj)` : `obj` est dans la branche d'une source en lecture seule ;
- `holds_read_only(obj)` : `obj` est un ancêtre (ou le parent) d'une telle branche ;
- `is_single_source_head(obj)` : `obj` est l'objet d'une source dont la cible est une référence simple.

La présentation s'en sert pour désactiver les champs (même chemin que `editable: false`, `form-editing`), et pour l'applicabilité des actions (`actions` : `Create` dont l'objet visé est en lecture seule ou dont la référence est la branche ; `Delete` dont la sélection contient un objet en lecture seule, qui tient une telle branche, ou qui est l'objet d'une source simple).

### D8 — Chemins de la configuration (`ortelia-config`)

Les chemins « montrés » se résolvent en `enum Shown { Attribute(AttrId), Link(RefId) }` : libellé, gabarit, colonnes, champs, `IsSet`. `Compare` et les descripteurs `features` restent sur `AttrId` (une référence y est une erreur nommée). Les chemins de branche (cibles, données, enfants d'arbre, `Create`) refusent une référence non contenante avec une nouvelle erreur, `NotContainment { reference }`, au message dans `config.ftl`. Le champ d'une référence n'admet que `TextField`.

### D9 — Valeur montrée (`ortelia-presentation`)

Une fonction unique donne le texte d'une valeur montrée : pour `Shown::Link`, l'identifiant actuel de la cible ou le texte non résolu, joints par `, ` pour une liste ; elle sert aux cellules (tri et filtre par ce texte), aux libellés et gabarits, et aux champs. Le champ d'une référence est un `TextField` désactivé, sans entrée dans la copie de travail. Le formulaire déduit ajoute les références non contenantes après les attributs (`form-view`). `IsSet` d'une référence : au moins un lien ou un identifiant gardé.

### D10 — Éditeur de modèles (`examples/model-editor/`)

- `metamodel.model.json`, format 0.3 : `Class.superClass` (première référence, non contenante, vers `Class`), `Attribute.type` (vers `Type`, `lowerBound` 1), `Reference.type` (vers `Class`, `lowerBound` 1), `Reference.containment` (`Boolean`, `defaultValue` `true`), `DataType.baseType` (vers `Type`, `lowerBound` 1) ; plus de `Attribute.refersTo`.
- `editor.model.json` (package `editor`) : `Workspace` { `model` : `Model` [1], `baseTypes` : `BaseTypes` [1] }, `BaseTypes` { `types` : `BaseType` [*] }, `BaseType` hérite de `Type` (identifiant `name` hérité). Classes en anglais, comme le reste du métamodèle.
- `base-types.json` : `[{ "name": "String" }, …, { "name": "DateTime" }]`, dans l'ordre des types de base du métamodèle. Un test de `ortelia-model` vérifie que ce fichier nomme exactement les types de base que la compilation connaît, dans le même ordre.
- `app.json` (format 0.14) : `model.files` = les deux fichiers, racine `Workspace` ; sources `modele` (`/model`) et `types-de-base` (`/baseTypes/types`, `readOnly`) ; le squelette crée l'objet `BaseTypes` intermédiaire. Présentations : `Workspace` (enfants d'arbre `model` puis `baseTypes`, icône `espace`), `BaseTypes` (enfants `types`, icône `types-de-base`), `BaseType` (gabarit `Type de base : {name}`, icône `type-de-base`). Arbre à trois niveaux dépliés. Libellés `Workspace`, `BaseTypes`, `BaseType` et leurs gabarits en `fr` et `en`. Trois icônes SVG dessinées pour Ortelia, dans le style des précédentes.

### D11 — Bibliothèques

Aucune nouvelle dépendance. Le lecteur et l'écrivain réutilisent les visiteurs serde et serde_json déjà employés par `json.rs` (versions du `Cargo.lock`, inchangées) ; aucune nouvelle API de bibliothèque n'est appelée, il n'y a donc rien à vérifier dans Context7 pour ce changement. egui n'est pas touché (le champ désactivé existe déjà).

## Risks / Trade-offs

- [L'ordre des clés écrites change pour les fichiers de modèle : `type` d'un attribut passe après `identifier`, et `superClass` d'une classe après `abstract`] → Accepté : la mise en page d'origine est déjà perdue au premier enregistrement (`data-saving`) ; l'ordre reste stable d'une écriture à l'autre (« Écriture stable »).
- [Le parcours de suppression (D5) est en O(objets vivants) quand la classe supprimée est désignable] → Seulement pour les modèles qui ont des références non contenantes (éditeur : quelques centaines d'objets). Un index inverse viendra si une application de données le demande.
- [La résolution (D4) écrit le Store hors d'une transaction] → Une seule fonction, appelée une seule fois par `open`, avant que la présentation n'existe ; un test vérifie que la révision ne change pas et qu'aucune source n'est modifiée.
- [Un identifiant ambigu entre un type de base et un type du modèle (un `DataType` nommé `String`)] → Diagnostic `AmbiguousReference`, référence non résolue : rien n'est perdu, et la validation de l'incrément 11 signalera le doublon à la source.
- [La case `Contenance` montrée indéterminée pour une référence sans clé `containment`, qui vaut `true`] → Hors périmètre (valeurs par défaut, incrément 11), dit dans la proposition.
- [`Slot` dépasse 16 octets par mégarde] → Le test existant de la taille échoue ; D2 est conçu pour le garder.

## Migration Plan

Pas de migration : les formats 0.2 des modèles et 0.13 de `app.json` sont refusés. Les exemples du dépôt passent aux nouveaux formats dans le même changement (`annuaire.model.json` et `reseau.model.json` : seulement `formatVersion` ; `examples/annuaire/app.json` : seulement `formatVersion`). Les schémas sont régénérés.
