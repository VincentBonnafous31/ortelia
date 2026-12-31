## ADDED Requirements

### Requirement: Coordonnées changées ensemble
Choisir une unité dans la liste d'une coordonnée SHALL changer toutes les coordonnées de la vue formulaire, avec ou sans liste, imposées ou non, y compris dans les lignes et les tables des objets contenus. Les autres vues et les autres angles SHALL NOT changer. « Unité par défaut » SHALL rendre à chaque champ la sienne. Un nombre en cours de saisie SHALL d'abord être lu dans l'ancienne unité. La copie de travail SHALL NOT être modifiée par ce choix.

#### Scenario: Latitude et longitude
- **WHEN** on choisit `DMS` dans la liste de la latitude d'une station, en 48,4442 et -4,4122
- **THEN** le formulaire montre `48°26'39,12" N` et `4°24'43,92" W`, les deux listes montrent `DMS`, et la table des stations ne change pas

#### Scenario: Table d'un contenu
- **WHEN** la vue montre aussi une zone, dont la table des points a une colonne `Latitude (°)`, et que l'on y choisit `DMS` pour une coordonnée
- **THEN** l'en-tête de cette colonne devient `Latitude`, et ses cellules sont en `dms`

#### Scenario: Saisie en cours
- **WHEN** on saisit `45,5` dans la latitude en degrés, puis choisit `DMS` dans la liste de la longitude
- **THEN** la latitude de la copie de travail est 45,5, et le champ montre `45°30'00" N`
