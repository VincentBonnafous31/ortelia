## MODIFIED Requirements

### Requirement: Disposition de l'éditeur
La fenêtre de l'éditeur SHALL être partagée en deux, de haut en bas. En haut, la vue arbre `arbre`, à gauche, part de la racine avec deux niveaux dépliés : les packages, les présentations et la fenêtre sont repliés ; la vue formulaire `proprietes`, à droite, n'a pas de classe déclarée. En bas, la vue table `problemes` montre le document des problèmes. L'arbre et la table des problèmes envoient sur le canal `selection`, que l'arbre et le formulaire reçoivent. L'arbre suit la sélection, actif à l'ouverture.

#### Scenario: Deux vues
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** la fenêtre montre en haut la vue arbre `arbre` à gauche et la vue formulaire `proprietes` à droite, sans objet montré

#### Scenario: Table des problèmes en bas
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** la vue table `problemes` occupe le bas de la fenêtre, sous l'arbre et le formulaire, sans ligne

#### Scenario: Suivi actif à l'ouverture
- **WHEN** on ouvre l'éditeur de modèles, sans état de session
- **THEN** le bouton de suivi de l'arbre est actif

### Requirement: Arbre du modèle édité
Chaque nœud de l'arbre de l'éditeur SHALL dire le genre de son objet par son libellé : l'espace de travail `Espace de travail`, le modèle `Modèle`, le groupe des types de base `Types de base`, un type de base `Type de base : <nom>`, un package `Package : <nom>`, une classe `Classe : <nom>` suivi de sa super-classe (voir « Super-classe dans le libellé d'une classe »), un énuméré `Énuméré : <nom>`, un type de donnée `Type de donnée : <nom>`, un import `Import : <modèle>`, un attribut `Attribut <nom> : <type>`, une référence `Référence <nom> : <type>`, une contrainte `Contrainte : <nom>`, un littéral par son nom. Sous l'espace de travail, l'arbre montre le modèle, puis les types de base. Sous le modèle, l'arbre montre ses imports, puis ses packages.

#### Scenario: Deux premiers niveaux
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** sous `Modèle`, l'arbre montre `Package : annuaire`, replié
- **THEN** une fois ce package déplié, il montre sous lui `Classe : Racine`, `Classe : Annuaire`, `Classe : Personne`, `Énuméré : SituationFamiliale` et `Type de donnée : TexteLong`, repliés

#### Scenario: Espace de travail et types de base
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** l'arbre montre, dans l'ordre : `Espace de travail`, `Modèle` et sa branche, puis `Types de base` et ses six types de base

#### Scenario: Attributs et références
- **WHEN** on déplie `Classe : Personne` et `Classe : Annuaire`
- **THEN** sous `Classe : Personne`, le premier enfant est `Attribut nom : String`, et sous `Classe : Annuaire`, l'unique enfant est `Référence personnes : Personne`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** le premier nœud est `Workspace`, le nœud du package est `Package: annuaire`, celui de la classe `Personne` est `Class: Personne`, et celui du type `String` est `Base type: String`

### Requirement: Modèles importés dans l'éditeur
`editor.model.json` SHALL déclarer la classe `ImportedModels`, de liste de contenance `models` de `Model`, et la référence de contenance obligatoire `imported` de `Workspace`, de type `ImportedModels`. L'arbre de l'éditeur SHALL montrer le nœud `Modèles importés` (`Imported models` en anglais), avec son icône, après les types de base, déplié à l'ouverture comme eux, et sous lui un modèle par fichier importé, replié. Ouvert sur `editor.model.json`, l'éditeur SHALL n'avoir aucune référence non résolue, aucune erreur de compilation, et proposer les classes du métamodèle dans les listes de types.

#### Scenario: Éditeur ouvert sur son propre modèle
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `editor.model.json`
- **THEN** il n'y a aucune référence non résolue, aucune erreur de compilation, et l'arbre montre, sous `Modèles importés`, les lignes repliées `Modèle (ortelia:metamodel)` et `Modèle (ortelia:app)`

#### Scenario: Nœud vide
- **WHEN** on ouvre l'éditeur de modèles, dont le modèle édité n'a pas d'import
- **THEN** l'arbre montre le nœud `Modèles importés`, sans enfant, après `Types de base`
