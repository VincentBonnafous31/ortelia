# presentation-editor Specification

## Purpose

Régler dans un seul formulaire de la fenêtre de design comment une application présente les objets d'une classe : son libellé, son icône, ses enfants dans l'arbre, sa table et les descripteurs de ses propriétés.

## Requirements

### Requirement: Formulaire d'une présentation
Dans la fenêtre de design, le formulaire du nœud d'une présentation, de l'application ou d'un jeu, SHALL montrer sa classe, non modifiable, puis quatre onglets, qui occupent toute la hauteur de la vue : « Libellé / Icône / Style / Arbre », « Formulaire », « Table » et « Comportement des champs ». Le premier SHALL montrer les sections libellé, icône, style et arbre l'une sous l'autre, le deuxième la section formulaire, le troisième la section table, chacune par le formulaire complet de sa classe (voir `form-contents`).

#### Scenario: Présentation de l'annuaire
- **WHEN** l'annuaire est en mode design, et que l'on sélectionne le nœud `Présentation : Personne`
- **THEN** sous la classe `Personne` viennent quatre onglets, dont le premier est courant, avec les cases `Libellé` et `Icône` cochées et les cases `Style` et `Arbre` décochées

#### Scenario: Onglet de la table
- **WHEN** l'on choisit ensuite l'onglet « Table »
- **THEN** il montre la case `Table` cochée, les options de la table, ses colonnes, puis ses critères de tri

#### Scenario: Présentation d'un jeu
- **WHEN** l'on sélectionne le nœud d'une présentation d'un jeu
- **THEN** son formulaire a les mêmes onglets

#### Scenario: Onglets en anglais
- **WHEN** la langue courante est `en`
- **THEN** les onglets sont `Label / Icon / Style / Tree`, `Form`, `Table` et `Field behavior`

### Requirement: Section déclarée par sa case
Cocher la case d'une section SHALL la créer dans la copie de travail ; la décocher SHALL la retirer avec son contenu. L'application n'est changée que par Appliquer. Une section qui n'est pas cochée est absente de `app.json` : la classe prend celle d'une classe mère, ou ce qui se déduit du modèle (voir `class-presentations`).

#### Scenario: Table retirée
- **WHEN** dans une copie de l'annuaire en mode design, on décoche la case `Table` de la présentation de `Personne`, puis applique
- **THEN** la présentation n'a plus de section table, et la table de la fenêtre principale a une colonne par attribut de `Personne`

#### Scenario: Case décochée par erreur
- **WHEN** l'on décoche la case `Table`, puis que l'on clique sur Annuler
- **THEN** la case est cochée, et les colonnes sont celles d'avant

#### Scenario: Arbre rendu au modèle
- **WHEN** l'on décoche la case `Arbre` de `Racine`, puis que l'on applique
- **THEN** la configuration n'a pas d'erreur, et l'arbre de la fenêtre principale montre toujours l'annuaire, déduit du modèle

#### Scenario: Section encore vide
- **WHEN** l'on coche la case `Libellé` de `Racine`, qui n'a pas d'attribut, puis que l'on applique
- **THEN** cette case est encadrée d'une erreur, qui disparaît quand un texte est choisi puis appliqué

### Requirement: Présentation faite sans appliquer entre-temps
Les sections d'une présentation SHALL pouvoir être créées et remplies en une seule fois dans son formulaire : sa classe est celle que connaissent les boîtes de choix de ses sections et les conditions de ses règles, celles d'une section cochée sans être appliquée comprises.

#### Scenario: Présentation refaite
- **WHEN** dans une copie de l'annuaire en mode design dont la présentation de `Personne` a été vidée de ses sections, on coche la case `Libellé` de `Personne` dans la table des classes et applique, puis, dans le formulaire de son nœud, coche `Table`, y retire toutes les colonnes et en ajoute une au chemin `prenom`, choisi dans sa boîte, puis applique une seule fois
- **THEN** la configuration n'a pas d'erreur, l'arbre de la fenêtre principale nomme les personnes par leur nom, et sa table a la seule colonne `Prénom`

### Requirement: Propriétés d'une présentation en table
L'onglet « Comportement des champs » SHALL montrer les descripteurs de propriété en table, avec les en-têtes « Chemin », « Modifiable », « Sélecteur » et « Créateur ». Sous elle, la fiche du descripteur sélectionné SHALL montrer tous ses réglages, dont ses valeurs décrites.

