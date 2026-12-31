# form-contents Specification

## Purpose

Montrer et éditer dans le formulaire le contenu d'une référence de contenance de l'objet montré : une ligne compacte par objet contenu, en retrait de sa profondeur, avec la liste des classes, les champs de sa classe et les boutons pour ajouter, retirer et déplacer ; le contenu est copié dans un brouillon au premier changement et remplace la branche à Appliquer.

## Requirements

### Requirement: Champ d'un contenu
Un champ dont le chemin désigne une référence de contenance SHALL montrer le contenu de cette référence pour l'objet montré : une ligne par objet contenu, dans l'ordre du document, et sous chaque ligne, en retrait d'un niveau, les lignes de ses propres contenus. Comme un autre champ, il occupe la cellule de son libellé et celle de son widget, qui reçoit les lignes. Sans objet montré, le champ n'a ni ligne ni bouton.

#### Scenario: Condition de `bornes`
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `bornes` de `Feature`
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
Après la liste des classes, une ligne SHALL montrer à la suite les champs du formulaire de la classe de son objet (voir `form-view`), chacun par son libellé puis son widget, groupes et onglets compris, sans séparateur, ni texte fixe, ni titre, et selon leur condition `visible`. Dans une ligne, le formulaire déduit d'une classe SHALL avoir aussi un champ par référence de contenance, héritées comprises, dans l'ordre du modèle ; un tel champ n'a pas de libellé, et ses lignes suivent celle de l'objet.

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
L'interface SHALL dessiner un contenu en table comme la table de la fenêtre : des en-têtes fixes, des colonnes séparées, que l'on élargit à la souris si les options de la table ne déclarent pas `resizable` à `false`, une ligne sur deux teintée si ces options déclarent `striped`. Il SHALL occuper toute la largeur du formulaire, son libellé au-dessus de lui sur la ligne de ses boutons. Ses colonnes SHALL se partager cette largeur : elles se rapprochent de leur largeur minimale avant que la table ne défile sur le côté. Une table plus haute que ce qui reste du formulaire visible sous son bord haut SHALL se limiter à cette place, et ses lignes défiler seules sous leurs en-têtes ; seules les lignes visibles SHALL être dessinées. Une cellule qui se modifie (voir « Table en textes ») SHALL montrer sa valeur sans cadre tant qu'elle n'a pas le focus ; un clic SHALL y ouvrir la saisie, et Tab passer à la cellule suivante que l'on peut saisir, à la ligne suivante au bout de la ligne. L'interface SHALL NOT calculer les colonnes, les cellules masquées, l'ordre des lignes ni l'état des boutons.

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

### Requirement: Contenu en table dans une ligne
Un champ au widget `ContentTable` SHALL se montrer en table dans le formulaire de l'objet montré, dans celui d'un contenu au widget `ContentForm`, et dans la fiche d'une ligne ou d'un nœud. Dans la ligne d'un contenu montré en lignes, le même champ SHALL se montrer en lignes, comme sans widget.

#### Scenario: Objet montré en ligne
- **WHEN** la classe d'un objet montré dans une ligne de contenu a un formulaire dont un champ a le widget `ContentTable`
- **THEN** ce contenu se montre en lignes, en retrait sous la ligne de l'objet

### Requirement: Contenu en colonnes
Dans un contenu en table, un champ au widget `ContentColumns` SHALL donner une colonne par objet du document que sa référence `by` peut désigner, dans l'ordre du document, d'en-tête le libellé de cet objet. Un objet sans identifiant, ou dont le nom désigne aussi un autre objet, SHALL NOT avoir de colonne. La cellule d'une ligne SHALL montrer l'attribut `value` de l'objet de son contenu qui désigne l'objet de la colonne, et être vide s'il n'y en a pas. Les objets de ce contenu n'ont pas de ligne. La boîte de création (voir `object-creator`) SHALL montrer ces colonnes en champs. Ailleurs, ce contenu SHALL se montrer en lignes, comme sans widget.

#### Scenario: Une colonne par langue
- **WHEN** dans une copie de l'annuaire en mode design, dont le libellé de `Personne.nom` n'a que le texte français, on sélectionne `Libellés`
- **THEN** sa ligne montre `Nom` sous « fr » et une cellule vide sous « en »

