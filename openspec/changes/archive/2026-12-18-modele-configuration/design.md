# Conception : modèle de la configuration

## Context

Motivation et périmètre : `proposal.md`. État de départ :

- Le métamodèle est intégré à `ortelia-model` (`metamodel::builtin`, `BuiltinModel::ALL` n'a que lui) et comparé au schéma des fichiers de modèle par `tests/metamodel_schema.rs`.
- L'écriture JSON (`ortelia_service::json::write`) omet un attribut sans valeur, une référence vide et une liste vide. Elle écrit `_type_` quand la classe déclarée de la référence a des sous-classes.
- Un nom est écrit par `Designations::written(classe cible, objet)` : le plus court suffixe du nom complet qui désigne l'objet. Les noms sont résolus par classe cible : un canal et une icône de même nom ne se gênent pas.
- `ElementLabel.element` désigne une classe, une propriété ou un littéral (`ElementNames`) ; le métamodèle ne leur donne pas de super-classe commune.
- Les types de `app.json` sont dans `ortelia-config` et implémentent `PartialEq`.

Les numéros de décision suivent ceux de `docs/architecture-couches.md`.

## Goals / Non-Goals

**Goals :**
- un seul mécanisme de lecture, de validation et d'écriture pour un modèle, des données et une configuration ;
- aucune règle propre à `app.json` dans le Store ou dans l'écriture JSON ;
- une divergence entre le format et son modèle fait échouer un test.

**Non-Goals :**
- remplacer la lecture de `app.json` par les types serde : elle reste la seule qui ouvre une application ;
- faire signaler par le modèle les règles de la vérification (`check.rs`).

## Decisions

### D227. `app.model.json` dans `ortelia-model`, sous le nom `ortelia:app`

Le fichier va dans `crates/ortelia-model/builtin/`, à côté du métamodèle. `BuiltinModel` reçoit la variante `App`, ajoutée à `ALL`. Le chargement suit déjà les imports d'un modèle intégré : `ortelia:app` importe `ortelia:metamodel`, compilé une seule fois.

`ortelia-config` aurait été le voisin naturel des types du format, mais la résolution des noms réservés est dans `ortelia-model`, qui ne dépend de personne. Le fichier n'est qu'un texte : il ne crée pas de dépendance de code. La version du format, constante de `ortelia-config`, est comparée à la valeur par défaut de `Application.formatVersion` par un test de `ortelia-config`.

Le package est `ortelia.app` : le package `app` dans le package réservé `ortelia`. Aucune application ne peut donc déclarer une classe de même nom complet. `Model::metamodel_class` MUST continuer à ne rendre que les classes du métamodèle : elle distingue les modèles intégrés au lieu de tester « vient d'un modèle intégré ».

### D228. Noms des classes

Un objet à `_type_` a pour classe la valeur de `_type_` : `File`, `Create`, `Field`, `Table`, `View`… Les autres ont un nom choisi, en évitant ceux du métamodèle :

| Super-classe abstraite | Classes |
|---|---|
| `Label` | `ElementLabel`, `TextLabel` |
| `Source` | `File`, `ModelImports` |
| `Action` | `Create`, `Delete`, `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`, `SaveAll`, `Quit`, `ToggleDesign` |
| `Element` | `Field`, `Group`, `Separator`, `Text` |
| `FieldWidget` | `TextField`, `TextArea`, `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField`, `DateTimeField` |
| `MenuEntry` | `Menu`, `Item`, `MenuSeparator`, `Languages` |
| `Content` | `View`, `Split` |
| `Widget` | `Table`, `Empty`, `Form`, `Tree` |
| aucune | `Application`, `Language`, `LabelText`, `Icon`, `ModelSection`, `Channel`, `Presentation`, `LabelSection`, `TableSection`, `Column`, `SortCriterion`, `FormSection`, `GridColumn`, `Cell`, `TreeSection`, `TreeChild`, `IconSection`, `IconRule`, `Decoration`, `PropertyDescriptor`, `ValueText`, `PresentationSet`, `Chooser`, `Selectable`, `Window` |

Énumérés : `SourceFormat`, `Align`, `SortOrder`, `Corner`, `ChooserResult`, `Direction`, aux littéraux écrits comme dans le format (`left`, `topLeft`). `CompareOp` est celui du métamodèle.

Une clé partagée par tous les genres d'une famille est portée par la super-classe si son caractère obligatoire est le même partout, sinon par chaque classe (`label` est obligatoire pour `Create` et `Delete`, facultatif pour les autres actions).

Les identifiants sont `id`, `key`, `code` ou `name` selon la clé. `Application.id` n'est pas un identifiant au sens du modèle : sinon le nom complet de chaque source commencerait par celui de l'application, sans que rien ne la désigne.

### D229. Références et textes

| Cible | Clés |
|---|---|
| `TextLabel` | `title`, `label` (source, action, champ, groupe, texte fixe, menu, valeur décrite), `text` d'un libellé d'objet |
| `Language` | `lang` |
| `Icon` | `default`, `icon` |
| `Channel` | `send`, `receive` |
| `Action` | `action` |
| `File` | `source` d'une action de source, `of` |
| `PresentationSet` | `extends`, `presentations` d'un widget et d'un sélecteur |
| `Chooser` | `chooser` |
| `Class` (métamodèle) | `root`, `class`, `owner` |
| `ModelElement` (métamodèle) | `element` |

`owner` est le nom d'une classe, comme `class` : il devient une référence, alors que `reference`, dont le sens dépend de `owner`, reste un chemin. `document` reste un texte : il désigne un document d'Ortelia, pas un objet.

Une référence non résolue garde son texte et se réécrit telle quelle. Une configuration qui cite un nom absent se lit donc et s'écrit sans perte, avec un problème de validation.

### D230. Clé `qualified` d'une classe

Sans elle, `"element": "Personne.nom"` se réécrirait `"element": "nom"`, puis changerait dès qu'une autre classe reçoit un attribut `nom`. Le nom complet écarterait l'instabilité, mais il est long et change avec le package.

`ClassDef.qualified` (`bool`, `false` par défaut) est compilé en un drapeau de la classe, vrai si elle ou une super-classe le déclare. `Designations::written` lit le drapeau de la classe de l'objet et passe à `NameIndex::written` un nombre minimal de segments, 2 au lieu de 1, borné par la longueur du nom complet. C'est la seule différence : la résolution ne change pas, ni les noms de la compilation, où seules les classes et les énumérés s'écrivent.

L'alternative, une option sur la référence (`element`), obligerait chaque futur modèle qui désigne une propriété à la répéter, et deux références pourraient écrire le même objet de deux façons.

La présentation montre une référence par sa forme écrite : les listes et les gabarits montrent donc aussi `Personne.nom`. Aucune référence des modèles actuels n'a pour cible une propriété ou un littéral : rien d'autre ne change.

### D231. `ModelElement` dans le métamodèle

Classe abstraite, d'attribut identifiant `name` (`Identifier`, obligatoire), super-classe de `Class`, `Feature` et `EnumLiteral`, qui perdent leur propre attribut `name`. `Feature` et `EnumLiteral` déclarent `qualified`. `Type` et `Package` gardent le leur : un libellé ne les désigne pas, et le type de base `String` rendrait ambigu un élément de même nom.

Conséquences :
- l'ordre des attributs ne change pas, `name` restant hérité en tête : les fichiers de modèle se réécrivent à l'identique ;
- `ModelElement` ne décrit aucun objet d'un fichier : comme `Type`, elle n'a pas de paire dans le test de conformité ;
- l'application de design nomme l'attribut par la classe qui le déclare : `Class.name`, `Feature.name` et `EnumLiteral.name` deviennent `ModelElement.name`, avec `class` si les textes diffèrent.

### D232. Liste vide, liste absente

L'écriture JSON omet une liste vide, et le Store ne distingue pas les deux. Le format suit, plutôt que l'inverse : écrire les listes vides remplirait les fichiers de clés sans contenu, et une présence à part serait une notion nouvelle dans le Store.

- `TreeDef.children`, `FormDef.elements` et `texts` des deux libellés : `#[serde(default)]`. Les autres listes obligatoires refusent déjà une liste vide à la vérification ; un test les parcourt toutes.
- `WindowDef.menu` et `columns` d'un formulaire ou d'un groupe : des listes simples, `#[serde(default)]`, et non plus des `Option<Vec<_>>` ; l'état ambigu ne se représente plus. Vides, elles valent la barre et la grille par défaut ; l'erreur d'une grille sans colonne disparaît.
- Une section vide (`"tree": {}`) est un objet : elle est écrite, et arrête toujours l'héritage.

### D233. Deux tests gardent le modèle

**Conformité** (`ortelia-model/tests/app_schema.rs`). La comparaison de `metamodel_schema.rs` passe dans un module commun aux deux tests, paramétré par les paires définition / classe et par les familles polymorphes (définition à `oneOf`, super-classe). Elle est étendue, pour les deux modèles, aux types des valeurs et aux énumérations. Une clé dont le modèle fait une référence non contenante est un texte, ou une liste de textes, dans le schéma.

**Aller-retour** (`ortelia-service`). Les deux `app.json` sont lus par l'application d'essai, écrits, puis :
1. relus comme données : mêmes objets, valeurs et cibles, et mêmes octets à la seconde écriture ;
2. lus comme `AppFile` : égal à l'original, `menu` vide ramené à absent ;
3. ouverts : sans erreur ni avertissement. Le relevé des textes montrés, dans `ortelia-presentation` (test `shown_texts_tests`), est refait sur les fichiers réécrits et comparé à la même référence.

L'égalité de `AppFile` demande que les noms soient écrits comme dans le dépôt. Un nom inutilement qualifié y serait raccourci : la comparaison le montrerait, et le fichier du dépôt prendrait la forme d'Ortelia.

### D234. Éditeur de configuration d'essai

Fichiers dans `crates/ortelia-service/test-apps/config-editor/` :
- `config.model.json` : importe `editor.model.json`, `ortelia:app` et `ortelia:metamodel` ; la classe `ConfigWorkspace`, sous-classe de `Workspace`, ajoute `application`, un `Application` ;
- `config.app.json` : seulement ce qui s'ajoute à l'éditeur de modèles, c'est-à-dire la source `application` de cible `/application`, les libellés et les présentations des classes de la configuration.

`test_apps::copy_config_editor(dossier)` construit l'`app.json` complet depuis celui de l'application de design : classe racine et modèle remplacés, listes `sources`, `labels` et `presentations` prolongées par `serde_json::Value`. Copier le millier de lignes de l'application de design obligerait à tenir deux fichiers. L'arbre de `ConfigWorkspace` liste `application`, puis les enfants de `Workspace`.

L'ordre des sources est sans effet : les références se résolvent une fois toutes les branches chargées.

Les formulaires sont déduits du modèle. Une référence non contenante y est déjà une liste, et une condition s'édite par les nœuds de l'arbre, sans champ typé (ses chemins, non modifiables dans l'application de design, y sont saisissables) : son contexte est une présentation et non une contrainte, ce que l'incrément 19 traitera.

`cargo xtask config-editor --out <dossier>` appelle cette fonction. `xtask` a donc `ortelia-service` avec `test-support` en dépendance normale, comme il a déjà `ortelia-config` avec `json-schema`. L'exécutable livré est compilé seul (`-p ortelia`) et n'en reçoit rien ; `cargo tree -p ortelia -e features` le vérifie. Un exemple Cargo de `ortelia-service` éviterait cette dépendance, mais les outils du dépôt sont tous dans `xtask`.

## Risks / Trade-offs

- [Deux formats changent, donc beaucoup de textes de test] → remplacement mécanique des versions en tête du changement, dans une tâche à part, tests au vert avant la suite.
- [Un point dans un identifiant de la configuration (`canal.a`), accepté par la vérification, est un problème de validation dans les données] → le lien reste résolu par le nom complet exact et le fichier se réécrit sans perte ; refuser le point dans `app.json` est à voir à l'incrément 19, avec les erreurs situées.
- [Un libellé d'élément raccourci par l'utilisateur (`"element": "nom"`) est réécrit `Personne.nom`] → voulu : même sens, forme lisible.
- [Renommer une classe met à jour `app.json`, renommer un attribut ne met pas à jour les chemins] → voulu dans ce changement, dit par un scénario ; les chemins se traitent à l'incrément 19.
- [Un modèle de plus à tenir avec le format] → c'est le rôle du test de conformité, qui nomme la clé et la classe.

## Migration Plan

Pas de migration automatique : les fichiers du dépôt sont convertis dans le changement. Un modèle au format 0.8 ou un `app.json` au format 0.27 d'un utilisateur demande seulement de changer sa version, sauf un `app.json` qui nomme une propriété du métamodèle par `Class.name`, `Feature.name` ou `EnumLiteral.name`.
