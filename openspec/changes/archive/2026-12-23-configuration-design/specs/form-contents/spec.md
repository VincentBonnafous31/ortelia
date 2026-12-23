## ADDED Requirements

### Requirement: Contenu en table
Un champ de contenu au widget `ContentTable` SHALL montrer son contenu en table : une ligne d'en-têtes, puis une ligne par objet, dans l'ordre du document. Les colonnes SHALL être les champs du formulaire de la classe de ces objets, dans leur ordre, chacune sous le libellé de son champ. Une ligne n'a ni liste des classes ni libellé de champ. Une liste vide montre ses en-têtes et son bouton d'ajout.

#### Scenario: Colonnes d'une table
- **WHEN** dans une application d'essai, le formulaire de `Annuaire` a le champ `personnes` au widget `ContentTable`, et que l'annuaire est sélectionné
- **THEN** le champ donne une colonne par champ du formulaire de `Personne`, et dix lignes, la première de valeur `Dupont` sous `Nom`

#### Scenario: Liste vide
- **WHEN** l'objet montré n'a aucun objet dans la liste
- **THEN** le champ donne les mêmes colonnes, aucune ligne et le bouton d'ajout actif

### Requirement: Modifier un contenu en table
Un contenu en table SHALL se modifier comme un contenu en lignes : saisie dans une cellule, ajout à la fin, retrait et déplacement d'une ligne dans la copie de travail, écrits par Appliquer. Les boutons d'une ligne SHALL suivre ses cellules. Un champ masqué par sa condition `visible` pour un objet SHALL laisser sa cellule vide sur cette ligne, sans décaler les autres.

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
L'interface SHALL dessiner les en-têtes et les cellules d'une même colonne à la même position et à la même largeur, celle de la plus large. Une table plus large que la vue SHALL défiler avec le formulaire, sans passer à la ligne. L'interface SHALL NOT calculer les colonnes, les cellules masquées ni l'état des boutons.

#### Scenario: Cellules alignées
- **WHEN** dans un test sans écran, un contenu en table a deux lignes aux valeurs de longueurs différentes
- **THEN** les cellules d'une colonne ont le même bord gauche, sous leur en-tête, et les cellules d'une ligne la même hauteur

#### Scenario: Saisie dans une cellule
- **WHEN** dans un test sans écran, on tape dans une cellule de la seconde ligne
- **THEN** l'interface émet l'intention de saisie de cet objet et de cette propriété, et la cellule garde le focus

### Requirement: Contenu en table dans une ligne
Un champ au widget `ContentTable` SHALL se montrer en table dans le formulaire de l'objet montré seulement. Dans la ligne d'un autre contenu, le même champ SHALL se montrer en lignes, comme sans widget.

#### Scenario: Objet montré en ligne
- **WHEN** la classe d'un objet montré dans une ligne de contenu a un formulaire dont un champ a le widget `ContentTable`
- **THEN** ce contenu se montre en lignes, en retrait sous la ligne de l'objet
