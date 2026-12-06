## MODIFIED Requirements

### Requirement: Formulaire déduit du modèle
Si ni la classe ni aucune de ses classes mères ne déclare de formulaire, le formulaire SHALL avoir un champ par attribut de la classe, hérités compris, dans l'ordre du modèle (attributs des classes mères d'abord), puis un champ par référence non contenante de la classe, héritées comprises, dans l'ordre du modèle, chacun avec le widget par défaut de son type, dans une grille de deux colonnes : la première sans poids, pour les libellés, la seconde de poids 1, pour les widgets. Les références de contenance n'ont pas de champ.

#### Scenario: Annuaire sans formulaire
- **WHEN** la présentation de `Personne` ne déclare pas de formulaire
- **THEN** le formulaire a neuf champs, `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription` et `notes`, chacun sur sa ligne, son libellé en colonne 0 et son widget en colonne 1

#### Scenario: Classe du métamodèle
- **WHEN** l'éditeur de modèles montre un objet `Class`, dont la présentation ne déclare pas de formulaire
- **THEN** le formulaire a les champs `name`, `abstract`, puis `superClass`, et aucun champ pour les références de contenance `attributes`, `references` et `constraints`

### Requirement: Widget par défaut
Un champ sans widget déclaré SHALL recevoir le widget par défaut du type de son attribut : `TextField` pour un texte, `NumberField` pour un entier ou un décimal, `CheckBox` pour un booléen, `ComboBox` pour un énuméré, `DateField` pour une date et `DateTimeField` pour une date-heure. Le champ d'une référence non contenante SHALL recevoir `TextField`, non modifiable (voir `object-references`).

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
- **THEN** le champ `type` a le widget `TextField`