#### Scenario: Champ rendu non modifiable
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute un descripteur à `Personne`, choisit `inscription` pour chemin, met « Modifiable » à faux, puis applique
- **THEN** le champ de `inscription` est désactivé dans le formulaire de la fenêtre principale

### Requirement: Onglet gardé d'une présentation à l'autre
L'onglet montré pour une présentation SHALL être montré aussi pour la suivante.

#### Scenario: Tables comparées
- **WHEN** l'onglet « Table » de `Présentation : Personne` est montré, et que l'on sélectionne `Présentation : Annuaire`
- **THEN** l'onglet « Table » est montré, sa case décochée

### Requirement: Formulaire à onglets construit sans JSON
La fenêtre de design SHALL permettre de déclarer des onglets dans un formulaire comme un groupe, dans l'onglet « Formulaire » : un nœud par élément `Tabs` et par onglet, le titre d'un onglet choisi ou créé dans ses réglages, et ses éléments ajoutés sous lui, sans appliquer entre-temps.

#### Scenario: Onglets ajoutés au formulaire de l'annuaire
- **WHEN** dans une copie de l'annuaire en mode design, on retire le champ `notes` du formulaire de `Personne`, y crée un élément `Tabs`, deux onglets avec leur titre, un champ `notes` dans le premier et un texte fixe dans le second, puis applique une seule fois
- **THEN** la configuration n'a pas d'erreur, et le formulaire de la fenêtre principale montre ces deux onglets, avec `notes` dans le premier

### Requirement: Onglet du formulaire
L'onglet « Formulaire » SHALL montrer la case de la section formulaire, puis ses éléments en arbre (voir `content-tree`) : groupes, éléments `Tabs` et onglets y sont dépliables, et le bouton « Champs manquants » ajoute un champ par attribut et par référence non contenante de la classe, héritées comprises, qu'aucun champ ne montre. Sous l'arbre et les réglages de l'élément sélectionné SHALL venir les colonnes de la grille, en table.

#### Scenario: Formulaire refait en une fois
- **WHEN** dans une copie de l'annuaire en mode design, on décoche puis recoche la case `Formulaire` de `Personne`, ajoute les champs manquants, ajoute un groupe avec son titre et y fait entrer deux champs, puis applique une seule fois
- **THEN** la configuration n'a pas d'erreur, et le formulaire de la fenêtre principale montre ce groupe avec ses deux champs, et les autres champs hors de lui

#### Scenario: Références contenantes laissées à l'arbre
- **WHEN** l'on ajoute les champs manquants au formulaire de `Annuaire`, qui n'a que la référence de contenance `personnes`
- **THEN** aucun champ n'est ajouté : le bouton est désactivé

#### Scenario: Chemin choisi dans les réglages
- **WHEN** l'on ajoute un champ et que l'on ouvre la boîte de choix de son chemin, sans avoir appliqué
- **THEN** elle montre les propriétés de la classe de la présentation

#### Scenario: Formulaire enregistré et rouvert
- **WHEN** l'on enregistre ce formulaire et que l'on rouvre l'application
- **THEN** l'arbre montre les mêmes éléments, aux mêmes places

### Requirement: Formulaire rangé à la souris
Dans l'onglet « Formulaire » d'une présentation, les éléments SHALL se ranger par glisser-déposer (voir `content-tree`), et la fenêtre principale SHALL montrer le résultat dès Appliquer.

#### Scenario: Formulaire de `Personne` rangé
- **WHEN** dans une copie de l'annuaire en mode design, on dépose deux champs de `Personne` dans un onglet, on en ressort un, puis que l'on applique
- **THEN** le formulaire de la fenêtre principale montre un champ dans l'onglet et l'autre hors de lui, et `app.json` enregistré puis rouvert donne le même formulaire

### Requirement: Nœud des présentations
Sous « Application », l'arbre SHALL avoir un nœud pour les présentations, « Présentations » en français et « Presentations » en anglais, là même si l'application n'en déclare aucune. Sous lui, comme sous un jeu de présentations, SHALL venir un nœud par présentation déclarée, dans l'ordre de `app.json`. Les présentations par défaut suivent les classes du modèle (voir `presentation-sync`) : une classe nommée SHALL avoir son nœud sous « Présentations » sans autre geste. Un jeu n'a que les classes qu'il surcharge : une présentation créée ou retirée dans sa table SHALL paraître ou disparaître dans l'arbre à Appliquer.

