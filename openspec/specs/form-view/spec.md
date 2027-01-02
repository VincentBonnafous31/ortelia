# form-view Specification

## Purpose

Montrer un objet dans un formulaire : une hiérarchie de champs, de groupes, de séparateurs et de textes, placés dans une grille, décrite par la présentation de la classe ou déduite du modèle, avec un widget par type d'attribut, en lecture seule.

## Requirements

### Requirement: Vue formulaire
Une vue dont le widget est `Form` SHALL montrer le formulaire de la classe que déclare ce widget ou, s'il n'en déclare pas, celui de la classe de l'objet montré. Tant qu'elle ne montre aucun objet, une vue qui déclare sa classe SHALL montrer ce formulaire vide, et une vue sans classe SHALL montrer, à la place d'un formulaire, un texte qui invite à sélectionner un objet, dans la langue courante.

#### Scenario: Vue de droite de l'annuaire
- **WHEN** la présentation est créée, sans interface et sans état de session, pour `test-data/annuaire`
- **THEN** la vue `proprietes` est une vue formulaire de la classe `Personne`, sans objet montré

#### Scenario: Vue sans classe et sans objet
- **WHEN** une vue formulaire sans classe déclarée ne montre aucun objet
- **THEN** elle ne montre ni libellé, ni widget, mais le texte `Sélectionnez un objet pour voir ses propriétés`

### Requirement: Formulaire de la présentation
Le formulaire d'une classe SHALL être celui de la classe la plus proche, la classe elle-même puis ses classes mères, qui déclare un formulaire (voir `class-presentations`). Ses éléments SHALL être ceux de `form`, dans leur ordre.

#### Scenario: Formulaire de l'annuaire
- **WHEN** la présentation est créée pour `test-data/annuaire`
- **THEN** le formulaire de `Personne` contient, dans l'ordre :
  - le groupe `personne-identite`, qui contient les champs `nom`, `prenom` et `date_naissance` ;
  - les champs `nombre_enfants`, `taille`, `contact_autorise`, `situation` et `inscription` ;
  - un séparateur ;
  - le champ `notes`, en zone de texte.

#### Scenario: Formulaire hérité
- **WHEN** une vue formulaire montre la classe `Employe`, sous-classe de `Personne`, sans présentation, et que la présentation de `Personne` déclare un formulaire
- **THEN** la vue montre le formulaire de `Personne`

#### Scenario: Formulaire hérité malgré une présentation sans formulaire
- **WHEN** une vue formulaire montre la classe `Employe`, sous-classe de `Personne`, dont la présentation ne déclare qu'une table, et que la présentation de `Personne` déclare un formulaire
- **THEN** la vue montre le formulaire de `Personne`

### Requirement: Formulaire déduit du modèle
Si ni la classe ni aucune de ses classes mères ne déclare de formulaire, le formulaire SHALL avoir un champ par attribut de la classe, hérités compris, dans l'ordre du modèle (attributs des classes mères d'abord), puis un champ par référence non contenante de la classe, héritées comprises, dans l'ordre du modèle, chacun avec le widget par défaut de son type, dans une grille de deux colonnes : la première sans poids, pour les libellés, la seconde de poids 1, pour les widgets. Les références de contenance n'ont pas de champ.

#### Scenario: Annuaire sans formulaire
- **WHEN** la présentation de `Personne` ne déclare pas de formulaire
- **THEN** le formulaire a neuf champs, `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription` et `notes`, chacun sur sa ligne, son libellé en colonne 0 et son widget en colonne 1

#### Scenario: Classe du métamodèle
- **WHEN** l'éditeur de modèles montre un objet `Class`, dont la présentation ne déclare pas de formulaire
- **THEN** le formulaire a les champs `name`, `abstract`, `qualified`, puis `superClass`, et aucun champ pour les références de contenance `attributes`, `references` et `constraints`

### Requirement: Widget par défaut
Un champ sans widget déclaré SHALL recevoir le widget par défaut du type de son attribut : `TextField` pour un texte, `NumberField` pour un entier ou un décimal, `CheckBox` pour un booléen, `ComboBox` pour un énuméré, `DateField` pour une date et `DateTimeField` pour une date-heure. Le champ d'un attribut à plusieurs valeurs SHALL recevoir `TextField`, non modifiable, qui montre le texte de la liste (voir `value-formats`). Le champ d'une référence non contenante simple SHALL recevoir `ComboBox`, celui d'une référence non contenante multiple `TextField`, non modifiable (voir `object-references`).

#### Scenario: Widgets de l'annuaire déduit
- **WHEN** la présentation de `Personne` ne déclare pas de formulaire
- **THEN** les champs ont pour widgets :
  - `TextField` pour `nom`, `prenom` et `notes` ;
  - `DateField` pour `date_naissance` ;
  - `NumberField` pour `nombre_enfants` et `taille` ;
  - `CheckBox` pour `contact_autorise` ;
  - `ComboBox` pour `situation` ;
  - `DateTimeField` pour `inscription`.

#### Scenario: Widget d'une référence
- **WHEN** l'éditeur de modèles montre un objet `Attribute`
- **THEN** le champ `type` a le widget `ComboBox`

#### Scenario: Widget d'une référence multiple
- **WHEN** dans une application d'essai, le formulaire déduit d'un article montre sa référence multiple `uses`
- **THEN** le champ `uses` a le widget `TextField`

#### Scenario: Widget d'une liste de valeurs
- **WHEN** le formulaire déduit d'une station montre `tags`, de valeurs `cote` et `vent`
- **THEN** le champ `tags` a le widget `TextField`, montre `cote, vent`, et n'est pas modifiable

#### Scenario: Liste gardée par le formulaire
- **WHEN** dans ce formulaire, on change le nom de la station et applique
- **THEN** ses `tags` sont inchangés

### Requirement: Cellules d'un champ
Un champ SHALL occuper deux cellules de la grille de son conteneur, dans cet ordre : son libellé, puis son widget. Chacune SHALL avoir sa propre mise en page (étendue, nouvelle ligne), d'étendue 1 par défaut.

