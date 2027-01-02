# Spec Delta

## ADDED Requirements

### Requirement: Attribut à plusieurs valeurs cité
Un attribut à plusieurs valeurs SHALL pouvoir être cité par une colonne, un tri initial, un champ, un libellé, un gabarit et une condition. Partout ailleurs où `app.json` cite un attribut dont il lit la valeur (série, lacune ou seuil d'une courbe, attribut qui reçoit le résultat d'une boîte), il MUST faire échouer la vérification, avec une erreur qui cite l'attribut, dit qu'il a plusieurs valeurs, et est située sur la clé en cause.

#### Scenario: Colonne et libellé
- **WHEN** la présentation de `Station` a une colonne `tags` et un gabarit de libellé `{nom} ({tags})`
- **THEN** la vérification réussit, et une station `Brest` de `tags` `cote`, `vent` a pour libellé `Brest (cote, vent)`

#### Scenario: Série d'une courbe
- **WHEN** la série d'une courbe a `y` valant `seuils`, une liste de `Float`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `seuils`, et dit qu'il a plusieurs valeurs

### Requirement: Descripteur d'un attribut à plusieurs valeurs
Un descripteur SHALL pouvoir donner des `values` à un attribut à plusieurs valeurs, pour chacune d'elles. Il MUST NOT lui donner `editable`, `chooser` ni `creator` ; sinon, la vérification échoue avec une erreur qui cite la classe et l'attribut.

#### Scenario: Sélecteur
- **WHEN** un descripteur de `Station` donne un `chooser` à `tags`
- **THEN** la vérification échoue avec une erreur qui cite `Station` et `tags`

#### Scenario: Valeurs décrites
- **WHEN** un descripteur décrit la valeur 0 de `seuils` par un texte
- **THEN** la vérification réussit, et ce texte remplace 0 dans la cellule d'une station de `seuils` 0 et 2

## MODIFIED Requirements

### Requirement: Colonnes vérifiées contre le modèle
Une colonne SHALL désigner par `path` un attribut de la classe de la présentation, hérité compris, ou, si elle déclare `of`, une propriété d'un conteneur (voir « Colonne d'un conteneur vérifiée »), et peut donner une largeur en points (`width`, entre 20 et 2 000), un alignement (`align` : `left`, `center` ou `right`), un format (`format`), une unité et un nombre de décimales (`unit`, `decimals`, voir « Réglages d'un nombre vérifiés »), une icône (`icon`), le masquage de sa valeur (`hideValue`, voir « Icône d'une colonne vérifiée »), un style (`style`, voir `styles`) et son masquage au départ (`hidden`, faux par défaut). Une liste de colonnes MUST NOT être toute masquée. Une liste de colonnes MUST NOT désigner deux fois le même attribut, ni deux fois le même `path` du même `of`. Absente ou vide, les colonnes sont celles d'une classe sans section `table` (voir `table-view` et `form-contents`). Une erreur cite la classe et la colonne.

#### Scenario: Attribut inconnu
- **WHEN** une colonne de la présentation de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Colonne en double
- **WHEN** la présentation de `Personne` a deux colonnes de chemin `nom`
- **THEN** la vérification échoue avec une erreur qui cite `nom`

#### Scenario: Alignement inconnu
- **WHEN** une colonne déclare `"align": "middle"`
- **THEN** la lecture échoue avec une erreur qui cite `middle`

#### Scenario: Section sans colonne
- **WHEN** la section table de `Personne` ne déclare que `"filter": true`
- **THEN** la vérification réussit

#### Scenario: Colonne masquée au départ
- **WHEN** la section table de `Personne` a les colonnes `nom` et `taille`, celle-ci avec `"hidden": true`, et trie par `taille`
- **THEN** la vérification réussit

#### Scenario: Colonnes toutes masquées
- **WHEN** la seule colonne de la section table de `Personne` déclare `"hidden": true`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

### Requirement: Widget compatible avec son attribut
Le widget d'un champ MUST convenir au type de son attribut : `TextField`, `TextArea`, `ColorField` et `UnitField` pour un texte, `NumberField` pour un entier ou un décimal, `CheckBox` pour un booléen, `ComboBox` et `RadioGroup` pour un énuméré, `DateField` pour une date, `DateTimeField` pour une date-heure. Pour un attribut à plusieurs valeurs, seul `TextField` convient, quel que soit le type. Sinon, la vérification échoue avec une erreur qui cite le chemin, le widget et le type.

#### Scenario: Case pour un texte
- **WHEN** le champ `nom`, de type `String`, a pour widget `CheckBox`
- **THEN** la vérification échoue avec une erreur qui cite `nom`, `CheckBox` et `String`

#### Scenario: Boutons radio pour un énuméré
- **WHEN** le champ `situation`, de type `SituationFamiliale`, a pour widget `RadioGroup`
- **THEN** la vérification réussit

#### Scenario: Couleur pour un entier
- **WHEN** le champ `nombre_enfants`, de type `Int`, a pour widget `ColorField`
- **THEN** la vérification échoue avec une erreur qui cite `nombre_enfants`, `ColorField` et `Int`

#### Scenario: Liste de nombres
- **WHEN** le champ `seuils`, une liste de `Float`, a pour widget `TextField`, puis `NumberField`
- **THEN** la première vérification réussit, la seconde échoue avec une erreur qui cite `seuils` et `NumberField`
