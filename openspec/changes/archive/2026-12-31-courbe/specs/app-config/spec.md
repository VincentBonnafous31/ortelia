## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.70`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.69"`
- **THEN** la lecture échoue avec une erreur qui cite `0.69` et `0.70`

### Requirement: Données selon le widget
Les widgets `Table`, `Tree` et `Chart` MUST avoir un chemin de données (`data`), et les widgets `Empty` et `Form` MUST NOT en avoir. La vue MUST NOT avoir de clé `data` : ses données sont celles de son widget. Sinon, la lecture échoue avec une erreur qui cite `data`.

#### Scenario: Table sans données
- **WHEN** le widget table de la vue `personnes` n'a pas de clé `data`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Arbre sans données
- **WHEN** le widget arbre de la vue `arbre` n'a pas de clé `data`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Courbe sans données
- **WHEN** le widget courbe de la vue `courbe` n'a pas de clé `data`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Vue vide avec des données
- **WHEN** le widget `Empty` de la vue `proprietes` a pour données `/annuaire/personnes`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Vue formulaire avec des données
- **WHEN** le widget formulaire de la vue `proprietes` a pour données `/annuaire/personnes`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Données sur la vue
- **WHEN** la vue `personnes` déclare `"data": "/annuaire/personnes"` à côté de son widget, comme au format 0.6
- **THEN** la lecture échoue avec une erreur qui cite `data`

## ADDED Requirements

### Requirement: Données d'une courbe vérifiées
Les données du widget `Chart` SHALL suivre les règles de celles d'une table, `from` compris, mais leur chemin MUST NOT traverser de liste : les mesures de plusieurs objets ne font pas une courbe. Sinon, la vérification échoue avec une erreur qui cite la vue et la liste traversée.

#### Scenario: Mesures du capteur reçu
- **WHEN** une courbe déclare `"from": "Capteur"`, `"data": "/mesures"` et un canal reçu
- **THEN** la vérification réussit

#### Scenario: Liste traversée
- **WHEN** une courbe a pour données `/stations/interventions`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `stations`

#### Scenario: Départ sans canal reçu
- **WHEN** une courbe déclare `"from": "Capteur"` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `from`

### Requirement: Série d'une courbe vérifiée
Le widget `Chart` MUST déclarer dans `series` une série, et une seule. Une série MUST avoir `class`, la classe de la liste ou l'une de ses sous-classes, abstraite ou non, `x`, un attribut `Date` ou `DateTime` de cette classe, et `y`, un attribut `Int` ou `Float`. Sinon, la vérification échoue avec une erreur qui cite la vue et ce qui est refusé, située sur la clé en cause.

#### Scenario: Attribut hérité
- **WHEN** la série a la classe `Releve`, `x` valant `instant`, déclaré par `Mesure`, et `y` valant `valeur`
- **THEN** la vérification réussit

#### Scenario: Sans série
- **WHEN** une courbe déclare `"series": []`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `series`

#### Scenario: Deux séries
- **WHEN** une courbe déclare deux séries
- **THEN** la vérification échoue avec une erreur qui cite la vue et `series`

#### Scenario: Classe étrangère à la liste
- **WHEN** la série a la classe `Station`, dans une courbe de `/mesures`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `Station`

#### Scenario: Attribut inconnu
- **WHEN** la série de classe `Mesure` a `y` valant `valeur`, un attribut de `Releve`
- **THEN** la vérification échoue avec une erreur qui cite `Mesure` et `valeur`

#### Scenario: Valeur qui n'est pas un nombre
- **WHEN** la série a `y` valant `qualite`, une énumération
- **THEN** la vérification échoue avec une erreur qui cite la vue et `qualite`

### Requirement: Lacunes d'une courbe vérifiées
Le widget `Chart` SHALL accepter une liste facultative `gaps`. Chacune MUST avoir `class`, avec la règle de celle d'une série, et `start`, un attribut `Date` ou `DateTime` de cette classe ; `end`, du même genre, est facultatif. Sinon, la vérification échoue avec une erreur située sur la clé en cause.

#### Scenario: Lacune complète
- **WHEN** une courbe déclare une lacune de classe `Lacune`, de `instant` à `fin`
- **THEN** la vérification réussit

#### Scenario: Fin qui n'est pas un instant
- **WHEN** la lacune a `end` valant `cause`, un texte
- **THEN** la vérification échoue avec une erreur qui cite la vue et `cause`

### Requirement: Canaux d'une courbe
Le widget `Chart` SHALL accepter `receive`, et MUST NOT avoir de `send`. Sinon, la lecture échoue avec une erreur qui cite `send`.

#### Scenario: Courbe qui envoie
- **WHEN** le widget courbe d'une vue déclare `"send": "personne"`
- **THEN** la lecture échoue avec une erreur qui cite `send`