#### Scenario: Nœud de l'annuaire
- **WHEN** l'annuaire est en mode design
- **THEN** l'arbre a sous `Présentations` les nœuds `Présentation : Racine`, `Présentation : Annuaire` et `Présentation : Personne`, sans enfant

#### Scenario: Présentation d'une classe ajoutée
- **WHEN** l'on ajoute une classe au modèle, la nomme `Service`, puis applique
- **THEN** l'arbre a sous `Présentations` un nœud `Présentation : Service`, dont le formulaire n'a aucune case cochée

#### Scenario: Jeu de présentations
- **WHEN** l'application a un jeu `compact` qui déclare une présentation de `Personne`
- **THEN** le nœud de ce jeu a un enfant, `Présentation : Personne`

#### Scenario: Classe ajoutée à un jeu
- **WHEN** l'on coche une case de `Annuaire` dans la table de ce jeu, puis applique
- **THEN** son nœud a deux enfants, et la table est toujours montrée, sa ligne `Annuaire` sélectionnée

### Requirement: Table des classes
Le formulaire de ce nœud, comme celui d'un jeu, SHALL montrer une table à une ligne par classe que la configuration peut citer, dans l'ordre des modèles, avec l'icône et le nom de la classe, puis une case par section : libellé, icône, style, arbre, formulaire et table. Une case SHALL être cochée si la présentation de la classe déclare la section. La table SHALL avoir un filtre, se trier par ses en-têtes, et ses cases se cocher sur place, plusieurs de suite avant d'appliquer. Elle MUST NOT avoir de fiche : les sections d'une classe se règlent dans le formulaire de sa présentation. Décocher toutes les cases d'une classe SHALL garder sa présentation par défaut, sans section ; dans un jeu nommé, SHALL la retirer.

#### Scenario: Classes de l'annuaire
- **WHEN** l'on sélectionne le nœud `Présentations` de l'annuaire
- **THEN** la table a les lignes `Racine`, `Annuaire` et `Personne` ; `Personne` a les cases `Libellé`, `Icône`, `Formulaire` et `Table` cochées, et les cases `Style` et `Arbre` décochées

#### Scenario: Classe ajoutée au modèle
- **WHEN** l'on ajoute une classe `Service` au modèle, puis que l'on sélectionne `Présentations`
- **THEN** la table a une ligne `Service`, sans case cochée

#### Scenario: Présentation vidée
- **WHEN** l'on décoche toutes les cases de `Annuaire`, puis que l'on applique
- **THEN** la présentation de `Annuaire` n'a plus de section, et son nœud et sa ligne sont toujours là

#### Scenario: Présentation retirée
- **WHEN** dans la table d'un jeu, l'on décoche toutes les cases de `Personne`, puis que l'on applique
- **THEN** le jeu n'a plus de présentation de `Personne`, l'arbre n'a plus son nœud, et sa ligne est toujours là

#### Scenario: Plusieurs classes cochées
- **WHEN** dans une copie de l'annuaire en mode design dont toutes les présentations ont été supprimées, on coche `Libellé` et `Table` pour `Personne`, `Arbre` pour `Annuaire`, puis applique une seule fois
- **THEN** la configuration a ces deux présentations, et la table est montrée tout du long

### Requirement: Section préremplie
Cocher la case d'une section, dans la table ou dans le formulaire, SHALL l'écrire telle qu'elle s'applique à la classe : une copie de la section qu'elle tient d'une classe mère ou d'un jeu parent ; sinon, une colonne par attribut pour la table, avec un filtre et le nombre d'éléments, un champ par attribut et par référence non contenante pour le formulaire, un enfant par référence de contenance pour l'arbre, l'identifiant ou le premier attribut texte à une seule valeur pour le libellé, tous hérités compris. Le champ d'une date SHALL avoir le widget `DateField`, celui d'une date avec heure le widget `DateTimeField` : il n'y a plus que le format à choisir. Le champ d'une liste de valeurs, de dates comprises, SHALL n'avoir aucun widget : il s'affiche en texte. Une icône ou un style que rien ne donne SHALL rester à choisir.