#### Scenario: Colonnes du document
- **WHEN** l'on ajoute une langue `es` sans appliquer
- **THEN** la table des libellés n'a pas encore de colonne « es »

#### Scenario: Langue sans code
- **WHEN** l'on vide le code de la langue `en`, puis applique
- **THEN** la table des libellés n'a plus de colonne anglaise, et la langue est signalée sans code

#### Scenario: Code en double
- **WHEN** l'on ajoute une seconde langue `fr`, puis applique, et que l'on corrige ensuite son code en `es`
- **THEN** la table n'a pas de colonne « fr » tant que le code est en double, puis elle la montre à nouveau avec tous ses textes

### Requirement: Saisie dans une cellule en colonnes
Une saisie dans une cellule vide SHALL créer dans la copie de travail un objet du contenu qui désigne l'objet de la colonne, avec cette valeur. Une cellule vidée SHALL en retirer l'objet quand on la quitte.

#### Scenario: Cellule vide remplie
- **WHEN** l'on tape `Surname` dans la cellule vide « en » de `Personne.nom`, sans appliquer
- **THEN** la cellule vaut `Surname`, le document n'a pas changé, et les boutons Appliquer et Annuler sont actifs

#### Scenario: Cellule vidée
- **WHEN** l'on vide la cellule « en » d'un libellé, quitte la cellule, puis applique
- **THEN** le libellé n'a plus de texte anglais, et aucun problème de valeur obligatoire n'est signalé

### Requirement: Objet d'une colonne retiré
Quand Appliquer retire un objet qu'une colonne du même formulaire représente, il SHALL retirer aussi, dans la même transaction, les objets de cette colonne, sauf si un objet ajouté depuis porte le même identifiant : ils désignent alors ce dernier.

#### Scenario: Colonne retirée sans autre changement
- **WHEN** l'on retire une langue sans avoir modifié les libellés, puis applique
- **THEN** la révision a augmenté de un, et aucun objet du document ne désigne plus cette langue

#### Scenario: Langue retirée puis remise
- **WHEN** l'on retire la langue `en`, ajoute une langue de code `en`, puis applique une seule fois
- **THEN** les textes anglais sont tous là, et désignent la langue ajoutée

### Requirement: Objet sans colonne
Un objet d'un contenu en colonnes dont la référence `by` est vide ou non résolue, ou qui désigne le même objet qu'un précédent, n'a pas de cellule. Ses problèmes SHALL être donnés par la ligne qui le contient.

#### Scenario: Langue répétée dans un libellé
- **WHEN** le libellé de `Personne.nom` a deux textes de langue `fr`
- **THEN** la cellule « fr » montre le premier, et la ligne a l'erreur de la langue répétée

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

### Requirement: Références gardées par Appliquer
Après Appliquer, une référence du document ou d'un autre contenu du formulaire, qui désignait un objet d'un contenu modifié, SHALL désigner toujours cet objet, même si son identifiant a changé. Si l'objet a été retiré, ou si son identifiant a été effacé, la référence SHALL devenir non résolue, avec l'identifiant qu'il avait.

#### Scenario: Objet désigné renommé
- **WHEN** l'on renomme dans un contenu un objet qu'un autre objet du document désigne, puis applique
- **THEN** l'autre objet le désigne toujours, et s'enregistre avec son nouvel identifiant

#### Scenario: Objet désigné par un autre contenu modifié
- **WHEN** l'on renomme un objet dans un contenu et que l'on modifie, dans un second contenu du même formulaire, un objet qui le désigne, puis que l'on applique une seule fois
- **THEN** le second objet désigne toujours le premier

#### Scenario: Objet désigné retiré
- **WHEN** l'on retire d'un contenu un objet désigné ailleurs, puis applique
- **THEN** la référence est non résolue, avec l'identifiant de l'objet retiré

#### Scenario: Identifiant effacé
- **WHEN** l'on vide le code de la langue `en` et applique, puis que l'on modifie un autre texte et applique, puis que l'on redonne `en` à cette langue et applique
- **THEN** les textes anglais désignent à nouveau cette langue

### Requirement: Ligne d'un objet reçu
Quand un formulaire remplace un objet reçu par l'ancêtre qui le montre en ligne (voir `form-view`), il SHALL désigner la ligne de cet objet, ou celle qui porte sa cellule, comme celle à montrer, la sélectionner, et effacer un filtre qui la cacherait. L'interface SHALL faire défiler la table et le formulaire jusqu'à elle, une fois.

