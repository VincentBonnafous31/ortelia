# icon-library Specification

## Purpose

Fournir des icônes avec Ortelia, sans connexion : leurs thèmes, leurs noms dans les deux langues, l'image qu'elles donnent avec une couleur et un fond, et leur provenance.

## Requirements

### Requirement: Icônes fournies
Ortelia SHALL inclure dans son exécutable une bibliothèque d'icônes, de nom réservé `ortelia:icons`, lisible sans connexion et sans fichier sur le disque. Ses icônes SHALL être réparties en thèmes, chacune dans un seul, dans un ordre fixe : personnes, lieux et bâtiments, technique et énergie, informatique, documents et rangement, données et calcul, modélisation (UML), temps, communication, transport, nature et météo, espace et observation de la Terre, commerce et vie quotidienne, états et repères, formes et flèches.

#### Scenario: Contenu de la bibliothèque
- **WHEN** on lit la bibliothèque `ortelia:icons`
- **THEN** elle a 15 thèmes et 354 icônes, sans identifiant en double, et le premier thème commence par l'icône `person`

#### Scenario: Images valides
- **WHEN** on construit l'image de chaque icône avec chaque fond
- **THEN** chacune est un SVG valide de 16 sur 16, dont le dessin n'est pas vide

### Requirement: Noms des icônes
Chaque icône et chaque thème SHALL avoir un nom en français et un nom en anglais, et une icône peut avoir des mots-clés dans chaque langue. Dans une langue, deux icônes MUST NOT avoir le même nom, ni des noms qui donnent le même fichier.

#### Scenario: Nom dans les deux langues
- **WHEN** on demande le nom de l'icône `building-factory`
- **THEN** il est `usine` en français et `factory` en anglais

#### Scenario: Icône sans nom
- **WHEN** on compare la bibliothèque aux textes des deux langues
- **THEN** aucune icône ni aucun thème n'est sans nom, et aucun nom n'est sans icône ni thème

### Requirement: Image d'une icône
L'image d'une icône SHALL être un SVG fait de son pictogramme, d'une couleur et d'un fond :
- sans fond, le pictogramme entier, de cette couleur ;
- sur un carré aux coins arrondis de cette couleur, le pictogramme centré, réduit à 75 % ;
- sur un disque de cette couleur, le pictogramme centré, réduit à 68,75 %.

La même icône, la même couleur et le même fond SHALL donner les mêmes octets.

#### Scenario: Sans fond
- **WHEN** on construit l'image de `person`, de couleur `#2f7fd6`, sans fond
- **THEN** le SVG a un seul tracé, de couleur `#2f7fd6`, et aucune autre forme

#### Scenario: Sur un disque
- **WHEN** on construit la même image sur un disque
- **THEN** le SVG a un disque de couleur `#2f7fd6`, puis le pictogramme en blanc

### Requirement: Pictogramme lisible sur son fond
Sur un fond, le pictogramme SHALL être blanc si le contraste du blanc avec la couleur du fond est d'au moins 3, sinon de couleur `#1b1b1b`.

#### Scenario: Fond clair
- **WHEN** on construit l'image d'une icône sur un carré de couleur `#ffe066`
- **THEN** son pictogramme est de couleur `#1b1b1b`

### Requirement: Couleurs proposées
Ortelia SHALL proposer onze couleurs : bleu, cyan, vert, olive, ocre, orange, rouge, rose, violet, brun et gris. Chacune SHALL avoir un contraste d'au moins 3 avec `#1b1b1b` et avec `#f8f8f8`, les fonds des thèmes sombre et clair.

#### Scenario: Contraste des couleurs
- **WHEN** on calcule le contraste de chaque couleur proposée avec les deux fonds
- **THEN** il est toujours d'au moins 3

### Requirement: Nom du fichier d'une icône
Le nom du fichier d'une icône SHALL être son nom dans la langue courante, en minuscules et sans accent, une ligature étant remplacée par ses lettres, et toute suite d'autres signes que des lettres et des chiffres par `-`, suivi de `.svg`.

#### Scenario: Nom de plusieurs mots
- **WHEN** on demande en français le nom du fichier de l'icône `toolbox`
- **THEN** il est `boite-a-outils.svg`

#### Scenario: Ligature
- **WHEN** on demande en français le nom du fichier de l'icône `eye`
- **THEN** il est `oeil.svg`

### Requirement: Provenance des icônes
L'exécutable SHALL contenir les notices et les licences des jeux d'icônes d'origine. Chaque image construite SHALL citer dans un commentaire l'identifiant de l'icône, son jeu et la notice de ce jeu, et dire que le dessin a été modifié s'il vient d'un autre projet qu'Ortelia.

#### Scenario: Commentaire d'une image
- **WHEN** on construit l'image de `person`
- **THEN** elle a un commentaire qui cite `person`, `Fluent UI System Icons`, `Microsoft Corporation` et `MIT License`

#### Scenario: Icône d'un autre jeu
- **WHEN** on construit l'image de `space-station`
- **THEN** son commentaire cite `Material Design Icons`, `Pictogrammers` et `Apache License 2.0`

#### Scenario: Notices incluses
- **WHEN** on lit les notices de la bibliothèque
- **THEN** elles citent chaque jeu dont une icône vient, et aucun autre
