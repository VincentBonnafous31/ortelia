## MODIFIED Requirements

### Requirement: Tri d'un contenu en table
Un clic sur l'en-tête d'une colonne SHALL trier un contenu en table par cette colonne : ordre croissant, puis décroissant, puis celui du document, selon la règle de comparaison d'une table (voir `table-view`), les cellules vides en dernier dans les deux sens. Seule une référence sans ordre (`"ordered": false`) SHALL se trier, si les options de la table ne déclarent pas `sortable` à `false`. La table d'une référence sans ordre SHALL d'abord avoir le tri initial d'une vue table de la même liste (voir « Tri initial » de `table-view`), tous critères compris, sauf sur une colonne masquée ; un clic sur un en-tête le remplace. L'en-tête d'une colonne SHALL alors montrer le rang de son critère s'il y en a plusieurs. Le tri SHALL NOT changer la copie de travail ni l'ordre enregistré. Une ligne modifiée SHALL garder sa place jusqu'au clic suivant.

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

#### Scenario: Tri initial à deux critères
- **WHEN** cette section trie par `date` décroissante, puis par `technicien`
- **THEN** deux interventions de même date sont dans l'ordre de leur technicien, et les en-têtes montrent les rangs 1 et 2 ; un clic sur `technicien` trie par cette seule colonne

#### Scenario: Tri de la classe de la liste
- **WHEN** la section table d'une classe abstraite, celle du type de la liste, trie par `date`, et que celle de sa première sous-classe trie par `technicien`
- **THEN** la table est d'abord triée par `date`

#### Scenario: Tri d'une classe parmi des colonnes de même nom
- **WHEN** deux classes de la liste ont chacune un attribut `rang`, que ces attributs ont chacun leur colonne parce que la première classe n'a pas de section table, et que celle de la seconde trie par `rang`
- **THEN** la table est d'abord triée par la colonne de la seconde classe

#### Scenario: Contenu qui ne se trie pas
- **WHEN** la section table des lignes d'une liste sans ordre trie par `date` et déclare `"sortable": false`
- **THEN** la table est triée par `date`, et un clic sur un en-tête ne change rien

### Requirement: Affichage d'un contenu en table
L'interface SHALL dessiner un contenu en table comme la table de la fenêtre : des en-têtes fixes, des colonnes séparées, que l'on élargit à la souris si les options de la table ne déclarent pas `resizable` à `false`, une ligne sur deux teintée. Il SHALL occuper toute la largeur du formulaire, son libellé au-dessus de lui sur la ligne de ses boutons. Ses colonnes SHALL se partager cette largeur : elles se rapprochent de leur largeur minimale avant que la table ne défile sur le côté. Une table plus haute que ce qui reste du formulaire visible sous son bord haut SHALL se limiter à cette place, et ses lignes défiler seules sous leurs en-têtes ; seules les lignes visibles SHALL être dessinées. Une cellule SHALL montrer sa valeur sans cadre tant qu'elle n'a pas le focus ; un clic SHALL y ouvrir la saisie, et Tab passer à la cellule suivante que l'on peut saisir, à la ligne suivante au bout de la ligne. L'interface SHALL NOT calculer les colonnes, les cellules masquées, l'ordre des lignes ni l'état des boutons.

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
- **WHEN** dans un test sans écran, la dernière cellule de la première ligne a le focus, et que l'on appuie sur Tab
- **THEN** la première cellule de la seconde ligne a le focus, et la seconde ligne est sélectionnée

#### Scenario: Saisie dans une cellule
- **WHEN** dans un test sans écran, on tape dans une cellule de la seconde ligne
- **THEN** l'interface émet l'intention de saisie de cet objet et de cette propriété, et la cellule garde le focus

#### Scenario: Largeurs fixes
- **WHEN** dans un test sans écran, la section table des lignes déclare `"resizable": false`, et que l'on glisse le bord d'un en-tête
- **THEN** la colonne garde sa largeur

### Requirement: Colonnes de la section table
Un contenu en table SHALL avoir, pour une classe de lignes dont la présentation a une section table avec des colonnes, les colonnes de cette section, sauf celles qu'elle déclare `hidden`, dans leur ordre, avec leur largeur et leur format, puis celles des contenus en colonnes de son formulaire. La section est celle qu'une vue table lirait : dans le jeu de présentations de la vue, celle de la classe ou de sa plus proche super-classe. Une cellule SHALL être le champ que le formulaire de la classe a pour cette propriété, à défaut un champ sans option. Deux classes SHALL partager une colonne pour la même propriété, pour des propriétés de même nom, ou pour la même clé de libellé de leurs champs. Une table avec une ligne par objet (`rowPer`) et la boîte qui crée un objet MUST NOT lire les colonnes de la section : elles gardent les champs du formulaire. L'en-tête d'une colonne partagée ne SHALL montrer une unité que si toutes les classes ont la même. L'alignement, l'icône et la valeur masquée d'une colonne sont ceux d'une vue table : ils sont sans effet ici, où une cellule se modifie.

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

#### Scenario: Unités différentes
- **WHEN** deux classes d'une liste ont chacune un attribut `valeur`, l'un en `mm`, l'autre en `degC`, qui partagent une colonne
- **THEN** son en-tête n'a pas d'unité

#### Scenario: Colonne masquée
- **WHEN** la section table de `Intervention` a les colonnes `date` et `technicien`, celle-ci masquée, et que ses interventions sont montrées en table avec une fiche
- **THEN** la table n'a pas la colonne `technicien`, et la fiche de la ligne montre ce champ

### Requirement: Options d'un contenu en table
Un contenu en table SHALL avoir les options de la section `table` qu'une vue table de la même liste lirait, dans le jeu de présentations du formulaire (voir « Options d'une table » de `table-view`), qu'il ait une ligne par objet désigné (`rowPer`) ou non. Les options `movable`, `columnChoice` et `keepSettings` SHALL y être sans effet : ses colonnes sont des champs de saisie, que l'utilisateur ne déplace ni ne choisit. La boîte qui crée un objet SHALL avoir les options par défaut.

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
