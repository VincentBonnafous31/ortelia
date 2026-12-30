## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.59`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.58"`
- **THEN** la lecture échoue avec une erreur qui cite `0.58` et `0.59`

## ADDED Requirements

### Requirement: Place des boutons d'une liste vérifiée
Les widgets `ContentTable` et `ContentTree`, seuls ou dans la clé `viewer` d'un `ContentWithForm`, SHALL accepter une clé facultative `buttons`, `above` (par défaut) ou `left`, la place des boutons de la liste. Une autre valeur MUST être refusée.

#### Scenario: Boutons à gauche
- **WHEN** un champ de contenu a pour widget `{ "_type_": "ContentTable", "buttons": "left" }`, puis un `ContentWithForm` dont `viewer` est `{ "_type_": "ContentTree", "buttons": "left" }`
- **THEN** la vérification réussit dans les deux cas

#### Scenario: Place inconnue
- **WHEN** la clé `buttons` vaut `right`
- **THEN** la lecture échoue avec une erreur qui cite `right`
