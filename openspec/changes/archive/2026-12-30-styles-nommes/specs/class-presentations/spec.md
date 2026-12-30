## MODIFIED Requirements

### Requirement: Sections héritées une à une
Le libellé (`label`), la table (`table`), le formulaire (`form`), l'arbre (`tree`), l'icône (`icon`) et le style (`style`) qui valent pour une classe SHALL être, chacun, la section déclarée par la classe la plus proche qui la déclare : la classe elle-même, puis ses classes mères, de la plus proche à la plus lointaine. Une présentation qui ne déclare pas une section MUST NOT masquer celle d'une classe plus haute. Une section est prise en entier : la section `icon` d'une sous-classe remplace celle de sa classe mère, règles et décorations comprises.

#### Scenario: Sous-classe qui ne déclare qu'une table
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Employe` ne déclare qu'une table, et que la présentation de `Personne` déclare le libellé `nom` et un formulaire
- **THEN** pour `Employe`, la table est celle de `Employe`, le libellé est `nom` et le formulaire est celui de `Personne`

#### Scenario: Section redéclarée
- **WHEN** `Employe` hérite de `Personne`, et que les présentations de `Employe` et de `Personne` déclarent chacune un formulaire
- **THEN** pour `Employe`, le formulaire est celui de `Employe`

#### Scenario: Classe sans présentation
- **WHEN** `Employe` hérite de `Personne`, n'a pas de présentation, et que la présentation de `Personne` déclare une table
- **THEN** pour `Employe`, la table est celle de `Personne`

#### Scenario: Section déclarée par aucune classe
- **WHEN** ni `Employe` ni `Personne` ne déclarent de formulaire
- **THEN** pour `Employe`, aucun formulaire n'est déclaré : il est déduit du modèle (voir `form-view`)

#### Scenario: Icône héritée
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Employe` ne déclare qu'une table, et que celle de `Personne` déclare l'icône par défaut `personne`
- **THEN** l'icône d'un employé est `personne`

#### Scenario: Icône redéclarée en entier
- **WHEN** la présentation de `Feature` déclare l'icône par défaut `propriete` et la décoration `multiple`, et que celle de `Attribute` déclare la seule icône par défaut `attribut`
- **THEN** l'icône d'un attribut de borne supérieure -1 est `attribut`, sans décoration

#### Scenario: Style hérité
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Employe` ne déclare qu'une table, et que celle de `Personne` déclare une section `style`
- **THEN** la section `style` d'un employé est celle de `Personne`
