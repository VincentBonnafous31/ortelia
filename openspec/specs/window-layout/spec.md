# window-layout Specification

## Purpose

Disposer le contenu de la fenêtre principale en conteneurs et en vues : des splits qui partagent l'espace entre leurs enfants selon des poids, des vues qui dessinent leur widget, et le suivi des séparations déplacées par l'utilisateur, dans une structure fixée par `app.json`.

## Requirements

### Requirement: Arbre de disposition fourni par la présentation
La couche de présentation SHALL fournir l'arbre de disposition de la fenêtre principale, calculé depuis `window.content` : pour chaque split, son identifiant, sa direction, ses enfants dans l'ordre de `app.json` et la part de chaque enfant ; pour chaque pile d'onglets, son identifiant, ses enfants dans l'ordre, le titre de chacun et l'onglet courant ; pour chaque vue, son identifiant et son widget. L'interface ne calcule pas cet arbre. Sans `window.content`, la présentation SHALL NOT fournir d'arbre.

#### Scenario: Disposition de l'annuaire
- **WHEN** la présentation est créée, sans interface et sans état de session, pour `test-data/annuaire`
- **THEN** l'arbre de disposition est le split horizontal `general`, dont les enfants sont la vue arbre `arbre`, de part 0,2, puis le split horizontal `principal`, de part 0,8, dont les enfants sont la vue table `personnes`, de part 0,65, puis la vue formulaire `proprietes`, de part 0,35

#### Scenario: Splits imbriqués
- **WHEN** la présentation est créée pour une application dont le contenu est un split horizontal de la vue `a` et d'un split vertical `droite` des vues `b` et `c`
- **THEN** l'arbre de disposition a pour racine le split horizontal, dont le second enfant est le split vertical `droite`, d'enfants `b` puis `c`

### Requirement: Parts calculées depuis les poids
La part de chaque enfant d'un split SHALL être son poids divisé par la somme des poids du split, de sorte que les parts d'un split font 1. Un enfant qui ne déclare pas de poids (`weight`) SHALL avoir pour poids la moyenne de ceux que déclarent les autres enfants ; si aucun n'en déclare, les parts SHALL être égales.

#### Scenario: Poids en pourcentages
- **WHEN** les deux enfants d'un split déclarent les poids 65 et 35
- **THEN** ils ont les parts 0,65 et 0,35

#### Scenario: Poids quelconques
- **WHEN** les trois enfants d'un split déclarent les poids 2, 1 et 1
- **THEN** ils ont les parts 0,5, 0,25 et 0,25

#### Scenario: Poids absents
- **WHEN** aucun des trois enfants d'un split ne déclare de poids
- **THEN** chacun a une part d'un tiers

#### Scenario: Un enfant sans poids parmi d'autres
- **WHEN** les deux premiers enfants d'un split de trois déclarent les poids 20 et 80, et que le dernier n'en déclare pas
- **THEN** le dernier a une part d'un tiers

### Requirement: Dessin selon les parts
L'interface SHALL dessiner chaque split en partageant son espace entre ses enfants selon leurs parts : côte à côte pour un split `horizontal`, l'un au-dessus de l'autre pour un split `vertical`, à l'épaisseur des séparations près. Quand la fenêtre change de taille, les parts SHALL être gardées.

#### Scenario: Table de l'annuaire à gauche
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine une image dans une fenêtre de 1000 points de large
- **THEN** la table des personnes est à gauche du formulaire et occupe environ 520 points de large, et l'arbre, à gauche de la table, environ 200 points, aux épaisseurs des séparations près

#### Scenario: Split vertical imbriqué
- **WHEN** dans un test sans écran, une application dont le contenu est un split horizontal de la table `a` et d'un split vertical, de poids `[1, 3]`, des tables `b` et `c`, dessine une image
- **THEN** `a` occupe toute la hauteur à gauche, `b` est à droite en haut et `c` à droite en bas, trois fois plus haute que `b`

#### Scenario: Fenêtre élargie
- **WHEN** dans un test sans écran, la fenêtre de l'annuaire passe de 1000 à 1500 points de large
- **THEN** la table des personnes occupe environ 780 points de large, et l'interface n'émet aucune intention de déplacement de séparation

