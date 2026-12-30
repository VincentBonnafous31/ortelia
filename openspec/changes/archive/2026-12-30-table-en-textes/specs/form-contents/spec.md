## ADDED Requirements

### Requirement: Table en textes
Les cellules d'un contenu en table SHALL se modifier sur place si la table n'a pas de fiche, ou si son widget `ContentWithForm` déclare `editInTable`. Sinon, la table est en textes : ses cellules SHALL montrer leurs valeurs comme celles d'une vue table (voir `table-view` et `value-formats`), lues dans la copie de travail, avec l'alignement, l'icône et la valeur masquée que déclare la section table ; une case y est cochée ou non, sans pouvoir changer. Un clic dans une ligne SHALL la sélectionner sans rien ouvrir, et toute valeur se modifie dans la fiche. Un problème SHALL encadrer la cellule de sa propriété et son champ dans la fiche.

#### Scenario: Clic dans une liste de choix
- **WHEN** dans un test sans écran, une table avec une fiche a une seule colonne, celle d'un énuméré, et que l'on clique une fois au milieu de sa deuxième ligne
- **THEN** la deuxième ligne est sélectionnée, sa fiche est montrée, aucune liste n'est ouverte, et les boutons Appliquer et Annuler restent désactivés

#### Scenario: Valeur modifiée dans la fiche
- **WHEN** l'on tape un nouveau `nom` dans la fiche de la ligne sélectionnée, sans appliquer
- **THEN** la cellule `nom` de cette ligne montre le texte tapé, et le document n'a pas changé

#### Scenario: Textes d'une vue table
- **WHEN** une table en textes a les colonnes d'un entier, d'une date au format `dd MMMM yyyy`, d'un énuméré, d'un booléen et d'une référence
- **THEN** ses cellules sont un nombre aligné à droite, la date à ce format, le libellé du littéral, une case non modifiable et le libellé de l'objet désigné, celui que montre son champ

#### Scenario: Icône à la place d'une valeur
- **WHEN** la section table des lignes donne à la colonne `urgent` une icône sous condition et une valeur masquée, et que l'on coche `urgent` dans la fiche, sans appliquer
- **THEN** la cellule montre l'icône de la condition, et le nom de cette icône pour un lecteur d'écran est la valeur

#### Scenario: Table modifiable sur place
- **WHEN** le widget de cette table déclare `"editInTable": true`, et que l'on clique dans le texte d'une cellule
- **THEN** la ligne est sélectionnée, et la cellule a le focus

#### Scenario: Valeur obligatoire absente
- **WHEN** l'on vide dans la fiche le `nom` obligatoire de la ligne sélectionnée, puis que l'on quitte le champ
- **THEN** la cellule `nom` de cette ligne et le champ de la fiche sont encadrés, et le bandeau compte une seule erreur

#### Scenario: Source en lecture seule
- **WHEN** une table en textes montre une liste d'une source en lecture seule
- **THEN** ses textes ont la couleur ordinaire, une ligne se sélectionne, et les champs de la fiche sont désactivés

### Requirement: Clavier d'une table en textes
Une table en textes SHALL prendre le focus en un seul arrêt de Tab, comme une vue table : les flèches haut et bas SHALL y sélectionner la ligne voisine et la montrer, et Tab SHALL aller au premier champ de la fiche. Un clic dans une ligne SHALL donner le focus à la table.

#### Scenario: Flèche vers le bas
- **WHEN** dans un test sans écran, on clique dans la première ligne d'une table en textes de cent lignes, puis que l'on appuie trente fois sur la flèche vers le bas
- **THEN** la trente et unième ligne est sélectionnée et dans la partie visible de la table, et la fiche est la sienne

#### Scenario: De la table à la fiche
- **WHEN** la table a le focus, et que l'on appuie sur Tab
- **THEN** le premier champ de la fiche a le focus

### Requirement: Ligne ajoutée à une table en textes
Ajouter une ligne à une table en textes SHALL la sélectionner, la montrer, et donner le focus au premier champ de sa fiche.

#### Scenario: Saisie après un ajout
- **WHEN** dans un test sans écran, on clique sur le bouton d'ajout d'une table en textes, puis on tape un texte
- **THEN** le texte est dans le premier champ de la fiche de la ligne ajoutée, et dans la cellule de cette propriété

## MODIFIED Requirements

### Requirement: Modifier un contenu en table
Un contenu en table SHALL se modifier comme un contenu en lignes : saisie dans une cellule qui se modifie, ou dans la fiche (voir « Table en textes »), ajout à la fin, retrait et déplacement d'une ligne dans la copie de travail, écrits par Appliquer. Les boutons d'une ligne SHALL suivre ses cellules. Un champ masqué par sa condition `visible` pour un objet SHALL laisser sa cellule vide sur cette ligne, sans décaler les autres.

