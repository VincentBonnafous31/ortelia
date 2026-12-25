# Spec Delta

## MODIFIED Requirements

### Requirement: Descripteurs de propriété
La section `features` d'une présentation SHALL décrire des propriétés de sa classe, une entrée par propriété : un attribut, ou une référence qui cite un sélecteur (`chooser`), un créateur (`creator`) ou les deux. Pour une classe et une propriété, le descripteur SHALL être l'entrée de la classe la plus proche, elle-même puis ses classes mères, qui décrit cette propriété, prise en entier. Un attribut que nulle classe ne décrit SHALL être modifiable, sans valeur montrée par un texte, ni sélecteur, ni créateur.

#### Scenario: Entrée héritée malgré une section redéclarée
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Personne` décrit `nombre_enfants`, et que celle de `Employe` déclare une section `features` qui ne décrit que `taille`
- **THEN** pour `Employe`, le descripteur de `nombre_enfants` est celui de `Personne`, et celui de `taille` est celui de `Employe`

#### Scenario: Entrée redéclarée prise en entier
- **WHEN** `Employe` hérite de `Personne`, que la présentation de `Personne` décrit `nombre_enfants` avec `editable: false`, et que celle de `Employe` décrit `nombre_enfants` avec une valeur montrée par un texte, sans `editable`
- **THEN** pour `Employe`, `nombre_enfants` est modifiable et a cette valeur montrée par un texte

#### Scenario: Attribut non décrit
- **WHEN** aucune présentation ne décrit `taille`
- **THEN** pour `Personne`, `taille` est modifiable, et ses valeurs sont toutes mises en forme selon `value-formats`

#### Scenario: Référence décrite par son sélecteur
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "classe" }`
- **THEN** pour une classe, le descripteur de la référence `superClass` cite le sélecteur `classe`

#### Scenario: Référence décrite par son créateur
- **WHEN** la présentation de `Create` décrit `{ "path": "label", "creator": "nouveau-texte" }`
- **THEN** pour une action de création, le descripteur de la référence `label` cite le créateur `nouveau-texte`