#### Scenario: Libellé et widget côte à côte
- **WHEN** un champ sans mise en page est le premier élément d'une grille de deux colonnes
- **THEN** son libellé est en ligne 0 colonne 0, et son widget en ligne 0 colonne 1

#### Scenario: Notes sous leur libellé
- **WHEN** la présentation est créée pour `test-data/annuaire`
- **THEN** dans la grille du formulaire de `Personne`, le libellé de `notes` occupe les colonnes 0 et 1 d'une ligne, et sa zone de texte les colonnes 0 et 1 de la ligne suivante, la dernière de la grille

### Requirement: Cellule d'un groupe, d'un séparateur, d'un texte
Un groupe, un séparateur et un texte SHALL occuper chacun une cellule de la grille de leur conteneur. Sans étendue déclarée, un groupe ou un séparateur SHALL occuper toute la ligne, et un texte une colonne. Un groupe SHALL avoir sa propre grille pour ses éléments, de colonnes `[0, 1]` (sans poids, puis de poids 1) par défaut.

#### Scenario: Groupe de l'annuaire
- **WHEN** la présentation est créée pour `test-data/annuaire`
- **THEN** le groupe `personne-identite` occupe les colonnes 0 et 1 de la ligne 0 du formulaire, et sa grille, de deux colonnes, place `nom`, `prenom` et `date_naissance` sur ses lignes 0 à 2

#### Scenario: Deux groupes côte à côte
- **WHEN** un formulaire de quatre colonnes a deux groupes d'étendue 2
- **THEN** les deux groupes sont sur la ligne 0, l'un sur les colonnes 0 et 1, l'autre sur les colonnes 2 et 3

#### Scenario: Séparateur
- **WHEN** la présentation est créée pour `test-data/annuaire`
- **THEN** le séparateur occupe à lui seul une ligne du formulaire, entre le champ `inscription` et le libellé de `notes`

### Requirement: Libellé d'un champ
Le libellé d'un champ SHALL être celui de son attribut, cherché comme l'en-tête d'une colonne (voir `labels`), ou, si le champ déclare la clé d'un texte (`label`), ce texte. Si l'attribut a une unité, celle qui est affichée (voir `units`) SHALL suivre le libellé entre parenthèses, par son symbole.

#### Scenario: Libellé avec unité
- **WHEN** l'attribut `taille`, d'unité `m`, a pour libellé `Taille`
- **THEN** le libellé de son champ est `Taille (m)`

#### Scenario: Clé déclarée par le champ
- **WHEN** un champ de `nom` déclare la clé `personne-nom-usage`, de texte français `Nom d'usage`
- **THEN** le libellé du champ est `Nom d'usage`

#### Scenario: Libellé dans l'unité affichée
- **WHEN** l'attribut `mini`, d'unité `degC`, a pour libellé `Minimum`
- **THEN** le libellé de son champ est `Minimum (°C)`, et `Minimum (K)` quand les températures s'affichent en `K`

### Requirement: Titre d'un groupe et texte fixe
Le titre d'un groupe et un texte fixe SHALL être le texte de leur clé dans la langue courante, ou `#clé#` s'il n'en a pas. Un groupe sans clé SHALL NOT avoir de titre.

#### Scenario: Titre du groupe de l'annuaire
- **WHEN** la langue courante est `fr`, et que `personne-identite` a pour texte `Identité`
- **THEN** le titre du groupe est `Identité`

#### Scenario: Texte sans libellé
- **WHEN** un texte fixe a la clé `personne-aide`, sans texte en français
- **THEN** il affiche `#personne-aide#`

### Requirement: Valeurs de l'objet montré
Le widget d'un champ SHALL montrer la valeur de son attribut dans la copie de travail de l'objet montré (voir `form-editing`), identique à l'objet tant qu'elle n'est pas modifiée, formatée selon les règles de `value-formats`, avec le format de date du widget s'il en déclare un et s'il est réversible, sinon avec le format par défaut de la langue. Une zone de texte SHALL garder les sauts de ligne de la valeur.

#### Scenario: Personne Dupont
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`, la langue courante étant `fr`
- **THEN** les valeurs affichées sont :
  - `Dupont` pour `nom`, et `Marie` pour `prenom` ;
  - `12 mars 1985` pour `date_naissance`, au format `d MMMM yyyy` de son champ ;
  - `2` pour `nombre_enfants`, et `1,68` pour `taille` ;
  - `15/01/2024 09:30:00` pour `inscription`.

#### Scenario: Notes sur plusieurs lignes
- **WHEN** l'objet montré a pour `notes` `Ligne 1\nLigne 2`, dans une zone de texte
- **THEN** la zone de texte affiche deux lignes, `Ligne 1` puis `Ligne 2`

#### Scenario: Texte sur une ligne
- **WHEN** l'objet montré a pour `notes` `Ligne 1\nLigne 2`, dans un `TextField`
- **THEN** le champ affiche `Ligne 1 Ligne 2`

#### Scenario: Format de date non réversible
- **WHEN** la langue courante est `fr`, et que le champ `date_naissance` de `Dupont` a pour format `MMMM yyyy`, sans jour
- **THEN** le champ affiche `12/03/1985`, au format par défaut du français

### Requirement: Booléen dans une case
Une case à cocher SHALL être cochée pour vrai et décochée pour faux. Pour un attribut sans valeur, elle SHALL être dans l'état indéterminé.

#### Scenario: Contact autorisé
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** la case de `contact_autorise` est cochée

#### Scenario: Booléen absent
- **WHEN** l'objet montré n'a pas de valeur pour `contact_autorise`
- **THEN** sa case est dans l'état indéterminé

### Requirement: Énuméré en liste ou en boutons radio
Une liste déroulante (`ComboBox`) SHALL montrer le libellé du littéral de la valeur. Des boutons radio (`RadioGroup`) SHALL présenter un bouton par littéral, dans l'ordre de l'énuméré, chacun avec son libellé, et seul le bouton du littéral de la valeur SHALL être choisi. Pour un attribut sans valeur, la liste SHALL être vide, et aucun bouton SHALL NOT être choisi.

#### Scenario: Situation en liste
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`, la langue courante étant `fr`
- **THEN** la liste de `situation` montre `Marié(e)`

