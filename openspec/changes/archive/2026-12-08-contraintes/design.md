# Conception : contraintes

## Context

État actuel, pour ce que le changement touche :
- **`ortelia-model::metamodel`** : `ConstraintDef` (`metamodel/file.rs`) est lu (`name`, `severity`, `expression`, `message`) puis ignoré par la compilation (`metamodel/compile.rs`, qui rend `Result<Model, Located>` : une seule erreur, située dans son fichier). `Severity` est déjà l'énuméré des fichiers de modèle, réexporté par la validation. `MODEL_FORMAT_VERSION` vaut `0.3`. Les attributs multivalués sont refusés (`ModelError::MultiValuedAttribute`).
- **`ortelia-model::condition`** (changement `conditions-etendues`, D62–D67) : définitions serde (`ConditionDef`…), `check_condition(model, class, def, location, errors) -> Option<CheckedCondition>`, `holds(condition, store, obj, edits) -> bool`. `UniqueDef.among` est un `Vec<String>`. `holds` parcourt les voisins à chaque appel pour `Unique`.
- **`ortelia-model::validation`** (D53–D61) : `Problem { object, feature: Feature, position, kind }`, `Problem::severity()` rend toujours `Error`, `Problem::is_global()` distingue les règles calculées sur le document. `validate(store)` parcourt le document. `validate_object(store, obj, edits)` évalue les règles locales sur la copie de travail.
- **`ortelia-presentation::validation`** : `ValidationState` garde les problèmes de la révision, leur index par objet, l'ensemble `marked` des objets qui mènent à une erreur (avec leurs conteneurs) et le nombre d'erreurs. Le formulaire (`form.rs`) et l'arbre (`tree.rs`) lisent un booléen `marked`. La barre d'état a un bouton des avertissements de la configuration (`status-warnings`, `⚠ n avertissements`) et un bouton des erreurs de validation.
- **`ortelia-ui-egui`** : `icon::draw(ui, icône, marquée: bool)` peint `icons/error.svg`. Le cadre d'un champ prend déjà sa couleur dans le thème selon la sévérité (`error_fg_color`, `warn_fg_color`, `hyperlink_color`).
- **Test `ortelia-model/tests/metamodel_schema.rs`** : compare chaque définition d'objet de `schemas/model.schema.json` à la classe de même rôle du métamodèle.

Motivation et décisions du porteur du projet : voir `proposal.md`.

## Goals / Non-Goals

**Goals:**
- des contraintes compilées une fois, avec le modèle, et évaluées sans recherche de nom ;
- un seul chemin de validation : les contraintes sont des règles comme les autres, dans `validate` et `validate_object` ;
- une validation qui reste linéaire avec `Unique`, quel que soit le nombre de voisins ;
- les sévérités `WARNING` et `INFO` montrées partout où `ERROR` l'est.

**Non-Goals:**
- création d'une condition dans l'éditeur, valeurs par défaut lues par les conditions, message à paramètres (voir la proposition) ;
- validation incrémentale : le document est toujours validé en entier à chaque révision.

## Decisions

### D68. Contraintes compilées dans le modèle, après les classes

`ConstraintDef` devient (`ortelia-model::metamodel::file`) :

```rust
pub struct ConstraintDef {
    pub name: String,
    pub condition: ConditionDef,     // contained, chosen by `_type_`
    #[serde(default)] pub severity: Option<Severity>,
    #[serde(default)] pub message: Option<String>,   // a label key of app.json
    #[serde(default)] pub feature: Option<String>,
}
```

La compilation vérifie les contraintes dans une **seconde passe**. `check_condition` a besoin du modèle compilé pour résoudre les chemins, les classes et les références. `compile` construit donc d'abord le `Model` comme aujourd'hui. Il parcourt ensuite les classes de chaque fichier et vérifie chaque contrainte contre sa classe, avec l'endroit `condition`, ce qui donne `condition.conditions[1]` pour une condition imbriquée. Il range enfin le résultat dans le modèle :

```rust
pub struct Constraint {
    name: String,
    class: ClassId,                  // the class that declares it
    severity: Severity,              // `Error` when the file gives none
    message: Option<String>,
    feature: Option<Feature>,        // the `Feature` of the validation
    condition: CheckedCondition,
    global: bool,                    // its condition contains a `Unique`
}
// Model: `constraints: Vec<Constraint>`, all of them (`Model::constraints()`), and
// `constraints_of: Vec<Vec<usize>>`, indexed by ClassId: the indices of those of its super
// classes, from the root of the hierarchy down, then of its own (`Model::constraints_of(class)`).
```

