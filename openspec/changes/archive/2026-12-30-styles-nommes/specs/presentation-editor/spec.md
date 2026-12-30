## MODIFIED Requirements

### Requirement: Formulaire d'une présentation
Dans la fenêtre de design, le formulaire de la ligne sélectionnée dans la table des classes, de l'application ou d'un jeu, SHALL montrer quatre onglets : « Libellé / Icône / Style / Arbre », « Formulaire », « Table » et « Comportement des champs ». Le premier SHALL montrer les sections libellé, icône, style et arbre l'une sous l'autre, le deuxième la section formulaire, le troisième la section table, chacune par le formulaire complet de sa classe (voir `form-contents`).

#### Scenario: Présentation de l'annuaire
- **WHEN** l'annuaire est en mode design, et que l'on sélectionne la ligne `Personne` du nœud `Présentations`
- **THEN** sous la table viennent quatre onglets, dont le premier est courant, avec les cases `Libellé` et `Icône` cochées et les cases `Style` et `Arbre` décochées

#### Scenario: Onglet de la table
- **WHEN** l'on choisit ensuite l'onglet « Table »
- **THEN** il montre la case `Table` cochée, les options de la table, ses colonnes, puis ses critères de tri

#### Scenario: Présentation d'un jeu
- **WHEN** l'on sélectionne une ligne de la table d'un jeu de présentations
- **THEN** son formulaire a les mêmes onglets

#### Scenario: Onglets en anglais
- **WHEN** la langue courante est `en`
- **THEN** les onglets sont `Label / Icon / Style / Tree`, `Form`, `Table` et `Field behavior`

### Requirement: Table des classes
Le formulaire de ce nœud, comme celui d'un jeu, SHALL montrer une table à une ligne par classe que la configuration peut citer, dans l'ordre des modèles, avec l'icône et le nom de la classe, puis une case par section : libellé, icône, style, arbre, formulaire et table. Une case SHALL être cochée si la présentation de la classe déclare la section. La table SHALL avoir un filtre et se trier par ses en-têtes.

#### Scenario: Classes de l'annuaire
- **WHEN** l'on sélectionne le nœud `Présentations` de l'annuaire
- **THEN** la table a les lignes `Racine`, `Annuaire` et `Personne` ; `Personne` a les cases `Libellé`, `Icône`, `Formulaire` et `Table` cochées, et les cases `Style` et `Arbre` décochées

#### Scenario: Classe ajoutée au modèle
- **WHEN** l'on ajoute une classe `Service` au modèle, puis que l'on sélectionne `Présentations`
- **THEN** la table a une ligne `Service`, sans case cochée, et la configuration n'est pas modifiée

#### Scenario: Présentation retirée
- **WHEN** l'on décoche toutes les cases de `Annuaire`, puis que l'on applique
- **THEN** la configuration n'a plus de présentation de `Annuaire`, et sa ligne est toujours là

### Requirement: Section préremplie
Cocher la case d'une section, dans la table ou dans le formulaire, SHALL l'écrire telle qu'elle s'applique à la classe : une copie de la section qu'elle tient d'une classe mère ou d'un jeu parent ; sinon, une colonne par attribut pour la table, avec un filtre et le nombre d'éléments, un champ par attribut et par référence non contenante pour le formulaire, un enfant par référence de contenance pour l'arbre, l'identifiant ou le premier attribut texte pour le libellé, tous hérités compris. Le champ d'une date SHALL avoir le widget `DateField`, celui d'une date avec heure le widget `DateTimeField` : il n'y a plus que le format à choisir. Une icône ou un style que rien ne donne SHALL rester à choisir.

#### Scenario: Table déduite
- **WHEN** dans une copie de l'annuaire en mode design, on décoche la case `Table` de `Personne`, la recoche, puis applique
- **THEN** sa section table a une colonne par attribut de `Personne`, dans l'ordre du modèle, un filtre et le nombre d'éléments, et la configuration n'a pas d'erreur

#### Scenario: Section de la classe mère
- **WHEN** la classe `Employe` hérite de `Personne`, et que l'on coche sa case `Table`
- **THEN** sa section table a les colonnes de celle de `Personne`

#### Scenario: Section du jeu parent
- **WHEN** dans un jeu `compact` sans présentation, on coche la case `Formulaire` de `Personne`
- **THEN** sa section formulaire a les éléments de celle du jeu par défaut

#### Scenario: Arbre déduit
- **WHEN** l'on décoche puis recoche la case `Arbre` de `Racine`
- **THEN** sa section arbre a le seul enfant `annuaire`

#### Scenario: Widget d'une date
- **WHEN** l'on décoche la case `Formulaire` de `Personne`, la recoche, puis applique
- **THEN** le champ `date_naissance` a le widget `DateField`, `inscription` le widget `DateTimeField`, et les autres champs aucun

### Requirement: Onglet de la case cochée
Cocher une case de la table des classes SHALL montrer l'onglet de la section créée, sous la table. Décocher une case SHALL laisser l'onglet montré.

#### Scenario: Formulaire coché
- **WHEN** l'onglet « Libellé / Icône / Style / Arbre » de `Personne` est montré, et que l'on coche la case `Formulaire` de sa ligne
- **THEN** l'onglet « Formulaire » est montré

#### Scenario: Case décochée
- **WHEN** l'on décoche ensuite la case `Table` de cette ligne
- **THEN** l'onglet « Formulaire » est toujours montré

## ADDED Requirements

### Requirement: Styles d'une présentation choisis
Le formulaire de la section `Style` d'une présentation, et celui du style d'une colonne, SHALL montrer le style par défaut, puis les règles en table avec leur fiche. Un style SHALL s'y choisir dans la liste de ceux de l'application, et la condition d'une règle s'éditer comme celle d'une icône.

#### Scenario: Style des lignes sans JSON
- **WHEN** dans une copie de l'annuaire en mode design, on ajoute un style `discret`, applique, coche la case `Style` de `Personne`, ajoute une règle qui compare `contact_autorise` à `false` et choisit `discret`, puis applique et enregistre
- **THEN** `app.json` déclare le style et la règle, sans erreur, et dans la fenêtre principale, les lignes des personnes sans contact autorisé ont ce style

#### Scenario: Style d'une colonne sans JSON
- **WHEN** l'on coche ensuite la case `Style` de la colonne `nom`, y choisit `discret` par défaut, puis applique
- **THEN** toutes les cellules de cette colonne ont ce style