#### Scenario: Situation en boutons radio
- **WHEN** un champ `RadioGroup` de `situation` montre la personne `Dupont`, la langue courante étant `fr`
- **THEN** il a cinq boutons, `Célibataire`, `Marié(e)`, `Pacsé(e)`, `Divorcé(e)` et `Veuf, veuve`, et seul `Marié(e)` est choisi

### Requirement: Formulaire vide
Sans objet montré, le formulaire SHALL montrer tous ses libellés, titres, séparateurs et textes fixes, sauf ceux des éléments qui déclarent une condition `visible`, masqués tant qu'il n'y a pas d'objet. Chaque widget SHALL y être comme pour un attribut sans valeur : texte vide, case indéterminée, liste vide, aucun bouton radio choisi.

#### Scenario: Annuaire au lancement
- **WHEN** la présentation est créée pour `test-data/annuaire`
- **THEN** le formulaire de la vue `proprietes` a ses libellés (`Nom`, `Prénom`, `Taille (m)`…) et le titre `Identité`, et tous ses widgets sont sans valeur

#### Scenario: Formulaire vide avec une condition
- **WHEN** une vue formulaire de la classe `Personne` ne montre aucun objet, et que son formulaire a un champ `notes` qui déclare `visible` si `nom` est renseigné
- **THEN** le champ `notes` est masqué, et les autres champs sont montrés vides

### Requirement: Objet montré
Le widget `Form` d'une vue, quand il reçoit un événement `Select`, SHALL montrer son objet s'il en porte exactement un, ou l'ancêtre qui le montre en ligne (voir « Objet reçu montré en ligne d'un contenu »), et ne montrer aucun objet s'il n'en porte aucun ou plusieurs. Un formulaire qui déclare sa classe SHALL rester vide pour un objet qui n'est ni de cette classe ni d'une de ses sous-classes. Un objet retiré du document SHALL NOT être montré : le formulaire redevient vide.

#### Scenario: Changement d'objet
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire reçoit un événement `Select` de la personne `Dupont`, puis un autre de la personne `Martin`
- **THEN** le champ `nom` vaut `Martin`, et le champ `prenom` `Lucas`

#### Scenario: Plusieurs objets
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire reçoit un événement `Select` des personnes `Dupont` et `Martin`
- **THEN** il ne montre aucun objet, et le champ `nom` est vide

#### Scenario: Sélection effacée
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire montre la personne `Dupont`, puis reçoit un événement `Select` sans objet
- **THEN** il ne montre aucun objet, et le champ `nom` est vide

#### Scenario: Objet d'une autre classe
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire reçoit un événement `Select` de l'objet `Annuaire`
- **THEN** le formulaire est vide

#### Scenario: Objet retiré
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`, puis la branche `/annuaire/personnes` est remplacée par une autre liste
- **THEN** le formulaire est vide

### Requirement: Valeurs à jour
Les valeurs montrées SHALL être celles de la révision courante du document pour chaque champ que la copie de travail n'a pas modifié : une modification de l'objet montré SHALL apparaître à l'image suivante dans ces champs. Un champ modifié dans la copie SHALL garder la valeur de la copie.

#### Scenario: Prénom modifié
- **WHEN** la vue `proprietes` montre la personne `Dupont`, puis une transaction du document change son `prenom` en `Marie-Anne`
- **THEN** à l'image suivante, le champ `prenom` vaut `Marie-Anne`

#### Scenario: Champ modifié dans la copie
- **WHEN** la vue `proprietes` montre la personne `Dupont`, que la copie a `Anne` pour `prenom`, puis qu'une transaction du document change le `prenom` de `Dupont` en `Marie-Anne` et son `nom` en `Durand`
- **THEN** à l'image suivante, le champ `prenom` vaut `Anne`, et le champ `nom` vaut `Durand`

### Requirement: Affichage du formulaire
L'interface SHALL afficher les libellés, les valeurs, les cases, les listes, les boutons radio, les titres des groupes, les séparateurs et les textes fixes fournis par la présentation. Chaque widget SHALL être relié à son libellé, pour l'accessibilité.

#### Scenario: Formulaire de Dupont affiché
- **WHEN** dans un test sans écran, la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** le champ de texte de libellé `Nom` vaut `Dupont`, la case de libellé `Contact` est cochée, la liste de libellé `Situation` montre `Marié(e)`, et le titre `Identité` est présent

#### Scenario: Formulaire vide affiché
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine une image
- **THEN** le libellé `Nom` est présent dans la vue de droite, et le champ de texte de libellé `Nom` est vide

### Requirement: Dessin en grille
L'interface SHALL dessiner chaque cellule dans sa colonne et sa ligne : à la position et sur la largeur que donne la grille pour sa colonne, ou pour l'ensemble de ses colonnes, espacements compris. Elle SHALL fournir à la grille la largeur minimale qu'elle mesure pour chaque cellule. Un groupe SHALL être dessiné dans un cadre, avec son titre au-dessus de sa grille.

#### Scenario: Champs alignés
- **WHEN** dans un test sans écran, la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** les champs de libellés `Enfants` et `Taille (m)` commencent à la même abscisse, et s'étendent jusqu'au bord droit de la vue, à la marge près

#### Scenario: Zone de texte sous son libellé
- **WHEN** dans un test sans écran, la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** la zone de texte de `notes` est sous le libellé `Notes`, et commence à la même abscisse que lui

#### Scenario: Groupe dans son cadre
- **WHEN** dans un test sans écran, la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** le titre `Identité` est au-dessus du champ de libellé `Nom`, et le champ de libellé `Enfants`, hors du groupe, est sous le champ de libellé `Né le`

### Requirement: Défilement du formulaire
Quand le formulaire est plus haut que sa vue, l'interface SHALL permettre de le faire défiler verticalement. Quand la vue est plus étroite que la largeur minimale du formulaire, elle SHALL permettre de le faire défiler horizontalement.

#### Scenario: Notes atteintes par défilement
- **WHEN** dans un test sans écran, dans une fenêtre de 640 × 240 points, la vue `proprietes` de l'annuaire montre la personne `Dupont`, et l'on fait défiler le formulaire vers le bas avec la molette
- **THEN** avant le défilement, la zone de texte de `notes` est hors de la vue ; après, elle est dans la vue

### Requirement: Formulaire selon la classe de l'objet
Une vue formulaire sans classe déclarée SHALL montrer, pour un objet de la classe C, le formulaire que montrerait une vue de la classe C : celui de la présentation de C ou de sa classe mère la plus proche qui en a un, sinon le formulaire déduit du modèle. Elle SHALL changer de formulaire quand l'objet montré change de classe.

#### Scenario: Personne, puis annuaire
- **WHEN** dans l'annuaire, le formulaire sans classe d'une vue reçoit un événement `Select` de la personne `Dupont`, puis un autre de l'objet `Annuaire`
- **THEN** elle montre d'abord le formulaire de `Personne`, avec le groupe `Identité` et `Dupont` pour `nom`, puis le formulaire déduit d'`Annuaire`, sans aucun champ

### Requirement: Libellés des formulaires de toute classe
Pour une vue formulaire sans classe déclarée, le formulaire de chaque classe concrète du modèle SHALL être construit à l'ouverture. Ses libellés manquants SHALL être signalés au lancement, avant toute sélection, comme ceux d'un formulaire de classe déclarée.

#### Scenario: Libellé manquant signalé au lancement
- **WHEN** l'annuaire a une vue formulaire sans classe, que la clé `Personne.prenom` n'a pas de texte en français, et que l'application est ouverte sans rien sélectionner
- **THEN** il y a un avertissement de libellé manquant qui cite `Personne.prenom` et `fr`

### Requirement: Bandeau du formulaire
Une vue formulaire dont le widget ne déclare pas `"banner": false` SHALL avoir un bandeau, au-dessus du formulaire : l'icône et le libellé de l'objet montré, calculés comme dans l'arbre (voir `icons` et `object-labels`) avec les valeurs de la révision courante du document, et non celles de la copie de travail. Sans objet montré, le bandeau SHALL être vide. Le bandeau SHALL suivre la langue courante.

#### Scenario: Personne montrée
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** son bandeau a l'icône `personne` et le libellé `Dupont`

#### Scenario: Copie de travail modifiée
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`, et que la copie de travail a `Durand` pour `nom`, sans être appliquée
- **THEN** le bandeau a toujours le libellé `Dupont` ; après Appliquer, il a le libellé `Durand`

