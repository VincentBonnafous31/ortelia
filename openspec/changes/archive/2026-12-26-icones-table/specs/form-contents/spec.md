## ADDED Requirements

### Requirement: Détail de la ligne sélectionnée
Quand le formulaire de la classe d'une ligne d'un contenu en table a des champs de contenu qui ne sont pas des colonnes, la table SHALL avoir un détail sous elle : pour la ligne sélectionnée, chacun de ces champs, sous son libellé, son contenu en lignes (voir « Champ d'un contenu »), selon sa condition `visible`. Ces lignes SHALL se modifier comme celles d'un contenu, dans la même copie de travail que la table, et être écrites par le même Appliquer. Sans ligne sélectionnée, le détail SHALL être un texte qui invite à en sélectionner une et nomme ces champs. Une table dont aucune ligne ne peut avoir de tels champs n'a pas de détail.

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

### Requirement: Problèmes et objets du détail
Les problèmes des objets du détail SHALL encadrer leurs champs comme dans un contenu en lignes, et compter dans le bandeau. La ligne de la table qui les porte SHALL les signaler aussi, sélectionnée ou non. Un objet reçu que le détail montre (voir « Ligne d'un objet reçu ») SHALL faire sélectionner la ligne qui le porte.

#### Scenario: Problème dans une ligne non sélectionnée
- **WHEN** une valeur obligatoire manque dans le contenu de la deuxième ligne, et que la première est sélectionnée
- **THEN** la deuxième ligne signale ce problème, et le bandeau le compte

#### Scenario: Objet reçu
- **WHEN** le formulaire reçoit un objet du contenu de la troisième ligne
- **THEN** la troisième ligne est sélectionnée et montrée, et le détail montre cet objet

### Requirement: Affichage du détail
L'interface SHALL dessiner le détail sous les lignes de la table, comme un contenu en lignes. Une table qui a un détail SHALL lui laisser au moins la moitié de la partie visible du formulaire, ses lignes défilant alors seules. L'interface SHALL NOT calculer le contenu du détail.

#### Scenario: Longue table avec un détail
- **WHEN** dans un test sans écran, une table de cent lignes a un détail, et que l'on sélectionne sa première ligne
- **THEN** la première ligne du détail est dans la partie visible du formulaire, sans le faire défiler

## MODIFIED Requirements

### Requirement: Contenu en table
Un champ de contenu au widget `ContentTable` SHALL montrer son contenu en table : une ligne d'en-têtes, puis une ligne par objet, dans l'ordre du document. Les colonnes SHALL être les champs des formulaires des classes concrètes acceptées, dans l'ordre du modèle puis des champs, chacune sous le libellé de son champ. Deux champs de classes différentes qui montrent la même propriété, ou qui déclarent la même clé de libellé, SHALL partager une colonne. Un champ de contenu n'a de colonnes que par le widget `ContentColumns` ; un autre se montre dans le détail de la ligne sélectionnée. Une cellule dont la classe de la ligne n'a pas le champ SHALL rester vide. Une ligne n'a ni liste des classes ni libellé de champ. Une liste vide montre ses en-têtes et ses boutons d'ajout.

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

### Requirement: Contenu d'une liste
Le contenu d'une liste SHALL se terminer par un bouton d'ajout, au retrait de ses lignes, qui propose les classes concrètes acceptées, dans l'ordre et avec les noms de la liste d'une ligne, et ajoute à la fin de la liste, dans la copie, un objet de la classe choisie ; quand une seule classe convient, il l'ajoute sans choix. Quand l'objet d'une ligne montre plusieurs listes, le bouton de chacune SHALL porter le libellé de sa référence. Chaque ligne d'une liste SHALL avoir un bouton qui retire de la copie son objet et son contenu, sans confirmation.

#### Scenario: Comparaison ajoutée à un `Ou`
- **WHEN** la condition d'une contrainte neuve est un `Ou`, et que l'on choisit `Comparaison` dans le bouton d'ajout de ses conditions
- **THEN** le `Ou` a une ligne `Comparaison`, au niveau suivant, et le bouton d'ajout reste sous elle

#### Scenario: Ligne retirée
- **WHEN** on clique ensuite sur le bouton qui retire la ligne `Comparaison`
- **THEN** le `Ou` n'a plus de ligne, et son bouton d'ajout reste

#### Scenario: Une seule classe possible
- **WHEN** la condition d'une contrainte neuve est une `Unicité`, et que l'on clique sur le bouton d'ajout de ses voisinages
- **THEN** une ligne `Voisinage` est ajoutée sans choix de classe

#### Scenario: Deux listes d'un même objet
- **WHEN** dans l'annuaire en mode design, le détail de la colonne `situation` montre une icône « Selon des conditions » sans règle ni décoration
- **THEN** sa ligne est suivie du bouton d'ajout `+ Règles`, puis du bouton `+ Décorations`