### Requirement: Disposition fixe
La structure de la disposition SHALL être celle de `app.json` : l'interface SHALL NOT afficher d'autres onglets que ceux des piles déclarées (voir `tab-stacks`), ni de barre de titre de vue hors du mode design ; hors de ce mode, une vue SHALL NOT pouvoir être déplacée par glisser-déposer. Seules les séparations des splits bougent, et seul l'onglet courant d'une pile change. En mode design, le menu de la disposition et les vues déposées ailleurs changent `app.json` (voir `layout-editor`), et la structure suit.

#### Scenario: Pas d'onglets
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine une image
- **THEN** aucun onglet ni aucun bouton portant le nom d'une vue n'est présent

#### Scenario: Vue glissée
- **WHEN** dans un test sans écran, on glisse le pointeur depuis le milieu de la vue formulaire `proprietes` jusqu'au bord gauche de la fenêtre de l'annuaire
- **THEN** l'arbre reste à gauche, la table des personnes garde sa place et sa largeur, et l'interface n'émet aucune intention de déplacement de séparation

#### Scenario: Titre glissé hors du mode design
- **WHEN** dans un test sans écran, la table et le formulaire étant en onglets, hors du mode design, on glisse le titre `personnes` jusque sur l'arbre
- **THEN** l'interface n'émet aucune intention

### Requirement: Vue vide
Une vue dont le widget est `Empty` SHALL occuper sa place dans la disposition sans rien dessiner : ni texte, ni widget. En mode design, son bandeau SHALL montrer son identifiant, comme celui de toute vue (voir `view-configuration`), pour qu'on la reconnaisse.

#### Scenario: Vue de droite de l'annuaire
- **WHEN** dans un test sans écran, une copie de l'annuaire dont la vue de droite `proprietes` est une vue vide, et non une vue formulaire, dessine une image
- **THEN** aucun texte ni widget n'est présent dans la partie droite de la fenêtre, au-delà de la séparation du split `principal`

#### Scenario: Vue vide en mode design
- **WHEN** dans un test sans écran, cette copie de l'annuaire est en mode design
- **THEN** le texte `proprietes` est dans le bandeau de la partie droite de la fenêtre, rien n'est dessiné dessous, et le bandeau disparaît à la sortie du mode design

### Requirement: Séparation déplacée traduite en intention
Quand l'utilisateur déplace une séparation, l'interface SHALL émettre une intention qui désigne le split par son identifiant et donne les nouvelles parts de ses enfants ; elle SHALL NOT en émettre tant qu'aucune séparation n'a été déplacée. Un double-clic sur une séparation SHALL partager également l'espace entre ses deux voisins, dans la limite de leur hauteur minimale, et émettre aussi cette intention. À la fin du geste (bouton relâché, ou double-clic), l'interface SHALL émettre une seule intention de fin, qui désigne le split.

#### Scenario: Séparation glissée
- **WHEN** dans un test sans écran, on glisse la séparation entre la table et le formulaire de l'annuaire de 80 points vers la gauche, dans une fenêtre de 1000 points de large
- **THEN** l'interface émet une intention de déplacement du split `principal`, dont la première part vaut environ 0,55, et la table occupe environ 440 points de large

#### Scenario: Double-clic sur la séparation
- **WHEN** dans un test sans écran, on double-clique sur la séparation entre la table et le formulaire de l'annuaire
- **THEN** l'interface émet une intention de déplacement du split `principal` aux parts 0,5 et 0,5

#### Scenario: Aucune séparation déplacée
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine dix images sans interaction
- **THEN** l'interface n'émet aucune intention de déplacement de séparation

#### Scenario: Fin du geste
- **WHEN** dans un test sans écran, on glisse cette séparation pendant trois images, puis qu'on relâche le bouton
- **THEN** l'interface émet l'intention de fin du split `principal` une seule fois, après la dernière intention de déplacement

#### Scenario: Séparation pressée sans bouger
- **WHEN** dans un test sans écran, on presse puis relâche le bouton sur cette séparation, sans la déplacer
- **THEN** l'interface n'émet ni intention de déplacement, ni intention de fin