#### Scenario: Sans objet
- **WHEN** la vue `proprietes` de l'annuaire ne montre aucun objet
- **THEN** son bandeau est vide : ni icône, ni libellé

#### Scenario: Bandeau retiré
- **WHEN** le widget de la vue `proprietes` déclare `"banner": false`, et qu'elle montre la personne `Dupont`
- **THEN** la vue n'a pas de bandeau

#### Scenario: Changement de langue
- **WHEN** dans l'éditeur de modèles, la vue `proprietes` montre la classe `Personne`, puis la langue courante passe à `en`
- **THEN** le libellé du bandeau passe de `Classe : Personne` à `Class: Personne`

### Requirement: Affichage du bandeau
L'interface SHALL dessiner le bandeau en haut de la vue formulaire, hors de la zone de défilement du formulaire : l'icône et ses décorations, puis le libellé, en texte plus gras que les libellés des champs. Elle SHALL NOT calculer l'icône ni le libellé. Le libellé SHALL être trouvable dans un nœud d'accessibilité propre au bandeau.

#### Scenario: Bandeau de Dupont affiché
- **WHEN** dans un test sans écran, la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** le bandeau de la vue contient une image, puis le libellé `Dupont`, au-dessus du titre `Identité`

#### Scenario: Bandeau vide affiché
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine sa première image
- **THEN** le bandeau de la vue `proprietes` ne contient ni image ni libellé

### Requirement: Référence simple en liste
La liste déroulante (`ComboBox`) d'une référence non contenante simple SHALL montrer, fermée, l'icône et le libellé de la cible dans la copie de travail, calculés comme dans l'arbre, avec les valeurs du document. Une cible dont la classe a des noms qualifiés (clé `qualified`, voir `metamodel`) SHALL être nommée par le nom que la référence écrit (`Personne.nom`), dans la liste fermée comme dans ses entrées, car son libellé ne dit pas où elle se trouve. Pour une référence non résolue, elle SHALL montrer l'identifiant gardé suivi de « (introuvable) » dans la langue courante, sans icône. Pour une référence vide, ou sans objet montré, la liste SHALL être vide.

#### Scenario: Type d'un attribut
- **WHEN** l'éditeur de modèles montre l'attribut `taille` de `Personne`, la langue courante étant `fr`
- **THEN** la liste du champ `Type` montre l'icône `type-de-base` et le libellé `Type de base : Float`

#### Scenario: Super-classe vide
- **WHEN** l'éditeur de modèles montre la classe `Personne`
- **THEN** la liste du champ `Super-classe` est vide

#### Scenario: Référence non résolue
- **WHEN** après la suppression de la classe `Personne`, l'éditeur de modèles montre la référence `personnes` d'`Annuaire`, la langue courante étant `fr`
- **THEN** la liste du champ `Type` montre `Personne (introuvable)`, sans icône ; en anglais, `Personne (not found)`

#### Scenario: Attribut désigné par un libellé
- **WHEN** dans l'annuaire en mode design, le formulaire des libellés montre le libellé de l'attribut `nom` de `Personne`
- **THEN** la liste de son champ `Libellé` montre l'icône d'un attribut et `Personne.nom`, non `Attribut nom : String`

### Requirement: Problèmes de l'objet montré dans le bandeau
Le bandeau d'un formulaire SHALL donner les nombres de problèmes de l'objet montré par sévérité, et leur liste : par problème, les libellés de ses propriétés, s'il en a, séparés par `, `, et son message. Ce sont ceux de la copie de travail pour les règles évaluées sur elle, et du document pour les autres (voir `validation`). L'icône du bandeau SHALL porter la marque de la sévérité la plus grave des problèmes du document sur l'objet.

