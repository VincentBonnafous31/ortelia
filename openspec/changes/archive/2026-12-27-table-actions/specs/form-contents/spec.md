## ADDED Requirements

### Requirement: Colonnes choisies d'un contenu en table
Dans le formulaire de l'objet montré, une table de contenu qui déclare `columns` SHALL avoir une colonne par nom cité, dans l'ordre de cette liste. Les propriétés de même nom de classes différentes SHALL partager la colonne, sous le libellé qu'elles ont dans la première de ces classes, dans l'ordre du modèle. Une cellule dont la classe de la ligne n'a pas cette propriété reste vide. Ailleurs, dans le formulaire d'un objet contenu ou d'un nœud, la table est une table ordinaire : `columns` n'y a pas d'effet.

#### Scenario: Ordre des colonnes
- **WHEN** dans une application d'essai, une liste de deux classes, aux propriétés `nom`, `note` et `rang`, déclare les colonnes `rang` puis `nom`
- **THEN** la table a ces deux colonnes, dans cet ordre

#### Scenario: Colonne partagée par le nom
- **WHEN** les deux classes déclarent chacune leur propre propriété `rang`
- **THEN** la table a une seule colonne `Rang`, où chaque ligne montre la propriété de sa classe

### Requirement: Autres propriétés sous la table
Sous une table aux colonnes choisies SHALL se montrer le formulaire de l'objet de la ligne sélectionnée, sans les propriétés des colonnes, contenus compris. Quand la liste accepte plusieurs classes, il SHALL avoir pour titre le libellé de la classe de l'objet. S'il ne reste rien à montrer, un texte SHALL dire qu'il n'y a pas d'autre réglage. Ses valeurs se modifient dans la même copie de travail que les cellules, et sont écrites par le même Appliquer.

#### Scenario: Ligne sélectionnée
- **WHEN** l'on sélectionne une ligne de la table précédente
- **THEN** sous la table, le formulaire a pour titre la classe de l'objet, montre `note`, et ni `nom` ni `rang`

#### Scenario: Cellule et formulaire modifiés
- **WHEN** l'on change `rang` dans la cellule, puis `note` sous la table, et applique
- **THEN** la révision a augmenté de un, l'objet a les deux valeurs, et sa ligne est toujours sélectionnée

#### Scenario: Rien d'autre à régler
- **WHEN** toutes les propriétés de la classe de la ligne sont des colonnes
- **THEN** le titre est montré, avec un texte qui dit qu'il n'y a pas d'autre réglage

#### Scenario: Ligne retirée
- **WHEN** l'on supprime la ligne sélectionnée
- **THEN** la ligne voisine est sélectionnée, et le formulaire est celui de son objet

### Requirement: Problèmes hors des colonnes
Un problème d'une propriété qui n'est pas une colonne, ou d'un objet contenu dans celui d'une ligne, SHALL être signalé sur cette ligne, sélectionnée ou non, compter dans le bandeau, et encadrer son champ dans le formulaire sous la table.

#### Scenario: Ligne non sélectionnée
- **WHEN** la `note` obligatoire de la deuxième ligne est absente, et que la première est sélectionnée
- **THEN** la deuxième ligne est encadrée, et le bandeau compte une erreur

#### Scenario: Objet reçu
- **WHEN** le formulaire reçoit l'objet de la deuxième ligne
- **THEN** cette ligne est sélectionnée et montrée, et son formulaire est sous la table

## MODIFIED Requirements

### Requirement: Contenu en table
Un champ de contenu au widget `ContentTable` SHALL montrer son contenu en table : une ligne d'en-têtes, puis une ligne par objet, dans l'ordre du document. Les colonnes SHALL être les champs des formulaires des classes concrètes acceptées, dans l'ordre du modèle puis des champs, chacune sous le libellé de son champ, sauf si le widget choisit ses colonnes (voir « Colonnes choisies d'un contenu en table »). Deux champs de classes différentes qui montrent la même propriété, ou qui déclarent la même clé de libellé, SHALL partager une colonne. Un champ de contenu n'a de colonnes que par le widget `ContentColumns` ; un autre se montre dans le détail de la ligne sélectionnée. Une cellule dont la classe de la ligne n'a pas le champ SHALL rester vide. Une ligne n'a ni liste des classes ni libellé de champ. Une liste vide montre ses en-têtes et ses boutons d'ajout.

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

### Requirement: Détail de la ligne sélectionnée
Quand le formulaire de la classe d'une ligne d'un contenu en table a des champs de contenu qui ne sont pas des colonnes, la table SHALL avoir un détail sous elle : pour la ligne sélectionnée, chacun de ces champs, sous son libellé, son contenu en lignes (voir « Champ d'un contenu »), selon sa condition `visible`. Ces lignes SHALL se modifier comme celles d'un contenu, dans la même copie de travail que la table, et être écrites par le même Appliquer. Sans ligne sélectionnée, le détail SHALL être un texte qui invite à en sélectionner une et nomme ces champs. Une table dont aucune ligne ne peut avoir de tels champs n'a pas de détail. Une table à une ligne par objet désigné, ou aux colonnes choisies, SHALL montrer à la place le formulaire de l'objet de la ligne sélectionnée.

#### Scenario: Ligne sélectionnée
- **WHEN** dans une application d'essai, une table de contenu montre des objets dont la classe a une référence de contenance montrée en lignes, et que l'on sélectionne la deuxième ligne
- **THEN** le détail a le libellé de cette référence et les lignes du contenu du deuxième objet, avec leurs boutons

#### Scenario: Autre ligne
- **WHEN** l'on sélectionne ensuite la première ligne
- **THEN** le détail montre le contenu du premier objet, et la copie de travail n'a pas changé

#### Scenario: Aucune ligne sélectionnée
- **WHEN** l'on sélectionne l'objet qui porte cette table, sans sélectionner de ligne
- **THEN** le détail n'a aucune ligne, et son texte nomme la référence

#### Scenario: Contenu du détail modifié
- **WHEN** l'on ajoute un objet dans le détail de la deuxième ligne, puis change une cellule de la première, et applique
- **THEN** la révision a augmenté de un, et le document a les deux changements

#### Scenario: Saisie en cours dans le détail
- **WHEN** l'on vide un texte obligatoire du détail, puis que l'on sélectionne une autre ligne sans avoir quitté le champ autrement
- **THEN** la saisie compte comme au départ du champ : le bandeau signale la valeur obligatoire

#### Scenario: Ligne ajoutée
- **WHEN** l'on ajoute une ligne à la table
- **THEN** elle est sélectionnée, et le détail montre son contenu, vide

#### Scenario: Table sans contenu
- **WHEN** l'on montre les libellés de l'annuaire en mode design
- **THEN** la table n'a pas de détail