#### Scenario: Table déduite
- **WHEN** dans une copie de l'annuaire en mode design, on décoche la case `Table` de `Personne`, la recoche, puis applique
- **THEN** sa section table a une colonne par attribut de `Personne`, dans l'ordre du modèle, un filtre et le nombre d'éléments, et la configuration n'a pas d'erreur

#### Scenario: Section de la classe mère
- **WHEN** la classe `Employe` hérite de `Personne`, et que l'on coche sa case `Table`
- **THEN** sa section table a les colonnes de celle de `Personne`

#### Scenario: Section du jeu parent
- **WHEN** dans un jeu `compact` sans présentation, on coche la case `Formulaire` de `Personne`
- **THEN** sa section formulaire a les éléments de celle du jeu par défaut

#### Scenario: Section héritée dans le formulaire d'une présentation
- **WHEN** la présentation d'`Employe`, sous-classe de `Personne`, n'a que son libellé, et que l'on coche `Table` dans le formulaire de son nœud
- **THEN** sa section table a les colonnes de celle de `Personne`

#### Scenario: Section du jeu parent dans le formulaire d'une présentation
- **WHEN** un jeu `compact` a une présentation de `Personne` qui n'a que son libellé, et que l'on coche `Formulaire` dans le formulaire de son nœud
- **THEN** sa section formulaire a les éléments de celle du jeu par défaut

#### Scenario: Arbre déduit
- **WHEN** l'on décoche puis recoche la case `Arbre` de `Racine`
- **THEN** sa section arbre a le seul enfant `annuaire`

#### Scenario: Widget d'une date
- **WHEN** l'on décoche la case `Formulaire` de `Personne`, la recoche, puis applique
- **THEN** le champ `date_naissance` a le widget `DateField`, `inscription` le widget `DateTimeField`, et les autres champs aucun

#### Scenario: Liste de dates
- **WHEN** `Personne` a un attribut `conges`, de type `Date` et de borne supérieure `*`, et l'on décoche puis recoche sa case `Formulaire`
- **THEN** le champ `conges` n'a pas de widget, et l'aperçu est à jour une fois la case appliquée

#### Scenario: Libellé sans liste
- **WHEN** une classe sans identifiant a une liste de textes `tags`, puis un attribut texte `nom`, et l'on coche sa case `Libellé`
- **THEN** le libellé montre `nom`

### Requirement: Présentations refaites sans JSON
Les présentations de l'annuaire SHALL pouvoir se refaire dans la fenêtre de design, en partant des sections préremplies.

#### Scenario: Annuaire refait
- **WHEN** dans une copie de l'annuaire en mode design, on retire toutes les présentations et applique, puis coche les cases de `Racine`, `Annuaire` et `Personne` et applique, choisit l'icône de chacune dans son formulaire, applique, enregistre et rouvre l'application
- **THEN** elle s'ouvre sans erreur, l'arbre nomme les personnes par leur `nom`, et la table et le formulaire montrent les attributs de `Personne`

### Requirement: Nœud intermédiaire dans la fenêtre de design
La ligne d'un enfant d'arbre SHALL montrer, après son chemin, une case « Nœud intermédiaire », et, quand elle est cochée, l'icône de ce nœud, choisie par son image.

#### Scenario: Case cochée
- **WHEN** dans l'arbre de la présentation d'`Annuaire`, on coche « Nœud intermédiaire » de l'enfant `personnes`, puis que l'on applique
- **THEN** le champ de l'icône paraît, et l'arbre de l'application montre les personnes sous un nœud au libellé de la référence

### Requirement: Contenu et fiche choisis
Dans la fenêtre de design, le widget d'un champ SHALL pouvoir être « Contenu et fiche ». Ses réglages SHALL proposer « Table du contenu » ou « Arbre du contenu » pour montrer la liste, avec leurs propres réglages, la place de la fiche, « En dessous » ou « À droite », et, pour une table seulement, une case « Table modifiable sur place » (`Table editable in place` en anglais). Les réglages d'une table du contenu MUST NOT proposer de colonnes.

#### Scenario: Fiche à droite
- **WHEN** dans une application d'essai en mode design, on donne au champ d'une liste le widget « Contenu et fiche », avec une table, à droite, puis que l'on applique
- **THEN** la configuration n'a pas d'erreur, et la fenêtre principale montre la table, et à sa droite la fiche de la ligne sélectionnée

