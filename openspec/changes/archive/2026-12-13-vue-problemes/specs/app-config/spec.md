# Spec Delta

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.23`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.22"`
- **THEN** la lecture échoue avec une erreur qui cite `0.22` et `0.23`

## ADDED Requirements

### Requirement: Document d'une table
Le widget `Table` SHALL accepter une clé facultative `document`, qui MUST valoir `ortelia:problems`, le document des problèmes (voir `problems-view`). Sans cette clé, la table montre le document de l'application. Son chemin `data` est alors vérifié contre le modèle du document des problèmes, et MUST être `/problems`. Les widgets `Tree`, `Form` et `Empty`, et la vue, MUST NOT avoir de clé `document`.

#### Scenario: Table des problèmes
- **WHEN** le widget d'une vue table `problemes` déclare `"document": "ortelia:problems"` et `"data": "/problems"`
- **THEN** la vérification réussit, et la classe affichée est `Problem`

#### Scenario: Document inconnu
- **WHEN** le widget de la vue table `problemes` déclare `"document": "ortelia:sources"`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `ortelia:sources`

#### Scenario: Chemin hors du document des problèmes
- **WHEN** le widget de la vue table `problemes` déclare `"document": "ortelia:problems"` et `"data": "/annuaire/personnes"`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `annuaire`

#### Scenario: Arbre d'un autre document
- **WHEN** le widget arbre de la vue `arbre` déclare `"document": "ortelia:problems"`
- **THEN** la lecture échoue avec une erreur qui cite `document`

### Requirement: Restrictions d'une table du document des problèmes
Une table du document des problèmes MUST NOT avoir de clé `receive`, `toolbar`, `contextMenu` ni `presentations` : elle ne reçoit aucune sélection, aucune action ne s'y applique, et ses colonnes sont celles d'Ortelia. Sinon, la vérification échoue avec une erreur qui cite la vue et la clé. Elle SHALL accepter `send`.

#### Scenario: Table des problèmes qui reçoit
- **WHEN** le widget de la vue table `problemes`, du document des problèmes, déclare `"receive": ["selection"]`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `receive`

#### Scenario: Bandeau d'une table des problèmes
- **WHEN** le widget de la vue table `problemes`, du document des problèmes, déclare un `toolbar`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `toolbar`

#### Scenario: Table des problèmes qui envoie
- **WHEN** le widget de la vue table `problemes`, du document des problèmes, déclare `"send": "selection"`
- **THEN** la vérification réussit, et le widget de `problemes` envoie sur `selection`

### Requirement: Suivi de la sélection d'un arbre
Le widget `Tree` SHALL accepter une clé facultative `followSelection`, un booléen : sa présence donne à l'arbre le bouton de suivi de la sélection, et sa valeur l'état initial de ce bouton (voir `tree-view`). Un arbre qui déclare `followSelection` MUST recevoir au moins un canal. Sinon, la vérification échoue avec une erreur qui cite la vue et `followSelection`. Les autres widgets, et la vue, MUST NOT avoir cette clé.

#### Scenario: Arbre qui suit la sélection
- **WHEN** le widget arbre de la vue `arbre` déclare `"receive": ["selection"]` et `"followSelection": true`
- **THEN** la vérification réussit, et l'arbre a le bouton de suivi, actif à l'ouverture

#### Scenario: Suivi sans canal reçu
- **WHEN** le widget arbre de la vue `arbre` déclare `"followSelection": true` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `followSelection`

#### Scenario: Suivi sur une table
- **WHEN** le widget table de la vue `personnes` déclare `"followSelection": true`
- **THEN** la lecture échoue avec une erreur qui cite `followSelection`

#### Scenario: Arbre sans la clé
- **WHEN** le widget arbre de la vue `arbre` de l'annuaire ne déclare pas `followSelection`
- **THEN** la lecture réussit, et l'arbre n'a pas de bouton de suivi
