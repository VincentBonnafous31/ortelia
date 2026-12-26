## MODIFIED Requirements

### Requirement: Icônes de l'application
`app.json` SHALL déclarer les icônes de l'application dans une liste `icons` optionnelle : chaque icône a un identifiant (`id`) et un fichier SVG (`file`), relatif au dossier de `app.json`. Deux icônes MUST NOT avoir le même identifiant. Une icône est citée par son identifiant dans la section `icon` d'une présentation (voir `class-presentations`), ou dans l'icône d'une colonne de table (voir `table-view`).

#### Scenario: Icônes de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient les icônes `annuaire`, de fichier `icons/annuaire.svg`, et `personne`, de fichier `icons/personne.svg`

#### Scenario: Identifiant en double
- **WHEN** `icons` contient deux icônes d'identifiant `personne`
- **THEN** la vérification échoue avec une erreur qui cite `personne`

#### Scenario: Icône inconnue
- **WHEN** la section `icon` de la présentation de `Personne` cite l'icône `persone`, absente de `icons`
- **THEN** la vérification échoue avec une erreur qui cite `persone` et la classe `Personne`

#### Scenario: Icône citée par une colonne
- **WHEN** `icons` contient l'icône `mariage`, que cite seulement une règle de la colonne `situation` de `Personne`
- **THEN** l'application s'ouvre sans avertissement

#### Scenario: Icône inutilisée
- **WHEN** `icons` contient l'icône `station`, qu'aucune présentation ne cite
- **THEN** l'application s'ouvre, avec un avertissement qui cite `station`