#### Scenario: Case selon la liste
- **WHEN** l'on choisit « Table du contenu » dans ces réglages, puis « Arbre du contenu »
- **THEN** la case « Table modifiable sur place » est montrée, décochée, puis ne l'est plus

### Requirement: Options d'une table dans son formulaire
Le formulaire de la section table SHALL montrer quatre onglets : `Colonnes`, `Filtres préparés`, `Tri` et `Options` (`Columns`, `Prepared filters`, `Sort` et `Options` en anglais), et rien au-dessus d'eux. Il SHALL s'ouvrir sur `Colonnes`. L'onglet `Options` SHALL ranger les douze options de la table en trois groupes : `Affichage` (`En-tête`, `Icône de l'objet`, `Fond alterné` et la liste `Hauteur des lignes`), `Bandeau et filtres` (`Filtre`, `Nombre d'éléments` et `Filtre par colonne`) et `Ce que l'utilisateur peut faire` (`Trier`, `Élargir`, `Déplacer`, `Choisir les colonnes` et `Garder les réglages`) ; en anglais, `Display` (`Header`, `Object icon`, `Alternate rows` et `Row height`), `Toolbar and filters` (`Filter`, `Count` et `Column filter`) et `What the user can do` (`Sort`, `Resize`, `Move`, `Choose columns` et `Keep settings`). L'onglet `Filtres préparés` SHALL montrer la table des filtres, avec leur nom, leur libellé et la case `Actif à l'ouverture`, et sous elle la fiche de celui qui est sélectionné, avec sa condition, dont les chemins se choisissent parmi les propriétés de la classe de la présentation.

#### Scenario: Options rangées dans leur onglet
- **WHEN** en mode design, on ouvre l'onglet `Table` de la présentation de `Personne`, puis `Options`
- **THEN** l'onglet `Colonnes` est montré d'abord, sans option au-dessus, puis les trois groupes et leurs options, dans cet ordre

#### Scenario: Filtre retiré
- **WHEN** dans une copie de l'annuaire en mode design, on décoche `Filtre` dans la section table de `Personne`, puis applique
- **THEN** la table des personnes n'a plus de filtre, et garde le nombre d'éléments

#### Scenario: Options d'une section créée
- **WHEN** l'on coche la case `Table` de `Personne`, dont aucune section table n'est déclarée
- **THEN** les cases `Filtre par colonne`, `Icône de l'objet` et `Choisir les colonnes` sont décochées, les huit autres cochées, et la hauteur des lignes est `Normale`

#### Scenario: Colonnes mises au choix
- **WHEN** dans une copie de l'annuaire en mode design, on coche `Choisir les colonnes` dans la section table de `Personne`, puis applique
- **THEN** la table des personnes propose ses colonnes au choix

#### Scenario: Colonnes filtrées
- **WHEN** dans une copie de l'annuaire en mode design, on coche `Filtre par colonne` dans la section table de `Personne`, puis applique
- **THEN** les colonnes de la table des personnes se filtrent

#### Scenario: Filtre préparé déclaré
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute à la section table de `Personne` un filtre préparé `maries`, avec un libellé et la condition `situation` égale à `MARIE`, puis applique
- **THEN** la table des personnes propose ce filtre, et ne montre que trois lignes quand on le choisit

#### Scenario: Attribut renommé
- **WHEN** un filtre préparé compare `situation`, et que l'on renomme cet attribut en `statut` dans le modèle, en mode design
- **THEN** la condition du filtre compare `statut`

#### Scenario: Grandes lignes sans fond alterné
- **WHEN** dans une copie de l'annuaire en mode design, on choisit `Grande` dans `Hauteur des lignes` et on décoche `Fond alterné`, dans la section table de `Personne`, puis applique
- **THEN** la table des personnes a de grandes lignes, sans fond alterné

### Requirement: Styles d'une présentation choisis
Le formulaire de la section `Style` d'une présentation, et celui du style d'une colonne, SHALL montrer le style par défaut, puis les règles en table, et à sa droite la fiche de la règle sélectionnée. Un clic sur une règle MUST NOT ouvrir la liste des styles. Un style SHALL s'y choisir dans la liste de ceux de l'application, et la condition d'une règle s'éditer comme celle d'une icône.

