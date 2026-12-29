## MODIFIED Requirements

### Requirement: Contenu en table
Un champ de contenu au widget `ContentTable` SHALL montrer son contenu en table : une ligne d'en-têtes, puis une ligne par objet, dans l'ordre du document. Les colonnes de chaque classe concrète acceptée, dans l'ordre du modèle, SHALL être celles de la section table de sa présentation (voir « Colonnes de la section table »), à défaut les champs de son formulaire, chacune sous le libellé de son champ. Deux champs de classes différentes qui montrent la même propriété, ou qui déclarent la même clé de libellé, SHALL partager une colonne. Un champ de contenu n'a de colonnes que par le widget `ContentColumns` ; un autre n'est pas montré par la table. Une table MUST NOT avoir de fiche ni de détail sous elle, sauf dans un widget `ContentWithForm`. Une cellule dont la classe de la ligne n'a pas le champ SHALL rester vide. Une ligne n'a ni liste des classes ni libellé de champ. Une liste vide montre ses en-têtes et ses boutons d'ajout.

#### Scenario: Colonnes d'une table
- **WHEN** dans une application d'essai, le formulaire de `Annuaire` a le champ `personnes` au widget `ContentTable`, et que l'annuaire est sélectionné
- **THEN** le champ donne une colonne par champ du formulaire de `Personne`, et dix lignes, la première de valeur `Dupont` sous `Nom`

#### Scenario: Liste vide
- **WHEN** l'objet montré n'a aucun objet dans la liste
- **THEN** le champ donne les mêmes colonnes, aucune ligne, et le bouton d'ajout est actif

#### Scenario: Colonne partagée
- **WHEN** deux classes d'une même liste ont chacune dans leur formulaire un champ de même clé de libellé, sur deux attributs différents
- **THEN** la table a une seule colonne pour ces deux champs, où chaque ligne montre l'attribut de sa classe

#### Scenario: Champ d'une seule classe
- **WHEN** seule la première de ces classes a un second champ
- **THEN** la cellule de ce champ est vide sur les lignes de l'autre classe

#### Scenario: Table seule
- **WHEN** un champ a pour widget `ContentTable`, et que l'on sélectionne une ligne
- **THEN** la ligne est surlignée, et rien ne se montre sous la table

### Requirement: Contenu en table dans une ligne
Un champ au widget `ContentTable` SHALL se montrer en table dans le formulaire de l'objet montré, dans celui d'un contenu au widget `ContentForm`, et dans la fiche d'une ligne ou d'un nœud. Dans la ligne d'un contenu montré en lignes, le même champ SHALL se montrer en lignes, comme sans widget.

#### Scenario: Objet montré en ligne
- **WHEN** la classe d'un objet montré dans une ligne de contenu a un formulaire dont un champ a le widget `ContentTable`
- **THEN** ce contenu se montre en lignes, en retrait sous la ligne de l'objet

### Requirement: Tri d'un contenu en table
Un clic sur l'en-tête d'une colonne SHALL trier un contenu en table par cette colonne : ordre croissant, puis décroissant, puis celui du document, selon la règle de comparaison d'une table (voir `table-view`), les cellules vides en dernier dans les deux sens. Seule une référence sans ordre (`"ordered": false`) SHALL se trier. Une telle table SHALL d'abord être triée par le premier critère de tri de la section table de la classe de ses lignes, si elle en a un. Le tri SHALL NOT changer la copie de travail ni l'ordre enregistré. Une ligne modifiée SHALL garder sa place jusqu'au clic suivant.

#### Scenario: Tri croissant puis décroissant
- **WHEN** l'on clique deux fois sur l'en-tête « fr » des libellés
- **THEN** les lignes sont dans l'ordre croissant des textes français, puis dans l'ordre décroissant, celles sans texte français en dernier les deux fois

#### Scenario: Ordre du document retrouvé
- **WHEN** l'on clique une troisième fois sur cet en-tête
- **THEN** les lignes sont dans l'ordre du document

#### Scenario: Ligne modifiée dans une table triée
- **WHEN** la table est triée par « fr », et que l'on remplace `Nom` par `Zone`
- **THEN** la ligne garde sa place

#### Scenario: Liste ordonnée
- **WHEN** l'on clique sur l'en-tête de la table des langues
- **THEN** l'ordre des lignes n'a pas changé, et l'en-tête n'a pas d'indicateur de tri

#### Scenario: Fichier après un tri
- **WHEN** l'on trie les libellés, modifie un texte, applique et enregistre
- **THEN** les libellés de `app.json` sont dans leur ordre d'origine

#### Scenario: Tri initial
- **WHEN** dans une application d'essai, la section table de la classe des lignes d'une liste sans ordre trie par `date`, en ordre décroissant
- **THEN** la table du contenu montre d'abord la date la plus récente, l'en-tête a l'indicateur de tri, et un clic sur cet en-tête rend l'ordre du document