#### Scenario: Personne créée
- **WHEN** dans l'annuaire, on exécute l'action `ajouter-personne`, et que la vue `proprietes` montre la personne créée
- **THEN** son bandeau donne 1 problème, dont la ligne cite la propriété `Nom`, et son icône porte la marque d'erreur

#### Scenario: Nom saisi sans appliquer
- **WHEN** ensuite on saisit `Durand` dans le champ `nom`, sans appliquer
- **THEN** le bandeau ne donne plus de problème, et son icône porte toujours la marque d'erreur, jusqu'à Appliquer

#### Scenario: Objet sans problème
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** son bandeau ne donne aucun problème, et son icône n'a pas de marque

#### Scenario: Erreur et avertissement
- **WHEN** dans l'éditeur, l'attribut `prenom` de `Personne` est un identifiant sans borne inférieure, renommé `2prenom`, appliqué, et montré par la vue `proprietes`
- **THEN** son bandeau donne 1 erreur et 1 avertissement, et son icône porte la marque d'erreur

#### Scenario: Problème sur deux propriétés
- **WHEN** dans l'éditeur, la vue `proprietes` montre un attribut de borne inférieure 3 et de borne supérieure 2
- **THEN** son bandeau donne 1 erreur, dont la ligne commence par `Borne inférieure, Borne supérieure : `

#### Scenario: Problème sans propriété
- **WHEN** une contrainte `WARNING` de `Personne` dont la condition est une `InstanceOf` sans chemin, de message `contrainte-prenom-conseille`, n'est pas respectée par la personne montrée
- **THEN** la ligne de son problème dans le bandeau est le seul libellé de `contrainte-prenom-conseille`

### Requirement: Champ en erreur
Chaque champ d'un formulaire SHALL donner les problèmes de l'objet montré dont sa propriété fait partie, comme le bandeau, avec leur sévérité la plus grave : le problème d'une contrainte est donné par le champ de chacune de ses propriétés. Un champ sans problème n'en donne aucun. Un problème sans propriété n'est donné par aucun champ.

#### Scenario: Nom vidé
- **WHEN** la vue `proprietes` de l'annuaire montre `Dupont`, et que l'on vide le champ `nom` sans appliquer
- **THEN** le champ `nom` donne un problème de sévérité `ERROR`, et le champ `prenom` aucun

#### Scenario: Liste d'une référence non résolue
- **WHEN** dans l'éditeur, sur une copie de `test-data` où la référence `personnes` a le type `Personnes`, la vue `proprietes` montre cette référence
- **THEN** le champ `type` donne le problème de la référence non résolue

#### Scenario: Avertissement d'une contrainte
- **WHEN** dans l'éditeur, la vue `proprietes` montre l'attribut `prenom` de `Personne`, identifiant sans borne inférieure
- **THEN** les champs `lowerBound` et `identifier` donnent chacun le problème `identifiantObligatoire`, de sévérité `WARNING`

#### Scenario: Bornes inversées
- **WHEN** dans l'éditeur, la vue `proprietes` montre la référence `personnes`, et que l'on saisit 3 dans `lowerBound` et 2 dans `upperBound` sans appliquer
- **THEN** les champs `lowerBound` et `upperBound` donnent chacun le problème `bornes`

