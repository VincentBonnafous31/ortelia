# Proposition : types de donnée dérivés d'un type de base seulement

## Why

L'incrément 13 de l'éditeur de modèles (`docs/feuille-de-route-editeur-modeles.md`, point 2) veut montrer dans le formulaire d'un type de donnée les seules facettes qui ont un sens pour son type de base : motif et longueurs pour `String`, bornes pour `Int` et `Float`. Aujourd'hui, le type de base d'un type de donnée peut être un autre type de donnée, ou même un énuméré : `CodeCourt` dérive de `Code`, qui dérive de `String`. Le type de base réel est alors au bout d'une chaîne, et aucune condition structurée ne le lit sans une forme de chemin nouvelle. Les exemples n'utilisent aucune chaîne ; la règle d'Ecore, où un type de donnée enveloppe un type primitif, suffit. Ce changement pose cette règle avant `visibilite-champs`, qui pourra alors écrire `baseType.name` égal à `String`, sans exception.

## What Changes

- **BREAKING** Le type de base (`baseType`) d'un type de donnée MUST être l'un des six types de base (`String`, `Int`, `Float`, `Boolean`, `Date`, `DateTime`). Un type de donnée ou un énuméré comme type de base fait échouer la compilation, avec une erreur qui cite le type de donnée, son type de base et son fichier. L'erreur de cycle de types de donnée disparaît, comme la fusion des facettes le long d'une chaîne : un attribut a les facettes de son seul type de donnée.
- **BREAKING** Les fichiers de modèle passent au format 0.5 : la syntaxe ne change pas, mais un fichier 0.4 qui chaîne des types de donnée devient invalide. Les quatre fichiers de modèle des exemples (`annuaire.model.json`, `reseau.model.json`, `metamodel.model.json`, `editor.model.json`) et la valeur par défaut de `Model.formatVersion` dans le métamodèle passent à `0.5`.
- La classe `BaseType` passe de `editor.model.json` au métamodèle (`metamodel.model.json`), comme Ecore définit ses types prédéfinis dans son propre package ; elle ne décrit aucune clé d'un fichier de modèle. La référence non contenante `DataType.baseType` a pour type `BaseType` au lieu de `Type`.
- Dans l'éditeur, la liste du champ `Type de base` d'un type de donnée ne propose plus que les six types de base ; un fichier écrit à la main qui désigne un type de donnée ou un énuméré comme type de base s'ouvre avec une référence non résolue, signalée par la validation.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `metamodel` : format 0.5 ; type de base d'un type de donnée limité aux types de base (erreur de compilation) ; facettes d'un seul type de donnée ; `BaseType` dans le métamodèle et `DataType.baseType` vers `BaseType`.
- `model-editor` : candidats de la liste `Type de base` d'un type de donnée ; types de base de l'éditeur, de la classe `BaseType` du métamodèle ; modèle neuf enregistré au format 0.5.
- `data-sources` : modèle vide de l'éditeur, de `formatVersion` `0.5`.
- `default-values` : valeur par défaut de `Model.formatVersion` égale à `0.5`.

## Impact

- `ortelia-model` : compilation des types (`metamodel/compile.rs` : résolution d'un type de donnée, facettes, erreur `ModelError::DataTypeCycle` remplacée par une erreur de type de base), version du format (`MODEL_FORMAT_VERSION`), messages de l'erreur dans `model.ftl` (français et anglais) et exemple de `message::samples()`, tests de compilation qui chaînaient des types.
- Version du format dans les fichiers de modèle écrits par les tests (une trentaine de fichiers de test, remplacement mécanique), dans les exemples, et dans `schemas/model.schema.json` si la description de `baseType` change (`cargo xtask gen-schemas`).
- `examples/model-editor/metamodel.model.json` et `editor.model.json` : déplacement de `BaseType`, type de `DataType.baseType`.
- Documentation : `CLAUDE.md`, `docs/feuille-de-route-editeur-modeles.md` (format 0.5 des fichiers de modèle).
- Aucun changement de `app.json` (format 0.18), ni de l'interface.

Hors périmètre : la visibilité des champs d'un formulaire selon une condition et le formulaire déclaré du type de donnée (changement suivant, `visibilite-champs`) ; une contrainte qui signale une facette sans objet pour le type de base ; une forme de chemin qui suit une référence jusqu'au bout ; la migration des fichiers de modèle 0.4 (aucune, comme aux versions précédentes).

Critère « Fini quand » de l'incrément 13 servi par ce changement, en partie : le formulaire d'un type de donnée pourra montrer ou masquer ses facettes selon son seul type de base (`visibilite-champs`). Ce changement est fini quand les modèles des exemples se compilent au format 0.5, qu'un type de donnée dérivé d'un type de donnée ou d'un énuméré est refusé, et que la liste `Type de base` de l'éditeur ne propose que les six types de base.
