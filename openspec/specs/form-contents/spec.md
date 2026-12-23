# form-contents Specification

## Purpose

Montrer et éditer dans le formulaire le contenu d'une référence de contenance de l'objet montré : une ligne compacte par objet contenu, en retrait de sa profondeur, avec la liste des classes, les champs de sa classe et les boutons pour ajouter, retirer et déplacer ; le contenu est copié dans un brouillon au premier changement et remplace la branche à Appliquer.

## Requirements

### Requirement: Champ d'un contenu
Un champ dont le chemin désigne une référence de contenance SHALL montrer le contenu de cette référence pour l'objet montré : une ligne par objet contenu, dans l'ordre du document, et sous chaque ligne, en retrait d'un niveau, les lignes de ses propres contenus. Comme un autre champ, il occupe la cellule de son libellé et celle de son widget, qui reçoit les lignes. Sans objet montré, le champ n'a ni ligne ni bouton.

#### Scenario: Condition de `bornes`
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `bornes` de `Feature`
- **THEN** le champ `Condition` a, dans l'ordre, les lignes `Ou` (profondeur 0), `Non` (1), `Valeur renseignée` (2), `Comparaison` (1), `Comparaison d'attributs` (1), `Et` (1), `Non` (2), `Valeur renseignée` (3) et `Comparaison` (2), chacune nommée par la classe de son objet

#### Scenario: Formulaire sans objet
- **WHEN** dans une application d'essai, une vue formulaire de classe `Annuaire`, dont le formulaire déclaré a le champ de contenu `personnes`, ne montre aucun objet
- **THEN** le champ `personnes` n'a ni ligne ni bouton

### Requirement: Classes proposées par une ligne
Une ligne SHALL commencer par la liste des classes concrètes que la référence accepte, son type et ses sous-classes, dans l'ordre du modèle, chacune nommée par le libellé de la classe dans la langue courante, à défaut par son nom. La classe de l'objet de la ligne y est choisie.

#### Scenario: Classes d'une condition
- **WHEN** la contrainte `bornes` est sélectionnée dans cette copie
- **THEN** la liste de la ligne `Ou` propose `Comparaison`, `Valeur parmi`, `Valeur renseignée`, `Comparaison d'attributs`, `Instance d'une classe`, `Unicité`, `Cycle`, `Et`, `Ou` et `Non`, et `Ou` y est choisie

#### Scenario: Classes en anglais
- **WHEN** la langue courante passe ensuite à `en`
- **THEN** la même liste propose `Comparison`, `Value among`, `Value set`, `Comparison of attributes`, `Instance of a class`, `Uniqueness`, `Cycle`, `And`, `Or` et `Not`

### Requirement: Champs d'une ligne
Après la liste des classes, une ligne SHALL montrer à la suite les champs du formulaire de la classe de son objet (voir `form-view`), chacun par son libellé puis son widget, groupes compris, sans séparateur ni texte fixe, et selon leur condition `visible`. Dans une ligne, le formulaire déduit d'une classe SHALL avoir aussi un champ par référence de contenance, héritées comprises, dans l'ordre du modèle ; un tel champ n'a pas de libellé, et ses lignes suivent celle de l'objet.

#### Scenario: Ligne d'une comparaison
- **WHEN** la contrainte `bornes` est sélectionnée dans cette copie
- **THEN** la première ligne `Comparaison` montre `Chemin` de valeur `upperBound`, `Opérateur` de valeur `=` et `Valeur` de valeur `-1`

#### Scenario: Ligne d'une négation
- **WHEN** la contrainte `bornes` est sélectionnée dans cette copie
- **THEN** la première ligne `Non` ne montre aucun champ, et la ligne `Valeur renseignée`, de chemin `lowerBound`, la suit au niveau suivant

### Requirement: Contenu d'une référence simple
Le contenu vide d'une référence simple SHALL être une ligne dont la liste des classes a l'entrée vide choisie : choisir une classe y crée un objet de cette classe dans la copie de travail. La liste d'une ligne d'une référence simple SHALL avoir aussi l'entrée vide, qui retire de la copie l'objet et son contenu.

#### Scenario: Condition d'une contrainte neuve
- **WHEN** dans l'éditeur, on crée une contrainte dans la classe `Personne`, puis on choisit `Ou` dans la liste de la ligne du champ `Condition`
- **THEN** le champ `Condition` a la ligne `Ou`, suivie du bouton d'ajout de ses conditions, et le document n'a pas changé depuis la création

#### Scenario: Condition retirée
- **WHEN** la contrainte `cycleHeritage` est sélectionnée dans la copie qui lit le métamodèle, et que l'on choisit l'entrée vide dans la liste de la ligne `Non`
- **THEN** le champ `Condition` n'a plus qu'une ligne, à l'entrée vide choisie

### Requirement: Contenu d'une liste
Le contenu d'une liste SHALL se terminer par un bouton d'ajout, au retrait de ses lignes, qui propose les classes concrètes acceptées, dans l'ordre et avec les noms de la liste d'une ligne, et ajoute à la fin de la liste, dans la copie, un objet de la classe choisie ; quand une seule classe convient, il l'ajoute sans choix. Chaque ligne d'une liste SHALL avoir un bouton qui retire de la copie son objet et son contenu, sans confirmation.

#### Scenario: Comparaison ajoutée à un `Ou`
- **WHEN** la condition d'une contrainte neuve est un `Ou`, et que l'on choisit `Comparaison` dans le bouton d'ajout de ses conditions
- **THEN** le `Ou` a une ligne `Comparaison`, au niveau suivant, et le bouton d'ajout reste sous elle

#### Scenario: Ligne retirée
- **WHEN** on clique ensuite sur le bouton qui retire la ligne `Comparaison`
- **THEN** le `Ou` n'a plus de ligne, et son bouton d'ajout reste

#### Scenario: Une seule classe possible
- **WHEN** la condition d'une contrainte neuve est une `Unicité`, et que l'on clique sur le bouton d'ajout de ses voisinages
- **THEN** une ligne `Voisinage` est ajoutée sans choix de classe

### Requirement: Liste pleine
Le bouton d'ajout d'une liste SHALL être désactivé tant que la liste a autant d'objets que sa borne supérieure.

#### Scenario: Liste à sa borne supérieure
- **WHEN** dans une application d'essai, un formulaire montre le contenu d'une liste de borne supérieure 2 qui a deux objets
- **THEN** son bouton d'ajout est désactivé, et il redevient actif quand on retire une des deux lignes

### Requirement: Changement de classe d'une ligne
Choisir une autre classe dans la liste d'une ligne SHALL remplacer, dans la copie, son objet par un objet de la nouvelle classe, à sa place, qui reçoit les valeurs par défaut de sa classe, puis la valeur de chaque attribut de même nom et de même type, et, pour chaque référence de même nom, les objets qui conviennent à son type. Si rien n'a été repris par une contenance et qu'une contenance de la nouvelle classe accepte l'ancien objet, la première dans l'ordre du modèle, il y est placé.

#### Scenario: Chemin gardé
- **WHEN** la ligne d'une comparaison de chemin `nom` passe à `Valeur renseignée`
- **THEN** la ligne `Valeur renseignée` a le chemin `nom`, et n'a ni opérateur ni valeur

#### Scenario: Conditions gardées
- **WHEN** la ligne `Ou` de `bornes` passe à `Et`
- **THEN** la ligne `Et` a les quatre mêmes conditions, dans le même ordre, avec leurs valeurs

#### Scenario: Comparaison enveloppée
- **WHEN** la ligne d'une comparaison de chemin `upperBound`, d'opérateur `=` et de valeur `-1` passe à `Non`
- **THEN** la ligne `Non` est suivie, au niveau suivant, de la ligne `Comparaison` de chemin `upperBound`, d'opérateur `=` et de valeur `-1`

#### Scenario: Enveloppement non défait
- **WHEN** la ligne `Non` de `cycleHeritage` passe à `Cycle`
- **THEN** la ligne `Cycle` n'a pas de chemin, et la condition `Cycle` que contenait le `Non` n'est plus dans la copie

### Requirement: Ordre d'une liste ordonnée
Chaque ligne d'une liste ordonnée (voir `metamodel`) SHALL avoir un bouton qui la monte d'une place et un bouton qui la descend d'une place, dans la copie, avec son contenu ; le premier est désactivé sur la première ligne, le second sur la dernière. Les lignes d'une liste non ordonnée SHALL NOT avoir ces boutons.

#### Scenario: Condition descendue
- **WHEN** la contrainte `bornes` est sélectionnée, et que l'on descend la première ligne `Non` du `Ou`
- **THEN** les conditions du `Ou` sont, dans l'ordre, `Comparaison`, `Non`, `Comparaison d'attributs` et `Et`, le `Non` toujours suivi de sa `Valeur renseignée`

