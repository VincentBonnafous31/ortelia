## ADDED Requirements

### Requirement: Onglet de la case cochée
Cocher une case de la table des classes SHALL montrer l'onglet de la section créée, sous la table. Décocher une case SHALL laisser l'onglet montré.

#### Scenario: Formulaire coché
- **WHEN** l'onglet « Libellé / Icône / Arbre » de `Personne` est montré, et que l'on coche la case `Formulaire` de sa ligne
- **THEN** l'onglet « Formulaire » est montré

#### Scenario: Case décochée
- **WHEN** l'on décoche ensuite la case `Table` de cette ligne
- **THEN** l'onglet « Formulaire » est toujours montré

## MODIFIED Requirements

### Requirement: Section préremplie
Cocher la case d'une section, dans la table ou dans le formulaire, SHALL l'écrire telle qu'elle s'applique à la classe : une copie de la section qu'elle tient d'une classe mère ou d'un jeu parent ; sinon, une colonne par attribut pour la table, un champ par attribut et par référence non contenante pour le formulaire, un enfant par référence de contenance pour l'arbre, l'identifiant ou le premier attribut texte pour le libellé, tous hérités compris. Le champ d'une date SHALL avoir le widget `DateField`, celui d'une date avec heure le widget `DateTimeField` : il n'y a plus que le format à choisir. Une icône que rien ne donne SHALL rester à choisir.

#### Scenario: Table déduite
- **WHEN** dans une copie de l'annuaire en mode design, on décoche la case `Table` de `Personne`, la recoche, puis applique
- **THEN** sa section table a une colonne par attribut de `Personne`, dans l'ordre du modèle, et la configuration n'a pas d'erreur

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
