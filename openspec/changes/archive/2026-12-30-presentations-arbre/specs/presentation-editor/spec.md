## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: Présentation faite sans appliquer entre-temps
Les sections d'une présentation SHALL pouvoir être créées et remplies en une seule fois dans son formulaire : sa classe est celle que connaissent les boîtes de choix de ses sections et les conditions de ses règles, celles d'une section cochée sans être appliquée comprises.

#### Scenario: Présentation refaite
- **WHEN** dans une copie de l'annuaire en mode design dont la présentation de `Personne` a été supprimée, on coche la case `Libellé` de `Personne` dans la table des classes et applique, puis, dans le formulaire de son nœud, coche `Table`, y retire toutes les colonnes et en ajoute une au chemin `prenom`, choisi dans sa boîte, puis applique une seule fois
- **THEN** la configuration n'a pas d'erreur, l'arbre de la fenêtre principale nomme les personnes par leur nom, et sa table a la seule colonne `Prénom`

### Requirement: Onglet gardé d'une présentation à l'autre
L'onglet montré pour une présentation SHALL être montré aussi pour la suivante.

#### Scenario: Tables comparées
- **WHEN** l'onglet « Table » de `Présentation : Personne` est montré, et que l'on sélectionne `Présentation : Annuaire`
- **THEN** l'onglet « Table » est montré, sa case décochée

### Requirement: Nœud des présentations
Sous « Application », l'arbre SHALL avoir un nœud pour les présentations, « Présentations » en français et « Presentations » en anglais, là même si l'application n'en déclare aucune. Sous lui, comme sous un jeu de présentations, SHALL venir un nœud par présentation déclarée, dans l'ordre de `app.json`, et aucun pour une classe sans présentation. Une présentation créée ou retirée dans la table des classes SHALL paraître ou disparaître dans l'arbre à Appliquer.

#### Scenario: Nœud de l'annuaire
- **WHEN** l'annuaire est en mode design
- **THEN** l'arbre a sous `Présentations` les nœuds `Présentation : Racine`, `Présentation : Annuaire` et `Présentation : Personne`, sans enfant

#### Scenario: Présentation d'une classe ajoutée
- **WHEN** l'on ajoute une classe `Service` au modèle, coche sa case `Table`, puis applique
- **THEN** l'arbre a un nœud `Présentation : Service`, et la table des classes est toujours montrée, sa ligne `Service` sélectionnée

#### Scenario: Jeu de présentations
- **WHEN** l'application a un jeu `compact` qui déclare une présentation de `Personne`
- **THEN** le nœud de ce jeu a un enfant, `Présentation : Personne`

### Requirement: Table des classes
Le formulaire de ce nœud, comme celui d'un jeu, SHALL montrer une table à une ligne par classe que la configuration peut citer, dans l'ordre des modèles, avec l'icône et le nom de la classe, puis une case par section : libellé, icône, style, arbre, formulaire et table. Une case SHALL être cochée si la présentation de la classe déclare la section. La table SHALL avoir un filtre, se trier par ses en-têtes, et ses cases se cocher sur place, plusieurs de suite avant d'appliquer. Elle MUST NOT avoir de fiche : les sections d'une classe se règlent dans le formulaire de sa présentation.

#### Scenario: Classes de l'annuaire
- **WHEN** l'on sélectionne le nœud `Présentations` de l'annuaire
- **THEN** la table a les lignes `Racine`, `Annuaire` et `Personne` ; `Personne` a les cases `Libellé`, `Icône`, `Formulaire` et `Table` cochées, et les cases `Style` et `Arbre` décochées

#### Scenario: Classe ajoutée au modèle
- **WHEN** l'on ajoute une classe `Service` au modèle, puis que l'on sélectionne `Présentations`
- **THEN** la table a une ligne `Service`, sans case cochée, et la configuration n'est pas modifiée

#### Scenario: Présentation retirée
- **WHEN** l'on décoche toutes les cases de `Annuaire`, puis que l'on applique
- **THEN** la configuration n'a plus de présentation de `Annuaire`, l'arbre n'a plus son nœud, et sa ligne est toujours là

#### Scenario: Plusieurs classes cochées
- **WHEN** dans une copie de l'annuaire en mode design dont toutes les présentations ont été supprimées, on coche `Libellé` et `Table` pour `Personne`, `Arbre` pour `Annuaire`, puis applique une seule fois
- **THEN** la configuration a ces deux présentations, et la table est montrée tout du long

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

### Requirement: Présentations refaites sans JSON
Les présentations de l'annuaire SHALL pouvoir se refaire dans la fenêtre de design, en partant des sections préremplies.

#### Scenario: Annuaire refait
- **WHEN** dans une copie de l'annuaire en mode design, on retire toutes les présentations et applique, puis coche les cases de `Racine`, `Annuaire` et `Personne` et applique, choisit l'icône de chacune dans son formulaire, applique, enregistre et rouvre l'application
- **THEN** elle s'ouvre sans erreur, l'arbre nomme les personnes par leur `nom`, et la table et le formulaire montrent les attributs de `Personne`

## REMOVED Requirements

### Requirement: Onglet de la case cochée
**Reason** : la table des classes n'a plus de fiche sous elle ; aucun onglet n'est à montrer quand on coche une case. La règle reste pour toute table à une ligne par objet qui a une fiche.
**Migration** : voir « Case d'un contenu dans une cellule » de `form-contents`. Dans la fenêtre de design, un double-clic sur la ligne montre la présentation.
