# Conception : types de donnée dérivés d'un type de base seulement

## Context

Toute la compilation des types est dans `ortelia-model` (couche 0), module `metamodel` :

- `compile.rs` : `resolve_type` suit les `baseType` d'un nom de type jusqu'à un type de base ou un énuméré, en gardant la chaîne des types de donnée rencontrés (`visited`) ; un type de donnée rencontré deux fois donne `ModelError::DataTypeCycle`. `merge_facets` fusionne les facettes de la chaîne (tous les motifs, les bornes les plus strictes), mises en cache par premier type de la chaîne (`facets: RefCell<HashMap<usize, …>>`). Un type de donnée n'est résolu que si un attribut l'utilise : un type inutilisé au type de base inconnu passe aujourd'hui sans erreur.
- `mod.rs` : `MODEL_FORMAT_VERSION` (`"0.4"`), `ModelError` et son `user_message()` ; `Facets` (une liste de motifs, des bornes facultatives), lue par la validation (`validation::facet_problems`).
- Messages : `crates/ortelia-presentation/locales/{fr,en}/model.ftl` (`model-data-type-cycle`), exemple dans `message::samples()` de `ortelia-model`.

Côté exemples, `BaseType` est déclarée dans `examples/model-editor/editor.model.json` (package `editor`), et `DataType.baseType` du métamodèle a pour type `Type`. Le garde `crates/ortelia-model/tests/metamodel_schema.rs` part des définitions du schéma (`PAIRS`) vers les classes du métamodèle : une classe du métamodèle sans définition dans le schéma n'y est pas signalée.

Aucun des quatre fichiers de modèle des exemples ne chaîne de types de donnée ; seuls des tests de `compile.rs` le font (`Code` → `Identifier`, `CodeCourt` → `Code`, `NoteHaute` → `Note`, cycle `X` ↔ `Y`).

## Goals / Non-Goals

**Goals:**
- Refuser à la compilation un type de donnée dont le type de base n'est pas un type de base, qu'il soit utilisé ou non.
- Simplifier la résolution d'un type : un seul saut d'un type de donnée à son type de base, facettes d'un seul type de donnée.
- Format 0.5 des fichiers de modèle ; `BaseType` dans le métamodèle, cible de `DataType.baseType`.

**Non-Goals:**
- La visibilité des champs d'un formulaire et le formulaire déclaré du type de donnée (`visibilite-champs`).
- Une contrainte du métamodèle qui signale une facette sans objet pour le type de base.
- Une migration des fichiers 0.4.

## Decisions

### D106. Un type de donnée dérive d'un type de base seulement, vérifié pour chaque type déclaré

Une passe de la compilation (`ortelia-model`, `compile.rs`), après la construction de la table des noms de types (`self.types`), parcourt tous les types de donnée déclarés (`decls.data_types`) : le nom de leur `baseType` MUST désigner une entrée `TypeEntry::Base`. Sinon, l'erreur nouvelle `ModelError::DataTypeBase { name, base_type }` est située dans le fichier du type de donnée (`decls.data_type_files[index]`), comme l'est aujourd'hui `DataTypeCycle`. Le même message couvre un type de donnée, un énuméré et un nom inconnu : dans les trois cas, le nom n'est pas celui d'un type de base, et l'utilisateur corrige de la même façon.

