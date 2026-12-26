## ADDED Requirements

### Requirement: Icône d'une ligne d'un contenu en table
Un contenu en table dont le widget déclare `objectIcon` SHALL montrer, avant la première cellule de chaque ligne, l'icône de l'objet de la ligne, celle de sa présentation dans le jeu du formulaire (voir `icons`). Elle SHALL être calculée avec les valeurs de la copie de travail ; un fichier d'image désigné par l'objet part du dossier de la source qui tient la liste. Une icône qui dépend d'un objet désigné par une référence non contenante reste celle du document jusqu'à Appliquer. Un chemin en cours de frappe n'est lu sur le disque qu'au départ du champ. Un objet sans icône laisse la place vide. Sans `objectIcon`, une ligne n'a ni icône ni place pour elle.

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
- **WHEN** l'on montre la table des langues, dont le widget ne déclare pas `objectIcon`
- **THEN** ses lignes n'ont pas d'icône, bien que la classe des langues en ait une

### Requirement: Dessin de l'icône d'une ligne
L'interface SHALL dessiner ces icônes dans une première colonne de largeur fixe, sans en-tête, à la taille de celles de l'arbre. Cette colonne SHALL NOT se trier ni s'élargir, et Tab SHALL NOT s'y arrêter. Un clic dans cette colonne SHALL sélectionner la ligne.

#### Scenario: Colonnes alignées
- **WHEN** dans un test sans écran, une table à icônes a une ligne avec icône et une ligne sans icône
- **THEN** l'icône est à gauche de la première cellule, et les cellules des deux lignes ont les mêmes bords, sous leurs en-têtes

#### Scenario: Clic sur une icône
- **WHEN** dans un test sans écran, on clique sur l'icône de la seconde ligne
- **THEN** la seconde ligne est sélectionnée
