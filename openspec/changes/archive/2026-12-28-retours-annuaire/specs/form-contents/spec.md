## MODIFIED Requirements

### Requirement: Colonnes choisies d'un contenu en table
Dans le formulaire de l'objet montré, une table de contenu qui déclare `columns` SHALL avoir une colonne par nom cité, dans l'ordre de cette liste, et pour un contenu en colonnes toutes ses colonnes, à la place de son nom. Les propriétés citées de classes différentes qui ont le même nom, ou la même clé de libellé, SHALL partager la colonne, sous le libellé qu'elles ont dans la première de ces classes, dans l'ordre du modèle. Une cellule dont la classe de la ligne n'a pas cette propriété reste vide. Ailleurs, dans le formulaire d'un objet contenu ou d'un nœud, la table est une table ordinaire : `columns` n'y a pas d'effet.

#### Scenario: Ordre des colonnes
- **WHEN** dans une application d'essai, une liste de deux classes, aux propriétés `nom`, `note` et `rang`, déclare les colonnes `rang` puis `nom`
- **THEN** la table a ces deux colonnes, dans cet ordre

#### Scenario: Colonne partagée par le nom
- **WHEN** les deux classes déclarent chacune leur propre propriété `rang`
- **THEN** la table a une seule colonne `Rang`, où chaque ligne montre la propriété de sa classe

#### Scenario: Clé de libellé d'une propriété non citée
- **WHEN** `columns` cite `rang`, et qu'une classe a aussi une propriété `note` de même clé de libellé
- **THEN** la colonne montre `rang`, et `note` se montre dans le formulaire de la ligne, sous la table

#### Scenario: Liste montrée en lignes par une classe
- **WHEN** `columns` cite la liste `details`, montrée en colonnes par une classe et en lignes par une autre
- **THEN** la ligne de la seconde montre ses `details` sous la table

#### Scenario: Colonne partagée par la clé de libellé
- **WHEN** la table des libellés de l'annuaire déclare les colonnes `element`, `key` et `texts`
- **THEN** elle a une seule colonne « Libellé », pour l'élément ou la clé, puis une colonne par langue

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
- **WHEN** l'on montre la table des langues de l'annuaire en mode design
- **THEN** la table n'a pas de détail