- La liste par classe, héritées comprises, est calculée une fois. La validation lit `model.constraints_of(class)` sans remonter la hiérarchie à chaque objet. C'est l'équivalent d'une table de méthodes virtuelles (vtable) en C++ : une liste par classe concrète, préparée une fois.
- Erreurs (`ModelError`, situées dans le fichier de la classe comme les autres) : `Constraint { class, constraint, error: Box<ConditionError> }` (en boîte : sinon l'erreur serait trop grosse pour être rendue par valeur, lint `result_large_err`), dont le message imbrique celui de la condition par `MessageArg::Message`, comme `config-condition` (« classe `Feature` : contrainte `bornes` : condition `condition.conditions[1]` : … »), `ConstraintFeature { class, constraint, feature }` et `DuplicateConstraint { class, constraint }`. La première erreur arrête la compilation, comme aujourd'hui (`Located`).
- Le test de l'aller-retour des fichiers de modèle compare les `ModelFile` relus (`PartialEq`, `Eq`) : `ConstraintDef` garde ces dérivations, ce que permet `ConditionDef` (`Eq`).
- `MODEL_FORMAT_VERSION` passe à `0.4`.

*Alternative écartée* : vérifier les contraintes dans `ortelia-config`, comme les conditions des icônes. Le modèle se suffit à lui-même (l'éditeur, la ligne de commande un jour) et la validation, en couche 0, doit les trouver dans le modèle.

### D69. `among` en objets

```rust
pub struct UniqueDef { pub path: String, #[serde(default)] pub among: Vec<AmongDef> }
pub struct AmongDef { pub reference: String }
```

Le métamodèle refuse les attributs multivalués. Les accepter toucherait le Store, la lecture, l'écriture et le formulaire. Une liste d'objets contenus se décrit avec ce qui existe déjà. `CheckedCondition::Unique` garde ses noms (`Vec<String>`). `APP_FORMAT_VERSION` passe à `0.16`.

### D70. Problème d'une contrainte

```rust
pub struct Problem {
    pub object: ObjectId,
    pub feature: Option<Feature>,    // None: the problem of a constraint without `feature`
    pub position: u32,
    pub severity: Severity,          // a field: `Error` for the built-in rules
    pub kind: ProblemKind,
}
pub enum ProblemKind { /* … */ Constraint { name: String, message: Option<String>, global: bool } }
```

- La sévérité devient un champ : seule la contrainte la connaît. `Problem::severity()` disparaît.
- Le nom, la clé et le drapeau `global` sont recopiés dans le problème, seulement pour une contrainte non respectée, donc rarement. En échange, `ToUserMessage` et `is_global` n'ont pas besoin du modèle : `validation-constraint` (« Contrainte `{ $name }` non respectée. »), dans `data.ftl` avec les autres messages de la validation.
- `is_global()` vaut aussi pour une contrainte `global` (D68). `validate_object` évalue les contraintes non globales avec la copie de travail ; `validate` les évalue toutes avec `Edits::default()`, par un même évaluateur (D71).
- Ordre : pour un objet, les règles intégrées (attributs puis références), puis les contraintes de `constraints_of`.
- Le texte du journal (`Display`) cite la règle et le nom de la contrainte, jamais une valeur.

### D71. `Unique` indexé pendant une validation

`holds` reste la fonction publique. Il appelle un évaluateur qui porte un cache :

```rust
pub struct Evaluator<'s> { store: &'s Store, neighbours: Option<HashMap<NeighbourKey, Neighbours<'s>>> }
// NeighbourKey: the container, the `Unique` term (its address in the model), the type of the
// attribute. Neighbours: the references counted (those of `among`, each once, or the containing
// one) and the number of children with each value.
```

Au premier `Unique` évalué pour un conteneur, l'évaluateur compte une fois les valeurs des voisins de ce conteneur, puis répond par une recherche dans cette table : la valeur est unique si son compte, moins l'objet lui-même s'il est compté avec la même valeur stockée, vaut 0 (avec une copie de travail, l'objet est comparé par sa nouvelle valeur). La clé d'une valeur (`ValueKey`) reprend la valeur, empruntée au Store pour un texte, et un flottant par ses bits : un `f64` n'implémente pas `Hash`, et deux clés sont égales exactement quand `same_value` trouve les valeurs égales. Un texte canonique, d'abord prévu, aurait demandé une allocation par valeur. La table est retrouvée par le terme `Unique` lui-même (son adresse dans le modèle, qui vit plus longtemps que l'évaluateur), sans allocation quand elle existe ; les références de `among` ne sont résolues qu'à sa construction. `validate` crée un évaluateur pour tout le document. `holds`, qui sert au formulaire (`validate_object`) et aux règles d'icône, évalue sans table : il parcourt les voisins et s'arrête au premier de même valeur, car une icône est évaluée à chaque dessin d'une ligne de l'arbre.