#### Scenario: Bouts de la liste
- **WHEN** la contrainte `bornes` est sélectionnée
- **THEN** le bouton qui monte la première condition du `Ou` est désactivé, comme celui qui descend la dernière

#### Scenario: Liste non ordonnée
- **WHEN** dans une application d'essai, un formulaire montre le contenu d'une liste déclarée `"ordered": false`
- **THEN** ses lignes n'ont ni bouton pour monter ni bouton pour descendre

### Requirement: Contenu dans la copie de travail
Tout changement d'un contenu (classe choisie, objet ajouté, retiré ou déplacé, valeur saisie ou choisie dans une ligne) SHALL aller dans la copie de travail du formulaire (voir `form-editing`) : le document ne change pas avant Appliquer, les boutons Appliquer et Annuler deviennent actifs, Annuler ramène le contenu à celui du document, et un changement de sélection ouvre la boîte « Modifications non appliquées ».

#### Scenario: Valeur saisie dans une ligne
- **WHEN** la contrainte `bornes` est sélectionnée, et que l'on remplace `-1` par `-2` dans le champ `Valeur` de la première ligne `Comparaison`, puis quitte le champ
- **THEN** le champ vaut `-2`, la comparaison du document a toujours la valeur `-1`, la révision n'a pas changé, et les boutons Appliquer et Annuler sont actifs