#### Scenario: Style des lignes sans JSON
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute un style `discret`, applique, coche la case `Style` de `Personne`, ajoute une règle qui compare `contact_autorise` à `false` et choisit `discret`, puis applique et enregistre
- **THEN** `app.json` déclare le style et la règle, sans erreur, et dans la fenêtre principale, les lignes des personnes sans contact autorisé ont ce style

#### Scenario: Style d'une colonne sans JSON
- **WHEN** l'on coche ensuite la case `Style` de la colonne `nom`, y choisit `discret` par défaut, puis applique
- **THEN** toutes les cellules de cette colonne ont ce style

#### Scenario: Règle montrée d'un clic
- **WHEN** dans un test sans écran, une section `Style` a deux règles, et que l'on clique une fois sur la deuxième
- **THEN** sa fiche est à droite de la table, avec son style et sa condition, aucune liste n'est ouverte, et la configuration n'est pas modifiée

### Requirement: Icône d'une présentation choisie
Le formulaire de la section `Icône` d'une présentation, et celui de l'icône sous conditions d'une colonne, SHALL montrer dans l'ordre l'icône par défaut, les règles, les décorations, puis l'attribut qui donne l'image, sous le libellé « Image lue dans l'attribut » (`Image read from the attribute` en anglais).

#### Scenario: Ordre des réglages
- **WHEN** l'on montre la section `Icône` de `Personne` dans l'annuaire en mode design
- **THEN** son premier champ est `Icône par défaut`, et le dernier « Image lue dans l'attribut »

### Requirement: Présentation ouverte depuis la table
Un double-clic sur la ligne d'une classe, dans la table des classes de l'application ou d'un jeu, SHALL sélectionner dans l'arbre le nœud de sa présentation et montrer son formulaire (voir « Objet d'une ligne ouvert » de `form-contents`). Sur une classe sans présentation, il MUST NOT changer la sélection.

#### Scenario: Présentation ouverte
- **WHEN** le nœud `Présentations` de l'annuaire est montré, et que l'on double-clique sur la ligne `Personne`
- **THEN** le nœud `Présentation : Personne` est sélectionné dans l'arbre, et son formulaire est montré

#### Scenario: Cases cochées puis présentation ouverte
- **WHEN** l'on coche les cases `Libellé` et `Table` de `Annuaire`, dont la présentation avait été supprimée, double-clique sur sa ligne, et répond Appliquer à la boîte des modifications
- **THEN** la configuration a cette présentation, avec ses deux sections, et son formulaire est montré

#### Scenario: Classe sans présentation
- **WHEN** l'on double-clique sur la ligne d'une classe sans case cochée
- **THEN** la sélection ne change pas, et la table est toujours montrée

### Requirement: Présentation par défaut non supprimable
Une présentation par défaut SHALL NOT se supprimer seule : ni le menu de son nœud, ni la table des classes ne le proposent. Une présentation d'un jeu nommé SHALL pouvoir l'être par les deux.

#### Scenario: Présentation par défaut
- **WHEN** l'on ouvre le menu contextuel de `Présentation : Personne`, sous `Présentations`
- **THEN** « Supprimer » n'y est pas, et la touche Suppr n'ouvre aucune boîte

#### Scenario: Présentation d'un jeu
- **WHEN** l'on ouvre le menu contextuel d'une présentation du jeu `compact`
- **THEN** « Supprimer » y est

### Requirement: Bouton de synchronisation des présentations
Dans le formulaire du nœud « Présentations », la table des classes SHALL avoir le bouton « Synchroniser les présentations… » (voir `presentation-sync`), et MUST NOT avoir de bouton « Supprimer ». La table d'un jeu nommé SHALL garder « Supprimer », et MUST NOT avoir ce bouton.

#### Scenario: Boutons de la table des classes
- **WHEN** l'on sélectionne le nœud `Présentations`, puis la ligne `Personne`
- **THEN** la table a le bouton « Synchroniser les présentations… », sans « Supprimer »

#### Scenario: Boutons de la table d'un jeu
- **WHEN** l'on sélectionne le nœud d'un jeu, puis une ligne qui a une présentation
- **THEN** la table a le bouton « Supprimer », actif, et pas celui de la synchronisation
