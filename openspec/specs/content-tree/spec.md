# content-tree Specification

## Purpose

Montrer et modifier en arbre, dans un formulaire, une liste d'objets qui en contiennent d'autres : choisir un nœud, régler son objet sous l'arbre, en ajouter, en retirer et les ranger, sans rien changer au document avant Appliquer.

## Requirements

### Requirement: Contenu en arbre
Un champ de contenu au widget `ContentTree` SHALL montrer, sous son libellé, un nœud par objet de sa liste, dans l'ordre de la liste, et sous chaque nœud les objets que son arbre montre : les enfants déclarés par la section `tree` de sa classe, dans le jeu de présentations de la vue, ou à défaut ceux de toutes ses références de contenance (voir `tree-view`). Chaque nœud SHALL avoir l'icône et le libellé de son objet, lus dans la copie de travail. Sans objet montré, l'arbre SHALL être vide.

#### Scenario: Éléments du formulaire de l'annuaire
- **WHEN** l'annuaire est en mode design, et que l'on montre l'onglet « Formulaire » de `Présentation : Personne`
- **THEN** l'arbre montre les éléments du formulaire dans l'ordre de `app.json`, le groupe `Identité` déplié, avec ses champs un niveau plus bas

#### Scenario: Libellé avant Appliquer
- **WHEN** l'on change le chemin du champ sélectionné en `notes`, sans appliquer
- **THEN** son nœud devient `Champ : notes`, et le document n'a pas changé

#### Scenario: Conteneur sans enfant
- **WHEN** l'arbre montre un groupe sans élément
- **THEN** son nœud n'a pas de triangle

### Requirement: Nœuds pliés d'un contenu en arbre
Les nœuds SHALL être dépliés au départ. Un clic sur le triangle d'un nœud, ou un double-clic sur sa ligne, SHALL le replier ou le déplier. Les nœuds repliés SHALL le rester tant que le formulaire montre le même objet, copie du contenu et Appliquer compris. Replier un nœud qui contient le nœud sélectionné SHALL le sélectionner à sa place.

#### Scenario: Groupe replié gardé
- **WHEN** l'on replie le groupe `Identité`, change le libellé d'un champ hors de ce groupe, puis applique
- **THEN** le groupe est toujours replié

#### Scenario: Sélection dans un nœud replié
- **WHEN** un champ du groupe `Identité` est sélectionné, et que l'on replie ce groupe
- **THEN** le groupe est sélectionné

### Requirement: Nœud sélectionné et ses réglages
Un clic sur une ligne SHALL sélectionner son nœud, un seul à la fois ; les flèches SHALL déplacer la sélection, replier et déplier, comme dans un arbre de la fenêtre. Quand l'arbre est dans un widget `ContentWithForm`, SHALL se montrer à côté de lui, sous lui ou à sa droite, le formulaire complet de l'objet sélectionné, comme celui d'un contenu au widget `ContentForm`, sans les contenus que l'arbre montre déjà. Un arbre seul n'a rien d'autre que ses nœuds. Sans nœud sélectionné, un texte, à la place de ce formulaire, SHALL inviter à en choisir un. La sélection SHALL être gardée par Appliquer et par Annuler, si son objet existe encore. La saisie en cours SHALL être lue avant que la sélection change.

#### Scenario: Champ sélectionné
- **WHEN** l'on clique sur le nœud `Champ : prenom`
- **THEN** ses réglages se montrent sous l'arbre : chemin, libellé, widget, cellules et condition

#### Scenario: Groupe sélectionné
- **WHEN** l'on clique sur le nœud du groupe `Identité`
- **THEN** ses réglages montrent son titre et sa grille, et non ses éléments

#### Scenario: Aucune sélection
- **WHEN** aucun nœud n'est sélectionné
- **THEN** un texte sous l'arbre invite à choisir un élément

#### Scenario: Sélection gardée par Appliquer
- **WHEN** l'on change le chemin du deuxième champ d'un groupe, puis que l'on applique
- **THEN** ce champ est toujours sélectionné, et ses réglages montrés

