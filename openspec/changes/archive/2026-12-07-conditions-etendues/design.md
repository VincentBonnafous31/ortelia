# Conception : conditions étendues

## Context

Les conditions structurées viennent de l'incrément 9 (D48 de `docs/architecture-couches.md`) et sont réparties sur trois crates :
- `ortelia-config`, module `condition` : les types lus par serde (`ConditionDef` et ses structures), la vérification contre une classe (`check_condition`, qui donne `CheckedCondition`) et cinq erreurs de `ConfigError` (`UnknownConditionAttribute`, `InvalidConditionValue`, `UnorderedComparison`, `EmptyConditionList`, `ConditionReference`). Elle s'appuie sur trois aides de la configuration : `resolve_shown` (module `shown`), `parse_storable` et `is_ordered` (module `features`) ;
- `ortelia-presentation`, module `condition` : l'évaluation (`holds(condition, store, obj)`), seule utilisatrice aujourd'hui, pour l'icône d'un objet (module `object_icon`) ;
- `ortelia-model` fournit déjà ce dont l'évaluation a besoin : `Store::get`, `Store::link`, `Store::container`, `Store::children`, `same_value`, `OwnedValue`, `parse_canonical`.

La validation (`ortelia-model`, module `validation`, D53–D56) évaluera les contraintes au changement suivant, sur le document et sur la copie de travail (`Edits`). Elle ne peut dépendre ni de la configuration ni de la présentation (règle des couches).

## Goals / Non-Goals

**Goals:**
- un seul module `condition` dans `ortelia-model` : définitions, vérification, évaluation, erreurs ;
- les quatre nouvelles conditions et les chemins pointés, vérifiés une fois et évalués sans recherche de nom ni allocation, sauf `Unique` et `Cycle`, qui en font une petite ;
- une évaluation qui sait lire une copie de travail, prête pour le changement `contraintes` ;
- un comportement inchangé pour les conditions existantes, aux messages d'erreur près.

**Non-Goals:**
- les contraintes dans les fichiers de modèle et leur évaluation par la validation (changement `contraintes`) ;
- les listes dans un chemin ;
- un index pour `Unique` (voir Risks).

## Decisions

### D62. Module `condition` dans `ortelia-model`

Les conditions sont un élément du format des fichiers de modèle à venir (contraintes, format 0.4). Elles vont donc dans la couche 0, comme le métamodèle, et non dans la configuration. Le module `ortelia-model::condition` est découpé en trois parties :
- `condition/file.rs` : les types serde (`ConditionDef`, `CompareDef`, `IsSetDef`, `CompareAttributesDef`, `InstanceOfDef`, `UniqueDef`, `CycleDef`, `ConditionListDef`, `NotDef`, `CompareOp`), avec `#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]` comme ceux de `metamodel::file`. Leurs commentaires `///` restent les descriptions des schémas ;
- `condition/check.rs` : `check_condition(model, class, def, location, errors) -> Option<CheckedCondition>` ;
- `condition/eval.rs` : `holds(condition, store, obj, edits) -> bool`.

`ortelia-config` réexporte les types de définition, pour que `app.rs` et `icon.rs` ne changent que leur `use`. Le module `condition` de `ortelia-config` disparaît, comme celui de `ortelia-presentation`.

`is_ordered` et `parse_storable` passent dans `ortelia-model::value`, à côté de `parse_canonical` qu'ils utilisent. La configuration les importe de là pour ses descripteurs de propriété.

Alternative écartée : une crate `ortelia-condition` de couche 0 bis. Elle ajouterait une couche à la table de `xtask` pour un module de quelques centaines de lignes, qui a besoin du Store et du métamodèle.

### D63. Condition vérifiée : chemins résolus en identifiants

```rust
// ortelia-model::condition
pub enum CheckedCondition {
    Compare { target: Target, op: CompareOp, value: OwnedValue },
    IsSet(Target),
    CompareAttributes { path: Target, op: CompareOp, other: Target },
    InstanceOf { via: Vec<RefId>, class: ClassId },
    Unique { attr: String, among: Vec<String> },   // names: siblings of several classes
    Cycle { via: Vec<RefId> },
    And(Vec<CheckedCondition>),
    Or(Vec<CheckedCondition>),
    Not(Box<CheckedCondition>),
}

/// The end of a path: the single references followed, then the feature read.
pub struct Target { pub via: Vec<RefId>, pub feature: Feature }
```

