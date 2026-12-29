# model-editor

## MODIFIED Requirements

### Requirement: Arbre du modèle édité
Chaque nœud de l'arbre de l'éditeur SHALL dire le genre de son objet par son libellé : l'espace de travail `Espace de travail`, le modèle `Modèle`, le groupe des types de base `Types de base`, un type de base `Type de base : <nom>`, un package `Package : <nom>`, une classe `Classe : <nom>` suivi de sa super-classe (voir « Super-classe dans le libellé d'une classe »), un énuméré `Énuméré : <nom>`, un type de donnée `Type de donnée : <nom>`, un import `Import : <modèle>`, un attribut `Attribut <nom> : <type>`, une référence `Référence <nom> : <type>`, une contrainte `Contrainte : <nom>`, un littéral par son nom. Sous l'espace de travail, l'arbre montre le modèle, puis les types de base. Sous le modèle, l'arbre montre ses imports, puis ses packages.

#### Scenario: Deux premiers niveaux
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** sous `Modèle`, l'arbre montre `Package : annuaire`, puis sous lui `Classe : Racine`, `Classe : Annuaire`, `Classe : Personne`, `Énuméré : SituationFamiliale` et `Type de donnée : TexteLong`, repliés

#### Scenario: Espace de travail et types de base
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** l'arbre montre, dans l'ordre : `Espace de travail`, `Modèle` et sa branche, puis `Types de base` et ses six types de base

#### Scenario: Attributs et références
- **WHEN** on déplie `Classe : Personne` et `Classe : Annuaire`
- **THEN** sous `Classe : Personne`, le premier enfant est `Attribut nom : String`, et sous `Classe : Annuaire`, l'unique enfant est `Référence personnes : Personne`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** le premier nœud est `Workspace`, le nœud du package est `Package: annuaire`, celui de la classe `Personne` est `Class: Personne`, et celui du type `String` est `Base type: String`

## ADDED Requirements

### Requirement: Super-classe dans le libellé d'une classe
Dans l'arbre de l'éditeur, le libellé d'une classe qui a une super-classe SHALL être suivi de `<- ` et du nom de sa super-classe, en italique. Celui d'une classe sans super-classe reste `Classe : <nom>`.

#### Scenario: Classe qui hérite
- **WHEN** dans l'éditeur, on donne à la classe `Personne` la super-classe `Annuaire`
- **THEN** le libellé de son nœud est `Classe : Personne <- Annuaire`, dont `<- Annuaire` en italique

#### Scenario: Super-classe retirée
- **WHEN** on retire ensuite la super-classe de `Personne`
- **THEN** le libellé de son nœud est `Classe : Personne`

#### Scenario: Super-classe en anglais
- **WHEN** `Personne` a la super-classe `Annuaire`, et que la langue courante passe à `en`
- **THEN** le libellé de son nœud est `Class: Personne <- Annuaire`