#### Scenario: Ligne cachée par le filtre
- **WHEN** le filtre `last` est saisi, et que le formulaire reçoit le libellé `annuaire-titre`
- **THEN** le filtre est vide, et la ligne de `annuaire-titre` est celle à montrer et la ligne sélectionnée

#### Scenario: Défilement
- **WHEN** dans un test sans écran, une table de plusieurs centaines de lignes reçoit un objet de sa dernière ligne
- **THEN** cette ligne est dessinée dans la partie visible de la table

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
Un contenu en table SHALL avoir ses boutons au-dessus de lui, ou à sa gauche (voir « Boutons en colonne ») : un bouton d'ajout par classe concrète acceptée, nommé par elle (`+ Ajouter` s'il n'y en a qu'une), « Supprimer » et, pour une référence ordonnée seulement, « Monter » et « Descendre ». Les trois derniers SHALL agir sur la ligne sélectionnée, et être désactivés sans elle. Les boutons d'ajout SHALL être désactivés quand la liste est pleine. Une ligne SHALL NOT avoir de bouton. Dans une source en lecture seule, ou sans objet montré, il n'y a aucun bouton. Après une suppression, la ligne suivante SHALL être sélectionnée, ou la précédente si c'était la dernière.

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
- **WHEN** dans un test sans écran, on clique sur un bouton d'ajout, puis on tape un texte
- **THEN** la ligne ajoutée est sélectionnée et visible, et le texte est dans sa première cellule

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

### Requirement: Bandeau d'un contenu en table
Les entrées `toolbar` d'un widget `ContentTable` SHALL être montrées après les boutons de la table, comme dans le bandeau d'une table, et une entrée dont l'action ne s'applique pas SHALL être désactivée.

#### Scenario: Action choisie
- **WHEN** dans un test sans écran, on clique sur l'entrée d'une action `SaveAll` citée par ce bandeau, avec une modification à enregistrer
- **THEN** l'intention de cette action est émise

#### Scenario: Sans bandeau
- **WHEN** le widget ne déclare pas `toolbar`
- **THEN** la table n'a que ses propres boutons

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

### Requirement: Dessin de l'icône d'une ligne
L'interface SHALL dessiner ces icônes dans une première colonne de largeur fixe, sans en-tête, à la taille de celles de l'arbre. Cette colonne SHALL NOT se trier ni s'élargir, et Tab SHALL NOT s'y arrêter. Un clic dans cette colonne SHALL sélectionner la ligne.

#### Scenario: Colonnes alignées
- **WHEN** dans un test sans écran, une table à icônes a une ligne avec icône et une ligne sans icône
- **THEN** l'icône est à gauche de la première cellule, et les cellules des deux lignes ont les mêmes bords, sous leurs en-têtes

#### Scenario: Clic sur une icône
- **WHEN** dans un test sans écran, on clique sur l'icône de la seconde ligne
- **THEN** la seconde ligne est sélectionnée

### Requirement: Formulaire d'un contenu
Un champ de contenu au widget `ContentForm` SHALL montrer, sous son libellé, le formulaire complet de l'objet de sa référence : la grille de sa classe, groupes, onglets et conditions `visible` compris, et ses contenus selon leurs widgets. Ce formulaire est celui de la présentation de la classe ou, à défaut, celui déduit du modèle, avec ses références de contenance comme dans une ligne. Il occupe toute la ligne de la grille.

#### Scenario: Section de table
- **WHEN** l'annuaire est en mode design, et que l'on montre l'onglet « Table » de `Présentation : Personne`
- **THEN** le formulaire de la section montre deux tables, `Colonnes` et `Tri`, avec leurs en-têtes

#### Scenario: Formulaire déduit
- **WHEN** dans une application d'essai, un champ `ContentForm` désigne un objet dont la classe n'a pas de formulaire déclaré, avec un attribut et une référence de contenance
- **THEN** il montre le champ de cet attribut, puis les lignes de cette référence

### Requirement: Contenu créé ou retiré par sa case
Quand la référence d'un champ `ContentForm` n'accepte qu'une classe concrète, son libellé SHALL être une case à cocher, cochée si la référence a un objet. La cocher SHALL créer cet objet dans la copie de travail, la décocher le retirer avec son contenu. Elle SHALL être désactivée sans objet montré et pour une source en lecture seule.

