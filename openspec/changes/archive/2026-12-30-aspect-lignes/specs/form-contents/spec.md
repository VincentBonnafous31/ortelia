## ADDED Requirements

### Requirement: Hauteur des lignes d'un contenu en table
Les lignes d'un contenu en table SHALL avoir la hauteur que donnent ses options, comme celles d'une vue table (voir « Hauteur des lignes » de `table-view`). Dans une table dont les cellules se modifient, cette hauteur SHALL être un minimum : une ligne reste assez haute pour ses champs et pour ses zones de texte. Dans une ligne plus haute que ses champs, ils SHALL être centrés en hauteur, comme l'icône de l'objet ; si c'est une zone de texte qui l'agrandit, ils SHALL être à la hauteur de sa première ligne.

#### Scenario: Table en textes aux grandes lignes
- **WHEN** dans un test sans écran, la section table des lignes déclare `"rowHeight": "large"`, et que leur table est en textes
- **THEN** ses lignes ont 36 points de haut

#### Scenario: Table modifiable
- **WHEN** dans un test sans écran, les cellules de cette table se modifient, et que sa section déclare `normal` puis `large`
- **THEN** ses lignes ont la hauteur de leurs champs, puis 36 points

#### Scenario: Champs d'une grande ligne
- **WHEN** dans un test sans écran, les cellules de cette table se modifient, et que sa section déclare `large`
- **THEN** le champ et la case à cocher d'une ligne sont au milieu de sa hauteur

## MODIFIED Requirements

### Requirement: Affichage d'un contenu en table
L'interface SHALL dessiner un contenu en table comme la table de la fenêtre : des en-têtes fixes, des colonnes séparées, que l'on élargit à la souris si les options de la table ne déclarent pas `resizable` à `false`, une ligne sur deux teintée si ces options déclarent `striped`. Il SHALL occuper toute la largeur du formulaire, son libellé au-dessus de lui sur la ligne de ses boutons. Ses colonnes SHALL se partager cette largeur : elles se rapprochent de leur largeur minimale avant que la table ne défile sur le côté. Une table plus haute que ce qui reste du formulaire visible sous son bord haut SHALL se limiter à cette place, et ses lignes défiler seules sous leurs en-têtes ; seules les lignes visibles SHALL être dessinées. Une cellule qui se modifie (voir « Table en textes ») SHALL montrer sa valeur sans cadre tant qu'elle n'a pas le focus ; un clic SHALL y ouvrir la saisie, et Tab passer à la cellule suivante que l'on peut saisir, à la ligne suivante au bout de la ligne. L'interface SHALL NOT calculer les colonnes, les cellules masquées, l'ordre des lignes ni l'état des boutons.

#### Scenario: Cellules alignées
- **WHEN** dans un test sans écran, un contenu en table a deux lignes aux valeurs de longueurs différentes
- **THEN** les cellules d'une colonne ont le même bord gauche, sous leur en-tête, et les cellules d'une ligne la même hauteur

#### Scenario: Longue table
- **WHEN** dans un test sans écran, une table de plusieurs centaines de lignes est montrée, puis défilée jusqu'au milieu
- **THEN** la table s'arrête au bas de la partie visible du formulaire, les nœuds d'accessibilité ne comptent que les lignes visibles, et les en-têtes n'ont pas bougé

#### Scenario: Colonnes dans la largeur
- **WHEN** dans un test sans écran, une table a une valeur bien plus longue que la vue n'est large
- **THEN** toutes ses colonnes sont dans la largeur de la vue

#### Scenario: Tab
- **WHEN** dans un test sans écran, la dernière cellule de la première ligne d'une table sans fiche a le focus, et que l'on appuie sur Tab
- **THEN** la première cellule de la seconde ligne a le focus, et la seconde ligne est sélectionnée

#### Scenario: Saisie dans une cellule
- **WHEN** dans un test sans écran, on tape dans une cellule de la seconde ligne d'une table sans fiche
- **THEN** l'interface émet l'intention de saisie de cet objet et de cette propriété, et la cellule garde le focus

#### Scenario: Largeurs fixes
- **WHEN** dans un test sans écran, la section table des lignes déclare `"resizable": false`, et que l'on glisse le bord d'un en-tête
- **THEN** la colonne garde sa largeur
