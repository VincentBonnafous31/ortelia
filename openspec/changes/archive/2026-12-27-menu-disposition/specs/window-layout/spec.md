# Spec Delta

## MODIFIED Requirements

### Requirement: Disposition fixe
La structure de la disposition SHALL être celle de `app.json` : l'interface SHALL NOT afficher d'onglets ni de barre de titre de vue, et SHALL NOT permettre de déplacer une vue par glisser-déposer. Seules les séparations des splits bougent. En mode design, le menu de la disposition change `app.json` (voir `layout-editor`), et la structure suit.

#### Scenario: Pas d'onglets
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine une image
- **THEN** aucun onglet ni aucun bouton portant le nom d'une vue n'est présent

#### Scenario: Vue glissée
- **WHEN** dans un test sans écran, on glisse le pointeur depuis le milieu de la vue formulaire `proprietes` jusqu'au bord gauche de la fenêtre de l'annuaire
- **THEN** l'arbre reste à gauche, la table des personnes garde sa place et sa largeur, et l'interface n'émet aucune intention de déplacement de séparation

### Requirement: Vue vide
Une vue dont le widget est `Empty` SHALL occuper sa place dans la disposition sans rien dessiner : ni texte, ni widget. En mode design, elle SHALL montrer son identifiant en son centre, en texte atténué, pour qu'on la reconnaisse.

#### Scenario: Vue de droite de l'annuaire
- **WHEN** dans un test sans écran, une copie de l'annuaire dont la vue de droite `proprietes` est une vue vide, et non une vue formulaire, dessine une image
- **THEN** aucun texte ni widget n'est présent dans la partie droite de la fenêtre, au-delà de la séparation du split `principal`

#### Scenario: Vue vide en mode design
- **WHEN** dans un test sans écran, cette copie de l'annuaire est en mode design
- **THEN** le texte `proprietes` est au centre de la partie droite de la fenêtre, et disparaît à la sortie du mode design

### Requirement: Séparation déplacée traduite en intention
Quand l'utilisateur déplace une séparation, l'interface SHALL émettre une intention qui désigne le split par son identifiant et donne les nouvelles parts de ses enfants ; elle SHALL NOT en émettre tant qu'aucune séparation n'a été déplacée. Un double-clic sur une séparation SHALL partager également l'espace entre ses deux voisins, et émettre aussi cette intention. À la fin du geste (bouton relâché, ou double-clic), l'interface SHALL émettre une seule intention de fin, qui désigne le split.

#### Scenario: Séparation glissée
- **WHEN** dans un test sans écran, on glisse la séparation entre la table et le formulaire de l'annuaire de 80 points vers la gauche, dans une fenêtre de 1000 points de large
- **THEN** l'interface émet une intention de déplacement du split `principal`, dont la première part vaut environ 0,55, et la table occupe environ 440 points de large

#### Scenario: Double-clic sur la séparation
- **WHEN** dans un test sans écran, on double-clique sur la séparation entre la table et le formulaire de l'annuaire
- **THEN** l'interface émet une intention de déplacement du split `principal` aux parts 0,5 et 0,5

#### Scenario: Aucune séparation déplacée
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine dix images sans interaction
- **THEN** l'interface n'émet aucune intention de déplacement de séparation

#### Scenario: Fin du geste
- **WHEN** dans un test sans écran, on glisse cette séparation pendant trois images, puis qu'on relâche le bouton
- **THEN** l'interface émet l'intention de fin du split `principal` une seule fois, après la dernière intention de déplacement

#### Scenario: Séparation pressée sans bouger
- **WHEN** dans un test sans écran, on presse puis relâche le bouton sur cette séparation, sans la déplacer
- **THEN** l'interface n'émet ni intention de déplacement, ni intention de fin

### Requirement: Fenêtre sans contenu
Sans `window.content`, la fenêtre principale SHALL montrer sa barre de menus et rien d'autre : ni texte, ni widget. En mode design, elle montre aussi le bouton « Ajouter une vue » (voir `layout-editor`).

#### Scenario: Fenêtre vide
- **WHEN** dans un test sans écran, une application sans modèle ni contenu dessine une image en français
- **THEN** la fenêtre montre les menus `Fichier` et `Affichage`, et aucun autre texte ni widget

#### Scenario: Titre et taille
- **WHEN** la présentation est créée, sans interface, pour cette application, de `name` `Essai`, dont `window` déclare la largeur 800 et la hauteur 600
- **THEN** le titre de la fenêtre est `Essai`, et sa taille initiale 800 × 600 points
