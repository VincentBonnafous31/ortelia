# Design

## Context

Aujourd'hui (voir proposal.md, « Why ») :
- `ortelia-service` (`AppContext::open_with`) parcourt `app.model.files`, remplace chaque nom réservé (`ortelia:metamodel`) par le modèle intégré (`BuiltinModel::file`), lit les autres fichiers relativement au dossier de `app.json`, puis appelle `Model::load(&[NamedModelFile])` (`ortelia-model`).
- `Model::load` lit tous les fichiers (erreurs de version et de syntaxe de chacun), refuse le package `ortelia` hors du métamodèle intégré et un modèle intégré cité deux fois (`BuiltinTwice`), puis appelle `compile::compile(&[ModelFile], builtin: &[bool])`.
- `compile` (passe 1) construit **un** index des classes (`NameIndex<ClassId>`) et **un** index des types (`NameIndex<TypeEntry>`) pour tous les fichiers, qui servent aux super-classes (passe 2), aux types des propriétés (passe 3) et aux types de base des types de donnée (passe 1). Les contraintes (passe 5) sont vérifiées par `condition::check_condition(&Model, ..)`, qui résout la classe d'un `InstanceOf` par `Model::find_class`, l'index global.
- `analysis::analyze` convertit les modèles du document en `ModelFile` (`Reader`) et les compile ensemble, sans modèle intégré.
- `DeclPath` situe chaque déclaration par l'indice de son fichier : on sait donc quel fichier déclare chaque classe et chaque type.

## Goals / Non-Goals

**Goals :**
- Charger un modèle à partir d'un fichier racine en suivant les imports, avec toute la logique (parcours, identité, ordre, cycles, erreurs) dans `ortelia-model`, testable sans disque.
- Donner à chaque fichier son périmètre de noms, sans second compilateur ni changement du `Model` compilé.
- Garder `Model` et ses index globaux pour `app.json`, le `_type_` et le Store.

**Non-Goals :**
- Lire un fichier depuis l'analyse (troisième changement de l'incrément).
- Des espaces de noms par fichier au-delà de la compilation : un `ClassId` reste global, et deux fichiers ne peuvent pas déclarer le même nom complet.

## Decisions

### D181. Le parcours des imports est dans `ortelia-model`, la lecture des fichiers dans `ortelia-service`

`ortelia-model` reçoit un lecteur, une fermeture fournie par le service :

```rust
// ortelia-model, module metamodel::load (nouveau)
pub struct ReadFile { pub key: String, pub name: String, pub text: String }
pub enum ReadError { NotFound, Unreadable { message: String } }

impl Model {
    pub fn load_from(
        root: &str,
        read: &mut dyn FnMut(Option<&str>, &str) -> Result<ReadFile, ReadError>,
    ) -> Result<Model, Vec<ModelLoadError>>;
}
```

`read(importer, import)` reçoit la clé du fichier qui importe (`None` pour la racine, citée par `app.json`) et l'import tel qu'il est écrit ; il rend la clé du fichier (son identité), son nom pour les messages et son texte. `ortelia-model` traite lui-même les noms réservés (préfixe `ortelia:`, `BuiltinModel::by_name`) : le lecteur ne voit que des chemins.

Dans `ortelia-service`, le lecteur résout l'import relativement au dossier de la clé qui importe (le dossier de `app.json` pour la racine), prend pour clé le chemin canonique (`std::fs::canonicalize`) et pour nom le chemin joint, tel que l'utilisateur le reconnaît (`examples/model-editor/../annuaire/x.model.json`). `NotFound` vient de `io::ErrorKind::NotFound`, toute autre erreur de lecture donne `Unreadable` avec le message du système (comme `system-other`).

Alternatives écartées :
- Un trait `ModelReader` : un seul appelant et une seule méthode ; une fermeture `&mut dyn FnMut` suffit (comme un `java.util.function.BiFunction` passé en paramètre), sans généricité.
- Tout dans le service : le parcours (cycles, identité, ordre) ne serait testable qu'avec des fichiers ; dans `ortelia-model`, les tests passent une `HashMap` de textes.
- La racine lue à part par le service : la traiter comme un import sans importeur donne les mêmes erreurs (introuvable, nom réservé inconnu) pour `model.file` et pour un import.

### D182. Parcours en profondeur, imports d'abord, chaque fichier une fois