- **`Feature`** est celui de la validation (`Feature::Attribute(AttrId)` ou `Feature::Reference(RefId)`), à la place de `Shown`, qui reste dans `ortelia-config` pour les libellés, colonnes et champs. `IsSet` admet une référence non contenante au dernier maillon, comme aujourd'hui ; `Compare` et `CompareAttributes`, un attribut seulement.
- **Un chemin** est découpé sur `.` à la vérification. Chaque maillon sauf le dernier est cherché parmi les références de la classe atteinte (hérités compris). Il doit être simple (contenant ou non), et sa classe cible devient la classe du maillon suivant. Un chemin d'un seul maillon a `via` vide : les conditions existantes se vérifient et s'évaluent comme avant.
- **`InstanceOf`** et **`Cycle`** finissent sur une référence simple : `via` porte tout le chemin. Pour `InstanceOf` sans `path`, `via` est vide et le test porte sur l'objet lui-même.
- **`Unique`** garde des noms, et non des identifiants. Les voisins peuvent être de classes sans lien d'héritage (une classe et un énuméré), dont les attributs `name` sont deux `AttrId` différents. Le nom est cherché dans la classe de chaque voisin à l'évaluation : c'est une recherche dans une petite liste, faite une fois par voisin. Les noms de `among` sont vérifiés : chacun doit être une référence contenante d'une classe dont une référence contenante peut tenir un objet de la classe de la condition (sa cible est cette classe, l'une de ses super-classes ou, pour un objet d'une sous-classe, l'une de ses sous-classes : un objet d'une classe abstraite comme `Type` est toujours d'une sous-classe, et `enums` peut le tenir).
- **`Cycle`** est vérifié possible : la classe cible du dernier maillon doit être la classe de la condition, l'une de ses super-classes ou l'une de ses sous-classes. Sinon le parcours ne pourrait jamais revenir à l'objet.

`Vec<RefId>` plutôt qu'un tableau fixe : un chemin a presque toujours un ou deux maillons. La petite allocation est faite une fois, à l'ouverture.

### D64. Évaluation : un lecteur de l'objet et de sa copie de travail

```rust
// ortelia-model::condition::eval
pub fn holds(condition: &CheckedCondition, store: &Store, obj: ObjectId, edits: &Edits) -> bool
```

- **Copie de travail** : `Edits` est celui de `validation` (D56). Seul l'objet de départ est lu à travers elle : un attribut changé par `edits.values`, une référence simple par `edits.links`, sinon le Store. Un objet atteint par un chemin, ou un voisin de `Unique`, est lu dans le Store. Les règles d'icône passent `&Edits::default()`. On ajoute à `Edits` deux méthodes, `value(attr)` et `link(reference)`, qui donnent l'entrée de la copie si elle en a une. `validate_object` s'en sert aussi, à la place de sa recherche écrite à la main.
- **Suivre un chemin** : depuis l'objet, chaque maillon donne `Some(cible)` pour un lien résolu, `None` pour une référence vide ou non résolue (`LinkRef::Unresolved`), ou, pour une référence contenante, son unique enfant s'il en a un. Un `None` arrête le chemin, et la condition qui le lit est fausse : `Compare`, `IsSet`, `CompareAttributes` et `InstanceOf`.
- **`IsSet` sans chemin sur une référence non contenante** garde sa règle : vraie avec un identifiant non résolu. Avec un chemin, un maillon non résolu rend le chemin sans valeur.
- **`CompareAttributes`** lit deux valeurs. L'égalité est `same_value` ; l'ordre compare deux `Value` de même genre. La fonction `order` d'aujourd'hui (une `Value` et une `OwnedValue`) devient `order(&Value, &Value)`, et `Compare` passe `expected.as_value()`.
- **`Unique`** : le conteneur de l'objet et ses voisins sont lus dans le Store (l'objet de la copie n'a pas changé de conteneur). La valeur de l'objet est lue à travers la copie, et celle de chaque voisin dans le Store, par l'attribut de même nom de sa classe. On s'arrête au premier voisin égal.
- **`Cycle`** : on suit le chemin depuis l'objet (premier pas à travers la copie), puis depuis chaque objet atteint, dans le Store. Les objets atteints sont gardés dans un `Vec`, petit (une chaîne d'héritage) ; on s'arrête sur l'objet de départ (vrai), sur un `None`, ou sur un objet déjà atteint (faux). Le parcours finit toujours : chaque pas atteint un objet nouveau, ou s'arrête.