### Requirement: Affichage des problèmes du formulaire
L'interface SHALL dessiner les nombres de problèmes du bandeau après son libellé, sur la même ligne, avec leur liste en infobulle, et la marque de la sévérité la plus grave dans le coin bas gauche de l'icône du bandeau. Elle SHALL encadrer un champ qui a des problèmes de la couleur de sa sévérité la plus grave (couleur d'erreur du thème pour `ERROR`, d'avertissement pour `WARNING`, d'information pour `INFO`), avec la liste de ses problèmes en infobulle. Elle SHALL NOT calculer les problèmes.

#### Scenario: Champ encadré
- **WHEN** dans un test sans écran, la vue `proprietes` de l'annuaire montre la personne créée par `ajouter-personne`
- **THEN** le bandeau contient le texte `✖ 1 erreur` après le libellé, et le champ `nom` est dessiné avec un cadre rouge, que le champ `prenom` n'a pas

#### Scenario: Champ d'un avertissement
- **WHEN** dans un test sans écran de l'éditeur, la vue `proprietes` montre l'attribut `prenom` de `Personne`, identifiant sans borne inférieure
- **THEN** le bandeau contient le texte `⚠ 1 avertissement`, et l'infobulle du champ `lowerBound` donne le message de la contrainte `identifiantObligatoire`

### Requirement: Élément visible selon sa condition
Un élément d'un formulaire qui déclare une condition `visible` SHALL être montré si cette condition est vraie pour l'objet montré, et masqué sinon. Elle SHALL être évaluée avec la copie de travail de l'objet (voir `form-editing` et `conditions`) : une valeur ou un lien changé dans le formulaire SHALL montrer ou masquer les éléments à l'image suivante, avant Appliquer. Un texte tapé dans un champ SHALL compter au départ du champ seulement, pour que la frappe ne masque pas le champ qui la reçoit.

#### Scenario: Type de base choisi dans le formulaire
- **WHEN** la vue formulaire montre un type de donnée de type de base `String`, et qu'un groupe déclare `visible` si `baseType.name` vaut `Int`
- **THEN** le groupe est masqué ; après le choix de `Int` dans la liste `Type de base`, sans Appliquer, il est montré

#### Scenario: Annuler rétablit la visibilité
- **WHEN** dans la même vue, après le choix de `Int`, on annule la copie de travail
- **THEN** le groupe est de nouveau masqué

#### Scenario: Frappe dans un champ de texte
- **WHEN** un groupe déclare `visible` si `pattern` est renseigné, et qu'on efface tout le texte du champ `pattern` de ce groupe, sans le quitter
- **THEN** le groupe reste montré ; au départ du champ, il est masqué

### Requirement: Visibilité à jour
Une transaction du document qui change l'objet montré, ou un objet atteint par le chemin d'une condition `visible`, SHALL montrer ou masquer les éléments concernés à l'image suivante.

#### Scenario: Changement par une transaction
- **WHEN** la vue montre la personne `Dupont`, qu'un champ déclare `visible` si `nombre_enfants` est renseigné, et qu'une transaction du document donne une valeur à `nombre_enfants` de `Dupont`, qui n'en avait pas
- **THEN** à l'image suivante, le champ est montré

### Requirement: Élément masqué sans place
Un élément masqué SHALL NOT occuper de cellule : les cellules des éléments visibles de sa grille SHALL être placées en flux comme si les éléments masqués n'existaient pas (voir `grid-layout`). Un champ masqué SHALL masquer son libellé et son widget, un groupe masqué tous ses éléments. Une condition `visible` d'un élément contenu dans un groupe masqué n'a pas d'effet visible.

#### Scenario: Champ masqué entre deux champs
- **WHEN** dans une grille de deux colonnes, trois champs sans mise en page se suivent, et que celui du milieu est masqué
- **THEN** le libellé et le widget du troisième champ sont en ligne 1, colonnes 0 et 1, et la grille a deux lignes

#### Scenario: Groupe masqué
- **WHEN** un formulaire a un groupe masqué de trois champs, suivi d'un champ
- **THEN** le champ est en ligne 0, et aucune cellule du groupe ni de ses champs n'est placée

### Requirement: Valeur d'un champ masqué gardée
La visibilité SHALL NOT changer les données : la valeur de l'attribut d'un champ masqué SHALL rester dans l'objet et dans sa copie de travail, être écrite par Appliquer si la copie l'a modifiée, être enregistrée, et compter pour la validation de l'objet.

#### Scenario: Facette masquée après un changement de type de base
- **WHEN** la vue montre un type de donnée de type de base `String` dont le motif est `^[A-Z]`, que le champ du motif est dans un groupe qui déclare `visible` si `baseType.name` vaut `String`, qu'on choisit `Int` comme type de base, ce qui masque le groupe, puis qu'on applique
- **THEN** le type de donnée a le type de base `Int` et garde le motif `^[A-Z]` dans le document

#### Scenario: Problème d'un champ masqué
- **WHEN** un champ masqué montre un attribut obligatoire sans valeur
- **THEN** l'objet a un problème de valeur obligatoire, compté dans le bandeau

### Requirement: Affichage des seuls éléments visibles
L'interface SHALL dessiner les seules cellules que la présentation place, et rien pour un élément masqué. Elle ne calcule pas la visibilité.

#### Scenario: Groupe masqué absent de l'affichage
- **WHEN** dans un test sans écran, la vue formulaire de l'éditeur montre le type de donnée `TexteLong`, de type de base `String`
- **THEN** le champ de libellé `Motif` est présent, et aucun champ de libellé `Minimum` ni `Maximum` n'est présent

### Requirement: Bouton de choix d'un champ
Le champ d'une propriété dont le descripteur cite un sélecteur (voir `class-presentations`) SHALL avoir, après son widget, un bouton `…` qui ouvre la boîte de choix (voir `object-chooser`), la boîte d'images d'un sélecteur `ImageChooser` (voir `image-chooser`), ou la boîte de fichier du système pour un sélecteur `FileChooser` (voir `file-chooser`), dans le formulaire de l'objet montré comme dans une ligne de contenu. Le bouton SHALL être désactivé sans objet montré, pour une source en lecture seule, ou quand le sélecteur n'a pas d'objet source. Pour un sélecteur `ImageChooser`, il SHALL l'être aussi quand sa liste n'existe pas dans le document ou que la source qui la tient n'a pas d'emplacement ; et, pour une référence, quand cette liste est en lecture seule ou pleine, ou que le formulaire a des changements non appliqués dans un contenu qui la comprend. Pour un sélecteur `FileChooser`, il SHALL l'être aussi quand la source qui tient l'objet n'a pas d'emplacement. La saisie dans le champ reste possible, sauf pour un champ non modifiable.

#### Scenario: Super-classe
- **WHEN** l'éditeur de modèles montre la classe `Personne`
- **THEN** le champ `Super-classe` a sa liste et, après elle, un bouton de choix actif

#### Scenario: Icône par défaut
- **WHEN** l'annuaire est en mode design, et que l'on montre la section icône de la présentation de `Personne`
- **THEN** le champ `Icône par défaut` a sa liste et, après elle, un bouton de choix actif

#### Scenario: Images sans emplacement
- **WHEN** la source qui tient la liste d'un sélecteur d'images n'a encore été ni lue ni enregistrée dans un fichier
- **THEN** le bouton de choix d'un champ qui cite ce sélecteur est désactivé

#### Scenario: Formulaire sans objet
- **WHEN** la vue formulaire de l'éditeur ne montre aucun objet
- **THEN** aucun bouton de choix n'est actif

#### Scenario: Source en lecture seule
- **WHEN** un champ dont la propriété cite un sélecteur montre un objet d'une source en lecture seule
- **THEN** son bouton de choix est désactivé

#### Scenario: Fichier sans emplacement
- **WHEN** un champ qui cite un sélecteur de fichier montre un objet d'une source qui n'a encore été ni lue ni enregistrée dans un fichier
- **THEN** son bouton de choix est désactivé, et le champ se saisit au clavier

### Requirement: Champ non modifiable avec un sélecteur
Un champ non modifiable (`editable: false`, voir `form-editing`) dont le descripteur cite un sélecteur SHALL garder son bouton de choix actif : sa valeur ne se change que par la boîte.

#### Scenario: Chemin d'une comparaison
- **WHEN** l'éditeur de modèles montre la contrainte `facetteMotif` de `DataType`
- **THEN** le champ `Chemin` de la ligne `Comparaison` est désactivé, avec le texte `baseType.name`, et son bouton de choix est actif ; une saisie dans ce champ ne change rien

### Requirement: Affichage du bouton de choix
L'interface SHALL dessiner le bouton de choix après le widget du champ, sur la même ligne, nommé « Choisir… » pour l'accessibilité et en infobulle, et SHALL émettre, au clic, l'intention qui ouvre la boîte de ce champ.

#### Scenario: Clic sur le bouton
- **WHEN** on clique sur le bouton de choix du champ `Chemin` d'une ligne de condition
- **THEN** l'interface émet l'intention qui ouvre la boîte de choix de ce champ et de cette ligne

### Requirement: Objet reçu montré en ligne d'un contenu
Un objet reçu par un formulaire, montré comme ligne d'un champ de contenu, comme nœud d'un contenu en arbre, ou par le formulaire d'un contenu, dans le formulaire de l'un de ses ancêtres (voir `form-contents`), quel que soit l'onglet courant, SHALL être remplacé par le plus proche de ces ancêtres, puis la même règle s'applique à cet ancêtre. Le formulaire de l'ancêtre est celui que la vue montrerait pour lui. Un ancêtre qui ne montre pas l'objet reçu, comme celui dont une table sans fiche ne montre que la ligne qui porte cet objet, SHALL être passé ; de même, celui dont la table qui porte cet objet déclare que ses lignes s'ouvrent (`openRows`, voir « Objet d'une ligne ouvert » de `form-contents`), quand la vue a un formulaire pour cet objet. Un objet qui n'est montré en ligne par aucun ancêtre est montré lui-même.