#### Scenario: Ligne descendue
- **WHEN** dans une table de trois lignes, on descend la première, puis on applique
- **THEN** avant Appliquer, la table montre la ligne au deuxième rang et le document est inchangé ; après, la liste du document a le nouvel ordre

#### Scenario: Cellule masquée
- **WHEN** un champ de la classe a une condition fausse pour le premier objet et vraie pour le second
- **THEN** la cellule de la première ligne est vide, et celle de la seconde montre la valeur, dans la même colonne

#### Scenario: Cellule en erreur
- **WHEN** une ligne est ajoutée, et qu'une de ses valeurs obligatoires manque
- **THEN** la cellule de cette valeur a un problème de valeur obligatoire, et le bandeau le compte

### Requirement: Affichage d'un contenu en table
L'interface SHALL dessiner un contenu en table comme la table de la fenêtre : des en-têtes fixes, des colonnes séparées, que l'on élargit à la souris si les options de la table ne déclarent pas `resizable` à `false`, une ligne sur deux teintée. Il SHALL occuper toute la largeur du formulaire, son libellé au-dessus de lui sur la ligne de ses boutons. Ses colonnes SHALL se partager cette largeur : elles se rapprochent de leur largeur minimale avant que la table ne défile sur le côté. Une table plus haute que ce qui reste du formulaire visible sous son bord haut SHALL se limiter à cette place, et ses lignes défiler seules sous leurs en-têtes ; seules les lignes visibles SHALL être dessinées. Une cellule qui se modifie (voir « Table en textes ») SHALL montrer sa valeur sans cadre tant qu'elle n'a pas le focus ; un clic SHALL y ouvrir la saisie, et Tab passer à la cellule suivante que l'on peut saisir, à la ligne suivante au bout de la ligne. L'interface SHALL NOT calculer les colonnes, les cellules masquées, l'ordre des lignes ni l'état des boutons.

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

### Requirement: Ligne sélectionnée d'un contenu en table
Un contenu en table SHALL avoir au plus une ligne sélectionnée, mise en évidence : celle où l'on clique, celle dont une cellule prend le focus, celle où mènent les flèches (voir « Clavier d'une table en textes »), ou celle qu'on vient d'ajouter. La sélection SHALL NOT changer la copie de travail, et SHALL être possible dans une source en lecture seule. Appliquer SHALL la garder. Elle SHALL s'effacer quand un autre objet est montré, et une ligne que le filtre cache SHALL NOT compter comme sélectionnée.

#### Scenario: Clic dans une cellule
- **WHEN** dans un test sans écran, on clique dans le texte d'une cellule de la seconde ligne d'une table sans fiche
- **THEN** la seconde ligne est sélectionnée, la cellule a le focus, et les boutons Appliquer et Annuler restent désactivés

#### Scenario: Sélection gardée
- **WHEN** l'on modifie le texte de la ligne sélectionnée, puis applique
- **THEN** la même ligne est sélectionnée

#### Scenario: Ligne sélectionnée cachée
- **WHEN** la ligne sélectionnée ne convient pas au filtre que l'on tape
- **THEN** aucune ligne n'est sélectionnée, et le bouton Supprimer est désactivé ; elle l'est à nouveau quand on vide le filtre

### Requirement: Boutons d'un contenu en table
Un contenu en table SHALL avoir ses boutons au-dessus de lui : un bouton d'ajout par classe concrète acceptée, nommé par elle (`+ Ajouter` s'il n'y en a qu'une), « Supprimer » et, pour une référence ordonnée seulement, « Monter » et « Descendre ». Les trois derniers SHALL agir sur la ligne sélectionnée, et être désactivés sans elle. Les boutons d'ajout SHALL être désactivés quand la liste est pleine. Une ligne SHALL NOT avoir de bouton. Dans une source en lecture seule, ou sans objet montré, il n'y a aucun bouton. Après une suppression, la ligne suivante SHALL être sélectionnée, ou la précédente si c'était la dernière.

#### Scenario: Liste ordonnée d'une classe
- **WHEN** l'on montre les langues de l'annuaire en mode design, sans ligne sélectionnée
- **THEN** la table a les boutons « + Ajouter », « Supprimer », « Monter » et « Descendre », et seul le premier est actif

#### Scenario: Liste sans ordre de deux classes
- **WHEN** l'on montre les libellés
- **THEN** la table a un bouton d'ajout par classe de libellé et « Supprimer », sans « Monter » ni « Descendre »