Le parcours est un parcours en profondeur en postfixe (imports avant l'importeur), dans l'ordre des imports déclarés, avec trois états par clé : inconnue, en cours, chargée. Un import d'une clé en cours est un cycle : l'erreur `ImportCycle { files }` cite les noms de la pile depuis cette clé jusqu'à l'importeur, puis de nouveau la clé. Un import d'une clé chargée ne fait rien (losange, même fichier par deux chemins, import répété). Un fichier illisible (syntaxe, version, introuvable) donne son erreur et ses imports ne sont pas suivis ; le parcours continue avec les autres. On ne compile que si aucune erreur de lecture.

L'ordre postfixe garde l'ordre actuel de l'éditeur (métamodèle, puis `editor.model.json`) et compile un fichier après ceux dont il dépend, comme un éditeur de liens qui lit les bibliothèques d'abord. Il fixe aussi la numérotation des `ClassId`, sur laquelle compte l'analyse (classes dans l'ordre des déclarations, fichier par fichier).

La version d'un fichier est lue avant tout (`declared_format_version`), comme aujourd'hui. Le refus du package `ortelia` s'applique à tout fichier non intégré atteint. `BuiltinTwice` disparaît : un modèle intégré importé deux fois est chargé une fois.

Nouvelles variantes de `ModelLoadErrorKind`, avec `file` = le nom de l'importeur (aucun pour la racine) : `ImportNotFound { import }`, `ImportUnreadable { import, message }`, `ImportCycle { files }` ; `UnknownBuiltin { name }` reste. Messages dans `model.ftl` (français, anglais), exemples dans `message::samples()`. La liste des fichiers d'un cycle s'écrit avec ` -> `, comme un cycle d'héritage.

`Model::load(&[NamedModelFile])` disparaît : `load_from` compile lui-même les fichiers chargés, avec les périmètres calculés par le parcours. `problems_model` passe par `Model::load_builtin(BuiltinModel::Problems)` (le texte intégré, compilé seul) ; `BuiltinModel::by_name` ne connaît que les modèles importables, et `ortelia:problems` ne l'est pas. Les tests passent `Model::load_texts(racine, &[(nom, texte)])`, un lecteur sur une liste de textes.

### D183. Le périmètre d'un fichier : des index par fichier dans la compilation

`compile(files, info)` reçoit, pour chaque fichier, ce que la compilation en sait en plus de son texte (`FileInfo { name, builtin, scope }`) : son nom pour les messages, s'il est intégré, et les indices des fichiers visibles, lui-même et ses imports directs (`scope: Option<Vec<usize>>`). Sans périmètre (`Model::compile` des tests et outils, `info` vide), chaque fichier voit tout, comme aujourd'hui.

La passe 1 garde les index globaux (doublons par le nom complet, `Model::find_class`, `find_enum`, clés de libellé) et construit en plus, pour chaque périmètre distinct, un index des classes et un index des types limités à ce périmètre (`Scope { classes, types }`, rangés dans `Scopes` avec le périmètre de chaque fichier), les types de base compris. Des fichiers de même périmètre partagent leur index (le cas courant : un seul fichier, ou des fichiers sans imports). La super-classe, le type d'une propriété et le type de base d'un type de donnée se résolvent dans l'index du fichier de la déclaration (`DeclPath::file`), au lieu de l'index global.

Un nom qui ne désigne rien dans le périmètre mais un seul élément de l'index global donne la nouvelle erreur `ModelError::NotImported { name, file }` (le nom du fichier qui déclare l'élément), à la place de l'erreur « inconnu » ; ambigu ou absent partout, rien ne change. Le doublon d'un élément exclu de l'index global (seconde déclaration) n'entre pas non plus dans les index par fichier.

Alternatives écartées :
- Un index de suffixes par fichier calculé à chaque résolution : coût par nom, alors que les index sont petits et construits une fois.
- Les imports transitifs : écartés par le porteur du projet (proposal.md) ; un fichier importe ce qu'il nomme, comme en Java.

### D184. La classe d'un `InstanceOf` d'une contrainte se cherche dans le périmètre de son fichier

`check_condition_in` prend un résolveur de noms de classe ; `check_condition`, inchangée, l'appelle avec `ClassNames::Model` :

```rust
pub enum ClassNames<'a> { Model, Scope(&'a dyn Fn(&str) -> Result<ClassId, ConditionErrorKind>) }
```

`ortelia-config` garde `check_condition` (tous les modèles chargés, D177 inchangée) ; `compile_constraints` passe le résolveur du périmètre du fichier de la classe (`Scopes::condition_class`), qui rend l'erreur de la condition elle-même, qui donne aussi l'erreur « non importé » (nouvelle `ConditionErrorKind::NotImported { class, file }`, reprise par `ModelError::Constraint`). Une enum plutôt qu'un paramètre générique : un seul point d'appel par variante, et pas de monomorphisation à expliquer.

### D185. Format des fichiers de modèle 0.8 : `imports`, classe `Import` du métamodèle