### Requirement: Tables d'un formulaire contenu
Une table montrée dans le formulaire d'un contenu SHALL avoir son filtre, son tri, sa ligne sélectionnée et sa fiche à elle, comme dans le formulaire de l'objet montré. Ils SHALL être gardés quand le contenu est modifié et quand il est appliqué, et perdus quand un autre objet est montré.

#### Scenario: Ligne sélectionnée gardée par Appliquer
- **WHEN** l'on sélectionne la deuxième colonne d'une table de présentation, change sa largeur, puis applique
- **THEN** la deuxième colonne est encore sélectionnée, et sa fiche montrée

#### Scenario: Deux tables de même référence
- **WHEN** dans une application d'essai, deux champs `ContentForm` montrent deux objets de même classe, dont le formulaire a une table, et que l'on filtre celle du premier
- **THEN** la table du second montre toutes ses lignes

### Requirement: Formulaire d'un contenu dans une ligne
Dans la ligne d'un contenu montré en lignes, un champ au widget `ContentForm` SHALL se montrer en lignes, comme sans widget.

#### Scenario: Objet montré en ligne
- **WHEN** la classe d'un objet montré dans une ligne de contenu a un formulaire dont un champ a le widget `ContentForm`
- **THEN** ce contenu se montre en lignes, en retrait sous la ligne de l'objet

### Requirement: Formulaire de la ligne sélectionnée
Dans un widget `ContentWithForm`, la fiche d'une telle table SHALL être le formulaire complet de l'objet de la ligne sélectionnée, sans la référence de `rowPer`, ou une invitation à sélectionner une ligne. L'onglet courant de ce formulaire SHALL être gardé d'une ligne à l'autre, et la ligne sélectionnée SHALL le rester après Appliquer. Un objet reçu que ce formulaire montre SHALL sélectionner sa ligne et montrer son onglet. La place que le formulaire laisse libre SHALL aller à un contenu montré sous la table avant d'aller à la table.

#### Scenario: Sans sélection
- **WHEN** aucune ligne n'est sélectionnée
- **THEN** une invitation vient sous la table

#### Scenario: Boîte ouverte depuis une ligne
- **WHEN** aucune modification n'est en cours, et que l'on choisit, depuis le formulaire de la ligne sélectionnée, une icône que la boîte déclare dans le document
- **THEN** le champ de cette ligne montre l'icône choisie

#### Scenario: Ligne gardée après Appliquer
- **WHEN** l'on modifie une valeur dans le formulaire de la ligne sélectionnée, puis que l'on applique
- **THEN** la même ligne est sélectionnée, et son formulaire montre la nouvelle valeur

### Requirement: Problèmes hors des colonnes
Un problème d'une propriété qui n'est pas une colonne, ou d'un objet contenu dans celui d'une ligne, SHALL être signalé sur cette ligne, sélectionnée ou non, compter dans le bandeau, et encadrer son champ dans la fiche, s'il y en a une.

#### Scenario: Ligne non sélectionnée
- **WHEN** la `note` obligatoire de la deuxième ligne est absente, et que la première est sélectionnée
- **THEN** la deuxième ligne est encadrée, et le bandeau compte une erreur

#### Scenario: Objet reçu
- **WHEN** le formulaire reçoit l'objet de la deuxième ligne
- **THEN** cette ligne est sélectionnée et montrée, et sa fiche est montrée

## REMOVED Requirements

### Requirement: Détail de la ligne sélectionnée
**Reason**: un contenu en table n'a plus rien sous lui.
**Migration**: le widget `ContentWithForm` montre la fiche de la ligne sélectionnée, contenus compris.

### Requirement: Problèmes et objets du détail
**Reason**: le détail n'existe plus.
**Migration**: voir « Problèmes hors des colonnes » et « Contenu et fiche ».

### Requirement: Affichage du détail
**Reason**: le détail n'existe plus.
**Migration**: voir « Place de la fiche ».

### Requirement: Colonnes choisies d'un contenu en table
**Reason**: les colonnes viennent de la section table de la présentation.
**Migration**: voir « Colonnes de la section table ».

### Requirement: Autres propriétés sous la table
**Reason**: ce formulaire est celui du widget `ContentWithForm`.
**Migration**: voir « Contenu et fiche ».

## ADDED Requirements

