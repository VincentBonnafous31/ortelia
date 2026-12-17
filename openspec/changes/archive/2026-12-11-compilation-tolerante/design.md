# Conception : le modèle édité compris par Ortelia, compilation tolérante

## Context

Motivation et périmètre : voir `proposal.md`. Exigences : `specs/model-analysis`, et les deltas de `metamodel`, `app-config`, `app-launch` et `model-editor`.

État actuel :

- `ortelia-model::metamodel::compile` (`compile.rs`) compile une liste de `ModelFile` en `Model` par passes successives : noms des classes, types, super-classes et cycles, propriétés, liens, valeurs par défaut, contraintes. Il rend `Result<Model, Located>` et s'arrête à la première erreur (17 sorties). `Located` ne porte que l'indice du fichier et une `ModelError`, qui nomme la classe, la propriété ou la contrainte en cause.
- `Model::load(&[NamedModelFile])` lit chaque fichier (version, syntaxe), puis compile ; la première erreur de lecture arrête tout. `ortelia-service` (`AppContext::open_with`) lit les fichiers de `model.files` depuis le dossier de `app.json`, et transmet l'erreur dans `OpenError::Model(ModelLoadError)`.
- Les identifiants des classes (`ClassId`) sont leurs indices dans l'ordre des déclarations, tous fichiers confondus. Une classe compilée ne sait pas de quel fichier elle vient.
- L'éditeur de modèles ouvre un fichier de modèle comme les données d'une application dont le modèle est le métamodèle : chaque package, classe, propriété, contrainte, condition est un objet du `Store`, et les références non contenantes (`superClass`, `type`, `baseType`, `InstanceOf.class`) sont des liens.
- `ortelia-model::validation::validate(store)` parcourt le document en profondeur et rend les problèmes dans l'ordre du document, ceux d'un même objet contigus. `ortelia-presentation::validation::ValidationState` revalide à chaque nouvelle révision et indexe les problèmes par objet (`by_object`, qui suppose cette contiguïté), avec les marques de l'arbre et les nombres par sévérité.

## Goals / Non-Goals

**Goals:**