`ModelFile` reçoit `#[serde(default)] imports: Vec<ImportDef>` avant `packages`, `ImportDef { model: String }` en `deny_unknown_fields`. Le métamodèle déclare la classe `Import` (attribut `model`, `String`, obligatoire) et `Model.imports` (contenance, `0..*`), avant `packages` pour que l'écriture d'un modèle par Ortelia place `imports` avant `packages`. `MODEL_FORMAT_VERSION` passe à `0.8`, et `Model.formatVersion` a pour valeur par défaut `0.8` (test existant). Le test `metamodel_schema` apparie `ImportDef` et `Import`.

### D186. `app.json` 0.24 : `model.file`

`ModelSection { file: String, root: String }` remplace `files`. La lecture refuse `files` comme toute clé inconnue. `AppContext::open_with` appelle `Model::load_from(&app.model.file, &mut lecteur)`. Un fichier racine qui ne peut pas être lu reste, comme avant, une erreur du système sur son chemin complet (`OpenError::Io`), comme pour `app.json` : son message ne parle pas d'import. Le lecteur du service la garde de côté quand il lit la racine (appel sans importeur), et l'ouverture la rend à la place des erreurs du modèle (écart constaté à la réalisation : le message « Modèle introuvable » d'`error-messages` cite le chemin complet). Un import illisible garde le genre de l'erreur du système (`ReadError::Unreadable { kind, message }`), rendu dans la langue courante comme celle d'un fichier de l'application (`io_message`).

### D187. L'analyse compile les modèles intégrés importés par les modèles du document

`Reader::model_file` convertit les objets `Import` (un import sans `model` est écarté, comme un élément incomplet). `analyze` compile, avant les modèles du document, chaque modèle intégré qu'ils importent, une fois, marqué intégré (`builtin`) ; le périmètre d'un modèle du document est fait des modèles du document (qui peuvent être les fichiers qu'il importe, que l'analyse ne suit pas) et des modèles intégrés qu'il importe, celui d'un modèle intégré lui-même. Un import d'un nom réservé inconnu devient un problème de compilation que l'analyse pose elle-même sur l'objet `Import` (propriété `model`, erreur `ModelError::UnknownBuiltin { name }`, au message de `model-unknown-builtin`) : il n'est pas une erreur de la compilation, et aucun `Site::Import` n'est nécessaire. Un import d'un fichier est ignoré : l'analyse ne lit rien (`ortelia-model` n'a pas d'accès au disque). L'association des classes compilées aux objets `Class` du document (`Analysis::classes`) saute les classes des modèles intégrés, compilées d'abord.

Les modèles intégrés compilés pour l'analyse sont relus et recompilés à chaque révision avec le document : le métamodèle se compile en bien moins d'une milliseconde, et l'éditeur n'en importe qu'un. Si la mesure le contredit, ses `ModelFile` pourront être lus une fois (`LazyLock`, comme `problems_model`).

### D188. Éditeur de modèles

`editor.model.json` importe `ortelia:metamodel` ; `examples/model-editor/app.json` déclare `"model": { "file": "editor.model.json", "root": "Workspace" }`. La présentation de `Model` a pour enfants d'arbre `imports` puis `packages` ; `Import` a le gabarit `Import : {model}` (`Import: {model}`), l'icône `import` (SVG dessiné pour Ortelia, dans `examples/model-editor/icons/`) et la clé de libellé `Import.model` (« Modèle », « Model ») ; l'action `nouvel-import` (`Create` d'un `Import` dans `Model.imports`), libellée « Nouvel import » (« New import »), vient avant `nouveau-package-du-modele` dans le sous-menu « Nouveau ». Le formulaire d'un import est déduit (un champ de texte).

## Risks / Trade-offs

- [Deux fichiers indépendants ne peuvent toujours pas déclarer le même nom complet] → voulu : le `_type_` et `app.json` voient tout ; le message cite le nom complet, et un package distinct règle le conflit.
- [Chemin canonique sous Windows (`\\?\C:\…`)] → il ne sert que de clé d'identité, jamais de nom affiché ni écrit.
- [Tous les `app.json` et fichiers de modèle des tests changent de format] → changements mécaniques, regroupés dans une tâche par crate ; `gen-schemas --check` et les tests des exemples les gardent.
- [L'analyse ignore les imports de fichiers : en éditant un modèle qui importe un fichier, ses types importés sont inconnus] → limite assumée jusqu'au troisième changement, dite dans la feuille de route.

## Migration Plan

Pas de migration automatique (comme pour chaque version) : les fichiers du dépôt (`examples/`, `crates/ortelia-model/builtin/problems.model.json`, les textes des tests) passent à 0.8 et 0.24 dans ce changement. Un utilisateur hors du dépôt remplace `"files": [...]` par `"file"` du modèle racine et ajoute les `imports` dans ce modèle.
