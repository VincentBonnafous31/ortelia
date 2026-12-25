## ADDED Requirements

### Requirement: Contenu en colonnes
Dans un contenu en table, un champ au widget `ContentColumns` SHALL donner une colonne par objet du document que sa référence `by` peut désigner, dans l'ordre du document, d'en-tête le libellé de cet objet. Un objet sans identifiant, ou dont le nom désigne aussi un autre objet, SHALL NOT avoir de colonne. La cellule d'une ligne SHALL montrer l'attribut `value` de l'objet de son contenu qui désigne l'objet de la colonne, et être vide s'il n'y en a pas. Les objets de ce contenu n'ont pas de ligne. Ailleurs que dans une table, ce contenu SHALL se montrer en lignes, comme sans widget.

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
Un contenu en table dont le widget déclare `"filter": true` SHALL avoir un filtre de texte, de la même règle que celui d'une table (voir `table-view`), appliqué aux textes de ses cellules. Le filtre SHALL NOT changer la copie de travail. Une ligne modifiée SHALL rester montrée jusqu'au changement suivant du filtre. Ajouter une ligne SHALL effacer le filtre et montrer la ligne ajoutée. Tant qu'un filtre est saisi, les boutons qui déplacent une ligne SHALL être désactivés. Le nombre de lignes montrées et leur nombre total SHALL être donnés à côté du filtre.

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
Un contenu en table SHALL avoir au plus une ligne sélectionnée, mise en évidence : celle où l'on clique, celle dont une cellule prend le focus, ou celle qu'on vient d'ajouter. La sélection SHALL NOT changer la copie de travail, et SHALL être possible dans une source en lecture seule. Appliquer SHALL la garder. Elle SHALL s'effacer quand un autre objet est montré, et une ligne que le filtre cache SHALL NOT compter comme sélectionnée.

#### Scenario: Clic dans une cellule
- **WHEN** dans un test sans écran, on clique dans le texte d'une cellule de la seconde ligne
- **THEN** la seconde ligne est sélectionnée, la cellule a le focus, et les boutons Appliquer et Annuler restent désactivés

#### Scenario: Sélection gardée
- **WHEN** l'on modifie le texte de la ligne sélectionnée, puis applique
- **THEN** la même ligne est sélectionnée

#### Scenario: Ligne sélectionnée cachée
- **WHEN** la ligne sélectionnée ne convient pas au filtre que l'on tape
- **THEN** aucune ligne n'est sélectionnée, et le bouton Supprimer est désactivé ; elle l'est à nouveau quand on vide le filtre

### Requirement: Boutons d'un contenu en table
Un contenu en table SHALL avoir ses boutons au-dessus de lui : un bouton d'ajout par classe concrète acceptée, nommé par elle (`+ Ajouter` s'il n'y en a qu'une), « Supprimer » et, pour une référence ordonnée seulement, « Monter » et « Descendre ». Les trois derniers SHALL agir sur la ligne sélectionnée, et être désactivés sans elle. Les boutons d'ajout SHALL être désactivés quand la liste est pleine. Une ligne SHALL NOT avoir de bouton. Dans une source en lecture seule, ou sans objet montré, il n'y a aucun bouton. Après une suppression, la ligne suivante SHALL être sélectionnée, ou la précédente si c'était la dernière.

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
Un clic sur l'en-tête d'une colonne SHALL trier un contenu en table par cette colonne : ordre croissant, puis décroissant, puis celui du document, selon la règle de comparaison d'une table (voir `table-view`), les cellules vides en dernier dans les deux sens. Seule une référence sans ordre (`"ordered": false`) SHALL se trier. Le tri SHALL NOT changer la copie de travail ni l'ordre enregistré. Une ligne modifiée SHALL garder sa place jusqu'au clic suivant.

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

## MODIFIED Requirements

### Requirement: Contenu en table
Un champ de contenu au widget `ContentTable` SHALL montrer son contenu en table : une ligne d'en-têtes, puis une ligne par objet, dans l'ordre du document. Les colonnes SHALL être les champs des formulaires des classes concrètes acceptées, dans l'ordre du modèle puis des champs, chacune sous le libellé de son champ. Deux champs de classes différentes qui montrent la même propriété, ou qui déclarent la même clé de libellé, SHALL partager une colonne. Une cellule dont la classe de la ligne n'a pas le champ SHALL rester vide. Une ligne n'a ni liste des classes ni libellé de champ. Une liste vide montre ses en-têtes et ses boutons d'ajout.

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

### Requirement: Affichage d'un contenu en table
L'interface SHALL dessiner un contenu en table comme la table de la fenêtre : des en-têtes fixes, des colonnes séparées que l'on élargit à la souris, une ligne sur deux teintée. Il SHALL occuper toute la largeur du formulaire, son libellé au-dessus de lui sur la ligne de ses boutons. Ses colonnes SHALL se partager cette largeur : elles se rapprochent de leur largeur minimale avant que la table ne défile sur le côté. Une table plus haute que ce qui reste du formulaire visible sous son bord haut SHALL se limiter à cette place, et ses lignes défiler seules sous leurs en-têtes ; seules les lignes visibles SHALL être dessinées. Une cellule SHALL montrer sa valeur sans cadre tant qu'elle n'a pas le focus ; un clic SHALL y ouvrir la saisie, et Tab passer à la cellule suivante que l'on peut saisir, à la ligne suivante au bout de la ligne. L'interface SHALL NOT calculer les colonnes, les cellules masquées, l'ordre des lignes ni l'état des boutons.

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
