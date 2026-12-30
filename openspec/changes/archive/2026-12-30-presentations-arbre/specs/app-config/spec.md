## ADDED Requirements

### Requirement: Lignes qui s'ouvrent
Le widget `ContentTable`, seul ou dans la clé `viewer` d'un `ContentWithForm`, SHALL accepter une clé facultative `openRows`, un booléen, faux par défaut : ses lignes s'ouvrent (voir « Objet d'une ligne ouvert » de `form-contents`). Elle SHALL être acceptée que les vues formulaires aient un canal d'envoi ou non : une présentation sert à plusieurs vues. Le widget `ContentTree` MUST NOT l'avoir.

#### Scenario: Table dont les lignes s'ouvrent
- **WHEN** un champ de contenu a pour widget `{ "_type_": "ContentTable", "openRows": true }`
- **THEN** la vérification réussit

#### Scenario: Arbre dont les lignes s'ouvrent
- **WHEN** un champ de contenu a pour widget `{ "_type_": "ContentTree", "openRows": true }`
- **THEN** la lecture échoue avec une erreur qui cite `openRows`

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.60`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.59"`
- **THEN** la lecture échoue avec une erreur qui cite `0.59` et `0.60`

### Requirement: Envoi et réception selon le widget
Les widgets `Table`, `Tree` et `Form` SHALL accepter `send` et `receive`. Une table et un arbre envoient leur sélection à chaque changement ; un formulaire envoie l'objet d'une ligne que l'on ouvre dans une table qui déclare `openRows` (voir « Objet d'une ligne ouvert » de `form-contents`). Le widget `Empty` MUST NOT avoir de `send` ni de `receive`. La vue MUST NOT avoir de clé `send` ni `receive` : ses canaux sont ceux de son widget. Sinon, la lecture échoue avec une erreur qui cite la clé.

#### Scenario: Formulaire qui envoie
- **WHEN** le widget formulaire de la vue `proprietes` déclare `"send": "personne"`
- **THEN** la lecture réussit, et le widget de `proprietes` envoie sur `personne`

#### Scenario: Widget vide qui reçoit
- **WHEN** le widget `Empty` d'une vue déclare `"receive": ["personne"]`
- **THEN** la lecture échoue avec une erreur qui cite `receive`

#### Scenario: Canal déclaré sur la vue
- **WHEN** la vue `personnes` déclare `"send": "personne"` à côté de son widget, et non dans son widget
- **THEN** la lecture échoue avec une erreur qui cite `send`

#### Scenario: Arbre qui envoie et reçoit
- **WHEN** le widget arbre de la vue `arbre` déclare `"send": "personne"` et `"receive": ["personne"]`
- **THEN** la lecture réussit, et le widget de `arbre` envoie sur `personne` et le reçoit