Comme `&&` et `||` en C++ ou en Java, `And` et `Or` s'arrêtent au premier terme qui décide (`Iterator::all`, `Iterator::any`).

### D65. Erreurs de vérification dans le modèle

```rust
// ortelia-model::condition
pub struct ConditionError { pub location: String, pub kind: ConditionErrorKind }
pub enum ConditionErrorKind {
    UnknownSegment { path: String, segment: String, class: String },
    ListInPath { path: String, segment: String },
    NotAnAttribute { path: String },          // Compare, CompareAttributes, Unique
    NotASingleReference { path: String },     // InstanceOf, Cycle
    InvalidValue { path: String, value: String },
    UnorderedComparison { path: String, op: String },
    DifferentTypes { path: String, other: String },
    EmptyList { kind: String },
    UnknownClass { class: String },
    UnknownSibling { name: String },
    CycleImpossible { path: String },
}
```

- `location` est l'endroit de la condition fautive, construit par la vérification depuis l'endroit qu'on lui donne (`icon.rules[0].when`, puis `.conditions[1]`, `.condition`), comme aujourd'hui.
- `ConditionError` implémente `ToUserMessage` : un identifiant par genre (`condition-unknown-segment`…) et ses paramètres, avec leurs messages dans `model.ftl`, en français et en anglais. Les exemples vont dans `message::samples()` de `ortelia-model`.
- `ConfigError` remplace ses cinq erreurs de condition par une seule, `Condition { class, error: ConditionError }`. Son message, `config-condition` (« présentation de `{ $class }` : condition `{ $location }` : { $detail } »), imbrique celui de l'erreur par un paramètre `MessageArg::Message`, comme les erreurs JSON des fichiers. Le changement `contraintes` fera de même pour les erreurs du modèle (« classe `X` : contrainte `bounds` : … »).
- `UnknownSegment` cite la classe atteinte par le chemin, et non celle de la condition : `type.nom` est inconnu de `Type`, pas de `Attribute`. Pour un chemin d'un maillon, c'est la même classe, et le message garde son sens d'aujourd'hui.

### D66. `app.json` au format 0.15

Les nouvelles conditions et les chemins pointés changent ce qu'accepte `app.json` : `APP_FORMAT_VERSION` passe à `0.15`, sans migration, comme à chaque changement du format. Les `app.json` des exemples, des tests et du générateur (`xtask gen-data`) passent à `0.15`. `cargo xtask gen-schemas` régénère `schemas/app.schema.json` ; `schemas/model.schema.json` ne change pas, car les fichiers de modèle ne portent pas encore de conditions.

### D67. Versions

Aucune nouvelle bibliothèque. Les définitions utilisent serde 1.0.229 (`#[serde(tag = "_type_", deny_unknown_fields)]`, déjà employé par `ConditionDef`) et schemars 1.2.3 (dérivation derrière la feature `json-schema`, déjà employée par `metamodel::file`) : aucune API nouvelle de ces bibliothèques n'est utilisée, d'où l'absence de recherche dans Context7.

## Risks / Trade-offs

- [`Unique` coûte un parcours des voisins à chaque évaluation, soit un temps quadratique pour un document entier] → Les règles d'icône n'évaluent que les lignes dessinées. Pour la validation, le changement `contraintes` mesurera et, s'il le faut, gardera pendant une validation un index par conteneur et par liste de références.
- [Messages des erreurs de condition changés : l'endroit et la classe y sont toujours, mais la phrase est imbriquée] → Les tests de `ortelia-config` et le test de couverture des messages le vérifient ; aucune donnée n'est concernée.
- [Les applications au format 0.14 sont refusées] → Comme à chaque version : pas de migration avant la version 1.0, les exemples sont mis à jour dans le même changement.
- [`Unique` lit des attributs par nom, ce qui échappe à la vérification pour les classes voisines] → Un voisin sans l'attribut est ignoré, comme le dit la spécification ; la vérification garantit au moins que la classe de la condition a cet attribut.
