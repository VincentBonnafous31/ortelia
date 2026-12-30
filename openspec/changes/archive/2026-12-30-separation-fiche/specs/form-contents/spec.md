## MODIFIED Requirements

### Requirement: Place de la fiche
L'interface SHALL dessiner la fiche sous la table ou l'arbre, ou à sa droite si `side` vaut `right`. La taille de la liste est sa hauteur, en-têtes compris, ou sa largeur si la fiche est à droite. Elle SHALL NOT dépendre de la fiche, de la ligne sélectionnée, ni du nombre de lignes. Au départ, elle SHALL valoir deux cinquièmes de la hauteur visible, et trois lignes au moins, ou la moitié de la largeur. La hauteur visible est celle de la partie visible du formulaire ou, dans une fiche qui défile seule, celle de cette fiche.

#### Scenario: Ligne choisie après une autre
- **WHEN** dans un test sans écran, une table de cent lignes a une fiche dessous, que la fiche de la première ligne a dix champs de plus que celle de la deuxième, et que l'on sélectionne la première ligne, puis la deuxième
- **THEN** la table a la même hauteur sans sélection, puis avec chacune des deux lignes

#### Scenario: Liste courte
- **WHEN** l'on supprime toutes les lignes de cette table sauf une
- **THEN** elle garde sa hauteur

#### Scenario: Liste vide
- **WHEN** un arbre avec une fiche dessous n'a aucun nœud
- **THEN** il a la même hauteur qu'un arbre de cinquante nœuds, et la même séparation

#### Scenario: Longue table au-dessus d'une fiche
- **WHEN** dans un test sans écran, une table de cent lignes a une fiche dessous, et que l'on sélectionne sa première ligne
- **THEN** le premier champ de la fiche est dans la partie visible du formulaire, sans le faire défiler

#### Scenario: Place laissée libre
- **WHEN** une table de cent lignes a une fiche courte dessous, et que l'on clique dans la dernière ligne entièrement visible
- **THEN** la table garde sa hauteur, et cette ligne, où la saisie commence, sa place

#### Scenario: Fiche à droite
- **WHEN** la même table a sa fiche à droite, et que l'on sélectionne une ligne
- **THEN** le premier champ de la fiche est à droite de la table, à la hauteur de son haut, et la table garde sa largeur

### Requirement: Formulaire de la ligne sélectionnée
Dans un widget `ContentWithForm`, la fiche d'une telle table SHALL être le formulaire complet de l'objet de la ligne sélectionnée, sans la référence de `rowPer`, ou une invitation à sélectionner une ligne. L'onglet courant de ce formulaire SHALL être gardé d'une ligne à l'autre, et la ligne sélectionnée SHALL le rester après Appliquer. Un objet reçu que ce formulaire montre SHALL sélectionner sa ligne et montrer son onglet.

#### Scenario: Sans sélection
- **WHEN** aucune ligne n'est sélectionnée
- **THEN** une invitation vient sous la table

#### Scenario: Boîte ouverte depuis une ligne
- **WHEN** aucune modification n'est en cours, et que l'on choisit, depuis le formulaire de la ligne sélectionnée, une icône que la boîte déclare dans le document
- **THEN** le champ de cette ligne montre l'icône choisie

#### Scenario: Ligne gardée après Appliquer
- **WHEN** l'on modifie une valeur dans le formulaire de la ligne sélectionnée, puis que l'on applique
- **THEN** la même ligne est sélectionnée, et son formulaire montre la nouvelle valeur

## ADDED Requirements

### Requirement: Séparation entre une liste et sa fiche
Quand un contenu avec fiche est le dernier élément du formulaire d'une vue, seul sur sa ligne, il SHALL prendre toute la hauteur que les éléments précédents laissent dans la partie visible. La liste et la fiche SHALL alors défiler chacune seule, et la séparation entre elles SHALL se glisser. Elle SHALL s'arrêter avant de cacher les deux dernières lignes visibles de la liste, et laisser à la fiche au moins 80 points. Dans une vue trop basse pour les deux, le formulaire SHALL défiler. La fiche d'un autre objet SHALL se montrer depuis son début.

