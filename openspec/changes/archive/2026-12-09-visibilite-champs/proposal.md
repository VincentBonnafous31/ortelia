# Proposition : visibilité des éléments d'un formulaire

## Why

Dans l'éditeur de modèles, le formulaire d'un type de donnée propose ses cinq facettes, quel que soit son type de base. Pourtant, `pattern`, `minLength` et `maxLength` ne valent que pour `String`, et `min` et `max` que pour `Int` et `Float` (incrément 13 de `docs/feuille-de-route-editeur-modeles.md`, point 2). Depuis `types-de-donnee`, le type de base se lit en un saut (`baseType.name`). Il manque une façon de montrer un élément de formulaire selon l'objet montré. Le mécanisme est général et servira à toute application.

Critère « Fini quand » de l'incrément repris ici : le formulaire d'un type de donnée de base `String` montre `pattern`, `minLength` et `maxLength` et masque `min` et `max`, et c'est l'inverse pour un `Int`, dès que le type de base change. Les deux autres critères de l'incrément sont la cardinalité dans l'arbre (déjà faite) et la construction d'une contrainte (`edition-contraintes`).

## What Changes

- **Condition `visible` d'un élément de formulaire.** Un `Field`, un `Group`, un `Separator` ou un `Text` peut déclarer une condition facultative `visible`, une condition structurée (voir `conditions`).
  - La condition est vérifiée à l'ouverture contre la classe de la présentation, avec une erreur située dans le formulaire.
  - Elle est évaluée sur l'objet montré avec sa copie de travail : choisir un autre type de base montre ou masque les champs aussitôt, avant Appliquer.
  - Sans objet montré, un élément qui déclare une condition est masqué.
- **Place d'un élément masqué.** Un élément masqué ne prend pas de place : les cellules visibles sont placées en flux comme si les autres n'existaient pas. Un champ masqué masque son libellé et son widget. Un groupe masqué masque tout son contenu.
- **Données inchangées.** La visibilité ne touche jamais aux données. La valeur d'un champ masqué reste dans l'objet, s'écrit à l'enregistrement et compte pour la validation.
- **BREAKING** : `app.json` passe au format 0.19. Les applications des exemples et les fichiers des tests sont mis à jour, et `schemas/app.schema.json` est régénéré.
- **Formulaire du type de donnée de l'éditeur.** La présentation de `DataType` déclare un formulaire :
  - le nom, puis le type de base ;
  - un groupe « Chaîne » (`pattern`, `minLength`, `maxLength`), visible si le type de base est `String` ou si l'une de ces facettes a une valeur ;
  - un groupe « Nombre » (`min`, `max`), visible si le type de base est `Int` ou `Float` ou si l'une de ces facettes a une valeur.

  Un groupe qui n'a pas d'objet pour le type de base reste donc visible tant qu'il a une valeur, et l'incohérence se voit.
- **Contraintes du métamodèle sur les facettes.** Cinq contraintes `WARNING` sur `DataType`, une par facette, portée par sa propriété. Chacune signale une facette qui a une valeur alors que le type de base ne l'admet pas (`pattern` pour un `Int`, `min` pour un `String`…), avec un message en français et en anglais. Les fichiers de modèle des exemples les respectent.

Hors périmètre :
- Le refus par la compilation d'une facette sans objet pour son type de base : cela changerait la lecture des fichiers de modèle. Un fichier écrit à la main reçoit seulement l'avertissement de l'éditeur.
- Vider la valeur d'un champ masqué, à Appliquer ou ailleurs.
- La visibilité d'une colonne de table, d'un enfant de l'arbre, d'une valeur d'une liste ou d'un littéral.
- L'édition d'une contrainte et de sa condition dans l'éditeur : c'est le changement suivant, `edition-contraintes`.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` :
  - format 0.19 ;
  - clé facultative `visible` des quatre éléments d'un formulaire ;
  - condition vérifiée contre la classe de la présentation ;
  - erreur située.
- `config-schemas` : la clé `visible`, une condition, dans les éléments d'un formulaire du schéma de `app.json`.
- `form-view` :
  - élément visible selon sa condition, évaluée avec la copie de travail ;
  - élément masqué sans place dans la grille ;
  - masqué sans objet ;
  - données inchangées.
- `model-editor` : formulaire déclaré du type de donnée, groupes « Chaîne » et « Nombre » selon le type de base, avertissement d'une facette sans objet dans l'éditeur.
- `metamodel` : contraintes du métamodèle sur les facettes d'un type de donnée, que les exemples respectent.
- `ui-snapshots` : capture du formulaire d'un type de donnée de l'éditeur.

## Impact

- `ortelia-config` :
  - clé `visible` de `FieldDef`, `GroupDef`, `SeparatorDef` et `TextDef` ;
  - condition vérifiée par `check_condition` de `ortelia-model` et rangée dans `CheckedElement` ;
  - erreur `ConfigError::Condition` située (`form.elements[2].visible`) ;
  - `formatVersion` 0.19.
- `ortelia-presentation` (module `form`) : visibilité calculée par l'évaluateur de conditions de `ortelia-model` (`Evaluator`, `Edits`), et placement des seules cellules visibles par la grille (`Grid::new`), recalculé quand l'objet montré, la copie de travail (la frappe comptant au départ du champ) ou la révision du document a changé.
- `ortelia-ui-egui` (module `form`) : saute les cellules sans place. Aucune logique de visibilité.
- `examples/model-editor/` :
  - `app.json` : formulaire de `DataType`, libellés des groupes, messages des contraintes ;
  - `metamodel.model.json` : cinq contraintes.
- `examples/annuaire/app.json` passe au format 0.19.
- `schemas/app.schema.json` régénéré.
- Documents : `docs/architecture-couches.md` (décisions), `CLAUDE.md`, `docs/feuille-de-route-editeur-modeles.md`.
- Aucune dépendance nouvelle. Aucun changement du format des fichiers de modèle.