### Requirement: Colonnes de la section table
Un contenu en table SHALL avoir, pour une classe de lignes dont la présentation a une section table, les colonnes de cette section, dans leur ordre, avec leur largeur et leur format, puis celles des contenus en colonnes de son formulaire. La section est celle qu'une vue table lirait : dans le jeu de présentations de la vue, celle de la classe ou de sa plus proche super-classe. Une cellule SHALL être le champ que le formulaire de la classe a pour cette propriété, à défaut un champ sans option. Deux classes SHALL partager une colonne pour la même propriété, pour des propriétés de même nom, ou pour la même clé de libellé de leurs champs. Une table avec une ligne par objet (`rowPer`) et la boîte qui crée un objet MUST NOT lire la section : elles gardent les champs du formulaire. L'alignement, l'icône et la valeur masquée d'une colonne sont ceux d'une vue table : ils sont sans effet ici, où une cellule se modifie.

#### Scenario: Même colonnes que la vue table
- **WHEN** dans une application d'essai, la section table de `Intervention` a les colonnes `date` puis `genre`, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a les colonnes `date` puis `genre`, comme une vue table des interventions

#### Scenario: Propriété sans champ
- **WHEN** la section table a une colonne `cout`, que le formulaire de la classe ne montre pas
- **THEN** la table a cette colonne, et sa cellule se modifie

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

### Requirement: Contenu et fiche
Un champ au widget `ContentWithForm` SHALL montrer son contenu en table ou en arbre, selon `viewer`, et à côté la fiche de l'objet sélectionné : son formulaire, sans les propriétés que la table ou l'arbre montre déjà, contenus compris. Quand la liste d'une table accepte plusieurs classes, la fiche SHALL avoir pour titre le libellé de la classe de l'objet. S'il ne reste rien à montrer, un texte SHALL le dire ; sans sélection, un texte SHALL inviter à en faire une. Les valeurs de la fiche se modifient dans la même copie de travail que les cellules, et sont écrites par le même Appliquer. Il en SHALL être de même dans le formulaire d'un objet contenu et dans une autre fiche.

#### Scenario: Ligne sélectionnée
- **WHEN** dans une application d'essai, une table avec fiche a la colonne `nom`, et que l'on sélectionne sa deuxième ligne
- **THEN** la fiche montre les autres propriétés du deuxième objet, et ses contenus, et non `nom`

#### Scenario: Cellule et fiche modifiées
- **WHEN** l'on change `nom` dans la cellule, puis `note` dans la fiche, et applique
- **THEN** la révision a augmenté de un, l'objet a les deux valeurs, et sa ligne est toujours sélectionnée

#### Scenario: Saisie en cours dans la fiche
- **WHEN** l'on vide un texte obligatoire de la fiche, puis que l'on sélectionne une autre ligne
- **THEN** la saisie compte comme au départ du champ : le bandeau signale la valeur obligatoire

#### Scenario: Ligne ajoutée, ligne retirée
- **WHEN** l'on ajoute une ligne, puis que l'on la supprime
- **THEN** la fiche est celle de la ligne ajoutée, puis celle de la ligne voisine

#### Scenario: Rien d'autre à régler
- **WHEN** toutes les propriétés de la classe de la ligne sont des colonnes
- **THEN** un texte dit qu'il n'y a pas d'autre réglage

#### Scenario: Fiche dans une fiche
- **WHEN** la fiche d'une ligne montre elle-même une liste avec une table et une fiche, que l'on y sélectionne une ligne, change une valeur de cette fiche, puis applique
- **THEN** le document a la valeur, et les deux lignes sont toujours sélectionnées

#### Scenario: Objet reçu dans une fiche
- **WHEN** le formulaire reçoit un objet que porte la troisième ligne
- **THEN** la troisième ligne est sélectionnée et montrée, et sa fiche montre cet objet

### Requirement: Place de la fiche
L'interface SHALL dessiner la fiche sous la table ou l'arbre, ou à sa droite si `side` vaut `right`. Dessous, la table ou l'arbre SHALL prendre au plus la moitié de la partie visible du formulaire, ou davantage si le reste du formulaire laisse de la place libre, ses lignes défilant alors seules ; quand elle rétrécit, la ligne sélectionnée SHALL rester visible. À droite, chacun SHALL avoir la moitié de la largeur, et la table ou l'arbre toute la hauteur visible s'il en a besoin.

#### Scenario: Longue table au-dessus d'une fiche
- **WHEN** dans un test sans écran, une table de cent lignes a une fiche dessous, et que l'on sélectionne sa première ligne
- **THEN** le premier champ de la fiche est dans la partie visible du formulaire, sans le faire défiler

#### Scenario: Place laissée libre
- **WHEN** une table de cent lignes a une fiche courte dessous, et que l'on clique dans la dernière ligne entièrement visible
- **THEN** la table remplissait la vue avant le clic ; elle laisse la place à la fiche au relâchement du bouton de la souris, et la ligne, où la saisie commence, reste visible

#### Scenario: Fiche à droite
- **WHEN** la même table a sa fiche à droite, et que l'on sélectionne une ligne
- **THEN** le premier champ de la fiche est à droite de la table, à la hauteur de son haut, et la table garde sa hauteur