#### Scenario: Saisie en cours
- **WHEN** l'on tape un chemin dans les réglages d'un champ, puis que l'on clique sur un autre nœud
- **THEN** le chemin tapé est gardé dans la copie de travail

#### Scenario: Deux objets de même classe
- **WHEN** deux groupes ont chacun une table de colonnes, que l'on y sélectionne la deuxième ligne du premier, puis que l'on sélectionne le second groupe
- **THEN** aucune ligne de la table du second n'est sélectionnée

#### Scenario: Arbre seul
- **WHEN** un champ a pour widget `ContentTree`, et que l'on sélectionne un nœud
- **THEN** le nœud est surligné, et rien ne se montre sous l'arbre

### Requirement: Place d'un objet ajouté
La place d'un objet d'une classe donnée SHALL être la première qui l'accepte parmi : la fin de la liste que montre le nœud sélectionné ; juste après ce nœud, dans sa liste ; juste après chacun de ses ancêtres, du plus proche au plus lointain. Sans nœud sélectionné, elle SHALL être la fin du contenu. Une liste pleine n'accepte rien.

#### Scenario: Dans un groupe
- **WHEN** le groupe `Identité` est sélectionné, et que l'on ajoute un champ
- **THEN** il est le dernier élément de ce groupe

#### Scenario: Après un champ
- **WHEN** le premier champ d'un groupe est sélectionné, et que l'on ajoute un séparateur
- **THEN** il est le deuxième élément du groupe

#### Scenario: Onglet depuis un champ
- **WHEN** un champ du premier onglet d'un élément `Tabs` est sélectionné, et que l'on ajoute un onglet
- **THEN** il vient juste après le premier onglet

#### Scenario: Champ depuis un élément `Tabs`
- **WHEN** un élément `Tabs` est sélectionné, et que l'on ajoute un champ
- **THEN** il vient juste après cet élément, et non dans un onglet

### Requirement: Boutons d'un contenu en arbre
Au-dessus de l'arbre, ou à sa gauche (voir « Boutons en colonne » de `form-contents`), un bouton « Ajouter » SHALL proposer dans un menu les classes concrètes qui ont une place, ou ajouter directement s'il n'y en a qu'une. L'objet ajouté SHALL recevoir les valeurs par défaut de sa classe et devenir le nœud sélectionné, ses ancêtres dépliés. « Supprimer » SHALL retirer le nœud sélectionné avec son contenu, sans boîte de confirmation, et sélectionner celui qui prend sa place, sinon le précédent, sinon son conteneur. Les boutons sans effet, et tous pour une source en lecture seule, SHALL être désactivés.

#### Scenario: Classes proposées
- **WHEN** aucun nœud n'est sélectionné dans l'arbre d'un formulaire
- **THEN** « Ajouter » propose un champ, un groupe, un séparateur, un texte et des onglets, mais pas un onglet seul

#### Scenario: Groupe supprimé puis rendu
- **WHEN** l'on supprime le groupe `Identité`, puis que l'on clique sur Annuler
- **THEN** le groupe et ses champs sont revenus

#### Scenario: Dernier élément d'un groupe supprimé
- **WHEN** l'on supprime le seul élément d'un groupe
- **THEN** le groupe est sélectionné

#### Scenario: Lecture seule
- **WHEN** l'objet montré vient d'une source en lecture seule
- **THEN** les boutons sont désactivés, et un nœud se sélectionne

#### Scenario: Boutons à gauche
- **WHEN** dans un test sans écran, l'arbre des éléments d'un formulaire déclare `"buttons": "left"`
- **THEN** « Ajouter », « Supprimer », « Monter », « Descendre », « Entrer » et « Sortir » sont l'un sous l'autre à gauche de l'arbre, et le bouton de `fill` reste au-dessus de lui

