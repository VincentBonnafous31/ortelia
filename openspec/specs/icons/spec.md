# icons Specification

## Purpose

Montrer le genre et l'état d'un objet par une icône : icônes SVG déclarées dans `app.json`, lues et vérifiées à l'ouverture, icône d'un objet choisie par la présentation de sa classe (icône par défaut, règles et décorations dans un coin) avec les valeurs courantes du document, et dessinée nette à toute échelle.

## Requirements

### Requirement: Icônes de l'application
`app.json` SHALL déclarer les icônes de l'application dans l'objet `icons`, obligatoire, dont la liste `items` est facultative et sans ordre : chaque icône a un identifiant (`id`) et un fichier SVG (`file`), relatif au dossier de `app.json`. Deux icônes MUST NOT avoir le même identifiant. Une icône est citée par son identifiant dans la section `icon` d'une présentation (voir `class-presentations`), ou dans l'icône d'une colonne de table (voir `table-view`).

#### Scenario: Icônes de l'annuaire
- **WHEN** le système lit `test-data/annuaire/app.json`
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

### Requirement: Fichiers d'icônes lus à l'ouverture
À l'ouverture d'une application, le système SHALL lire le fichier de chaque icône déclarée et l'analyser comme un SVG. Un fichier absent ou illisible, ou un contenu qui n'est pas un SVG valide, MUST faire échouer l'ouverture avec une erreur qui cite l'icône et le fichier. Un SVG dont une image est un autre fichier ou une adresse du réseau MUST être refusé de même, sans que ce fichier soit lu, ici et partout où Ortelia lit une image ; une image incorporée au SVG est acceptée. Les erreurs de toutes les icônes MUST être rassemblées. Les octets lus SHALL être gardés pour le dessin : aucun fichier d'icône n'est relu après l'ouverture, sauf en mode design (voir `configuration-editor`).

#### Scenario: Icônes de l'annuaire lues
- **WHEN** on ouvre `test-data/annuaire`
- **THEN** l'ouverture réussit, et l'application a les octets des icônes `annuaire` et `personne`

#### Scenario: Fichier absent
- **WHEN** sur une copie de l'annuaire dans un dossier temporaire, le fichier `icons/personne.svg` est supprimé, puis l'application est ouverte
- **THEN** l'ouverture échoue avec une erreur qui cite `personne` et `icons/personne.svg`

#### Scenario: Image d'un autre fichier
- **WHEN** sur une copie de l'annuaire, `icons/personne.svg` est un SVG valide qui contient `<image href="photo.png"/>`, puis l'application est ouverte
- **THEN** l'ouverture échoue avec une erreur qui cite `personne` et dit que le SVG désigne un autre fichier, et `photo.png` n'est pas lu

#### Scenario: SVG illisible
- **WHEN** sur une copie de l'annuaire dans un dossier temporaire, le fichier `icons/personne.svg` contient `pas du svg`, et le fichier `icons/annuaire.svg` est supprimé, puis l'application est ouverte
- **THEN** l'ouverture échoue avec deux erreurs, l'une qui cite `personne`, l'autre qui cite `annuaire`

### Requirement: Icône d'un objet
L'icône d'un objet SHALL être calculée par la section `icon` de la présentation qui vaut pour sa classe (voir `class-presentations`), avec les valeurs courantes du document : l'image de son attribut `image` (voir « Image lue dans un attribut »), sinon l'icône de la première règle (`rules`) dont la condition est vraie, sinon l'icône par défaut (`default`), sinon aucune icône. Un objet dont la classe n'a pas de section `icon` n'a pas d'icône.

#### Scenario: Icône par défaut
- **WHEN** dans `test-data/annuaire`, on demande l'icône de la personne `Dupont`
- **THEN** c'est l'icône `personne`, sans décoration

#### Scenario: Première règle vraie
- **WHEN** la section `icon` de `Class` a pour défaut `classe`, et pour règles `abstract` égal à `true` donne `classe-abstraite`, puis `name` absent donne `classe-sans-nom`, et que la classe montrée est abstraite et a un nom
- **THEN** son icône est `classe-abstraite`

#### Scenario: Aucune règle vraie
- **WHEN** la même section, pour une classe concrète qui a un nom
- **THEN** son icône est `classe`

#### Scenario: Règles sans défaut
- **WHEN** une section `icon` n'a que la règle `abstract` égal à `true` donne `classe-abstraite`, pour une classe concrète
- **THEN** l'objet n'a pas d'icône

#### Scenario: Classe sans section
- **WHEN** dans `test-data/annuaire`, on demande l'icône de l'objet `Racine`
- **THEN** il n'a pas d'icône

#### Scenario: Valeur modifiée
- **WHEN** une classe concrète a l'icône `classe`, puis une transaction du document met son attribut `abstract` à `true`
- **THEN** à la révision suivante, son icône est `classe-abstraite`

### Requirement: Décorations d'une icône
Chaque décoration (`decorations`) de la section `icon` dont la condition est vraie SHALL ajouter son icône à celle de l'objet, dans son coin (`corner` : `topLeft`, `topRight`, `bottomLeft` ou `bottomRight`, `bottomRight` par défaut), dans l'ordre de la section. Les décorations SHALL s'appliquer même quand l'objet n'a pas d'icône de base.

#### Scenario: Attribut multiple
- **WHEN** la section `icon` de `Attribute` a pour défaut `attribut` et la décoration `multiple` dans le coin `bottomRight`, de condition `upperBound` égal à -1 ou supérieur à 1, et que l'attribut montré a `upperBound` -1
- **THEN** son icône est `attribut`, décorée de `multiple` en bas à droite

#### Scenario: Attribut simple
- **WHEN** la même section, pour un attribut sans `upperBound`
- **THEN** son icône est `attribut`, sans décoration

#### Scenario: Deux décorations
- **WHEN** deux décorations sont vraies, `multiple` en bas à droite puis `obligatoire` en haut à gauche
- **THEN** l'icône porte les deux décorations, dans cet ordre

### Requirement: Dessin d'une icône
L'interface SHALL dessiner une icône à la taille d'une ligne de texte (16 points), et chaque décoration plus petite, dans son coin de l'icône, par-dessus elle et dans l'ordre de la présentation. Le SVG SHALL être tramé à la résolution de l'écran, pour rester net à toute échelle. Une icône SHALL être dessinée dès la première image où elle paraît. L'interface MUST NOT calculer quelle icône montrer : elle dessine celles que donne la présentation.

#### Scenario: Icône dans la première image
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine sa première image
- **THEN** la ligne `Dupont` de l'arbre contient une image, à gauche de son libellé

#### Scenario: Icône nette à l'échelle 2
- **WHEN** l'éditeur de modèles est rendue à l'échelle 2
- **THEN** l'icône est tramée à 32 pixels de côté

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

### Requirement: Images relues au retour du focus
Quand une fenêtre d'Ortelia reprend le focus, un fichier d'image déjà lu et changé sur le disque SHALL être relu, et sa nouvelle image dessinée partout où un attribut le désigne. Un fichier inchangé MUST NOT être relu.

#### Scenario: Image modifiée par un autre programme
- **WHEN** l'arbre de la fenêtre de design montre l'icône `personne`, que `icons/personne.svg` est remplacé par un autre SVG valide, puis que la fenêtre reprend le focus
- **THEN** la ligne montre la nouvelle image

#### Scenario: Image devenue illisible
- **WHEN** `icons/personne.svg` est remplacé par `pas du svg`, puis que la fenêtre reprend le focus
- **THEN** la ligne montre l'icône générique
