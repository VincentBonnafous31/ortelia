## MODIFIED Requirements

### Requirement: Formulaire de l'objet sélectionné
L'arbre SHALL envoyer sa sélection sur le canal `selection`, que le formulaire reçoit : le formulaire SHALL montrer l'objet sélectionné seul, dans le formulaire de sa classe réelle : celui que déclare la présentation d'un type de donnée (voir « Formulaire d'un type de donnée »), sinon le formulaire déduit de sa classe. Les champs des références non contenantes (super-classe, type, type de base) sont des listes des cibles possibles (voir `form-editing`).

#### Scenario: Classe sélectionnée
- **WHEN** on clique sur le nœud `Classe : Personne`
- **THEN** le formulaire montre les champs `Nom`, `Abstraite` et `Super-classe`, le champ `Nom` vaut `Personne`, et la liste `Super-classe`, active, est vide

#### Scenario: Référence sélectionnée
- **WHEN** on clique sur le nœud `Référence personnes : Personne`
- **THEN** le formulaire montre les champs de `Feature` puis ceux de `Reference` : `Nom` vaut `personnes`, `Borne supérieure` vaut `*`, et la liste `Type`, active, montre `Classe : Personne`

## ADDED Requirements

### Requirement: Formulaire d'un type de donnée
La présentation de `DataType` de l'éditeur SHALL déclarer un formulaire : le champ `Nom`, la liste `Type de base`, puis le groupe `Chaîne` (`Motif`, `Longueur minimale`, `Longueur maximale`) et le groupe `Nombre` (`Minimum`, `Maximum`). Le groupe `Chaîne` SHALL être visible si le type de base est `String` ou si l'une de ses facettes a une valeur ; le groupe `Nombre`, si le type de base est `Int` ou `Float` ou si l'une de ses facettes a une valeur.

#### Scenario: Type de donnée de base String
- **WHEN** on sélectionne le type de donnée `TexteLong` de l'annuaire, de type de base `String`, sans facette
- **THEN** le formulaire montre `Nom`, `Type de base`, et le groupe `Chaîne` avec `Motif`, `Longueur minimale` et `Longueur maximale` ; le groupe `Nombre` est masqué

#### Scenario: Type de base changé avant Appliquer
- **WHEN** dans ce formulaire, on choisit `Int` dans la liste `Type de base`, sans appliquer
- **THEN** le groupe `Nombre`, avec `Minimum` et `Maximum`, est montré, et le groupe `Chaîne` est masqué

#### Scenario: Type de base sans facette
- **WHEN** on choisit `Boolean` comme type de base d'un type de donnée sans facette
- **THEN** ni le groupe `Chaîne` ni le groupe `Nombre` n'est montré

#### Scenario: Facette sans objet gardée visible
- **WHEN** on choisit `Int` comme type de base d'un type de donnée de type de base `String` qui a le motif `^[A-Z]`
- **THEN** les groupes `Chaîne` et `Nombre` sont tous deux montrés, et le champ `Motif` vaut toujours `^[A-Z]`

#### Scenario: Titres en anglais
- **WHEN** la langue courante passe à `en`, le type de donnée `TexteLong` étant sélectionné
- **THEN** le titre du groupe montré est `Text` ; avec `Int` pour type de base, celui du groupe montré est `Number`

### Requirement: Facette sans objet signalée dans l'éditeur
Dans l'éditeur, une facette qui a une valeur alors que le type de base de son type de donnée ne l'admet pas SHALL être signalée par un avertissement des contraintes du métamodèle (voir `metamodel`), sur le champ de la facette, dans le bandeau et dans l'arbre.

#### Scenario: Motif d'un entier
- **WHEN** on choisit `Int` comme type de base d'un type de donnée qui a le motif `^[A-Z]`, puis qu'on applique
- **THEN** le type de donnée a un problème `WARNING` sur `pattern`, que son champ `Motif` donne avec son message, son bandeau donne 1 avertissement, et la ligne du type de donnée a la marque d'avertissement
