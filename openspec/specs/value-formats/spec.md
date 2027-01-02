# value-formats Specification

## Purpose

Définir le texte affiché pour chaque type de valeur d'un attribut, selon la langue courante et le format éventuel de la colonne, dont les motifs de date LDML, pour que les tables et, plus tard, les formulaires affichent les valeurs de la même façon.

## Requirements

### Requirement: Valeur absente
Un attribut sans valeur SHALL s'afficher comme une cellule vide, quel que soit son type.

#### Scenario: Notes absentes
- **WHEN** une personne n'a pas de `notes`
- **THEN** sa cellule `notes` est vide

### Requirement: Textes
Un texte SHALL s'afficher tel quel, sur une seule ligne : chaque saut de ligne ou tabulation SHALL être remplacé par une espace.

#### Scenario: Texte sur plusieurs lignes
- **WHEN** une note vaut `Ligne 1\nLigne 2`
- **THEN** sa cellule affiche `Ligne 1 Ligne 2`

### Requirement: Nombres
Un entier SHALL s'afficher en chiffres, sans séparateur de milliers, précédé de `-` s'il est négatif. Un décimal SHALL s'afficher avec le moins de chiffres qui le représente exactement, sans exposant, avec pour séparateur décimal la virgule en français et le point en anglais. Un nombre converti dans une autre unité (voir `units`), entier ou décimal, SHALL s'afficher comme un décimal arrondi à six chiffres significatifs, sans que sa partie entière soit arrondie à moins que l'unité.

#### Scenario: Taille en français
- **WHEN** la langue courante est `fr` et que la taille vaut 1.68
- **THEN** la cellule affiche `1,68`

#### Scenario: Taille en anglais
- **WHEN** la langue courante est `en` et que la taille vaut 1.68
- **THEN** la cellule affiche `1.68`

#### Scenario: Grand entier
- **WHEN** un entier vaut 1234567
- **THEN** la cellule affiche `1234567`

#### Scenario: Nombre converti
- **WHEN** un angle de 45 `deg` s'affiche en `rad`, et une distance de 1234567,8 `m` en `cm`
- **THEN** les cellules affichent `0,785398` et `123456780`

#### Scenario: Zéro converti
- **WHEN** une température de 273,15 `K` s'affiche en `degC`
- **THEN** la cellule affiche `0`

### Requirement: Booléens
Un booléen SHALL s'afficher en case cochée ou non, non modifiable, et SHALL NOT avoir de texte pour le filtre.

#### Scenario: Contact autorisé
- **WHEN** une personne a `contact_autorise` à vrai
- **THEN** sa cellule est une case cochée, non modifiable

### Requirement: Énumérés
Un littéral d'énuméré SHALL s'afficher par son libellé dans la langue courante, ou `#Énuméré.LITTÉRAL#` s'il n'en a pas.

#### Scenario: Situation avec libellé
- **WHEN** le littéral `MARIE` a pour libellé français `Marié(e)`
- **THEN** la cellule d'une personne mariée affiche `Marié(e)`

### Requirement: Dates et dates-heures par défaut
Sans format de colonne, une date SHALL s'afficher selon `dd/MM/yyyy` en français et `yyyy-MM-dd` en anglais, une date-heure selon `dd/MM/yyyy HH:mm:ss` en français et `yyyy-MM-dd HH:mm:ss` en anglais. Les dates-heures SHALL être affichées en UTC.

#### Scenario: Date de naissance
- **WHEN** la langue courante est `fr` et que la date de naissance vaut 1985-03-12
- **THEN** la cellule affiche `12/03/1985`

#### Scenario: Inscription en UTC
- **WHEN** la langue courante est `fr` et que l'inscription vaut `2024-01-15T09:30:00Z`
- **THEN** la cellule affiche `15/01/2024 09:30:00`, quel que soit le fuseau horaire du poste

### Requirement: Motifs de date LDML
Le format d'une colonne de date ou de date-heure SHALL être un motif LDML. Champs reconnus : `yy`, `yyyy` ; `M`, `MM`, `MMM`, `MMMM` ; `d`, `dd` ; `EEE`, `EEEE` ; pour les dates-heures, `H`, `HH`, `m`, `mm`, `s`, `ss` et `S` à `SSSSSS` (1 à 6 chiffres de fraction). Les noms suivent la langue courante. Le texte entre apostrophes et les caractères qui ne sont pas des lettres sont recopiés ; `''` donne une apostrophe.