Coût : linéaire en nombre de voisins par conteneur, au lieu de quadratique. C'est l'équivalent d'un `HashMap<String, Integer>` de comptage en Java.

### D72. Sévérité la plus grave dans la présentation

- `Severity` reçoit `gravity() -> u8` (`Error` 3, `Warning` 2, `Info` 1). L'ordre des variantes reste celui du fichier, et un `Ord` dérivé mettrait `Error` en premier, ce qui serait trompeur.
- `ValidationState` : `marked: HashMap<ObjectId, Severity>`. Pour chaque problème, `mark_with_containers` remonte les conteneurs tant que la sévérité gardée est moins grave, ce qui borne toujours le coût. Les compteurs sont par sévérité (`Counts { errors, warnings, infos }`).
- `TreeRef::marked(row) -> Option<Severity>`, `Banner::marked: Option<Severity>` ; `FormProblems` porte le texte des compteurs et la sévérité la plus grave, couleur des nombres du bandeau. Une ligne de la boîte ou du bandeau sans propriété utilise `validation-line-object` et `validation-banner-line-object`.
- Message d'un problème : pour `ProblemKind::Constraint { message: Some(clé), .. }`, la présentation rend le libellé de la clé (`LabelLookup`, `#clé#` s'il manque). Sinon, elle rend `Catalog::user_text`.
- `validation_count` existe dès qu'il y a un problème, quelle que soit sa sévérité. Il compose les parties présentes par `validation-count-errors`, `validation-count-warnings` et `validation-count-infos`, jointes par ` · `. Le séparateur est commun aux deux langues, comme ceux des listes de noms techniques.

### D73. Messages des contraintes : clés libres et libellés manquants

`ortelia-config` collecte les clés `message` des contraintes du modèle (`Model::constraints`) avec les autres clés libres. Une telle clé ne produit donc pas « Clé qui ne désigne rien ». La présentation ajoute ces clés aux libellés vérifiés au lancement et à chaque changement de langue. Une clé manquante produit l'avertissement habituel, qu'un objet viole la contrainte ou non : on le voit à l'ouverture, et non au premier problème.

### D74. Avertissements de la configuration renommés

Le bouton des avertissements de la configuration devient `⚠ n avertissement(s) de configuration`, pour ne pas se confondre avec le compteur des avertissements de validation (`⚠ n avertissement(s)`) placé à côté. Le titre de leur boîte reste `Avertissements`.

### D75. Interface : marques et symboles

- `crates/ortelia-ui-egui/icons/warning.svg` et `info.svg`, dessinés pour Ortelia, inclus par `include_bytes!` et enregistrés comme `error.svg` (`bytes://ortelia/builtin/…`). `icon::draw(ui, icône, Option<Severity>)` choisit la marque.
- Le cadre d'un champ garde sa couleur par sévérité (déjà en place). La barre d'état dessine le texte de `validation_count`.
- Symboles `⚠`, `ℹ`, `≤`, `≥`, `≠` (compteurs, libellés de `CompareOp` dans l'éditeur) : il faut vérifier qu'ils existent dans les polices d'egui 0.37 (`fc-query` sur celles de `epaint_default_fonts`), car egui_kittest panique sur un glyphe absent. Repli prévu : `🛈` pour l'information, `<=`, `>=`, `!=` pour les opérateurs. Vérifié : `⚠` et `ℹ` sont dans la police emoji d'egui (comme `✖`), `≤`, `≥`, `≠` et `·` dans Ubuntu-Light et Hack ; aucun repli n'est nécessaire.

### D76. Métamodèle : conditions et contraintes

Dans `metamodel.model.json`, package `ortelia` :
- `Constraint` : `name` (`Identifier`, obligatoire), `severity` (`Severity`, défaut `ERROR`), `message` (`String`), `feature` (`String`), et la référence de contenance simple obligatoire `condition` vers `Condition` ;
- `Condition`, abstraite, sans propriété, puis `Compare` (`path`, `op` : `CompareOp`, `value`), `IsSet` (`path`), `CompareAttributes` (`path`, `op`, `other`), `InstanceOf` (`path` facultatif, référence non contenante obligatoire `class` vers `Class`), `Unique` (`path`, contenance multiple `among` vers `Among`), `Cycle` (`path`), `And` et `Or` (contenance multiple `conditions`, borne inférieure 1), `Not` (contenance simple obligatoire `condition`) ;
- `Among` (`reference`, obligatoire) et l'énuméré `CompareOp` (`EQ` … `GE`).

`path`, `other`, `feature` et `reference` restent des textes. Ce sont des chemins ou des noms de propriété, que rien n'identifie de façon unique dans le document (deux classes ont chacune un attribut `name`).

Contraintes écrites sans valeur par défaut, puisque les conditions n'en lisent pas :
- `bornes` (`Feature`) : `Or[ Not IsSet lowerBound, Compare upperBound EQ -1, CompareAttributes lowerBound LE upperBound, And[ Not IsSet upperBound, Compare lowerBound LE 1 ] ]` ;
- `cycleHeritage` (`Class`) : `Not Cycle superClass` ;
- `packageUnique` (`Package`, propriété `name`) : `Unique name`. Pas de contrainte pour le nom d'une classe, d'un énuméré ou d'un type de donnée : ces noms sont les identifiants que désignent `superClass` et `type`, et l'identifiant en double de la validation intégrée les signale déjà, dans tout le document comme la compilation (classes entre elles, types entre eux). Une contrainte `nomUnique`, d'abord réalisée, donnait deux problèmes pour une même faute (retirée après l'essai manuel) ;
- `identifiantObligatoire` (`Attribute`) : `Or[ Not Compare identifier EQ true, Compare lowerBound EQ 1 ]`. Un `Compare` sur une valeur absente est faux, d'où le `Not` autour de lui.