#### Scenario: Première ligne
- **WHEN** l'on sélectionne la première langue
- **THEN** « Supprimer » et « Descendre » sont actifs, et « Monter » est désactivé

#### Scenario: Ligne supprimée
- **WHEN** l'on supprime la ligne sélectionnée, qui n'est pas la dernière
- **THEN** la ligne suivante est sélectionnée, et le document n'a pas changé

#### Scenario: Ligne ajoutée
- **WHEN** dans un test sans écran, on clique sur un bouton d'ajout d'une table sans fiche, puis on tape un texte
- **THEN** la ligne ajoutée est sélectionnée et visible, et le texte est dans sa première cellule

### Requirement: Colonnes de la section table
Un contenu en table SHALL avoir, pour une classe de lignes dont la présentation a une section table avec des colonnes, les colonnes de cette section, sauf celles qu'elle déclare `hidden`, dans leur ordre, avec leur largeur et leur format, puis celles des contenus en colonnes de son formulaire. La section est celle qu'une vue table lirait : dans le jeu de présentations de la vue, celle de la classe ou de sa plus proche super-classe. Une cellule SHALL être le champ que le formulaire de la classe a pour cette propriété, à défaut un champ sans option. Deux classes SHALL partager une colonne pour la même propriété, pour des propriétés de même nom, ou pour la même clé de libellé de leurs champs. Une table avec une ligne par objet (`rowPer`) et la boîte qui crée un objet MUST NOT lire les colonnes de la section : elles gardent les champs du formulaire. L'en-tête d'une colonne partagée ne SHALL montrer une unité que si toutes les classes ont la même. L'alignement, l'icône et la valeur masquée d'une colonne SHALL valoir dans une table en textes, et être sans effet dans une table dont les cellules se modifient.

#### Scenario: Même colonnes que la vue table
- **WHEN** dans une application d'essai, la section table de `Intervention` a les colonnes `date` puis `genre`, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a les colonnes `date` puis `genre`, comme une vue table des interventions

#### Scenario: Propriété sans champ
- **WHEN** la section table a une colonne `cout`, que le formulaire de la classe ne montre pas
- **THEN** la table a cette colonne ; sa cellule se modifie dans une table sans fiche, et se lit seulement dans une table en textes, dont la fiche ne montre pas `cout`

#### Scenario: Section d'une super-classe
- **WHEN** seule la super-classe des classes des lignes a une section table
- **THEN** la table a une fois chacune de ses colonnes, partagée par toutes les lignes

#### Scenario: Colonne partagée par la clé de libellé
- **WHEN** l'on montre la table des libellés de l'annuaire en mode design, où les sections table de `ElementLabel` et de `TextLabel` ont `element` et `key`
- **THEN** elle a une seule colonne « Libellé », pour l'élément ou la clé, puis une colonne par langue

#### Scenario: Format d'une colonne
- **WHEN** la section table montre une date au format `MM/dd/yyyy`, le formulaire de la classe au format `dd/MM/yyyy`, et que l'on tape `03/05/2026` dans la cellule
- **THEN** la date est lue au format de la colonne : le 5 mars

#### Scenario: Largeur changée en mode design
- **WHEN** en mode design, on change la largeur d'une colonne de la section, une table de ce contenu étant montrée, puis applique
- **THEN** la colonne prend sa nouvelle largeur

#### Scenario: Section table modifiée
- **WHEN** en mode design, on ajoute une colonne à la section table de la classe, puis applique
- **THEN** la table du contenu a la colonne de plus

#### Scenario: Unités différentes
- **WHEN** deux classes d'une liste ont chacune un attribut `valeur`, l'un en `mm`, l'autre en `degC`, qui partagent une colonne
- **THEN** son en-tête n'a pas d'unité

#### Scenario: Colonne masquée
- **WHEN** la section table de `Intervention` a les colonnes `date` et `technicien`, celle-ci masquée, et que ses interventions sont montrées en table avec une fiche
- **THEN** la table n'a pas la colonne `technicien`, et la fiche de la ligne montre ce champ

### Requirement: Contenu et fiche
Un champ au widget `ContentWithForm` SHALL montrer son contenu en table ou en arbre, selon `viewer`, et à côté la fiche de l'objet sélectionné : son formulaire. À côté d'une table en textes, il SHALL être complet ; à côté d'une table modifiable sur place ou d'un arbre, il SHALL être sans les propriétés que la table ou l'arbre montre déjà, contenus compris. Quand la liste d'une table accepte plusieurs classes, la fiche SHALL avoir pour titre le libellé de la classe de l'objet. S'il ne reste rien à montrer, un texte SHALL le dire ; sans sélection, un texte SHALL inviter à en faire une. Les valeurs de la fiche se modifient dans la même copie de travail que les cellules, et sont écrites par le même Appliquer. Il en SHALL être de même dans le formulaire d'un objet contenu et dans une autre fiche.