#### Scenario: Annuler
- **WHEN** après ce changement, on annule
- **THEN** le champ `Valeur` de la première ligne `Comparaison` vaut `-1`, et les boutons Appliquer et Annuler sont grisés

#### Scenario: Autre sélection
- **WHEN** après une ligne ajoutée au `Ou` de `bornes`, on sélectionne la contrainte `cycleHeritage` dans l'arbre
- **THEN** la boîte « Modifications non appliquées » est ouverte, et le formulaire montre toujours `bornes` avec la ligne ajoutée

### Requirement: Contenu modifié ailleurs
Quand une transaction du document change le contenu copié d'un champ (une valeur ou un lien d'un de ses objets, un objet créé, supprimé ou remplacé dans ce contenu) avant Appliquer, le formulaire SHALL abandonner la copie de ce contenu et ouvrir la boîte « Contenu modifié ailleurs », pour qu'Appliquer ne remette pas un contenu périmé. Une transaction qui ne change pas ce contenu SHALL garder la copie.

#### Scenario: Contenu modifié ailleurs
- **WHEN** la contrainte `bornes` est sélectionnée, que l'on remplace `-1` par `-2` dans le champ `Valeur` de la première ligne `Comparaison`, puis qu'une autre opération supprime la `Comparaison d'attributs` de `bornes` dans le document
- **THEN** la boîte « Contenu modifié ailleurs » est ouverte, les boutons Appliquer et Annuler sont grisés, les lignes n'ont plus de `Comparaison d'attributs`, et le champ `Valeur` de la première `Comparaison` vaut `-1`

#### Scenario: Changement hors du contenu
- **WHEN** après le même changement de `Valeur`, une autre opération renomme une classe du modèle
- **THEN** aucune boîte n'est ouverte, et le champ `Valeur` de la première `Comparaison` vaut toujours `-2`

### Requirement: Contenu appliqué
Appliquer SHALL écrire le contenu modifié dans le document, dans la transaction qui écrit les autres valeurs de l'objet : la référence contient alors les objets de la copie, dans leur ordre, avec leurs valeurs, leurs contenus et les cibles de leurs références non contenantes. Un contenu non modifié SHALL NOT être réécrit. La source de l'objet devient modifiée, et la copie est ensuite celle du document.

#### Scenario: Nom et condition appliqués ensemble
- **WHEN** dans l'éditeur, on crée une contrainte dans `Personne`, saisit le nom `nomRenseigne`, choisit `Valeur renseignée` pour sa condition, saisit le chemin `nom`, puis applique
- **THEN** la révision a augmenté de un depuis la création, la contrainte s'appelle `nomRenseigne`, sa condition est une `IsSet` de chemin `nom`, et le modèle a des modifications non enregistrées

#### Scenario: Classe d'une instance
- **WHEN** la condition d'une contrainte neuve de `Personne` est une `Instance d'une classe`, que l'on choisit `Classe : Annuaire` dans sa liste `Classe`, puis applique
- **THEN** la référence `class` de la condition `InstanceOf` du document désigne l'objet `Class` nommé `Annuaire`

