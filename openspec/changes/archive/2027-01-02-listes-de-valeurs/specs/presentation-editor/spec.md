## MODIFIED Requirements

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
