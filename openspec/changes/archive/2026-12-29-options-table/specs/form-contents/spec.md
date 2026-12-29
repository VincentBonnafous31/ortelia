## ADDED Requirements

### Requirement: Options d'un contenu en table
Un contenu en table SHALL avoir les options de la section `table` qu'une vue table de la même liste lirait, dans le jeu de présentations du formulaire (voir « Options d'une table » de `table-view`), qu'il ait une ligne par objet désigné (`rowPer`) ou non. La boîte qui crée un objet SHALL avoir les options par défaut.

#### Scenario: Même options que la vue table
- **WHEN** dans une application d'essai, la section table de `Intervention` déclare `filter` et `counter`, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a un filtre et le nombre d'éléments, comme une vue table des interventions

#### Scenario: Options d'une classe abstraite
- **WHEN** la section table de la classe du type de la liste, abstraite, déclare `filter` sans colonne, et que ses sous-classes n'ont pas de section
- **THEN** la table a un filtre, et les colonnes sont les champs de leurs formulaires

#### Scenario: Table à une ligne par objet
- **WHEN** l'on montre le nœud `Présentations` de l'annuaire en mode design
- **THEN** sa table a un filtre et le nombre de classes, et les colonnes de son formulaire

### Requirement: En-tête masqué d'un contenu en table
Un contenu en table dont les options déclarent `header` à `false` SHALL NOT montrer d'en-têtes. Ses cellules SHALL garder pour un lecteur d'écran le nom de leur colonne.

#### Scenario: Contenu sans en-tête
- **WHEN** dans un test sans écran, la section table des lignes déclare `"header": false`
- **THEN** la première ligne est en haut de la table, et une cellule se trouve par le nom de sa colonne

## MODIFIED Requirements

### Requirement: Filtre d'un contenu en table
Un contenu en table dont les options déclarent `filter` SHALL avoir un filtre de texte, de la même règle que celui d'une table (voir `table-view`), appliqué aux textes de ses cellules. Le filtre SHALL NOT changer la copie de travail. Une ligne modifiée SHALL rester montrée jusqu'au changement suivant du filtre. Ajouter une ligne SHALL effacer le filtre et montrer la ligne ajoutée. Tant qu'un filtre est saisi, les boutons qui déplacent une ligne SHALL être désactivés. Si les options déclarent `counter`, le nombre de lignes montrées et leur nombre total SHALL être donnés à côté du filtre ; sans filtre, leur seul nombre total.

#### Scenario: Deux mots
- **WHEN** l'on tape `personne pre` dans le filtre des libellés de l'annuaire
- **THEN** seule la ligne de `Personne.prenom` est montrée, et le compteur vaut `1 / 21`

#### Scenario: Ligne modifiée
- **WHEN** le filtre `last` montre la ligne de `Personne.nom`, et que l'on remplace `Last name` par `Surname`
- **THEN** la ligne reste montrée ; après un changement du filtre, elle ne l'est que si elle lui convient

#### Scenario: Ligne ajoutée
- **WHEN** un filtre est saisi, et que l'on ajoute une ligne
- **THEN** le filtre est vide, toutes les lignes sont montrées, et la ligne ajoutée est celle à montrer

#### Scenario: Autre objet montré
- **WHEN** un filtre est saisi, puis que le formulaire montre un autre objet et revient au premier
- **THEN** le filtre est vide

### Requirement: Tri d'un contenu en table
Un clic sur l'en-tête d'une colonne SHALL trier un contenu en table par cette colonne : ordre croissant, puis décroissant, puis celui du document, selon la règle de comparaison d'une table (voir `table-view`), les cellules vides en dernier dans les deux sens. Seule une référence sans ordre (`"ordered": false`) SHALL se trier. Une telle table SHALL d'abord avoir le tri initial d'une vue table de la même liste (voir « Tri initial » de `table-view`), tous critères compris ; un clic sur un en-tête le remplace. L'en-tête d'une colonne SHALL alors montrer le rang de son critère s'il y en a plusieurs. Le tri SHALL NOT changer la copie de travail ni l'ordre enregistré. Une ligne modifiée SHALL garder sa place jusqu'au clic suivant.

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

### Requirement: Icône d'une ligne d'un contenu en table
Un contenu en table dont les options déclarent `objectIcon` SHALL montrer, avant la première cellule de chaque ligne, l'icône de l'objet de la ligne, celle de sa présentation dans le jeu du formulaire (voir `icons`). Elle SHALL être calculée avec les valeurs de la copie de travail ; un fichier d'image désigné par l'objet part du dossier de la source qui tient la liste. Une icône qui dépend d'un objet désigné par une référence non contenante reste celle du document jusqu'à Appliquer. Un chemin en cours de frappe n'est lu sur le disque qu'au départ du champ. Un objet sans icône laisse la place vide. Sans `objectIcon`, une ligne n'a ni icône ni place pour elle.

#### Scenario: Image d'une ligne
- **WHEN** l'on montre la table des icônes de l'annuaire en mode design
- **THEN** la ligne `personne` a l'image de `icons/personne.svg`

#### Scenario: Fichier changé avant Appliquer
- **WHEN** l'on choisit `icons/annuaire.svg` pour le fichier de la ligne `personne`, sans appliquer
- **THEN** la ligne montre l'image de `icons/annuaire.svg`, et la fenêtre principale n'a pas changé

#### Scenario: Chemin en cours de frappe
- **WHEN** l'on tape dans la cellule `Fichier` de la ligne `personne` le chemin d'une image du dossier qu'Ortelia n'a pas encore lue
- **THEN** la ligne montre l'icône par défaut de sa classe pendant la frappe, et l'image du fichier dès que l'on quitte la cellule

#### Scenario: Icône qui suit une référence
- **WHEN** une règle d'icône compare un attribut de l'objet que la ligne désigne, et que l'on modifie une autre ligne sans appliquer
- **THEN** l'icône de la ligne ne change pas

#### Scenario: Ligne ajoutée
- **WHEN** l'on ajoute une ligne à cette table
- **THEN** elle montre l'icône par défaut de sa classe

#### Scenario: Table sans icône
- **WHEN** l'on montre la table des langues, dont la section table ne déclare pas `objectIcon`
- **THEN** ses lignes n'ont pas d'icône, bien que la classe des langues en ait une

### Requirement: Colonnes de la section table
Un contenu en table SHALL avoir, pour une classe de lignes dont la présentation a une section table avec des colonnes, les colonnes de cette section, dans leur ordre, avec leur largeur et leur format, puis celles des contenus en colonnes de son formulaire. La section est celle qu'une vue table lirait : dans le jeu de présentations de la vue, celle de la classe ou de sa plus proche super-classe. Une cellule SHALL être le champ que le formulaire de la classe a pour cette propriété, à défaut un champ sans option. Deux classes SHALL partager une colonne pour la même propriété, pour des propriétés de même nom, ou pour la même clé de libellé de leurs champs. Une table avec une ligne par objet (`rowPer`) et la boîte qui crée un objet MUST NOT lire les colonnes de la section : elles gardent les champs du formulaire. L'en-tête d'une colonne partagée ne SHALL montrer une unité que si toutes les classes ont la même. L'alignement, l'icône et la valeur masquée d'une colonne sont ceux d'une vue table : ils sont sans effet ici, où une cellule se modifie.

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