### Requirement: Déplacer un nœud
« Monter » et « Descendre » SHALL déplacer le nœud sélectionné d'un rang dans sa liste, si elle est ordonnée. « Entrer » SHALL le mettre à la fin du nœud précédent de sa liste, ou, si celui-ci ne l'accepte pas, à la fin de son dernier enfant, et ainsi de suite. « Sortir » SHALL le mettre juste après le plus proche de ses ancêtres dont la liste l'accepte. Le nœud SHALL garder son contenu, ses références et la sélection. Un déplacement impossible SHALL avoir son bouton désactivé.

#### Scenario: Champ entré dans un groupe
- **WHEN** un champ suit le groupe `Identité`, et que l'on clique sur « Entrer »
- **THEN** il est le dernier élément du groupe, toujours sélectionné

#### Scenario: Champ entré dans un onglet
- **WHEN** un champ suit un élément `Tabs` de deux onglets, et que l'on clique sur « Entrer »
- **THEN** il est le dernier élément du second onglet

#### Scenario: Champ sorti d'un onglet
- **WHEN** un champ d'un onglet est sélectionné, et que l'on clique sur « Sortir »
- **THEN** il vient juste après l'élément `Tabs`

#### Scenario: Onglet qui ne peut pas sortir
- **WHEN** un onglet d'un élément `Tabs` placé au premier niveau est sélectionné
- **THEN** « Sortir » est désactivé

#### Scenario: Groupe déplacé avec son contenu
- **WHEN** l'on fait entrer dans un onglet un groupe de trois champs, dont l'un a un libellé choisi, puis que l'on applique
- **THEN** le groupe a ses trois champs dans leur ordre, et le même libellé

### Requirement: Objets manquants
Un widget `ContentTree` qui déclare `fill` (voir `app-config`) SHALL avoir un bouton au libellé déclaré. Un clic SHALL ajouter un objet de la classe déclarée par réponse d'un seul nom que son sélecteur propose et qu'aucun objet de cette classe, à n'importe quelle profondeur de l'arbre, n'a pour valeur de l'attribut déclaré, cet attribut recevant la réponse. Les objets SHALL être ajoutés dans l'ordre du sélecteur, à la suite, à la place d'un objet ajouté. Le bouton SHALL être désactivé quand il n'en manque aucun, ou que le sélecteur n'a pas de point de départ.

#### Scenario: Formulaire neuf
- **WHEN** dans une copie de l'annuaire en mode design, on coche la case `Formulaire` d'une présentation neuve de `Personne`, puis que l'on clique sur « Champs manquants »
- **THEN** l'arbre a un champ par attribut de `Personne`, dans l'ordre du modèle, et le bouton est désactivé

#### Scenario: Champs déjà là
- **WHEN** le formulaire de `Personne` montre tous ses attributs, certains dans un groupe, sauf `notes`, et que l'on clique sur ce bouton
- **THEN** le seul champ ajouté est `notes`

#### Scenario: Attributs hérités
- **WHEN** la classe de la présentation hérite d'une classe qui a l'attribut `code`
- **THEN** le champ `code` est ajouté, avant ceux de la classe elle-même

#### Scenario: Dans le groupe sélectionné
- **WHEN** un groupe vide est sélectionné, et que l'on clique sur ce bouton
- **THEN** les champs ajoutés sont dans ce groupe

#### Scenario: Présentation sans classe
- **WHEN** la présentation n'a pas encore de classe
- **THEN** le bouton est désactivé

### Requirement: Problèmes d'un contenu en arbre
Un nœud SHALL porter la marque du problème le plus grave de son objet et de ce qu'il contient, qu'il soit déplié ou non. Les problèmes de l'objet sélectionné SHALL encadrer ses champs, et ceux de tous les nœuds compter dans le bandeau et marquer le titre de l'onglet. Un problème du contenu entier SHALL encadrer l'arbre.

#### Scenario: Erreur dans un groupe
- **WHEN** le chemin d'un champ du groupe `Identité` devient `inconnu`, appliqué, et que l'on replie le groupe
- **THEN** le nœud du groupe porte la marque d'erreur, comme le titre de l'onglet « Formulaire »

