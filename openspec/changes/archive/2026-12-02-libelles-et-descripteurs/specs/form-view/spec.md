## MODIFIED Requirements

### Requirement: Formulaire de la présentation
Le formulaire d'une classe SHALL être celui de la classe la plus proche, la classe elle-même puis ses classes mères, qui déclare un formulaire (voir `class-presentations`). Ses éléments SHALL être ceux de `form`, dans leur ordre.

#### Scenario: Formulaire de l'annuaire
- **WHEN** la présentation est créée pour `examples/annuaire`
- **THEN** le formulaire de `Personne` contient, dans l'ordre :
  - le groupe `Personne.identite`, qui contient les champs `nom`, `prenom` et `date_naissance` ;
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
Si ni la classe ni aucune de ses classes mères ne déclare de formulaire, le formulaire SHALL avoir un champ par attribut de la classe, hérités compris, dans l'ordre du modèle (attributs des classes mères d'abord), chacun avec le widget par défaut de son type, dans une grille de deux colonnes : la première sans poids, pour les libellés, la seconde de poids 1, pour les widgets.

#### Scenario: Annuaire sans formulaire
- **WHEN** la présentation de `Personne` ne déclare pas de formulaire
- **THEN** le formulaire a neuf champs, `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription` et `notes`, chacun sur sa ligne, son libellé en colonne 0 et son widget en colonne 1