Le type de base de chaque type de donnée est retenu dans un vecteur indexé comme `decls.data_types` (`Vec<AttrType>`), et ses facettes, construites une fois, dans un vecteur de même index (`Vec<Option<Arc<Facets>>>`). `resolve_type` devient un `match` sans boucle : type de base, énuméré, ou type de donnée (son type de base et ses facettes, lus par l'index). Le cache `RefCell<HashMap<…>>`, `merge_facets` et sa fonction `strictest` disparaissent, avec `ModelError::DataTypeCycle`, son bras de `user_message()`, son exemple et `model-data-type-cycle` des deux catalogues.

- Analogie : on passe d'une liste chaînée parcourue à chaque attribut à un tableau précalculé, comme on remplacerait en Java une `HashMap` paresseuse par un tableau rempli dans le constructeur.
- Alternative écartée : vérifier dans `resolve_type`, donc seulement pour les types utilisés. Un type inutilisé et faux resterait silencieux, et l'éditeur produirait des fichiers que l'application refuse plus tard, quand un attribut l'utilise.

### D107. `Facets` n'a plus qu'un motif

Sans chaîne, un type de donnée déclare un motif au plus : la liste de motifs de `Facets` devient un `Option<Regex>` (`Facets::pattern`), et la validation (`facet_problems`) teste ce seul motif. Garder une liste aurait laissé croire à des motifs fusionnés qui ne peuvent plus exister.

### D108. `BaseType` dans le métamodèle, cible de `DataType.baseType`

`examples/model-editor/metamodel.model.json` déclare, dans le package `ortelia`, la classe concrète `BaseType`, qui hérite de `Type` (donc de son attribut identifiant `name`) et ne déclare rien d'autre ; `editor.model.json` ne la déclare plus et sa référence `BaseTypes.types` la désigne par son nom, résolu d'un fichier à l'autre comme aujourd'hui `Type`. `DataType.baseType` a pour type `BaseType`. Comme Ecore définit `EString` ou `EInt` dans son propre package, le métamodèle décrit ainsi les types prédéfinis que les noms désignent ; aucun fichier de modèle ne contient d'objet `BaseType`.

Conséquences, sans code nouveau :
- les candidats de la liste du champ `Type de base` (classe cible et sous-classes, `ortelia-presentation`) se réduisent aux six objets de `base-types.json` ;
- un fichier écrit à la main dont le type de base nomme un type de donnée ou un énuméré s'ouvre dans l'éditeur avec une référence non résolue (aucun objet `BaseType` de ce nom), signalée par la validation ;
- `base-types.json` ne change pas (ses objets n'ont pas de `_type_` : la classe vient de la référence `types`).

Le garde `metamodel_schema.rs` ne compare que les classes appariées à une définition du schéma : `BaseType` n'y est pas comparée, comme `Workspace`. Son commentaire d'en-tête, qui dit que les classes de l'éditeur sont dans `editor.model.json`, est corrigé.

Alternative écartée : garder `Type` comme type de `DataType.baseType` et ajouter une contrainte du métamodèle « ni type de donnée, ni énuméré ». Elle signalerait l'erreur, mais la liste de l'éditeur continuerait de proposer des candidats refusés.

### D109. Format 0.5 des fichiers de modèle

`MODEL_FORMAT_VERSION` passe à `"0.5"`, comme la valeur par défaut de `Model.formatVersion` dans le métamodèle (le test de `default-values` les compare) et la clé `formatVersion` des quatre fichiers de modèle des exemples. La syntaxe ne change pas : le changement de version signale qu'un fichier 0.4 valide peut ne plus l'être. Les fichiers de modèle écrits par les tests (chaînes `"formatVersion": "0.4"`) passent à `0.5` un par un, et non par un remplacement aveugle : des tests de `app.json` citent aussi d'anciennes versions de son propre format. Le commentaire de doc (`///`) de `DataTypeDef::base_type` dit « le nom d'un type de base » ; `cargo xtask gen-schemas` régénère `schemas/model.schema.json`.

## Risks / Trade-offs

- [Un utilisateur qui chaînait des types de donnée perd la réutilisation de facettes (`NoteHaute` qui resserre `Note`)] → Aucun exemple ne le fait ; le message d'erreur nomme le type de donnée et son type de base, et il suffit de recopier les facettes sur un type dérivé directement d'un type de base.
- [Un fichier de modèle 0.4 n'est plus lu] → Comme aux versions précédentes, l'erreur de version cite le fichier, la version lue et l'attendue ; changer la version à la main suffit quand le fichier ne chaîne pas de types.
- [Oubli d'une chaîne `0.4` dans un test] → Le test échoue sur l'erreur de version, qui cite les deux versions : l'oubli se voit au premier `cargo test`.
