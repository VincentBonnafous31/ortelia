## MODIFIED Requirements

### Requirement: Widget par défaut
Un champ sans widget déclaré SHALL recevoir le widget par défaut du type de son attribut : `TextField` pour un texte, `NumberField` pour un entier ou un décimal, `CheckBox` pour un booléen, `ComboBox` pour un énuméré, `DateField` pour une date et `DateTimeField` pour une date-heure. Le champ d'une référence non contenante simple SHALL recevoir `ComboBox`, celui d'une référence non contenante multiple `TextField`, non modifiable (voir `object-references`).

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

## ADDED Requirements

### Requirement: Référence simple en liste
La liste déroulante (`ComboBox`) d'une référence non contenante simple SHALL montrer, fermée, l'icône et le libellé de la cible dans la copie de travail, calculés comme dans l'arbre, avec les valeurs du document. Pour une référence non résolue, elle SHALL montrer l'identifiant gardé suivi de « (introuvable) » dans la langue courante, sans icône. Pour une référence vide, ou sans objet montré, la liste SHALL être vide.

#### Scenario: Type d'un attribut
- **WHEN** l'éditeur de modèles montre l'attribut `taille` de `Personne`, la langue courante étant `fr`
- **THEN** la liste du champ `Type` montre l'icône `type-de-base` et le libellé `Type de base : Float`

#### Scenario: Super-classe vide
- **WHEN** l'éditeur de modèles montre la classe `Personne`
- **THEN** la liste du champ `Super-classe` est vide

#### Scenario: Référence non résolue
- **WHEN** après la suppression de la classe `Personne`, l'éditeur de modèles montre la référence `personnes` d'`Annuaire`, la langue courante étant `fr`
- **THEN** la liste du champ `Type` montre `Personne (introuvable)`, sans icône ; en anglais, `Personne (not found)`