#### Scenario: Case cochée
- **WHEN** une référence simple est vide, et que l'on coche la case de son champ
- **THEN** le formulaire de l'objet créé est montré, et le document n'a pas changé

#### Scenario: Case décochée
- **WHEN** l'on décoche la case d'un contenu qui a dix objets sous lui, puis que l'on applique
- **THEN** le document n'a plus ni l'objet ni ce qu'il contenait, et sa révision a augmenté de un

#### Scenario: Sans objet
- **WHEN** le formulaire ne montre aucun objet
- **THEN** la case est décochée et désactivée, sans formulaire sous elle

### Requirement: Classe d'un contenu montré en formulaire
Quand la référence d'un champ `ContentForm` accepte plusieurs classes concrètes, son libellé SHALL être suivi de la liste des classes d'une ligne, avec son entrée vide, à la place de la case. En choisir une SHALL agir comme dans une ligne (voir « Changement de classe d'une ligne »), et montrer le formulaire de cette classe.

#### Scenario: Autre classe
- **WHEN** l'objet montré par un champ `ContentForm` passe d'une classe à une autre qui a le même attribut `nom`
- **THEN** le formulaire de la seconde classe est montré, avec la valeur de `nom`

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

### Requirement: Problèmes d'un contenu montré en formulaire
Les problèmes de l'objet d'un champ `ContentForm` SHALL encadrer ses champs, comme ceux de l'objet montré, et compter dans le bandeau. Ceux qui portent sur l'objet entier, ou sur la référence vide, SHALL encadrer sa case, ou la liste de ses classes.

#### Scenario: Champ obligatoire vide
- **WHEN** une valeur obligatoire manque à l'objet d'un champ `ContentForm`
- **THEN** le champ de cette valeur est encadré, et le bandeau compte un problème

#### Scenario: Référence obligatoire vide
- **WHEN** l'on décoche la case d'une référence obligatoire
- **THEN** la case est encadrée, avec le message de la valeur obligatoire

### Requirement: Affichage du formulaire d'un contenu
L'interface SHALL dessiner ce formulaire dans un cadre dont le titre est la case, ou le libellé et la liste des classes, et traduire leurs gestes en intentions. Elle SHALL NOT calculer quel formulaire montrer.

#### Scenario: Clic sur la case
- **WHEN** dans un test sans écran, on clique sur la case d'un champ `ContentForm` dont la référence est vide
- **THEN** l'interface émet l'intention qui crée l'objet, et rien d'autre

### Requirement: Une ligne par objet désigné
Une table de contenu qui déclare `rowPer` SHALL avoir, dans le formulaire de l'objet montré, une ligne par objet que cette référence peut désigner, dans l'ordre du document, que la liste ait un objet qui le désigne ou non ; les lignes dont la référence n'est pas résolue viennent ensuite. Elle MUST NOT avoir de bouton d'ajout, et la cellule de cette référence MUST NOT se modifier. Montrer une telle table MUST NOT rendre le formulaire modifié.

#### Scenario: Cible sans objet
- **WHEN** dans une application d'essai, trois classes peuvent être désignées, et que la liste n'a un objet que pour la deuxième
- **THEN** la table a trois lignes, dans l'ordre du document, et les boutons Appliquer et Annuler sont désactivés

#### Scenario: Ligne vide remplie
- **WHEN** l'on coche une case de la première ligne, puis que l'on applique
- **THEN** la liste a deux objets, dont un qui désigne la première classe, et aucun pour la troisième

#### Scenario: Ligne vidée
- **WHEN** l'on sélectionne la deuxième ligne, clique sur « Supprimer », puis applique
- **THEN** la liste n'a plus d'objet pour la deuxième classe, dont la ligne est toujours là, vide et sélectionnée

#### Scenario: Cible ajoutée
- **WHEN** un objet que la référence peut désigner est ajouté au document
- **THEN** la table a une ligne de plus

### Requirement: Case d'un contenu dans une cellule
Dans une telle table, un contenu montré par le widget `ContentForm` SHALL être une colonne de cases, qui créent et retirent son objet comme la case de son formulaire. Ses autres contenus MUST NOT avoir de colonne. Si la table a une fiche à onglets, cocher une case SHALL y montrer l'onglet de l'objet créé ; la décocher SHALL laisser l'onglet montré.

#### Scenario: Case décochée
- **WHEN** l'on décoche une case, puis que l'on clique sur Annuler
- **THEN** la case est de nouveau cochée, et le contenu de son objet est celui d'avant

#### Scenario: Onglet de la case cochée
- **WHEN** dans une application d'essai, une telle table a une fiche dont le deuxième onglet montre le contenu d'une colonne, que le premier onglet est montré, et que l'on coche une case de cette colonne
- **THEN** le deuxième onglet est montré, et il l'est toujours quand on décoche la case

### Requirement: Formulaire de la ligne sélectionnée
Dans un widget `ContentWithForm`, la fiche d'une telle table SHALL être le formulaire complet de l'objet de la ligne sélectionnée, sans la référence de `rowPer`, ou une invitation à sélectionner une ligne. L'onglet courant de ce formulaire SHALL être gardé d'une ligne à l'autre, et la ligne sélectionnée SHALL le rester après Appliquer. Un objet reçu que ce formulaire montre SHALL sélectionner sa ligne et montrer son onglet.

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

### Requirement: Colonnes de la section table
Un contenu en table SHALL avoir, pour une classe de lignes dont la présentation a une section table avec des colonnes, les colonnes de cette section, sauf celles qu'elle déclare `hidden` et celles d'un conteneur (`of`), dont le formulaire montre déjà l'objet, dans leur ordre, avec leur largeur et leur format, puis celles des contenus en colonnes de son formulaire. La section est celle qu'une vue table lirait : dans le jeu de présentations de la vue, celle de la classe ou de sa plus proche super-classe. Une cellule SHALL être le champ que le formulaire de la classe a pour cette propriété, à défaut un champ sans option. Deux classes SHALL partager une colonne pour la même propriété, pour des propriétés de même nom, ou pour la même clé de libellé de leurs champs. Une table avec une ligne par objet (`rowPer`) et la boîte qui crée un objet MUST NOT lire les colonnes de la section : elles gardent les champs du formulaire. L'en-tête d'une colonne partagée ne SHALL montrer une unité que si toutes les classes ont la même. L'alignement, l'icône et la valeur masquée d'une colonne SHALL valoir dans une table en textes, et être sans effet dans une table dont les cellules se modifient.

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

#### Scenario: Colonne d'un conteneur
- **WHEN** la section table de `Intervention` a les colonnes `{ "of": "Station" }`, `date` et `technicien`, et trie par la première, et que le formulaire de `Station` montre ses interventions en table
- **THEN** cette table a les colonnes `date` et `technicien`, dans l'ordre de la liste

#### Scenario: Seulement des colonnes d'un conteneur
- **WHEN** la section table de `Intervention` n'a que la colonne `{ "of": "Station" }`
- **THEN** la table du formulaire a les champs du formulaire d'`Intervention`, comme sans section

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

### Requirement: En-tête masqué d'un contenu en table
Un contenu en table dont les options déclarent `header` à `false` SHALL NOT montrer d'en-têtes. Ses cellules SHALL garder pour un lecteur d'écran le nom de leur colonne.

#### Scenario: Contenu sans en-tête
- **WHEN** dans un test sans écran, la section table des lignes déclare `"header": false`
- **THEN** la première ligne est en haut de la table, et une cellule se trouve par le nom de sa colonne

### Requirement: Séparation entre une liste et sa fiche
Quand un contenu avec fiche est le dernier élément du formulaire d'une vue, seul sur sa ligne, il SHALL prendre toute la hauteur que les éléments précédents laissent dans la partie visible. La liste et la fiche SHALL alors défiler chacune seule, et la séparation entre elles SHALL se glisser. Elle SHALL s'arrêter avant de cacher les deux dernières lignes visibles de la liste, et laisser à la fiche au moins 80 points. Dans une vue trop basse pour les deux, le formulaire SHALL défiler. La fiche d'un autre objet SHALL se montrer depuis son début.

#### Scenario: Fiche qui défile seule
- **WHEN** dans un test sans écran, le formulaire d'une vue n'a qu'une table avec une fiche de trente champs, et que l'on fait défiler la fiche jusqu'à son dernier champ
- **THEN** ce champ est visible, et la table et ses en-têtes n'ont pas bougé

#### Scenario: Fiche d'une autre ligne
- **WHEN** la fiche de la première ligne a défilé jusqu'à son dernier champ, et que l'on sélectionne la deuxième ligne
- **THEN** le premier champ de sa fiche est visible

#### Scenario: Séparation glissée
- **WHEN** l'on glisse la séparation de 60 points vers le bas, puis que l'on sélectionne une autre ligne
- **THEN** la table a 60 points de plus, avant et après cette sélection, et la fiche va jusqu'au bas de la vue

#### Scenario: Butées
- **WHEN** l'on glisse la séparation jusqu'en haut de la vue, puis jusqu'en bas
- **THEN** la table montre encore deux lignes, puis la fiche a encore 80 points

#### Scenario: Champs avant la liste
- **WHEN** le formulaire a deux champs, puis la table et sa fiche
- **THEN** la table et la fiche remplissent la vue sous les deux champs, et le formulaire ne défile pas

### Requirement: Poignée d'une liste avec fiche
Partout ailleurs, dans une autre fiche, un groupe ou un onglet, ou avant d'autres éléments, la fiche SHALL suivre le défilement de ce qui la contient, et le bord de la liste du côté de la fiche SHALL se glisser. La liste SHALL garder au moins deux lignes, et au plus la hauteur visible. Avec la fiche à droite, la hauteur de la liste SHALL être celle de ses lignes, au plus la hauteur visible. Un champ de la fiche atteint au clavier SHALL être amené dans la partie visible, où que soit cette fiche.

#### Scenario: Poignée glissée
- **WHEN** dans la fenêtre de design, l'onglet « Table » de la présentation de `Personne` montre ses colonnes, et que l'on glisse de 40 points vers le bas le bord de leur table
- **THEN** cette table a 40 points de plus, et la fiche de la colonne commence 40 points plus bas

#### Scenario: Champ atteint au clavier
- **WHEN** dans un test sans écran, une fiche à droite de sa liste dépasse le bas de la vue, et que son dernier champ prend le focus au clavier
- **THEN** ce champ est dans la partie visible

#### Scenario: Autre objet
- **WHEN** l'on choisit ensuite la présentation d'une autre classe, qui a une table
- **THEN** la table de ses colonnes a la hauteur choisie pour `Personne`

### Requirement: Taille choisie d'une liste
La présentation SHALL garder, pour chaque vue formulaire, la taille que l'utilisateur a donnée à chaque liste avec fiche : une hauteur et une largeur, en points. Une liste est désignée par sa référence, quel que soit l'objet qui la porte et la profondeur où elle est montrée. L'interface SHALL émettre une intention avec la taille voulue, sans la garder elle-même. Changer une taille SHALL NOT modifier la copie de travail, ni lire une saisie en cours, et SHALL être possible dans une source en lecture seule. Un double-clic sur la séparation ou la poignée SHALL oublier la taille choisie : la liste reprend celle de départ.

#### Scenario: Taille gardée d'un objet à l'autre
- **WHEN** le formulaire reçoit la hauteur 200 pour la liste `personnes`, puis montre un autre objet de la même classe
- **THEN** la liste `personnes` a encore la hauteur 200

#### Scenario: Copie de travail inchangée
- **WHEN** aucune modification n'est en cours, et que le formulaire reçoit une taille
- **THEN** il n'y a toujours rien à appliquer

#### Scenario: Deux places
- **WHEN** une liste reçoit la hauteur 200, puis la largeur 300
- **THEN** elle a la hauteur 200 avec sa fiche dessous, et la largeur 300 avec sa fiche à droite

#### Scenario: Double-clic
- **WHEN** dans un test sans écran, on glisse la séparation, puis que l'on double-clique dessus
- **THEN** la table a sa hauteur de départ

#### Scenario: Vue devenue trop basse
- **WHEN** la taille choisie dépasse ce que permet une vue plus basse, puis que la vue retrouve sa hauteur
- **THEN** la liste est bornée dans la vue basse, puis retrouve la taille choisie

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

### Requirement: Boutons en colonne
Une liste, table ou arbre, dont le widget déclare `buttons` à `left` SHALL montrer ses boutons en icônes, l'un sous l'autre, à gauche de ses lignes : les mêmes, dans le même ordre, actifs dans les mêmes cas. Le nom de chacun SHALL être son infobulle et son nom accessible, qu'il soit actif ou non. Un seul bouton SHALL ajouter un objet : directement si une seule classe convient, sinon par un menu des classes. Le libellé, les entrées de `toolbar`, le filtre, le nombre d'éléments et les boutons au texte déclaré SHALL rester au-dessus de la liste. La liste SHALL être au moins aussi haute que ses boutons. Une fiche placée au-dessous SHALL garder toute la largeur. Sans bouton à montrer, il n'y a pas de colonne.

#### Scenario: Colonne d'une table ordonnée
- **WHEN** dans un test sans écran, une table d'une liste ordonnée d'une seule classe déclare `left`
- **THEN** « Ajouter », « Supprimer », « Monter » et « Descendre » sont l'un sous l'autre, à gauche des lignes, et seul le premier est actif

#### Scenario: Ajout par l'icône
- **WHEN** dans un test sans écran, on clique sur « Ajouter » dans cette colonne
- **THEN** la ligne ajoutée est sélectionnée, comme par le bouton à texte

#### Scenario: Plusieurs classes
- **WHEN** la liste accepte deux classes, et que l'on clique sur « Ajouter »
- **THEN** un menu propose les deux classes, et le choix de la seconde ajoute un objet de cette classe

#### Scenario: Liste sans ordre
- **WHEN** la liste n'a pas d'ordre
- **THEN** la colonne n'a que « Ajouter » et « Supprimer »

#### Scenario: Liste basse
- **WHEN** la liste n'a aucune ligne
- **THEN** elle est au moins aussi haute que la colonne, et rien ne recouvre le champ suivant

#### Scenario: Fiche au-dessous
- **WHEN** la liste a une fiche au-dessous d'elle
- **THEN** la fiche commence au même bord gauche que la colonne

#### Scenario: Lecture seule
- **WHEN** l'objet montré vient d'une source en lecture seule
- **THEN** la table n'a pas de colonne, et ses lignes ont toute la largeur

### Requirement: Objet d'une ligne ouvert
Une table de contenu dont le widget déclare `openRows` SHALL ouvrir ses lignes : un double-clic sur une ligne, hors d'une cellule qui se modifie, envoie un événement `Select` qui porte l'objet de cette ligne dans le document, sur le canal d'envoi (`send`) de la vue formulaire. La vue SHALL montrer elle-même cet objet si elle reçoit ce canal et a un formulaire pour lui. Une ligne sans objet dans le document MUST NOT rien envoyer, ni une vue sans canal d'envoi, ni la table d'une boîte de création. Ouvrir une ligne SHALL être possible dans une source en lecture seule.

Si la copie de travail est modifiée, la boîte « Modifications non appliquées » SHALL d'abord demander Appliquer ou Abandonner (voir `form-editing`) ; l'événement est envoyé après la réponse, pour la même ligne. Une ligne créée dans la copie SHALL être ouverte après Appliquer ; après Abandonner, elle n'existe plus, et rien n'est envoyé. La boîte MUST NOT s'ouvrir pour une ligne qui n'a d'objet ni dans le document, ni dans la copie : il n'y a rien à ouvrir.

#### Scenario: Objet ouvert
- **WHEN** dans une application d'essai, le formulaire d'une station montre ses capteurs dans une table qui déclare `openRows`, envoie et reçoit le canal d'un arbre, et que l'on double-clique sur la ligne d'un capteur
- **THEN** l'arbre a ce capteur pour sélection, et le formulaire montre le capteur

#### Scenario: Vue sans canal d'envoi
- **WHEN** la même vue ne déclare pas `send`
- **THEN** le double-clic sélectionne la ligne, et rien d'autre ne change

#### Scenario: Table dont les lignes ne s'ouvrent pas
- **WHEN** la table ne déclare pas `openRows`, et que la vue envoie sur le canal de l'arbre
- **THEN** le double-clic sélectionne la ligne, et rien n'est envoyé

#### Scenario: Ligne ajoutée puis ouverte
- **WHEN** l'on ajoute un capteur dans la table, double-clique sur sa ligne, puis répond Appliquer
- **THEN** le document a ce capteur, et le formulaire le montre

#### Scenario: Modification abandonnée
- **WHEN** l'on ajoute un capteur, double-clique sur sa ligne, puis répond Abandonner
- **THEN** le document est inchangé, et le formulaire montre toujours la station

#### Scenario: Ligne existante ouverte après Abandonner
- **WHEN** l'on ajoute un capteur, double-clique sur la ligne d'un autre, qui est dans le document, puis répond Abandonner
- **THEN** le document est inchangé, et le formulaire montre cet autre capteur

#### Scenario: Double-clic traduit en intention
- **WHEN** dans un test sans écran, on double-clique sur une cellule en texte d'une ligne, puis sur une case à cocher d'une autre
- **THEN** l'interface demande une fois d'ouvrir une ligne, la première

### Requirement: Contenu dont les objets ne se suppriment pas
Un contenu dont le descripteur déclare `removable: false` (voir `app-config`) SHALL NOT proposer de supprimer ses objets : une table n'a pas de bouton « Supprimer », celui d'un arbre est désactivé sur un tel objet, et une ligne n'a pas de bouton de suppression. Dans une table à une ligne par objet désigné, un objet du document dont on retire tout sauf sa cible SHALL être gardé à Appliquer ; une ligne sans objet MUST NOT en créer un.

#### Scenario: Boutons d'une table
- **WHEN** dans une application d'essai, une telle liste est montrée en table, et que l'on sélectionne une ligne
- **THEN** la table n'a pas de bouton « Supprimer », et garde ses boutons d'ajout

#### Scenario: Objet vidé
- **WHEN** dans une telle table à une ligne par objet désigné, on décoche la seule case d'une ligne, puis que l'on applique
- **THEN** la liste a toujours l'objet de cette ligne, qui n'a plus que sa cible

#### Scenario: Ligne sans objet
- **WHEN** l'on coche une case d'une ligne, et qu'une autre ligne n'a pas d'objet, puis que l'on applique
- **THEN** la liste a un objet de plus, et non deux

### Requirement: Hauteur des lignes d'un contenu en table
Les lignes d'un contenu en table SHALL avoir la hauteur que donnent ses options, comme celles d'une vue table (voir « Hauteur des lignes » de `table-view`). Dans une table dont les cellules se modifient, cette hauteur SHALL être un minimum : une ligne reste assez haute pour ses champs et pour ses zones de texte. Dans une ligne plus haute que ses champs, ils SHALL être centrés en hauteur, comme l'icône de l'objet ; si c'est une zone de texte qui l'agrandit, ils SHALL être à la hauteur de sa première ligne.

#### Scenario: Table en textes aux grandes lignes
- **WHEN** dans un test sans écran, la section table des lignes déclare `"rowHeight": "large"`, et que leur table est en textes
- **THEN** ses lignes ont 36 points de haut

#### Scenario: Table modifiable
- **WHEN** dans un test sans écran, les cellules de cette table se modifient, et que sa section déclare `normal` puis `large`
- **THEN** ses lignes ont la hauteur de leurs champs, puis 36 points

#### Scenario: Champs d'une grande ligne
- **WHEN** dans un test sans écran, les cellules de cette table se modifient, et que sa section déclare `large`
- **THEN** le champ et la case à cocher d'une ligne sont au milieu de sa hauteur

### Requirement: Voisins comptés une fois par modification
Dans un contenu montré en table ou en arbre, une condition d'icône ou de style qui compare un objet à ses voisins (`Unique`, voir `conditions`) SHALL compter leurs valeurs une seule fois entre deux modifications du document ou de la copie de travail, quel que soit le nombre d'images dessinées. Après une modification, la première image SHALL montrer le résultat des valeurs nouvelles. Le programme de mesure de la table SHALL donner le temps des styles d'une page de lignes d'un tel contenu, pour une image qui suit la première.

#### Scenario: Images sans modification
- **WHEN** un contenu en table dont une règle de style est la négation de `Unique` sur `nom` est dessiné plusieurs fois, puis filtré, sans modification
- **THEN** les valeurs des voisins ne sont comptées qu'une fois

#### Scenario: Nom rendu double puis annulé
- **WHEN** on tape dans une cellule le nom d'une autre ligne, puis qu'on annule la copie
- **THEN** les deux lignes ont le style après la saisie, et aucune après l'annulation

#### Scenario: Document modifié ailleurs
- **WHEN** une autre vue donne à un objet du contenu le nom d'un autre
- **THEN** les deux lignes ont le style à l'image suivante
