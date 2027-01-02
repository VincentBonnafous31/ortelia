# Spec Delta

## MODIFIED Requirements

### Requirement: Widget par défaut
Un champ sans widget déclaré SHALL recevoir le widget par défaut du type de son attribut : `TextField` pour un texte, `NumberField` pour un entier ou un décimal, `CheckBox` pour un booléen, `ComboBox` pour un énuméré, `DateField` pour une date et `DateTimeField` pour une date-heure. Le champ d'un attribut à plusieurs valeurs SHALL recevoir `TextField`, non modifiable, qui montre le texte de la liste (voir `value-formats`). Le champ d'une référence non contenante simple SHALL recevoir `ComboBox`, celui d'une référence non contenante multiple `TextField`, non modifiable (voir `object-references`).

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

#### Scenario: Widget d'une liste de valeurs
- **WHEN** le formulaire déduit d'une station montre `tags`, de valeurs `cote` et `vent`
- **THEN** le champ `tags` a le widget `TextField`, montre `cote, vent`, et n'est pas modifiable

#### Scenario: Liste gardée par le formulaire
- **WHEN** dans ce formulaire, on change le nom de la station et applique
- **THEN** ses `tags` sont inchangés
