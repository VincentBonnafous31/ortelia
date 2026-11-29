# value-formats

## ADDED Requirements

### Requirement: Lecture d'un entier saisi
Un texte saisi pour un entier SHALL être lu, espaces de début et de fin ignorés, comme un signe facultatif (`+` ou `-`) suivi de chiffres, sans séparateur de milliers. Un texte d'une autre forme, ou un nombre hors des bornes d'un entier sur 64 bits, SHALL être illisible.

#### Scenario: Entier saisi
- **WHEN** on lit ` 3 ` pour un entier
- **THEN** la valeur lue est 3

#### Scenario: Décimal pour un entier
- **WHEN** on lit `2,5` pour un entier
- **THEN** le texte est illisible

#### Scenario: Entier trop grand
- **WHEN** on lit `99999999999999999999` pour un entier
- **THEN** le texte est illisible

### Requirement: Lecture d'un décimal saisi
Un texte saisi pour un décimal SHALL être lu, espaces de début et de fin ignorés, comme un signe facultatif, des chiffres et au plus un séparateur décimal, avec au moins un chiffre, sans exposant ni séparateur de milliers. Le séparateur SHALL être la virgule ou le point en français, et le point seul en anglais.

#### Scenario: Virgule en français
- **WHEN** la langue courante est `fr`, et qu'on lit `1,75` pour un décimal
- **THEN** la valeur lue est 1.75

#### Scenario: Point en français
- **WHEN** la langue courante est `fr`, et qu'on lit `1.75` pour un décimal
- **THEN** la valeur lue est 1.75

#### Scenario: Virgule en anglais
- **WHEN** la langue courante est `en`, et qu'on lit `1,75` pour un décimal
- **THEN** le texte est illisible

#### Scenario: Exposant refusé
- **WHEN** on lit `1e3` pour un décimal
- **THEN** le texte est illisible

### Requirement: Motif de date réversible
Un motif de date SHALL être réversible s'il contient l'année sur quatre chiffres (`yyyy`), le mois, en chiffres ou en lettres, et le jour ; un motif de date-heure s'il contient en plus l'heure et les minutes. Un texte saisi SHALL être lu dans le motif de son champ s'il est réversible, sinon dans le motif par défaut de la langue.

#### Scenario: Motif de l'annuaire
- **WHEN** on considère le motif `d MMMM yyyy` d'une date
- **THEN** il est réversible

#### Scenario: Année sur deux chiffres
- **WHEN** on lit `12/03/85` pour une date dont le motif est `dd/MM/yy`, la langue courante étant `fr`
- **THEN** le texte est lu dans le motif `dd/MM/yyyy` et il est illisible

### Requirement: Lecture d'une date saisie
Un texte saisi pour une date SHALL être lu champ par champ selon son motif, espaces de début et de fin ignorés. Un champ numérique SHALL accepter de un chiffre au nombre de chiffres de son champ (quatre pour l'année) ; un nom de mois, le nom complet ou abrégé de la langue courante, point final facultatif, sans tenir compte de la casse ni des accents ; un nom de jour, l'un des jours de la langue, sans vérification. Le reste du motif SHALL être présent tel quel.

#### Scenario: Mois en lettres
- **WHEN** la langue courante est `fr`, et qu'on lit `3 AVRIL 1990` pour une date de motif `d MMMM yyyy`
- **THEN** la valeur lue est 1990-04-03

#### Scenario: Mois sans accent
- **WHEN** la langue courante est `fr`, et qu'on lit `1 fevrier 1990` pour une date de motif `d MMMM yyyy`
- **THEN** la valeur lue est 1990-02-01

#### Scenario: Chiffres non complétés
- **WHEN** la langue courante est `fr`, et qu'on lit `3/4/1990` pour une date sans format
- **THEN** la valeur lue est 1990-04-03, au motif par défaut `dd/MM/yyyy`

#### Scenario: Séparateur différent
- **WHEN** la langue courante est `fr`, et qu'on lit `03-04-1990` pour une date sans format
- **THEN** le texte est illisible

#### Scenario: Date qui n'existe pas
- **WHEN** la langue courante est `fr`, et qu'on lit `31/02/1990` pour une date sans format
- **THEN** le texte est illisible

### Requirement: Lecture d'une date-heure saisie
Un texte saisi pour une date-heure SHALL être lu comme une date, avec en plus l'heure, de 0 à 23, et les minutes ; des secondes et une fraction absentes du motif valent zéro. La date-heure lue SHALL être en UTC.

#### Scenario: Inscription en français
- **WHEN** la langue courante est `fr`, et qu'on lit `20/01/2024 08:15:00` pour une date-heure sans format
- **THEN** la valeur lue est `2024-01-20T08:15:00Z`

#### Scenario: Motif sans secondes
- **WHEN** on lit `20/01/2024 8h15` pour une date-heure de motif `dd/MM/yyyy H'h'mm`
- **THEN** la valeur lue est `2024-01-20T08:15:00Z`

#### Scenario: Heure hors bornes
- **WHEN** la langue courante est `fr`, et qu'on lit `20/01/2024 24:00:00` pour une date-heure sans format
- **THEN** le texte est illisible

### Requirement: Texte saisi vide
Un texte saisi vide, ou fait seulement d'espaces, SHALL être lu comme une valeur absente, pour un nombre, une date et une date-heure.

#### Scenario: Taille vidée
- **WHEN** on lit `  ` pour un décimal
- **THEN** la valeur lue est absente
