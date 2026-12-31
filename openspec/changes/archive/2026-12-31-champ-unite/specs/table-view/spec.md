## MODIFIED Requirements

### Requirement: Colonne partagée par plusieurs classes
Deux classes d'une même liste SHALL partager la colonne de leurs propriétés de même nom : chaque ligne y montre celle de sa classe, avec le format, l'icône et le masquage de valeur que déclare la table de sa classe. La largeur et l'alignement SHALL être ceux de la première classe qui les déclare. L'unité imposée et le nombre de décimales de la première classe qui les déclare SHALL valoir pour toute la colonne ; une classe dont la propriété a une unité d'une autre grandeur SHALL garder la sienne. Une ligne dont la classe n'a pas la propriété, ou dont la table ne la montre pas, SHALL y avoir une cellule vide.

#### Scenario: Cellule vide
- **WHEN** la table des mesures a une colonne `cause`, que seule `Lacune` a
- **THEN** la ligne d'un relevé y est vide, et celle d'une lacune montre sa cause

#### Scenario: Même nom dans deux classes
- **WHEN** deux sous-classes déclarent chacune un attribut `valeur`
- **THEN** la table a une seule colonne `valeur`, où chaque ligne montre l'attribut de sa classe

#### Scenario: Icône d'une seule classe
- **WHEN** la colonne `instant` n'a une icône que dans la table de `Lacune`
- **THEN** seules les lignes des lacunes ont une icône, et toutes les valeurs de la colonne restent alignées

#### Scenario: Valeur masquée d'une seule classe
- **WHEN** seule la table de `Lacune` masque la valeur de la colonne `instant`
- **THEN** la ligne d'une lacune montre son icône seule, que sa valeur nomme pour un lecteur d'écran, et celle d'un relevé montre sa valeur

#### Scenario: Unité imposée par une seule classe
- **WHEN** deux sous-classes ont chacune un attribut `portee`, l'un en `m`, l'autre en `km`, et que seule la table de la seconde déclare `"unit": "km"` et `"decimals": 1`
- **THEN** toutes les lignes sont en kilomètres, avec une décimale, et l'en-tête se termine par `(km)`
