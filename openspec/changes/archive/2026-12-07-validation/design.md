# Conception : validation intégrée

## Context

- **Diagnostics actuels.** `ortelia-model::builder` produit `Diagnostic { path, kind }` avec trois genres (`MissingRequired` à la lecture, `UnresolvedReference` et `AmbiguousReference` à la résolution). `ortelia-service` les garde dans `SourceStatus::Loaded { diagnostics, diagnostic_count }` (les 100 premiers), et `ortelia-presentation` les copie dans la barre des avertissements. Ils sont figés à l'ouverture (`AppContext::save` le dit : « its diagnostics stay »).
- **Facettes perdues.** `metamodel/file.rs` lit `pattern`, `min`, `max`, `minLength` et `maxLength` d'un `DataTypeDef`, mais la compilation ne garde que le type de base (test `derived_type_is_stored_as_its_base_type`) : `Attribute` n'a ni facette ni type déclaré.
- **Résolution.** `Store::resolve_links` construit un index des identifiants par classe cible (`identifier_index`, limité aux classes cibles d'une référence non contenante) puis parcourt les emplacements de liens. `Document::resolve_links` l'appelle une fois, hors du journal, depuis `AppContext::open` après la dernière source.
- **Révision.** Chaque transaction qui change quelque chose augmente la révision du Document (`Edit` est un garde : la fin de la transaction est son `Drop`). La présentation recalcule ce qui dépend du document une fois par intention et par révision (`refresh_modified`, lignes de l'arbre, index de la table).
- **Formulaire.** La copie de travail ne garde que les différences (`FormView::edits`, `link_edits`) ; `typing` garde un nombre ou une date en cours de frappe, lu au départ du champ.
- **Libellés.** La boîte de suppression nomme des objets quelconques par des `ObjectLabels` construits pour les classes des lignes montrées (`actions.rs`).

## Goals / Non-Goals

**Goals:**
- Un seul mécanisme de problèmes, dans `ortelia-model`, testable sans présentation, où le changement `contraintes` branchera ses conditions.
- Des problèmes justes à chaque révision, et sur la copie de travail pour les règles propres à un objet.
- Un coût nul pour un modèle sans facette, sans identifiant désignable et sans référence non contenante, et moins de 200 ms pour 100 000 personnes.
- Une forme de problème réutilisable par la future vue des problèmes.

**Non-Goals:**
- Validation incrémentale, contraintes, navigation depuis la boîte, marque dans la table, marques d'avertissement et d'information (voir la proposition).

## Decisions

### D53. Module `validation` dans `ortelia-model`

Les règles ne lisent que le modèle et le Store : elles vont dans la couche 0, à côté du Store (`crates/ortelia-model/src/validation.rs`, tests dans `validation/tests.rs`).

```rust
pub struct Problem {
    pub object: ObjectId,
    pub feature: Feature,      // enum Feature { Attribute(AttrId), Reference(RefId) }
    pub position: u32,         // position in a list of references; 0 otherwise
    pub kind: ProblemKind,
}

pub enum ProblemKind {
    Required { lower_bound: usize },
    Pattern { pattern: String },
    Min { min: f64 },  Max { max: f64 },
    MinLength { min: i64 },  MaxLength { max: i64 },
    DuplicateIdentifier,
    Unresolved { target: String, identifier: String }, // the name of the target class
}

pub fn validate(store: &Store) -> Vec<Problem>;
pub fn validate_object(store: &Store, obj: ObjectId, edits: &Edits<'_>) -> Vec<Problem>;
```

- `Problem::severity()` rend `Severity::Error` pour tous les genres actuels. `Severity` est l'énuméré de `metamodel::file` (déjà lu pour les contraintes), réexporté : le changement `contraintes` donnera aux siennes leur sévérité déclarée.
- `Problem` implémente `ToUserMessage` (identifiants `validation-required`, `validation-pattern`, `validation-min`, `validation-max`, `validation-min-length`, `validation-max-length`, `validation-duplicate-identifier`, `validation-unresolved`, dans `locales/*/data.ftl`) et `Display` pour le journal, qui ne cite jamais une valeur des données : ni l'identifiant d'une référence non résolue, ni la valeur fautive. Le motif, le minimum et les longueurs viennent du modèle : ils peuvent être cités.
- `Unresolved` garde le nom de la classe cible, et non son `ClassId` : `ToUserMessage` rend un message sans accès au modèle.
- Un problème ne cite pas la valeur fautive : le cadre est sur le champ qui la montre. Pas de troncature à gérer, et rien à cacher au journal.
- **Identité stable** : `(object, feature, position, discriminant de kind)`. Elle sert à comparer deux validations (tests) et servira à la vue des problèmes.
- *Alternative écartée* : les règles dans `ortelia-presentation`. Elles n'y liraient que le Store, et le changement `contraintes` devrait alors évaluer ses conditions dans la présentation, alors que la validation d'un fichier pourra un jour servir hors interface (ligne de commande, mode design).

### D54. Parcours dans l'ordre du document, une passe et un index

`validate` :
1. **Index des identifiants désignables**, seulement si le modèle a des références non contenantes : pour chaque classe cible (la même liste que `identifier_index`), les objets vivants de cette classe et de ses sous-classes, groupés par valeur d'identifiant ; un groupe de plus d'un objet marque ses objets (`HashSet<ObjectId>`). Un objet compté sous deux cibles (`Type` et `DataType`) ne donne qu'un problème.
2. **Parcours en profondeur depuis la racine**, enfants dans l'ordre des références de contenance : pour chaque objet, ses attributs dans l'ordre de la classe (obligatoire, facettes, identifiant en double), puis ses références (borne inférieure, références non résolues avec leur position).

Le parcours donne l'ordre du document sans tri. Les objets de l'annuaire n'ont ni facette ni identifiant désignable : la seule règle évaluée est la borne inférieure de `nom`, un test de valeur présente par personne. Le coût est un parcours du Store, de l'ordre de la préparation du filtre de la table, mesuré dans `table-bench`.

*Alternative écartée* : parcourir l'arène dans l'ordre des indices, puis trier par position dans le document. Un tri de 100 000 entrées sans gain, et l'ordre des indices change avec les suppressions.

### D55. Facettes compilées par attribut

`metamodel::compile` remonte la chaîne des types de donnée d'un attribut (elle le fait déjà pour trouver le type de base) et fusionne leurs facettes dans une `Facets` partagée par `Arc`, attachée à `Attribute` (`Attribute::facets() -> Option<&Facets>`, `None` pour un type de base ou un énuméré) :

```rust
pub struct Facets {
    patterns: Vec<Regex>, // every pattern of the chain must match; `Regex::as_str` gives it back
    min: Option<f64>, max: Option<f64>,            // the strictest of the chain
    min_length: Option<i64>, max_length: Option<i64>,
}
```

- Le motif est compilé une fois par type de donnée, à la compilation du modèle, par la crate **`regex` 1.12** (API vérifiée dans Context7 : `Regex::new(&str) -> Result<Regex, regex::Error>`, `is_match`). Elle est déjà dans `Cargo.lock` par ses crates `regex-automata` 0.4 et `regex-syntax` 0.8 (dépendances de `tracing-subscriber`) : elle s'ajoute au `Cargo.toml` racine et à `ortelia-model`. Sa recherche est en temps linéaire (pas de retour arrière) : un motif écrit par l'utilisateur ne peut pas bloquer l'interface.
- `is_match` cherche une correspondance n'importe où dans le texte, comme `pattern` de JSON Schema : un motif qui veut tout le texte s'ancre (`^…$`), comme `Identifier`.
- Un motif invalide donne `ModelError::InvalidPattern { data_type, pattern }`, situé dans son fichier, avec son exemple et ses messages dans `model.ftl`.
- `Regex` n'implémente pas `PartialEq` : `Facets` compare ses motifs par leur texte si un test compare deux modèles compilés.
- Les longueurs se comptent en caractères (`str::chars().count()`), et non en octets : `é` compte pour un.
- `Model` est partagé par `Arc<Model>` ; `Regex` est `Send + Sync` et se clone à bas coût : rien ne change pour le partage entre threads.

*Analogie* : `Arc<Facets>` est un `std::shared_ptr<const Facets>` : plusieurs attributs d'un même type de donnée partagent la même instance.

### D56. Validation d'un objet avec la copie de travail

`validate_object(store, obj, &edits)` n'évalue que les règles propres à un objet (borne inférieure, facettes), en lisant chaque valeur d'abord dans `edits` puis dans le Store :

```rust
pub struct Edits<'a> {
    pub values: &'a [(AttrId, OwnedValue)],        // FormView::edits
    pub links: &'a [(RefId, Option<ObjectId>)],    // FormView::link_edits
}
```

Le formulaire construit les problèmes de l'objet montré ainsi : ceux de `validate_object` avec sa copie, plus ceux du document pour cet objet dont le genre est global (identifiant en double, référence non résolue). Un texte en cours de frappe dans un nombre ou une date (`typing`) n'est pas encore une valeur : il ne compte pas, comme pour Appliquer avant sa lecture. Le calcul est fait à la demande, pour un seul objet (une douzaine de champs), à chaque image : pas de cache.

*Alternative écartée* : valider la copie seulement à Appliquer (A de l'exploration) : le cadre mentirait pendant la saisie.

### D57. Nouvelle résolution à la fin d'une transaction

- Le Store tient un compteur des références non résolues (`unresolved_count`), tenu à jour à chaque écriture d'un `Slot::Unresolved` ou `Link::Unresolved` (lecture, suppression d'une cible, remplacement d'une branche) et à chaque résolution ou retrait. Un test compare le compteur à un parcours complet après chaque genre d'opération.
- `Edit::drop`, après avoir enregistré une transaction qui a changé quelque chose, appelle `Store::resolve_links` si le compteur n'est pas nul. Comme à l'ouverture, ni le journal ni la révision ne changent : le fichier écrit est le même. Un lien déjà résolu n'est jamais touché : `resolve_links` ne lit que les emplacements non résolus.
- **Suspendue pendant l'ouverture.** L'intégration d'une source est une transaction, mais une résolution après chaque source résoudrait vers les objets de la première source un identifiant qu'une source lue ensuite porte aussi : un type de donnée `String` déclaré dans `modele` serait désigné avant que les types de base n'arrivent, et l'ambiguïté ne serait plus vue (un lien résolu n'est jamais changé). `AppContext::open` suspend donc la résolution de fin de transaction (`Document::set_resolve_on_edit(false)`), lit toutes les sources, la rétablit puis résout une fois (`Document::resolve_links`), comme aujourd'hui. Le résultat est celui d'aujourd'hui ; en session, chaque transaction résout.
- `resolve_links` ne rend plus de liste de références non résolues pour des diagnostics ; il rend leur nombre, que `ortelia-service` journalise à l'ouverture (`application opened`, champ `unresolved`), sans identifiant.
- **Liens retenus par transaction.** La transaction garde les liens que sa résolution de fin a établis (`Transaction::resolved` : l'objet qui tient la référence et sa cible). Un changement d'identifiant ne rend modifiée une autre source que par des liens qui existaient avant lui : renommer un objet en l'identifiant qu'une référence non résolue d'une autre source garde résout cette référence sans rendre sa source modifiée, car son fichier porte déjà cet identifiant ; un renommage suivant la rend modifiée.
- Respect de D31 : seul le Document modifie le Store, et la résolution reste interne à `ortelia-model`.

*Alternative écartée* : enregistrer la résolution dans le journal (`Change::Linked`). Elle rendrait la source modifiée sans que son fichier change, et une transaction de lecture seule ne doit rien écrire.

### D58. Problèmes dans la présentation : un cache par révision

`ortelia-presentation`, module `validation` :

```rust
pub(crate) struct ValidationState {
    revision: u64,
    problems: Vec<Problem>,                       // document order
    by_object: HashMap<ObjectId, Range<usize>>,   // contiguous: the walk visits an object once
    marked: HashSet<ObjectId>,                    // objects with an ERROR, and their ancestors
    error_count: usize,
}
```

- `AppState::refresh_validation`, appelé après chaque intention comme `refresh_modified`, valide de nouveau si la révision a changé. Les problèmes d'un objet sont contigus dans `problems`, parce que le parcours visite un objet une fois et émet tous ses problèmes ensemble : `by_object` donne une tranche.
- `marked` : pour chaque objet qui a un problème `ERROR`, on remonte ses conteneurs (`Store::container`) en ajoutant chacun à l'ensemble, et l'on s'arrête au premier déjà présent : le coût est borné par le nombre d'objets marqués.
- Les messages restent des `Problem` : ils sont rendus dans la langue courante à l'affichage (boîte, bandeau, infobulles). Un changement de langue ne revalide rien.
- La validation est journalisée au niveau `debug` : nombre de problèmes et durée.

### D59. View-models

- **Barre d'état** : `AppState` donne le nombre d'erreurs (`✖ n erreur(s)`, message Fluent `validation-count`) à côté du nombre d'avertissements, et l'intention `ShowValidation` ouvre la boîte `DialogKind::Validation`. Les lignes de la boîte sont rendues à son ouverture et à chaque changement de langue ou de révision pendant qu'elle est ouverte : les 100 premières, nommées par des `ObjectLabels` construits pour les classes des objets montrés (comme la boîte de suppression), le libellé de la classe quand celui de l'objet est vide, et le libellé de la propriété (`LabelLookup`).
- **Avertissements** : `SourceStatus::Loaded` perd `diagnostics` et `diagnostic_count`, et `Message::MoreDiagnostics` disparaît. Le nombre d'avertissements ne compte plus que la configuration et les libellés manquants.
- **Bandeau** : `Banner` reçoit `marked: bool` (problème `ERROR` du document sur l'objet) ; `FormRef::problems()` donne le nombre et les lignes (`{propriété} : {message}`) de l'objet montré, selon D56.
- **Champs** : `FormRef::field_problems(field)` (champ d'un attribut : texte, case, liste d'énuméré…) et `FormRef::link_problems(cell)` (champ d'une référence) donnent la sévérité la plus grave et les lignes des problèmes de la propriété du champ.
- **Arbre** : `TreeRef::marked(row) -> bool`, lu dans `ValidationState::marked` pour les lignes visibles.

### D60. Dessin dans `ortelia-ui-egui`

- **Cadre d'un champ** : après le widget, `ui.painter().rect_stroke(response.rect, radius, Stroke::new(1.5, ui.visuals().error_fg_color), StrokeKind::Outside)` (egui 0.37, vérifié dans les sources : `Painter::rect_stroke(rect, corner_radius, stroke, StrokeKind)`, `Visuals::error_fg_color`), puis `response.on_hover_text(lignes)`. Le rouge suit le thème clair ou sombre. Un test sans rendu ne voit pas un cadre : il vérifie que l'interface lit `cell_problems` (nœud d'accessibilité du champ avec sa description) ; la capture vérifie le rendu.
- **Marque d'erreur** : une icône SVG propre à Ortelia, `crates/ortelia-ui-egui/icons/error.svg`, incluse par `include_bytes!` et enregistrée avec les icônes de l'application (`bytes://ortelia/builtin/error.svg`, même chargeur synchrone). Elle est peinte par `Image::paint_at` dans un carré de 9 points au coin bas gauche, après les décorations de la présentation, comme une décoration. Une ligne sans icône ni décoration n'a pas de marque (pas de support).
- **Barre d'état** : le nombre d'erreurs est un second bouton de la barre, après celui des avertissements.
- **Bandeau** : `✖ n erreur(s)` après le libellé, sur la même ligne, avec les lignes en infobulle : la hauteur du bandeau ne change pas.

### D61. Mesure

`table-bench` mesure `validate` sur le document ouvert (ligne « validation »), seuil de 200 ms pour 100 000 personnes.

## Risks / Trade-offs

- [Validation complète à chaque révision sur un gros document] → Une révision ne change qu'à Appliquer, à une création, à une suppression ou à une intégration, jamais à la frappe ; la mesure de 100 000 personnes tranchera. Si elle dépasse le seuil, la validation incrémentale (par objets changés, d'après le journal) est la suite naturelle : le journal donne déjà les objets touchés.
- [Nouvelle résolution qui accroche une référence à un objet créé sans intention de remplacement] → Comportement voulu, celui des proxies d'EMF, et la promesse de « garder les identifiants ». L'utilisateur voit la référence désigner l'objet dans la liste.
- [« Supprimer et garder les identifiants » alors qu'un autre objet porte le même identifiant] → Voulu : la résolution de fin de transaction relie aussitôt les références à cet autre objet, seul à porter l'identifiant gardé, comme pour une cible recréée. Le texte écrit ne change pas.
- [Compteur des références non résolues désynchronisé] → Un test le compare à un parcours complet après chaque opération ; au pire, une résolution est faite pour rien ou manquée jusqu'à la transaction suivante, sans perte de données.
- [Marque d'erreur sur toute la branche d'un gros modèle très fautif] → Assumé : c'est ce qui guide jusqu'à l'objet tant que la vue des problèmes n'existe pas.
- [Une classe créée est en erreur jusqu'à ce qu'on la nomme] → Normal pour un éditeur ; les valeurs par défaut (incrément 12) n'y changeront rien pour `name`.
- [Retrait des diagnostics de lecture] → Les tests qui les vérifiaient passent à la validation ; une application qui ouvre un fichier avec des attributs obligatoires absents les voit toujours, désormais dans la boîte des erreurs de validation.
- [Motif `regex` différent des motifs de JSON Schema (ECMA-262)] → La syntaxe courante (classes, ancres, quantificateurs) est la même ; les références arrière et les assertions de voisinage n'existent pas dans `regex` et donnent une erreur de modèle explicite.