#### Scenario: Condition montrée par sa contrainte
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et que la vue `proprietes` reçoit un événement `Select` d'une `Comparaison` de la condition de la contrainte `bornes`, à la profondeur 1
- **THEN** le formulaire montre la contrainte `bornes`, et son champ `Condition` a la ligne de cette `Comparaison`

#### Scenario: Objet qui n'est pas montré en ligne
- **WHEN** dans l'éditeur, la vue `proprietes` reçoit un événement `Select` de l'attribut `nom` de `Personne`
- **THEN** le formulaire montre l'attribut `nom`

#### Scenario: Colonne montrée par sa présentation
- **WHEN** l'annuaire est en mode design, et que la vue `proprietes` reçoit un événement `Select` de la troisième colonne de la table de `Personne`
- **THEN** le formulaire montre la présentation de `Personne`, et la troisième ligne de ses colonnes est sélectionnée

#### Scenario: Objet porté par la ligne d'une table seule
- **WHEN** dans une application d'essai, le formulaire de la racine montre des notes par le widget `ContentTable`, et reçoit un détail de la deuxième note
- **THEN** il montre ce détail ; par le widget `ContentWithForm`, il montrerait la racine, la deuxième ligne sélectionnée

#### Scenario: Objet d'une table dont les lignes s'ouvrent
- **WHEN** dans une application d'essai, le formulaire d'une station montre ses capteurs dans une table qui déclare `openRows`, et reçoit un de ces capteurs
- **THEN** il montre ce capteur

#### Scenario: Vue limitée à une autre classe
- **WHEN** la même vue déclare la classe `Station`, et reçoit un de ces capteurs, ou que l'on double-clique sur sa ligne
- **THEN** elle montre toujours la station, la ligne de ce capteur sélectionnée

### Requirement: Bouton de création d'un champ
Le champ d'une propriété dont le descripteur cite un créateur (voir `class-presentations`) SHALL avoir, après son widget et son éventuel bouton de choix, un bouton `+` qui ouvre la boîte de création (voir `object-creator`), dans le formulaire de l'objet montré comme dans une ligne de contenu. Le bouton SHALL être désactivé sans objet montré, pour un objet d'une source en lecture seule, ou quand la liste du créateur n'existe pas dans le document, est pleine ou est en lecture seule. Il SHALL l'être aussi tant que le formulaire a des changements non appliqués dans un contenu qui comprend cette liste : l'ajout les ferait abandonner.

#### Scenario: Libellé d'une action
- **WHEN** l'annuaire est en mode design et que l'on sélectionne l'action `ajouter-personne`
- **THEN** le champ `Libellé` a sa liste et, après elle, un bouton de création actif

#### Scenario: Modèle en lecture seule
- **WHEN** le modèle en mode design importe `ortelia:metamodel`, et que l'on sélectionne la contrainte `bornes` sous « Modèles importés »
- **THEN** le bouton de création du champ `Message` est désactivé

#### Scenario: Liste modifiée dans le formulaire
- **WHEN** un formulaire montre une liste en table, que le champ d'une ligne cite un créateur de cette même liste, et que l'on tape dans une cellule sans appliquer
- **THEN** le bouton de création de ce champ est désactivé, et redevient actif après Appliquer

#### Scenario: Sans configuration
- **WHEN** la fenêtre de design montre un modèle sans configuration, et que l'on sélectionne une contrainte de ce modèle
- **THEN** le bouton de création du champ `Message` est désactivé

### Requirement: Affichage du bouton de création
L'interface SHALL dessiner le bouton de création après le widget du champ, sur la même ligne, nommé par le libellé du créateur pour l'accessibilité et en infobulle, et SHALL émettre, au clic, l'intention qui ouvre la boîte de ce champ.

#### Scenario: Clic sur le bouton
- **WHEN** l'on clique sur le bouton de création du champ `Libellé` d'une action
- **THEN** l'interface émet l'intention qui ouvre la boîte de création de ce champ

#### Scenario: Nom du bouton
- **WHEN** la langue courante est `en`
- **THEN** ce bouton s'appelle `New text`

### Requirement: Objet reçu montré dans un contenu en arbre
Quand l'objet reçu est un nœud d'un contenu en arbre, ou se montre dans les réglages d'un nœud, ce nœud SHALL être sélectionné, ses ancêtres dépliés, l'onglet qui tient l'arbre courant, et la ligne de l'objet montrée dans ces réglages s'il en a une.

#### Scenario: Problème d'un champ
- **WHEN** dans l'annuaire en mode design, l'onglet « Table » de `Présentation : Personne` est montré, le groupe `Identité` replié, et que l'on clique sur le problème d'un champ de ce groupe dans la table des problèmes
- **THEN** l'onglet « Formulaire » est montré, le groupe déplié et ce champ sélectionné

#### Scenario: Problème d'une condition
- **WHEN** l'on clique sur le problème de la condition `visible` d'un champ
- **THEN** le nœud de ce champ est sélectionné, et sa condition se voit dans ses réglages