#### Scenario: Élément `Tabs` sans onglet
- **WHEN** l'on ajoute un élément `Tabs` et que l'on applique
- **THEN** son nœud porte la marque d'erreur, avec le message de la liste vide dans le bandeau

### Requirement: Contenu en arbre dans une ligne
Dans la ligne d'un contenu montré en lignes, un champ au widget `ContentTree` SHALL se montrer en lignes, comme sans widget.

#### Scenario: Objet montré en ligne
- **WHEN** la classe d'un objet montré dans une ligne de contenu a un formulaire dont un champ a le widget `ContentTree`
- **THEN** ses objets se montrent en lignes, sous cette ligne

### Requirement: Affichage d'un contenu en arbre
L'interface SHALL dessiner les nœuds comme ceux d'un arbre de la fenêtre, dans une zone qui défile seule. Avec une fiche, cette zone SHALL avoir la taille que donne `form-contents` (« Place de la fiche ») ; sans fiche, la hauteur de ses lignes, au plus ce qui reste de la partie visible du formulaire, ou dix lignes s'il en reste moins. Le nœud d'un objet ajouté ou reçu SHALL être amené dans la partie visible, une fois. Un clic sur une ligne, un triangle ou un bouton SHALL produire l'intention correspondante.

#### Scenario: Clic sur une ligne
- **WHEN** dans un test sans écran, on clique sur la ligne d'un groupe, puis sur son triangle
- **THEN** l'interface émet la sélection de ce nœud, puis son repli

#### Scenario: Long formulaire
- **WHEN** l'arbre a cinquante nœuds et une fiche dessous, et que l'on sélectionne un nœud
- **THEN** les premiers réglages de ce nœud se voient dessous

#### Scenario: Place laissée libre
- **WHEN** l'arbre a cinquante nœuds, et que l'on sélectionne un nœud qui a peu de réglages, puis un autre qui en a beaucoup
- **THEN** l'arbre garde sa hauteur, et chaque ligne sa place

### Requirement: Déplacer un nœud à la souris
Un nœud d'un contenu en arbre SHALL pouvoir être glissé et déposé à une autre place du même arbre, avec son contenu et ses références, dans la copie de travail seulement. Le nœud déposé SHALL devenir le nœud sélectionné, ses ancêtres dépliés ; la saisie en cours SHALL être lue avant le déplacement. Commencer un geste SHALL NOT changer la sélection. Un geste abandonné (Échap, ou bouton relâché hors d'une place possible) SHALL NOT rien changer. Dans une source en lecture seule, et sur un écran tactile, où le doigt fait défiler les lignes, un nœud SHALL NOT se glisser.

#### Scenario: Champ déposé dans un groupe
- **WHEN** l'on dépose le champ `notes` sur le milieu du groupe `Identité`
- **THEN** il est le dernier élément du groupe, il est sélectionné, et le document n'a pas changé

#### Scenario: Groupe déplacé avec son contenu
- **WHEN** l'on dépose dans un onglet un groupe de trois champs, dont l'un a un libellé choisi, puis que l'on applique
- **THEN** l'onglet contient le groupe, avec ses trois champs dans leur ordre et le même libellé

#### Scenario: Annuler après un dépôt
- **WHEN** l'on dépose un champ dans un groupe, puis que l'on clique sur Annuler
- **THEN** le champ est revenu à sa place

#### Scenario: Saisie en cours
- **WHEN** l'on tape un chemin dans les réglages d'un champ, puis que l'on dépose un autre nœud
- **THEN** le chemin tapé est gardé dans la copie de travail

#### Scenario: Lecture seule
- **WHEN** l'objet montré vient d'une source en lecture seule
- **THEN** aucune place n'est proposée pour ses nœuds