- Une compilation qui rend toutes ses erreurs et un modèle partiel, sans changer le comportement des applications : une erreur refuse toujours l'ouverture.
- Des erreurs de compilation rattachées à l'objet et à la propriété du document qui les causent, sans deviner à partir des noms (deux classes peuvent avoir le même nom, c'est justement une erreur).
- Une analyse sans coût pour une application qui n'a pas de modèle d'Ortelia dans son document (l'annuaire et ses 100 000 personnes).
- Le code qui connaît la structure du métamodèle regroupé en un module de `ortelia-model`, gardé conforme au format par un test.

**Non-Goals:**

- La compilation de la copie de travail d'un formulaire ou d'un brouillon.
- Les imports, les noms qualifiés, le package de chaque classe (incrément 16).
- Supprimer toutes les erreurs en cascade (voir Risks).

## Decisions

### D1. Métamodèle inclus par `include_str!`, fichier laissé dans `examples/model-editor/`

`ortelia-model` gagne un module `metamodel::builtin` : `pub const METAMODEL: &str = include_str!("../../../../examples/model-editor/metamodel.model.json")` (chemin à ajuster à l'emplacement du module), et l'énumération `BuiltinModel { Metamodel }` avec `by_name("ortelia:metamodel")`, `name()` et `text()`. `include_str!` inclut le texte du fichier dans le binaire à la compilation, comme une ressource d'un jar Java lue par `getResourceAsStream`, ou un tableau généré par `xxd -i` en C ; Cargo recompile la crate quand le fichier change.

Alternatives écartées :
- *Déplacer le fichier dans la crate* (`crates/ortelia-model/metamodel/`) : une dizaine de scénarios des spécifications (`data-saving`, `data-sources`, `form-contents`, `object-chooser`, `ui-texts`…) ouvrent l'éditeur sur `examples/model-editor/metamodel.model.json` comme donnée. Le déplacement est prévu à l'incrément 17, avec le reste de l'éditeur (`app.json`, icônes, types de base) ; le faire maintenant le ferait deux fois.
- *Lire le fichier à côté de l'exécutable* : un fichier de plus à livrer, et une identité qui dépendrait de l'installation.

Une crate qui inclut un fichier hors de son dossier ne peut plus être publiée par `cargo package` ; aucune crate d'Ortelia n'est publiée.

### D2. Nom réservé résolu par le service, origine gardée par le modèle

`NamedModelFile` gagne un champ `builtin: Option<BuiltinModel>`. `ortelia-service` (`AppContext::open_with`) traite une entrée de `model.files` qui commence par `ortelia:` : `BuiltinModel::by_name` donne le texte inclus, sans lecture de fichier ; un nom inconnu donne l'erreur `ModelLoadErrorKind::UnknownBuiltin { name }`. `Model::load` refuse un modèle intégré cité deux fois (`ModelLoadErrorKind::BuiltinTwice`), et, dans un fichier qui n'est pas intégré, un package nommé `ortelia` à toute profondeur (`ModelError::ReservedPackage`, une erreur de compilation située dans son fichier).

La compilation reçoit, pour chaque fichier, s'il est le métamodèle intégré, et garde dans le `Model` les classes qui en viennent : `Model::metamodel_class(name) -> Option<ClassId>` ne trouve qu'une classe du métamodèle intégré. C'est l'identité de D4 de l'exploration : la classe `Model` de l'application est celle du métamodèle intégré, et non une classe qui en porte le nom.

Le package `ortelia` n'est vérifié que par `Model::load` : la compilation d'un modèle du document (D5), qui édite peut-être le métamodèle lui-même, n'est pas concernée. `ortelia-config` ne change pas : `model.files` reste une liste de chaînes.

### D3. Compilation tolérante : erreurs rassemblées, éléments écartés

`compile` devient `fn compile(files: &[CompileInput]) -> Compiled`, où `Compiled { model: Model, errors: Vec<CompileError> }`. Chaque passe reçoit `&mut Vec<CompileError>` et y pousse ses erreurs au lieu de sortir, comme un compilateur Java rapporte ses diagnostics à un `DiagnosticListener` et continue. `Model::load` garde sa signature de résultat : `Ok(model)` si `errors` est vide, sinon toutes les erreurs (`Err(Vec<ModelLoadError>)`). `Model::compile` (tests et outils) de même.

Chaque erreur écarte l'élément fautif et laisse compiler le reste :

| Erreur | Effet sur le modèle partiel |
|---|---|
| `DuplicateClass`, `DuplicateType` | la seconde déclaration reste compilée, mais son nom désigne la première |
| `UnknownSuperClass` | super-classe ignorée |
| `InheritanceCycle` | les classes du cycle perdent leur super-classe ; une erreur par cycle |
| `UnknownType` | propriété omise |
| `DataTypeBase` | type de donnée marqué fautif ; les attributs de ce type sont omis sans erreur |
| `DuplicateFeature`, `DuplicateLiteral`, `DuplicateConstraint` | le second élément est omis |
| `MultiValuedAttribute` | attribut omis |
| `InvalidBounds` | propriété gardée, avec les bornes par défaut |
| `InvalidDefaultValue` | valeur par défaut ignorée |
| `DuplicateIdentifier` | le second attribut perd son rôle d'identifiant |
| `TargetWithoutIdentifier`, `IdentifierNotText` | référence gardée : le modèle partiel ne sert pas à résoudre des liens, et l'omettre ferait échouer les chemins qui la traversent |
| `InvalidPattern` | motif ignoré |
| `Constraint` | contrainte omise ; une erreur par erreur de sa condition (la vérification d'une condition les rassemble déjà) |
| `ReservedPackage` | package compilé (erreur de chargement seulement) |
| `TooLarge` | compilation arrêtée, modèle vide |

Les identifiants (`ClassId` = indice de déclaration) ne changent pas : aucune classe n'est retirée par la compilation, ce qui évite de renuméroter.

### D4. Site d'une erreur : sa position dans les fichiers

`CompileError { file: Option<usize>, site: Site, error: ModelError }`. `Site` désigne la déclaration fautive par sa position dans le `ModelFile`, et la clé en cause :

```rust
pub enum Site {
    Model,                                        // aucune déclaration précise
    Package { path: Vec<usize> },                 // indices des packages, du fichier au package
    Class { class: DeclIndex },                   // DeclIndex : fichier, chemin des packages, indice
    Feature { class: DeclIndex, list: FeatureList, index: usize },
    Literal { enumeration: DeclIndex, index: usize },
    Enum { enumeration: DeclIndex },
    DataType { data_type: DeclIndex },
    Constraint { class: DeclIndex, index: usize },
    Condition { class: DeclIndex, constraint: usize, location: String },
}
```

avec la clé (`name`, `type`, `superClass`, `upperBound`, `defaultValue`, `pattern`…) dans un champ `key: Option<&'static str>`. Pour une condition, `location` est celle que donne déjà `check_condition` (`condition.conditions[1]`), complétée de la clé (`path`, `value`, `op`, `class`…). La position plutôt que le nom : deux déclarations de même nom sont justement une erreur, et la position désigne sans ambiguïté le second.

### D5. Modèle du document converti directement en `ModelFile`

Nouveau module `ortelia-model::analysis`, seul à connaître les noms des classes et des propriétés du métamodèle (`Package.classes`, `Attribute.type`…) : c'est le « code qui connaît le métamodèle » retenu par l'exploration. `fn to_model_file(store, model_obj) -> (ModelFile, Origins)` lit les objets d'un modèle du document par l'API du `Store` et construit le `ModelFile` équivalent ; `Origins` garde, pour chaque déclaration (même position que `Site`), l'`ObjectId` de son objet. Une référence non contenante s'écrit par l'identifiant actuel de sa cible, une référence non résolue par l'identifiant qu'elle garde, comme l'écriture d'un fichier. Un objet auquel manque une valeur obligatoire du format est omis avec son contenu (exigence « Élément incomplet écarté ») ; ses voisins gardent leur position dans `Origins`, qui ne compte que les déclarations écrites.

Alternative écartée : *l'aller-retour JSON en mémoire* (`write_json` de `ortelia-service`, puis `ModelFile::parse`), envisagé dans la feuille de route. (1) serde refuse tout le fichier à la première clé obligatoire absente : un attribut créé sans type empêcherait toute compilation ; (2) le texte perd le lien entre une déclaration et son objet ; (3) l'analyse dépendrait de `ortelia-service`, alors que le `Store` et la compilation sont dans `ortelia-model`.

Un test garde la conversion conforme au format, comme `tests/metamodel_schema.rs` garde le métamodèle conforme au schéma : les trois fichiers de modèle des exemples, lus comme données de l'éditeur puis convertis, donnent le même `ModelFile` que leur lecture directe (`PartialEq` dérivé sur les types de `metamodel::file`). Une nouvelle clé du format (changement `comparaisons-typees`) fait échouer ce test tant que la conversion ne la lit pas.

### D6. Modèles reconnus par leur classe, parcours élagué

`analysis::models_of(store) -> Vec<ObjectId>` : si `Model::metamodel_class("Model")` n'existe pas, aucun modèle, et l'analyse s'arrête sans parcourir le document (l'annuaire ne paie rien). Sinon, une table calculée une fois par modèle d'application, `can_hold[class]`, dit si une classe peut contenir, à quelque profondeur, un objet de `Model` ou d'une sous-classe ; le parcours ne descend que dans ces classes et ne descend pas sous un modèle trouvé. Dans l'éditeur, le parcours visite la racine `Workspace` et s'arrête à `/model` ; il ne visite ni les packages ni les types de base.

Les modèles trouvés sont convertis et compilés ensemble (un `ModelFile` par modèle, leur indice tenant lieu de fichier), comme les fichiers de `model.files`.

### D7. Problèmes de compilation ajoutés par le parcours de la validation

`ProblemKind` gagne `Compile(ModelError)` : sévérité `Error`, propriété donnée par `Site` (clé convertie en `Feature` de la classe de l'objet), position 0. Le message est celui de la `ModelError`, déjà traduit (`model.ftl`).

`analysis::analyze(store) -> Analysis { model: Option<Arc<Model>>, problems: HashMap<ObjectId, Vec<Problem>> }` rattache chaque `CompileError` à son objet par `Origins` (une erreur sans objet précis va à l'objet `Model`). `validation::validate` reçoit ces problèmes (`validate_with(store, &analysis.problems)`) : pour chaque objet, après ses propres problèmes, il ajoute ceux de la compilation, sauf ceux dont la propriété figure déjà parmi ses erreurs (exigence « La validation l'emporte » ; un avertissement ne masque pas une erreur de compilation). L'ordre du document, la contiguïté par objet dont dépend `ValidationState::by_object`, les marques de l'arbre et les nombres viennent ainsi sans code nouveau dans la présentation.

Alternative écartée : *fusionner dans la présentation* deux listes déjà triées. Il faudrait un rang de chaque objet dans l'ordre du document, que seul le parcours connaît.

### D8. Analyse à chaque révision, dans `ValidationState`

`ortelia-presentation::validation::ValidationState::refresh` appelle `analysis::analyze` puis `validate_with`, à la même condition qu'aujourd'hui (révision changée), et garde `Analysis::model` : le modèle partiel de la révision, que lira `comparaisons-typees` (accès `AppState::analysis_model()`, `#[cfg(test)]` d'abord s'il n'a pas d'autre lecteur). Un compteur `#[cfg(test)]` d'analyses, comme celui des validations, vérifie « Sans nouvelle révision ».

Le journal ne donne que des nombres (`debug!` : nombre de modèles, d'erreurs, durée) : les noms d'un modèle édité sont des données de l'utilisateur.

### D9. Ouverture : toutes les erreurs

`OpenError::Model(ModelLoadError)` devient `OpenError::Model(Vec<ModelLoadError>)` ; `user_messages` et `Display` les rendent toutes. La boîte d'ouverture les liste déjà, vingt au plus.

### Couches

- `ortelia-model` : `metamodel::builtin`, compilation tolérante (`compile.rs`), `Site`, `CompileError`, `Model::metamodel_class`, `ModelError::ReservedPackage`, `ModelLoadErrorKind::{UnknownBuiltin, BuiltinTwice}`, module `analysis`, `ProblemKind::Compile`, `validate_with`.
- `ortelia-config` : aucun changement.
- `ortelia-service` : noms réservés de `model.files`, `OpenError::Model` à plusieurs erreurs.
- `ortelia-presentation` : `ValidationState` (analyse), messages.
- `ortelia-ui-egui` : aucun changement (les problèmes passent par les chemins existants).

Aucune bibliothèque nouvelle.

## Risks / Trade-offs

- [Erreurs en cascade sur les conditions] Une propriété omise (type inconnu, attribut multivalué) fait échouer le chemin d'une condition qui la lit. → Accepté : la seconde erreur disparaît avec la première, et elle est sur un autre objet. La super-classe ignorée et le type de donnée fautif n'entraînent pas d'erreur (scénario « Pas d'erreur en cascade »).
- [Conversion désynchronisée du format] Une clé ajoutée au format sans être lue par `analysis` fausserait l'analyse. → Test d'égalité des `ModelFile` (D5) sur les trois exemples.
- [Coût par révision] Conversion et compilation à chaque transaction dans l'éditeur. → Modèles de quelques centaines d'objets : de l'ordre de la milliseconde ; durée journalisée en `debug`. Aucun coût sans modèle d'Ortelia (D6).
- [Masquage trop large] Une erreur de compilation réelle masquée par un problème de validation de même propriété mais d'une autre nature. → La correction du problème de validation révèle l'erreur à la révision suivante ; c'est le choix « la validation l'emporte ».
- [Chemin `include_str!` hors de la crate] Fragile si `examples/` est réorganisé. → Le test « Métamodèle intégré compilé » échoue à la compilation même ; le déplacement est prévu à l'incrément 17.

## Migration Plan

Aucun format ne change. `examples/model-editor/app.json` cite `ortelia:metamodel` ; les tests qui construisent une application avec le métamodèle par son chemin passent au nom réservé (sinon le package `ortelia` est refusé). Retour arrière : revenir au chemin dans `model.files` suffit tant que la vérification du package réservé n'existe pas.
