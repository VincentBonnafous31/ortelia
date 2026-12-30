## MODIFIED Requirements

### Requirement: Affichage des onglets
L'interface SHALL dessiner les titres au-dessus de la grille de l'onglet courant, celui de l'onglet courant distingué des autres (voir « Contour des titres »), et passer à la ligne ceux qui ne tiennent pas dans la vue. Un clic sur un titre, ou son activation au clavier, SHALL émettre l'intention qui montre cet onglet. Pour l'accessibilité, un titre SHALL avoir le rôle d'onglet et dire s'il est sélectionné. L'interface SHALL NOT décider de l'onglet courant ni de sa marque.

#### Scenario: Clic sur un titre
- **WHEN** dans un test sans écran, on clique sur le titre du second onglet
- **THEN** l'interface émet l'intention qui montre cet onglet, et rien d'autre

#### Scenario: Vue étroite
- **WHEN** dans un test sans écran, la vue est trop étroite pour les titres de quatre onglets
- **THEN** tous les titres sont dans la largeur de la vue, sur plusieurs lignes

## ADDED Requirements

### Requirement: Contour des titres
Chaque titre SHALL avoir un contour aux deux angles du haut arrondis, posé sur une ligne qui va d'un bord à l'autre de ce que les onglets montrent. Cette ligne SHALL s'interrompre sous le titre courant, et son contour avoir la couleur de la ligne, différente de celle des autres titres. Si les titres occupent plusieurs lignes, chacune a la sienne. Un titre survolé, ou qui a le focus du clavier, SHALL se distinguer, qu'il soit courant ou non, sans changer de taille. Les onglets de la boîte d'images SHALL être dessinés de la même façon.

#### Scenario: Titre courant ouvert sur son contenu
- **WHEN** dans un test sans écran, un formulaire montre le second de ses trois onglets
- **THEN** la ligne va du bord gauche du formulaire au bord gauche du second titre, puis de son bord droit au bord droit du formulaire

#### Scenario: Titres sur plusieurs lignes
- **WHEN** dans un test sans écran, les titres occupent deux lignes, le titre courant étant dans la première
- **THEN** la ligne sous la première s'interrompt sous le titre courant, et celle sous la seconde est continue

#### Scenario: Focus d'un titre
- **WHEN** dans un test sans écran, le titre courant reçoit le focus du clavier, puis un autre titre
- **THEN** le contour de chacun change tant qu'il l'a, et aucun titre ne bouge

#### Scenario: Titre survolé
- **WHEN** dans un test sans écran, le pointeur passe sur le titre courant, puis sur un autre titre
- **THEN** le fond de chacun change tant que le pointeur est sur lui, et aucun titre ne bouge
