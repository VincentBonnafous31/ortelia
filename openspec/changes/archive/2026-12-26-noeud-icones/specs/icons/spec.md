## MODIFIED Requirements

### Requirement: Icônes de l'application
`app.json` SHALL déclarer les icônes de l'application dans l'objet `icons`, obligatoire, dont la liste `items` est facultative et sans ordre : chaque icône a un identifiant (`id`) et un fichier SVG (`file`), relatif au dossier de `app.json`. Deux icônes MUST NOT avoir le même identifiant. Une icône est citée par son identifiant dans la section `icon` d'une présentation (voir `class-presentations`), ou dans l'icône d'une colonne de table (voir `table-view`).

#### Scenario: Icônes de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient les icônes `annuaire`, de fichier `icons/annuaire.svg`, et `personne`, de fichier `icons/personne.svg`

#### Scenario: Application sans icône
- **WHEN** `app.json` déclare `"icons": {}`
- **THEN** la vérification réussit, et l'application n'a pas d'icône

#### Scenario: Icônes non déclarées
- **WHEN** `app.json` n'a pas de clé `icons`
- **THEN** la lecture échoue avec une erreur qui cite `icons`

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

### Requirement: Image lue dans un attribut
Quand la section `icon` d'une présentation déclare `image`, l'icône d'un objet SHALL être l'image du fichier que donne cet attribut, relatif au dossier du fichier de la source qui tient l'objet dont c'est l'attribut (au bout du chemin, si `image` traverse des références). Si l'attribut n'a pas de valeur, si la source n'a pas d'emplacement, ou si le fichier est absent, illisible ou n'est pas un SVG valide, les règles puis l'icône par défaut SHALL valoir, sans erreur. Les décorations SHALL se poser par-dessus l'image. Un fichier SHALL n'être lu que quand un objet qui le désigne est montré.

#### Scenario: Icône de la configuration
- **WHEN** l'annuaire est en mode design, et que la table des icônes montre `personne`
- **THEN** l'image de sa ligne est celle de `icons/personne.svg`, non l'icône générique

#### Scenario: Fichier absent
- **WHEN** une icône de la configuration a pour fichier `icons/absent.svg`, qui n'existe pas
- **THEN** sa ligne montre l'icône générique

#### Scenario: Fichier changé dans le document
- **WHEN** le fichier de l'icône `personne` devient `icons/annuaire.svg` et est appliqué
- **THEN** l'image de sa ligne est celle de `icons/annuaire.svg`

#### Scenario: Image dans une liste
- **WHEN** l'on ouvre la liste déroulante du champ `Icône par défaut` d'une section icône de l'annuaire
- **THEN** l'entrée `Icône : personne` et l'entrée `Icône : annuaire` ont chacune leur image