#### Scenario: Mois en toutes lettres
- **WHEN** une colonne de date a pour format `d MMMM yyyy`, que la langue courante est `fr` et que la date vaut 1985-03-12
- **THEN** la cellule affiche `12 mars 1985`

#### Scenario: Même motif en anglais
- **WHEN** la même colonne est affichée avec la langue courante `en`
- **THEN** la cellule affiche `12 March 1985`

#### Scenario: Jour de la semaine et texte entre apostrophes
- **WHEN** une colonne de date-heure a pour format `EEEE d MMM 'à' HH'h'mm`, que la langue courante est `fr` et que la valeur vaut `2024-01-15T09:30:00Z`
- **THEN** la cellule affiche `lundi 15 janv. à 09h30`

#### Scenario: Microsecondes
- **WHEN** une colonne de date-heure a pour format `HH:mm:ss.SSSSSS` et que la valeur vaut `2026-11-23T10:15:30.123456Z`
- **THEN** la cellule affiche `10:15:30.123456`

### Requirement: Motif invalide refusé
Un motif qui contient une lettre hors des champs reconnus, une apostrophe non fermée, ou un champ d'heure pour une colonne de date MUST empêcher l'ouverture, avec une erreur qui cite la colonne et le motif. Un format pour une colonne qui n'est ni une date ni une date-heure MUST aussi empêcher l'ouverture.

#### Scenario: Lettre inconnue
- **WHEN** une colonne de date a pour format `dd/MM/yyyy Q`
- **THEN** l'ouverture échoue avec une erreur qui cite la colonne et `dd/MM/yyyy Q`

#### Scenario: Heure pour une date
- **WHEN** la colonne `date_naissance`, de type `Date`, a pour format `dd/MM/yyyy HH:mm`
- **THEN** l'ouverture échoue avec une erreur qui cite `date_naissance`

#### Scenario: Format sur un entier
- **WHEN** la colonne `nombre_enfants` a un format
- **THEN** l'ouverture échoue avec une erreur qui cite `nombre_enfants`

### Requirement: Alignement par défaut
Sans alignement de colonne, les nombres SHALL être alignés à droite, les booléens, dates et dates-heures centrés, les textes et énumérés à gauche. L'alignement de la colonne (`left`, `center`, `right`) SHALL remplacer celui du type.

#### Scenario: Alignements de l'annuaire
- **WHEN** l'annuaire est affiché avec les colonnes déduites du modèle
- **THEN** `nombre_enfants` et `taille` sont alignées à droite, `contact_autorise`, `date_naissance` et `inscription` centrées, et les autres à gauche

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

### Requirement: Liste de valeurs
Les valeurs d'une liste SHALL s'afficher dans leur ordre, chacune avec le texte d'une valeur seule (format, libellé d'un littéral, texte d'une valeur décrite, `vrai` ou `faux` pour un booléen), séparées par `, `, ou par `; ` pour des décimaux. L'unité que la cellule montre après un nombre n'est écrite qu'une fois, après la dernière valeur. Une cellule, un champ ou un libellé SHALL montrer au plus cent valeurs, puis `…`. Une liste SHALL être alignée à gauche, sauf alignement déclaré.

#### Scenario: Textes
- **WHEN** `tags` a les valeurs `cote` et `vent`
- **THEN** sa cellule affiche `cote, vent`, alignée à gauche

#### Scenario: Décimaux en français
- **WHEN** `seuils` a les valeurs 1,5 et 2,25, et que la langue courante est `fr`
- **THEN** sa cellule affiche `1,5; 2,25`

#### Scenario: Littéraux
- **WHEN** `niveaux` a les valeurs `JAUNE` et `ORANGE`, de libellés français `Jaune` et `Orange`
- **THEN** sa cellule affiche `Jaune, Orange`

#### Scenario: Longue liste
- **WHEN** un attribut a 150 valeurs
- **THEN** sa cellule en affiche cent, puis `…`
