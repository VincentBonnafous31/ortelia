# Spec Delta

## MODIFIED Requirements

### Requirement: Formulaire de la présentation
Le formulaire d'une classe SHALL être celui de la classe la plus proche, la classe elle-même puis ses classes mères, qui déclare un formulaire (voir `class-presentations`). Ses éléments SHALL être ceux de `form`, dans leur ordre.

#### Scenario: Formulaire de l'annuaire
- **WHEN** la présentation est créée pour `examples/annuaire`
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

### Requirement: Cellule d'un groupe, d'un séparateur, d'un texte
Un groupe, un séparateur et un texte SHALL occuper chacun une cellule de la grille de leur conteneur. Sans étendue déclarée, un groupe ou un séparateur SHALL occuper toute la ligne, et un texte une colonne. Un groupe SHALL avoir sa propre grille pour ses éléments, de colonnes `[0, 1]` (sans poids, puis de poids 1) par défaut.

#### Scenario: Groupe de l'annuaire
- **WHEN** la présentation est créée pour `examples/annuaire`
- **THEN** le groupe `personne-identite` occupe les colonnes 0 et 1 de la ligne 0 du formulaire, et sa grille, de deux colonnes, place `nom`, `prenom` et `date_naissance` sur ses lignes 0 à 2

#### Scenario: Deux groupes côte à côte
- **WHEN** un formulaire de quatre colonnes a deux groupes d'étendue 2
- **THEN** les deux groupes sont sur la ligne 0, l'un sur les colonnes 0 et 1, l'autre sur les colonnes 2 et 3

#### Scenario: Séparateur
- **WHEN** la présentation est créée pour `examples/annuaire`
- **THEN** le séparateur occupe à lui seul une ligne du formulaire, entre le champ `inscription` et le libellé de `notes`

### Requirement: Libellé d'un champ
Le libellé d'un champ SHALL être celui de son attribut, cherché comme l'en-tête d'une colonne (voir `labels`), ou, si le champ déclare la clé d'un texte (`label`), ce texte. Si l'attribut déclare une unité, elle SHALL suivre le libellé entre parenthèses.

#### Scenario: Libellé avec unité
- **WHEN** l'attribut `taille`, d'unité `m`, a pour libellé `Taille`
- **THEN** le libellé de son champ est `Taille (m)`

#### Scenario: Clé déclarée par le champ
- **WHEN** un champ de `nom` déclare la clé `personne-nom-usage`, de texte français `Nom d'usage`
- **THEN** le libellé du champ est `Nom d'usage`

### Requirement: Titre d'un groupe et texte fixe
Le titre d'un groupe et un texte fixe SHALL être le texte de leur clé dans la langue courante, ou `#clé#` s'il n'en a pas. Un groupe sans clé SHALL NOT avoir de titre.

#### Scenario: Titre du groupe de l'annuaire
- **WHEN** la langue courante est `fr`, et que `personne-identite` a pour texte `Identité`
- **THEN** le titre du groupe est `Identité`

#### Scenario: Texte sans libellé
- **WHEN** un texte fixe a la clé `personne-aide`, sans texte en français
- **THEN** il affiche `#personne-aide#`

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