### Requirement: Parts reçues par la présentation
La présentation SHALL remplacer les parts d'un split par celles d'une intention de déplacement, ramenées à une somme de 1. Elle SHALL ignorer une intention qui désigne un split inconnu, qui n'a pas autant de valeurs que le split a d'enfants, ou dont une valeur n'est pas un nombre fini strictement positif.

#### Scenario: Parts reçues
- **WHEN** la présentation de l'annuaire reçoit pour le split `principal` les valeurs 1,1 et 0,9
- **THEN** les parts du split `principal` valent 0,55 et 0,45

#### Scenario: Nombre de valeurs faux
- **WHEN** la présentation de l'annuaire reçoit pour le split `principal` trois valeurs
- **THEN** les parts du split `principal` restent 0,65 et 0,35

#### Scenario: Valeur invalide
- **WHEN** la présentation de l'annuaire reçoit pour le split `principal` les valeurs 0 et 1
- **THEN** les parts du split `principal` restent 0,65 et 0,35

#### Scenario: Split inconnu
- **WHEN** la présentation de l'annuaire reçoit des parts pour un split `lateral`
- **THEN** l'arbre de disposition est inchangé

### Requirement: Intentions d'une vue adressées à cette vue
Une intention émise par une vue table SHALL désigner sa vue par son identifiant, et la présentation SHALL l'appliquer à cette seule vue.

#### Scenario: Deux tables des mêmes données
- **WHEN** une application montre les personnes de l'annuaire dans deux vues table, `a` et `b`, et qu'on trie la vue `a` par `prenom`
- **THEN** la vue `a` est triée par `prenom`, et la vue `b` garde le tri de la présentation de `Personne`

### Requirement: Fenêtre sans contenu
Sans `window.content`, la fenêtre principale SHALL montrer sa barre de menus et rien d'autre : ni texte, ni widget. En mode design, elle montre aussi le bouton « Ajouter une vue » (voir `layout-editor`).

#### Scenario: Fenêtre vide
- **WHEN** dans un test sans écran, une application sans modèle ni contenu dessine une image en français
- **THEN** la fenêtre montre les menus `Fichier` et `Affichage`, et aucun autre texte ni widget

#### Scenario: Titre et taille
- **WHEN** la présentation est créée, sans interface, pour cette application, de `name` `Essai`, dont `window` déclare la largeur 800 et la hauteur 600
- **THEN** le titre de la fenêtre est `Essai`, et sa taille initiale 800 × 600 points

### Requirement: Hauteur minimale d'une vue à lignes
Une séparation déplacée SHALL s'arrêter avant de cacher les deux dernières lignes visibles d'une vue table ou arbre, en-têtes, bandeau, barre d'outils et titres d'onglets compris. Une vue qui ne peut plus se réduire SHALL pousser la suivante, sauf au double-clic. Une vue déjà plus basse, parce que la fenêtre a été réduite, MUST NOT être réduite davantage ; elle peut être agrandie. Seul l'onglet montré d'une pile compte.

#### Scenario: Séparation tirée jusqu'au bout
- **WHEN** dans un test sans écran, trois tables de 50 personnes sont l'une au-dessus de l'autre, et qu'on tire la séparation des deux dernières jusqu'en haut de la fenêtre
- **THEN** les deux premières tables montrent chacune deux lignes entières

#### Scenario: Pointeur revenu
- **WHEN** le pointeur, toujours pressé, revient ensuite à la place de départ de la séparation
- **THEN** la séparation revient sous lui

#### Scenario: Table sous un onglet
- **WHEN** dans un test sans écran, une table est au-dessus d'une pile de deux tables, et qu'on tire leur séparation jusqu'en bas de la fenêtre
- **THEN** la table de l'onglet montré a deux lignes entières visibles

#### Scenario: Double-clic sans place
- **WHEN** on double-clique sur une séparation dont l'une des voisines passerait sous sa hauteur minimale, dans un split de trois vues
- **THEN** cette voisine garde sa hauteur minimale, et la troisième vue ne change pas