### Requirement: Place de l'unité d'un champ
L'unité d'un champ numérique d'un formulaire SHALL être montrée selon `unitPlace` : dans le libellé, par défaut ; après la valeur, en texte (`after`) ; dans une liste après la valeur (`list`). Hors du libellé, celui-ci SHALL NOT la montrer. Une valeur sans unité SHALL NOT rien montrer après elle, et une unité que le catalogue ne connaît pas SHALL être montrée en texte, même avec `list`. Dans une table ou une ligne de contenu, l'unité SHALL rester dans l'en-tête ou le libellé, sans liste.

#### Scenario: Unité après la valeur
- **WHEN** le champ `altitude`, en `m`, déclare `"unitPlace": "after"`
- **THEN** son libellé est `Altitude`, et `m` suit la valeur

#### Scenario: Unité inconnue
- **WHEN** le champ `pression` a l'unité `hPa`, absente du catalogue, et déclare `"unitPlace": "list"`
- **THEN** `hPa` suit la valeur, sans liste

#### Scenario: Table d'un formulaire
- **WHEN** une table de contenu a la colonne `valeur`, dont le champ déclare `"unitPlace": "list"`
- **THEN** l'en-tête montre l'unité, et les cellules n'ont pas de liste

### Requirement: Unité choisie dans un champ
La liste d'un champ SHALL proposer « Unité par défaut », puis le symbole de chaque unité de la grandeur, dans l'ordre du catalogue, et montrer celle de la valeur. En choisir une SHALL changer l'affichage et la saisie de ce champ dans cette vue, quel que soit l'objet montré, et de lui seul. « Unité par défaut » SHALL revenir à l'unité imposée, ou à celle du menu des unités. Un texte en cours de saisie SHALL d'abord être lu dans l'ancienne unité. Choisir une unité SHALL NOT modifier la copie de travail, et SHALL rester possible dans une source en lecture seule.

#### Scenario: Un seul champ change
- **WHEN** un formulaire montre l'altitude 1250 et la portée 300, toutes deux en `m` avec une liste, et que l'on choisit `km` dans celle de l'altitude
- **THEN** l'altitude montre `1,25` en `km`, la portée reste `300` en `m`, et Appliquer reste inactif

#### Scenario: Retour à l'unité par défaut
- **WHEN** le champ `altitude` déclare `"unit": "km"`, que l'on choisit `m`, puis « Unité par défaut »
- **THEN** il montre de nouveau des kilomètres

#### Scenario: Autre station
- **WHEN** on choisit `km` pour l'altitude, puis que l'on sélectionne une autre station
- **THEN** son altitude est en kilomètres

#### Scenario: Relevés de deux grandeurs
- **WHEN** le champ `valeur`, qui lit son unité sur le capteur, a une liste, et que l'on choisit `K` devant un relevé en `degC`
- **THEN** les relevés de température se montrent en `K`, et la liste d'un relevé en `m/s` montre `m/s`

#### Scenario: Saisie puis changement d'unité
- **WHEN** on saisit `1300` dans l'altitude, en `m`, puis que l'on choisit `km` sans quitter le champ
- **THEN** le champ montre `1,3`

#### Scenario: Annulation après un changement d'unité
- **WHEN** on revient ensuite dans le champ, et que l'on tape Ctrl+Z
- **THEN** le champ montre toujours `1,3`

#### Scenario: Saisie dans la fiche d'un objet contenu
- **WHEN** la fiche d'une station montre celle de sa balise, que l'on choisit `km` pour sa hauteur, et que l'on y saisit `1,3`
- **THEN** la hauteur enregistrée est 1300

### Requirement: Plusieurs champs d'un même attribut
Un texte saisi SHALL être lu dans l'unité et le format du champ où il est saisi, et SHALL NOT paraître dans un autre champ du même attribut avant d'être lu.

#### Scenario: Deux champs d'un même attribut
- **WHEN** une fiche montre l'altitude en `m` et en `km`, et que l'on saisit `2` dans le second champ
- **THEN** le premier garde sa valeur pendant la saisie, et l'altitude enregistrée est 2000

### Requirement: Valeur au complet pendant la saisie
Un champ numérique qui déclare `decimals` SHALL montrer sa valeur sans arrondi tant qu'il a le focus, et arrondie sinon. Le quitter sans changer son texte SHALL NOT changer la valeur.

#### Scenario: Entrer et sortir
- **WHEN** le champ `altitude`, en `km` à deux décimales, montre `1,23` pour 1234 m, que l'on y entre, puis que l'on en sort
- **THEN** il montre `1,234`, puis `1,23`, et la copie de travail n'est pas modifiée

#### Scenario: Plus de décimales saisies
- **WHEN** on y saisit `1,2375`, que l'on quitte le champ et que l'on applique
- **THEN** il montre `1,24`, et la valeur enregistrée est 1238, l'entier le plus proche de 1237,5

### Requirement: Coordonnées changées ensemble
Choisir une unité dans la liste d'une coordonnée SHALL changer toutes les coordonnées de la vue formulaire, avec ou sans liste, imposées ou non, y compris dans les lignes et les tables des objets contenus. Les autres vues et les autres angles SHALL NOT changer. « Unité par défaut » SHALL rendre à chaque champ la sienne. Un nombre en cours de saisie SHALL d'abord être lu dans l'ancienne unité. La copie de travail SHALL NOT être modifiée par ce choix.

#### Scenario: Latitude et longitude
- **WHEN** on choisit `DMS` dans la liste de la latitude d'une station, en 48,4442 et -4,4122
- **THEN** le formulaire montre `48°26'39,12" N` et `4°24'43,92" W`, les deux listes montrent `DMS`, et la table des stations ne change pas

#### Scenario: Table d'un contenu
- **WHEN** la vue montre aussi une zone, dont la table des points a une colonne `Latitude (°)`, et que l'on y choisit `DMS` pour une coordonnée
- **THEN** l'en-tête de cette colonne devient `Latitude`, et ses cellules sont en `dms`

#### Scenario: Saisie en cours
- **WHEN** on saisit `45,5` dans la latitude en degrés, puis choisit `DMS` dans la liste de la longitude
- **THEN** la latitude de la copie de travail est 45,5, et le champ montre `45°30'00" N`