#### Scenario: Ligne sélectionnée
- **WHEN** dans une application d'essai, une table modifiable sur place, avec une fiche, a la colonne `nom`, et que l'on sélectionne sa deuxième ligne
- **THEN** la fiche montre les autres propriétés du deuxième objet, et ses contenus, et non `nom`

#### Scenario: Fiche d'une table en textes
- **WHEN** la même table ne déclare pas `editInTable`
- **THEN** la fiche montre toutes les propriétés du deuxième objet que déclare son formulaire, `nom` compris

#### Scenario: Format de la fiche
- **WHEN** une colonne montre une date en `MM/dd/yyyy`, son champ la montre en `dd/MM/yyyy`, et que l'on tape `03/05/2026` dans la fiche
- **THEN** la valeur est le 3 mai 2026, et la cellule montre `05/03/2026`

#### Scenario: Cellule et fiche modifiées
- **WHEN** l'on change `nom` dans la cellule de cette table modifiable sur place, puis `note` dans la fiche, et applique
- **THEN** la révision a augmenté de un, l'objet a les deux valeurs, et sa ligne est toujours sélectionnée

#### Scenario: Saisie en cours dans la fiche
- **WHEN** l'on vide un texte obligatoire de la fiche, puis que l'on sélectionne une autre ligne
- **THEN** la saisie compte comme au départ du champ : le bandeau signale la valeur obligatoire

#### Scenario: Ligne ajoutée, ligne retirée
- **WHEN** l'on ajoute une ligne, puis que l'on la supprime
- **THEN** la fiche est celle de la ligne ajoutée, puis celle de la ligne voisine

#### Scenario: Rien d'autre à régler
- **WHEN** toutes les propriétés de la classe de la ligne sont des colonnes d'une table modifiable sur place
- **THEN** un texte dit qu'il n'y a pas d'autre réglage

#### Scenario: Fiche dans une fiche
- **WHEN** la fiche d'une ligne montre elle-même une liste avec une table et une fiche, que l'on y sélectionne une ligne, change une valeur de cette fiche, puis applique
- **THEN** le document a la valeur, et les deux lignes sont toujours sélectionnées

#### Scenario: Objet reçu dans une fiche
- **WHEN** le formulaire reçoit un objet que porte la troisième ligne
- **THEN** la troisième ligne est sélectionnée et montrée, et sa fiche montre cet objet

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
- **THEN** la table garde sa hauteur, et cette ligne sa place

#### Scenario: Fiche à droite
- **WHEN** la même table a sa fiche à droite, et que l'on sélectionne une ligne
- **THEN** le premier champ de la fiche est à droite de la table, à la hauteur de son haut, et la table garde sa largeur

### Requirement: Options d'un contenu en table
Un contenu en table SHALL avoir les options de la section `table` qu'une vue table de la même liste lirait, dans le jeu de présentations du formulaire (voir « Options d'une table » de `table-view`), qu'il ait une ligne par objet désigné (`rowPer`) ou non. Les options `movable`, `columnFilter`, `columnChoice` et `keepSettings` et les filtres préparés SHALL y être sans effet, que ses cellules se modifient ou non : ses lignes sont celles d'une copie de travail. La boîte qui crée un objet SHALL avoir les options par défaut.

#### Scenario: Même options que la vue table
- **WHEN** dans une application d'essai, la section table de `Intervention` déclare `filter` et `counter`, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a un filtre et le nombre d'éléments, comme une vue table des interventions

#### Scenario: Options d'une classe abstraite
- **WHEN** la section table de la classe du type de la liste, abstraite, déclare `filter` sans colonne, et que ses sous-classes n'ont pas de section
- **THEN** la table a un filtre, et les colonnes sont les champs de leurs formulaires

#### Scenario: Table à une ligne par objet
- **WHEN** l'on montre le nœud `Présentations` de l'annuaire en mode design
- **THEN** sa table a un filtre et le nombre de classes, et les colonnes de son formulaire

#### Scenario: Colonnes d'un contenu sans choix
- **WHEN** la section table de `Intervention` a la colonne `date` et déclare `columnChoice`, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a la seule colonne `date`

#### Scenario: Compteur d'un contenu sans filtre
- **WHEN** la section table de `Intervention` déclare `counter`, `columnFilter` et un filtre préparé `active`, sans `filter`, et que le formulaire de `Station` montre ses trois interventions en table
- **THEN** cette table annonce `3`