#### Scenario: Fiche qui défile seule
- **WHEN** dans un test sans écran, le formulaire d'une vue n'a qu'une table avec une fiche de trente champs, et que l'on fait défiler la fiche jusqu'à son dernier champ
- **THEN** ce champ est visible, et la table et ses en-têtes n'ont pas bougé

#### Scenario: Fiche d'une autre ligne
- **WHEN** la fiche de la première ligne a défilé jusqu'à son dernier champ, et que l'on sélectionne la deuxième ligne
- **THEN** le premier champ de sa fiche est visible

#### Scenario: Séparation glissée
- **WHEN** l'on glisse la séparation de 60 points vers le bas, puis que l'on sélectionne une autre ligne
- **THEN** la table a 60 points de plus, avant et après cette sélection, et la fiche va jusqu'au bas de la vue

#### Scenario: Butées
- **WHEN** l'on glisse la séparation jusqu'en haut de la vue, puis jusqu'en bas
- **THEN** la table montre encore deux lignes, puis la fiche a encore 80 points

#### Scenario: Champs avant la liste
- **WHEN** le formulaire a deux champs, puis la table et sa fiche
- **THEN** la table et la fiche remplissent la vue sous les deux champs, et le formulaire ne défile pas

### Requirement: Poignée d'une liste avec fiche
Partout ailleurs, dans une autre fiche, un groupe ou un onglet, ou avant d'autres éléments, la fiche SHALL suivre le défilement de ce qui la contient, et le bord de la liste du côté de la fiche SHALL se glisser. La liste SHALL garder au moins deux lignes, et au plus la hauteur visible. Avec la fiche à droite, la hauteur de la liste SHALL être celle de ses lignes, au plus la hauteur visible. Un champ de la fiche atteint au clavier SHALL être amené dans la partie visible, où que soit cette fiche.

#### Scenario: Poignée glissée
- **WHEN** dans la fenêtre de design, l'onglet « Table » de la présentation de `Personne` montre ses colonnes, et que l'on glisse de 40 points vers le bas le bord de leur table
- **THEN** cette table a 40 points de plus, la fiche de la colonne commence 40 points plus bas, et la table des présentations n'a pas changé

#### Scenario: Champ atteint au clavier
- **WHEN** dans un test sans écran, une fiche à droite de sa liste dépasse le bas de la vue, et que son dernier champ prend le focus au clavier
- **THEN** ce champ est dans la partie visible

#### Scenario: Autre objet
- **WHEN** l'on choisit ensuite la présentation d'une autre classe, qui a une table
- **THEN** la table de ses colonnes a la hauteur choisie pour `Personne`

### Requirement: Taille choisie d'une liste
La présentation SHALL garder, pour chaque vue formulaire, la taille que l'utilisateur a donnée à chaque liste avec fiche : une hauteur et une largeur, en points. Une liste est désignée par sa référence, quel que soit l'objet qui la porte et la profondeur où elle est montrée. L'interface SHALL émettre une intention avec la taille voulue, sans la garder elle-même. Changer une taille SHALL NOT modifier la copie de travail, ni lire une saisie en cours, et SHALL être possible dans une source en lecture seule. Un double-clic sur la séparation ou la poignée SHALL oublier la taille choisie : la liste reprend celle de départ.

#### Scenario: Taille gardée d'un objet à l'autre
- **WHEN** le formulaire reçoit la hauteur 200 pour la liste `personnes`, puis montre un autre objet de la même classe
- **THEN** la liste `personnes` a encore la hauteur 200

#### Scenario: Copie de travail inchangée
- **WHEN** aucune modification n'est en cours, et que le formulaire reçoit une taille
- **THEN** il n'y a toujours rien à appliquer

#### Scenario: Deux places
- **WHEN** une liste reçoit la hauteur 200, puis la largeur 300
- **THEN** elle a la hauteur 200 avec sa fiche dessous, et la largeur 300 avec sa fiche à droite

#### Scenario: Double-clic
- **WHEN** dans un test sans écran, on glisse la séparation, puis que l'on double-clique dessus
- **THEN** la table a sa hauteur de départ

#### Scenario: Vue devenue trop basse
- **WHEN** la taille choisie dépasse ce que permet une vue plus basse, puis que la vue retrouve sa hauteur
- **THEN** la liste est bornée dans la vue basse, puis retrouve la taille choisie
