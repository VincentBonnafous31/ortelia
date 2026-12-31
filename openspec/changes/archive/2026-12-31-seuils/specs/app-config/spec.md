## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.72`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.71"`
- **THEN** la lecture échoue avec une erreur qui cite `0.71` et `0.72`

## ADDED Requirements

### Requirement: Seuils d'une courbe déclarés
Le widget `Chart` SHALL accepter une liste facultative `thresholds`, dont chaque élément est, par `_type_`, un `FixedThreshold`, avec un texte (`label`), une valeur (`value`) et une unité facultative (`unit`), ou un `AttributeThreshold`, avec une classe (`of`) et l'un de ses attributs (`path`). Les deux acceptent un style (`style`). Le texte d'un seuil compte parmi les textes cités (voir `labels`).

#### Scenario: Deux sortes de seuils
- **WHEN** une courbe déclare un `FixedThreshold` de texte `seuil-gel`, de valeur 0 et d'unité `degC`, et un `AttributeThreshold` lu dans `plage_max` de `Thermometre`
- **THEN** la vérification réussit, sans signaler `seuil-gel` comme inutilisé

#### Scenario: Sorte inconnue
- **WHEN** un seuil a pour `_type_` `Threshold`
- **THEN** la lecture échoue avec une erreur qui cite `Threshold`

### Requirement: Attribut d'un seuil vérifié
La classe `of` d'un `AttributeThreshold` MUST pouvoir contenir, directement ou non, les objets de la liste, elle ou l'une de ses sous-classes, et `path` MUST désigner un attribut `Int` ou `Float` de cette classe, hérité compris. Sinon, la vérification échoue avec une erreur qui cite la vue et ce qui est refusé, située sur la clé en cause.

#### Scenario: Sous-classe de l'objet reçu
- **WHEN** une courbe de `/mesures` depuis `Capteur` a un seuil de classe `Thermometre`, d'attribut `plage_max`
- **THEN** la vérification réussit

#### Scenario: Classe qui ne contient pas les mesures
- **WHEN** ce seuil a la classe `ZoneAlerte`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `ZoneAlerte`

#### Scenario: Attribut qui n'est pas un nombre
- **WHEN** ce seuil a `path` valant `unite`, un texte de `Capteur`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `unite`

### Requirement: Unité d'un seuil vérifiée
L'unité d'un `FixedThreshold` MUST être connue d'Ortelia ou de l'application, et déclarée si celle des mesures est lue dans les données. Si l'unité des mesures est celle du modèle, celle d'un seuil, fixe ou lue dans un attribut, MUST être de la même grandeur ; un seuil MUST NOT avoir d'unité si les mesures n'en ont pas. Sinon, la vérification échoue avec une erreur qui cite la vue.

#### Scenario: Unité absente
- **WHEN** l'unité des mesures est lue dans le capteur, et qu'un seuil fixe n'en déclare pas
- **THEN** la vérification échoue avec une erreur qui cite la vue et `unit`

#### Scenario: Unité inconnue
- **WHEN** un seuil fixe déclare l'unité `celsius`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `celsius`

#### Scenario: Autre grandeur que le modèle
- **WHEN** l'attribut des mesures a l'unité `degC` dans le modèle, et qu'un seuil fixe déclare `m/s`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `m/s`

#### Scenario: Unité du modèle par défaut
- **WHEN** l'attribut des mesures a l'unité `degC` dans le modèle, et qu'un seuil fixe n'en déclare pas
- **THEN** la vérification réussit

### Requirement: Couleur des points déclarée
Une série SHALL accepter une section `style` facultative, aux clés de celle d'une présentation, dont les conditions sont vérifiées contre la classe de la série (voir « Section `style` vérifiée » de `styles`). Une erreur SHALL citer la vue.

#### Scenario: Règle sur la qualité
- **WHEN** la série `Releve` déclare une règle dont la condition compare `qualite` à `DOUTEUSE`, et dont le style est déclaré
- **THEN** la vérification réussit

#### Scenario: Style inconnu
- **WHEN** la règle cite le style `douteux`, absent de `styles`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `douteux`, située à la clé `style` de la règle

#### Scenario: Condition sur un attribut inconnu
- **WHEN** la condition a pour chemin `fiabilite`
- **THEN** la vérification échoue avec une erreur qui cite `fiabilite`, située à la clé `path` de la condition

#### Scenario: Section vide
- **WHEN** la série déclare `"style": {}`
- **THEN** la vérification échoue avec une erreur qui cite la vue