### Requirement: Place désignée par le pointeur
La place SHALL dépendre de la ligne sous le pointeur, de la hauteur dans cette ligne et, sous la dernière ligne d'un nœud, du niveau. Sur un nœud qui accepte le nœud glissé, le quart haut SHALL désigner la place avant lui, le quart bas celle d'après, et le reste la fin de son contenu ; sur un autre, chaque moitié SHALL désigner la place avant ou après. Sous un nœud déplié qui a des enfants, la place d'après SHALL être celle qui précède son premier enfant. Sous le dernier nœud visible d'un ou de plusieurs ancêtres, la place SHALL être après celui, du nœud à ces ancêtres, dont le retrait est le plus proche à gauche du pointeur ; si celui-ci n'accepte pas le nœud glissé, après le plus proche qui l'accepte, vers la racine d'abord.

Une place SHALL être refusée si la liste n'accepte pas la classe du nœud ou est pleine, si elle est dans le nœud glissé lui-même, ou si le nœud y est déjà. Une liste sans ordre SHALL n'accepter qu'un nœud venu d'une autre liste.

#### Scenario: Entre deux champs
- **WHEN** l'on dépose le champ `notes` sur le quart haut du champ `prenom` d'un groupe
- **THEN** il est dans ce groupe, juste avant `prenom`

#### Scenario: Avant le premier enfant
- **WHEN** l'on dépose un champ sur le quart bas du groupe `Identité`, déplié
- **THEN** il est le premier élément du groupe

#### Scenario: Après un groupe déplié
- **WHEN** un groupe déplié est le dernier élément du formulaire, et que l'on dépose un champ sous son dernier champ, le pointeur au retrait du groupe
- **THEN** le champ est après le groupe, au premier niveau

#### Scenario: Au niveau du dernier champ
- **WHEN** dans le même cas, le pointeur est au retrait du dernier champ
- **THEN** le champ est le dernier élément du groupe

#### Scenario: Champ sur un élément `Tabs`
- **WHEN** l'on glisse un champ sur un élément `Tabs`, qui n'accepte que des onglets
- **THEN** les places proposées sont avant lui, ou après lui s'il est replié ; jamais directement dans sa liste d'onglets

#### Scenario: Groupe dans lui-même
- **WHEN** l'on glisse un groupe sur l'un de ses champs
- **THEN** aucune place n'est proposée

#### Scenario: Place actuelle
- **WHEN** l'on glisse un champ sur le quart haut de celui qui le suit
- **THEN** aucune place n'est proposée, et le dépôt ne change rien

### Requirement: Affichage d'un déplacement à la souris
Pendant un geste, l'interface SHALL montrer la place que donne la présentation : un trait entre deux lignes, qui commence au retrait du niveau de la place, ou un cadre autour du nœud qui recevra le nœud glissé. Sans place, elle SHALL NOT rien montrer et SHALL donner au pointeur la forme d'un refus. La ligne du nœud glissé SHALL être atténuée. L'arbre SHALL défiler quand le pointeur est près de son bord haut ou bas, et garder sa hauteur jusqu'à la fin du geste. L'interface SHALL NOT décider elle-même si une place est possible. Un clic sans mouvement SHALL sélectionner la ligne, comme avant.

#### Scenario: Dépôt dans un test sans écran
- **WHEN** l'on presse le bouton sur un nœud, que l'on déplace le pointeur sur le milieu d'un groupe, puis que l'on relâche
- **THEN** l'interface émet une seule intention, le déplacement de ce nœud dans ce groupe, et aucune sélection

#### Scenario: Échap
- **WHEN** l'on appuie sur Échap pendant un geste, puis que l'on relâche le bouton
- **THEN** aucune intention n'est émise

#### Scenario: Long arbre
- **WHEN** un arbre de cinquante nœuds défile, et que l'on tient un nœud près de son bord bas
- **THEN** l'arbre défile vers le bas, et le nœud peut être déposé sur une ligne qui n'était pas visible au début du geste

#### Scenario: Clic simple
- **WHEN** l'on clique sur une ligne sans bouger le pointeur
- **THEN** l'interface émet la sélection de ce nœud, et aucun déplacement
