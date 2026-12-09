## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.19`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.18"`
- **THEN** la lecture échoue avec une erreur qui cite `0.18` et `0.19`

## ADDED Requirements

### Requirement: Condition de visibilité d'un élément de formulaire
Un champ, un groupe, un séparateur et un texte fixe SHALL accepter une clé facultative `visible`, une condition (voir `conditions`). Sans elle, l'élément est toujours visible.

#### Scenario: Groupe visible selon le type de base
- **WHEN** un groupe du formulaire de `DataType` déclare `"visible": { "_type_": "Compare", "path": "baseType.name", "op": "EQ", "value": "String" }`
- **THEN** la vérification réussit, et le groupe a cette condition

#### Scenario: Élément sans condition
- **WHEN** un élément `Separator` ne déclare pas de clé `visible`
- **THEN** la lecture réussit, et le séparateur n'a pas de condition de visibilité

#### Scenario: Condition mal formée
- **WHEN** un champ déclare `"visible": { "_type_": "Compare", "path": "nom" }`
- **THEN** la lecture de `app.json` échoue avec une erreur qui cite `op`

### Requirement: Condition de visibilité vérifiée contre la classe
La condition `visible` d'un élément SHALL être vérifiée contre la classe de la présentation qui déclare le formulaire, comme la condition d'une règle d'icône (voir `conditions`). Une erreur SHALL citer la classe et situer la condition dans le formulaire, par la position de l'élément suivie de `visible` (`form.elements[2].visible`). Toutes les erreurs d'un formulaire SHALL être signalées.

#### Scenario: Chemin inconnu
- **WHEN** le deuxième élément du formulaire de `Personne` déclare `"visible": { "_type_": "IsSet", "path": "prenon" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `form.elements[1].visible` et `prenon`

#### Scenario: Condition dans un groupe
- **WHEN** le premier élément du formulaire de `Personne` est un groupe, et que son troisième élément déclare une condition `Compare` sur `nombre_enfants` dont la valeur est `beaucoup`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `form.elements[0].elements[2].visible`

#### Scenario: Erreur de condition et erreur d'étendue
- **WHEN** le formulaire de `Personne` a un champ dont la condition cite un chemin inconnu, et un séparateur d'étendue 5 dans une grille de deux colonnes
- **THEN** la vérification échoue avec deux erreurs
