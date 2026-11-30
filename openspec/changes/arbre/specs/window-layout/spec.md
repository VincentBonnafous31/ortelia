# Spec Delta

## MODIFIED Requirements

### Requirement: Arbre de disposition fourni par la présentation
La couche de présentation SHALL fournir l'arbre de disposition de la fenêtre principale, calculé depuis `window.content` : pour chaque split, son identifiant, sa direction, ses enfants dans l'ordre de `app.json` et la part de chaque enfant ; pour chaque vue, son identifiant et son widget. L'interface ne calcule pas cet arbre.

#### Scenario: Disposition de l'annuaire
- **WHEN** la présentation est créée, sans interface et sans état de session, pour `examples/annuaire`
- **THEN** l'arbre de disposition est le split horizontal `general`, dont les enfants sont la vue arbre `arbre`, de part 0,2, puis le split horizontal `principal`, de part 0,8, dont les enfants sont la vue table `personnes`, de part 0,65, puis la vue formulaire `proprietes`, de part 0,35

#### Scenario: Splits imbriqués
- **WHEN** la présentation est créée pour une application dont le contenu est un split horizontal de la vue `a` et d'un split vertical `droite` des vues `b` et `c`
- **THEN** l'arbre de disposition a pour racine le split horizontal, dont le second enfant est le split vertical `droite`, d'enfants `b` puis `c`

### Requirement: Dessin selon les parts
L'interface SHALL dessiner chaque split en partageant son espace entre ses enfants selon leurs parts : côte à côte pour un split `horizontal`, l'un au-dessus de l'autre pour un split `vertical`, à l'épaisseur des séparations près. Quand la fenêtre change de taille, les parts SHALL être gardées.

#### Scenario: Table de l'annuaire à gauche
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine une image dans une fenêtre de 1000 points de large
- **THEN** la table des personnes est à gauche du formulaire et occupe environ 520 points de large, et l'arbre, à gauche de la table, environ 200 points, aux épaisseurs des séparations près

#### Scenario: Split vertical imbriqué
- **WHEN** dans un test sans écran, une application dont le contenu est un split horizontal de la table `a` et d'un split vertical, de poids `[1, 3]`, des tables `b` et `c`, dessine une image
- **THEN** `a` occupe toute la hauteur à gauche, `b` est à droite en haut et `c` à droite en bas, trois fois plus haute que `b`

#### Scenario: Fenêtre élargie
- **WHEN** dans un test sans écran, la fenêtre de l'annuaire passe de 1000 à 1500 points de large
- **THEN** la table des personnes occupe environ 780 points de large, et l'interface n'émet aucune intention de déplacement de séparation

### Requirement: Disposition fixe
La structure de la disposition SHALL être celle de `app.json` : l'interface SHALL NOT afficher d'onglets ni de barre de titre de vue, et SHALL NOT permettre de déplacer une vue par glisser-déposer. Seules les séparations des splits bougent.

#### Scenario: Pas d'onglets
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine une image
- **THEN** aucun onglet ni aucun bouton portant le nom d'une vue n'est présent

#### Scenario: Vue glissée
- **WHEN** dans un test sans écran, on glisse le pointeur depuis le milieu de la vue formulaire `proprietes` jusqu'au bord gauche de la fenêtre de l'annuaire
- **THEN** l'arbre reste à gauche, la table des personnes garde sa place et sa largeur, et l'interface n'émet aucune intention de déplacement de séparation

### Requirement: Vue vide
Une vue dont le widget est `Empty` SHALL occuper sa place dans la disposition sans rien dessiner : ni texte, ni widget.

#### Scenario: Vue de droite de l'annuaire
- **WHEN** dans un test sans écran, une copie de l'annuaire dont la vue de droite `proprietes` est une vue vide, et non une vue formulaire, dessine une image
- **THEN** aucun texte ni widget n'est présent dans la partie droite de la fenêtre, au-delà de la séparation du split `principal`

### Requirement: Séparation déplacée traduite en intention
Quand l'utilisateur déplace une séparation, l'interface SHALL émettre une intention qui désigne le split par son identifiant et donne les nouvelles parts de ses enfants ; elle SHALL NOT en émettre tant qu'aucune séparation n'a été déplacée. Un double-clic sur une séparation SHALL partager également l'espace entre ses deux voisins, et émettre aussi cette intention.

#### Scenario: Séparation glissée
- **WHEN** dans un test sans écran, on glisse la séparation entre la table et le formulaire de l'annuaire de 80 points vers la gauche, dans une fenêtre de 1000 points de large
- **THEN** l'interface émet une intention de déplacement du split `principal`, dont la première part vaut environ 0,55, et la table occupe environ 440 points de large

#### Scenario: Double-clic sur la séparation
- **WHEN** dans un test sans écran, on double-clique sur la séparation entre la table et le formulaire de l'annuaire
- **THEN** l'interface émet une intention de déplacement du split `principal` aux parts 0,5 et 0,5

#### Scenario: Aucune séparation déplacée
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine dix images sans interaction
- **THEN** l'interface n'émet aucune intention de déplacement de séparation