Le test `metamodel_schema.rs` apprend à suivre un `oneOf` à `_type_` (la classe de même nom que la constante de `_type_`, sous-classe de `Condition`), et la définition `AmongDef` (classe `Among`).

### D77. Éditeur de modèles

`examples/model-editor/app.json` :
- une présentation par classe de condition et pour `Among`, avec un gabarit de libellé (`Comparer : {path} {op} {value}`, `Renseigné : {path}`, `Instance de : {class}`, `Unique : {path}`, `Cycle : {path}`, `Et`, `Ou`, `Non`, `Parmi : {reference}`) et l'icône `condition` (nouveau SVG). Les littéraux de `CompareOp` ont pour libellés `=`, `≠`, `<`, `≤`, `>`, `≥` ;
- les libellés des nouveaux attributs et des contraintes du métamodèle (`contrainte.bornes`, `contrainte.cycle-heritage`, `contrainte.package-unique`, `contrainte.identifiant-obligatoire`), en français et en anglais ; `Constraint.expression` retiré ;
- les enfants de l'arbre d'une contrainte et des conditions sont déduits du modèle : aucune section `tree` n'est déclarée pour elles.

Ces libellés ne sont visibles que si le modèle édité a des contraintes. L'annuaire n'en a pas : les captures existantes de l'éditeur ne changent pas.

## Risks / Trade-offs

- [Une contrainte créée dans l'éditeur n'a pas de condition, et aucune action ne permet de lui en donner une] → Elle est signalée par la validation (valeur obligatoire `condition`) et reste enregistrable. Le choix d'une classe à la création viendra plus tard (hors périmètre). On peut toujours écrire une contrainte à la main dans le fichier.
- [Les conditions ne lisent pas les valeurs par défaut : une contrainte mal écrite signale des objets valides] → Les contraintes du métamodèle sont écrites en conséquence (D76) et vérifiées par des tests sur les bornes absentes. L'incrément 12 traitera les valeurs par défaut.
- [Le cache de `Unique` grossit avec le document] → Il ne vit que le temps d'une validation et ne compte que les conteneurs rencontrés. L'annuaire n'a pas de contrainte, et sa mesure ne change pas. Un test de `ortelia-model` valide un package de 10 000 classes de noms distincts (sans seuil de temps en mode debug) pour garder le coût linéaire en vue.
- [Message d'une contrainte rendu par un libellé que l'application ne déclare pas] → Avertissement de libellé manquant à l'ouverture, et `#clé#` à l'affichage, comme tout libellé.
- [Renommer le bouton des avertissements de la configuration change des textes testés] → Les tests de `language_tests.rs` et les catalogues sont mis à jour. Aucune capture ne montre d'avertissement de configuration.
- [Tests et fichiers de modèle au format 0.3 dispersés dans les tests] → Remplacement mécanique de `"formatVersion": "0.3"` dans les fichiers de modèle (exemples, tests, `xtask gen-data`), et de `0.15` dans les `app.json`, vérifié par la suite de tests.

## Migration Plan

Pas de migration des fichiers : les versions antérieures sont refusées, comme à chaque format. Les exemples du dépôt sont convertis dans le même commit. `metamodel.model.json` remplace l'expression de `bornes` par sa condition.