#### Scenario: Contenu non modifié
- **WHEN** la contrainte `cycleHeritage` est sélectionnée, que l'on change seulement sa sévérité, puis applique
- **THEN** la transaction ne contient que le changement de la sévérité, et la condition du document garde ses objets

### Requirement: Problèmes d'un contenu
Les objets d'un contenu SHALL être validés avec la copie de travail (voir `validation`). Un champ d'une ligne qui a des problèmes SHALL être encadré et les donner comme un autre champ (voir `form-view`) ; les problèmes d'un objet sans propriété, ou d'une de ses références de contenance, vont sur la liste des classes de sa ligne. Le bandeau SHALL compter, avec ceux de l'objet montré, les problèmes des objets de ses contenus.

#### Scenario: `Ou` sans condition
- **WHEN** la condition d'une contrainte neuve est un `Ou` sans condition
- **THEN** la liste des classes de la ligne `Ou` a un problème de valeur obligatoire, et le bandeau compte une erreur de plus que pour la contrainte seule

#### Scenario: Chemin vide
- **WHEN** on ajoute une `Comparaison` à ce `Ou`
- **THEN** le champ `Chemin` de la ligne `Comparaison` a un problème de valeur obligatoire, et la liste de la ligne `Ou` n'en a plus

### Requirement: Contenu en lecture seule
Le contenu d'un objet d'une source en lecture seule SHALL être montré sans pouvoir changer : listes des classes et champs désactivés, sans bouton d'ajout, de retrait ni de déplacement. Une intention qui le changerait SHALL être ignorée.

#### Scenario: Source en lecture seule
- **WHEN** dans une application d'essai, le formulaire montre un objet d'une source en lecture seule dont un champ de contenu a deux lignes
- **THEN** les listes et les champs des deux lignes sont désactivés, et le contenu n'a ni bouton d'ajout, ni bouton de retrait, ni bouton de déplacement

### Requirement: Affichage des lignes d'un contenu
L'interface SHALL dessiner les lignes que donne la présentation, chacune décalée selon sa profondeur, avec sa liste des classes, ses champs et ses boutons, et traduire en intentions le choix d'une classe, les clics sur les boutons d'ajout, de retrait et de déplacement, et les saisies dans les champs d'une ligne. Elle SHALL NOT calculer les classes, les champs ni l'état des boutons.

#### Scenario: Lignes décalées
- **WHEN** dans un test sans écran, l'éditeur montre la contrainte `cycleHeritage` de la copie qui lit le métamodèle
- **THEN** la liste de la ligne `Cycle` est à droite de celle de la ligne `Non`, et le champ `Chemin` de la ligne `Cycle` vaut `superClass`

#### Scenario: Ajout depuis l'interface
- **WHEN** dans un test sans écran, la condition d'une contrainte neuve est un `Ou`, que l'on clique sur son bouton d'ajout puis sur `Comparaison`
- **THEN** l'interface émet l'intention d'ajouter une `Compare` aux conditions du `Ou`, et à l'image suivante une ligne `Comparaison` est dessinée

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
