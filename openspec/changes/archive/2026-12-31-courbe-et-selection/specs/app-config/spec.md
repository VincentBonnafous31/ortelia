## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.71`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.70"`
- **THEN** la lecture échoue avec une erreur qui cite `0.70` et `0.71`

### Requirement: Canaux d'une courbe
Le widget `Chart` SHALL accepter `send` et `receive`, avec les règles de ceux d'une table.

#### Scenario: Courbe qui envoie
- **WHEN** le widget courbe d'une vue déclare `"send": "selection"` et `"receive": ["selection"]`, canal déclaré par l'application
- **THEN** la vérification réussit, et la courbe compte parmi les émetteurs et les récepteurs du canal

#### Scenario: Canal inconnu
- **WHEN** le widget courbe de la vue `courbe` déclare `"send": "autre"`, que l'application ne déclare pas
- **THEN** la vérification échoue avec une erreur qui cite `courbe` et `autre`

## ADDED Requirements

### Requirement: Suivi de la sélection d'une courbe déclaré
Le widget `Chart` SHALL accepter une clé facultative `followSelection`, un booléen, avec les règles de celle d'une table : sa présence donne le bouton de suivi à la courbe, sa valeur en donne l'état initial. Une courbe qui la déclare MUST recevoir au moins un canal. Sinon, la vérification échoue avec une erreur qui cite la vue et `followSelection`.

#### Scenario: Courbe qui suit la sélection
- **WHEN** une courbe déclare un canal reçu et `"followSelection": true`
- **THEN** la vérification réussit, et la courbe a le bouton de suivi, actif à l'ouverture

#### Scenario: Courbe qui suit sans canal reçu
- **WHEN** la courbe de la vue `courbe` déclare `"followSelection": true` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite `courbe` et `followSelection`
