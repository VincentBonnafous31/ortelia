## ADDED Requirements

### Requirement: Icône d'une présentation choisie
Le formulaire de la section `Icône` d'une présentation, et celui de l'icône sous conditions d'une colonne, SHALL montrer dans l'ordre l'icône par défaut, les règles, les décorations, puis l'attribut qui donne l'image, sous le libellé « Image lue dans l'attribut » (`Image read from the attribute` en anglais).

#### Scenario: Ordre des réglages
- **WHEN** l'on montre la section `Icône` de `Personne` dans l'annuaire en mode design
- **THEN** son premier champ est `Icône par défaut`, et le dernier « Image lue dans l'attribut »

## MODIFIED Requirements

### Requirement: Propriétés d'une présentation en table
L'onglet « Comportement des champs » SHALL montrer les descripteurs de propriété en table, avec les en-têtes « Chemin », « Modifiable », « Sélecteur » et « Créateur ». Sous elle, la fiche du descripteur sélectionné SHALL montrer tous ses réglages, dont ses valeurs décrites.

#### Scenario: Champ rendu non modifiable
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute un descripteur à `Personne`, choisit `inscription` pour chemin, met « Modifiable » à faux, puis applique
- **THEN** le champ de `inscription` est désactivé dans le formulaire de la fenêtre principale

### Requirement: Contenu et fiche choisis
Dans la fenêtre de design, le widget d'un champ SHALL pouvoir être « Contenu et fiche ». Ses réglages SHALL proposer « Table du contenu » ou « Arbre du contenu » pour montrer la liste, avec leurs propres réglages, la place de la fiche, « En dessous » ou « À droite », et, pour une table seulement, une case « Table modifiable sur place » (`Table editable in place` en anglais). Les réglages d'une table du contenu MUST NOT proposer de colonnes.

#### Scenario: Fiche à droite
- **WHEN** dans une application d'essai en mode design, on donne au champ d'une liste le widget « Contenu et fiche », avec une table, à droite, puis que l'on applique
- **THEN** la configuration n'a pas d'erreur, et la fenêtre principale montre la table, et à sa droite la fiche de la ligne sélectionnée

#### Scenario: Case selon la liste
- **WHEN** l'on choisit « Table du contenu » dans ces réglages, puis « Arbre du contenu »
- **THEN** la case « Table modifiable sur place » est montrée, décochée, puis ne l'est plus

### Requirement: Options d'une table dans son formulaire
Le formulaire de la section table SHALL montrer ses dix cases, trois par ligne : `Filtre`, `Filtre par colonne`, `Nombre d'éléments`, `Icône de l'objet`, `En-tête`, `Trier`, `Élargir`, `Déplacer`, `Choisir les colonnes` et `Garder les réglages` (`Filter`, `Column filter`, `Count`, `Object icon`, `Header`, `Sort`, `Resize`, `Move`, `Choose columns` et `Keep settings` en anglais), puis trois onglets : `Colonnes`, `Filtres préparés` et `Tri` (`Columns`, `Prepared filters` et `Sort` en anglais). L'onglet `Filtres préparés` SHALL montrer la table des filtres, avec leur nom, leur libellé et la case `Actif à l'ouverture`, et sous elle la fiche de celui qui est sélectionné, avec sa condition, dont les chemins se choisissent parmi les propriétés de la classe de la présentation.

#### Scenario: Filtre retiré
- **WHEN** dans une copie de l'annuaire en mode design, on décoche `Filtre` dans la section table de `Personne`, puis applique
- **THEN** la table des personnes n'a plus de filtre, et garde le nombre d'éléments

#### Scenario: Options d'une section créée
- **WHEN** l'on coche la case `Table` de `Personne`, dont aucune section table n'est déclarée
- **THEN** les cases `Filtre par colonne`, `Icône de l'objet` et `Choisir les colonnes` sont décochées, et les sept autres cochées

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

### Requirement: Table des classes
Le formulaire de ce nœud, comme celui d'un jeu, SHALL montrer une table à une ligne par classe que la configuration peut citer, dans l'ordre des modèles, avec l'icône et le nom de la classe, puis une case par section : libellé, icône, style, arbre, formulaire et table. Une case SHALL être cochée si la présentation de la classe déclare la section. La table SHALL avoir un filtre, se trier par ses en-têtes, et ses cases se cocher sur place.

#### Scenario: Classes de l'annuaire
- **WHEN** l'on sélectionne le nœud `Présentations` de l'annuaire
- **THEN** la table a les lignes `Racine`, `Annuaire` et `Personne` ; `Personne` a les cases `Libellé`, `Icône`, `Formulaire` et `Table` cochées, et les cases `Style` et `Arbre` décochées

#### Scenario: Classe ajoutée au modèle
- **WHEN** l'on ajoute une classe `Service` au modèle, puis que l'on sélectionne `Présentations`
- **THEN** la table a une ligne `Service`, sans case cochée, et la configuration n'est pas modifiée

#### Scenario: Présentation retirée
- **WHEN** l'on décoche toutes les cases de `Annuaire`, puis que l'on applique
- **THEN** la configuration n'a plus de présentation de `Annuaire`, et sa ligne est toujours là
