## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.69`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.68"`
- **THEN** la lecture échoue avec une erreur qui cite `0.68` et `0.69`

## ADDED Requirements

### Requirement: Écriture déclarée des coordonnées
`units` SHALL pouvoir déclarer `coordinates`, l'unité dans laquelle les coordonnées s'affichent tant que l'utilisateur n'en choisit pas une autre : `deg`, `rad` ou `dms`. Un champ ou une colonne d'une coordonnée SHALL pouvoir imposer l'une de ces trois unités. L'application MUST NOT déclarer une grandeur nommée `coordinate`.

#### Scenario: Écriture par défaut
- **WHEN** `app.json` déclare `"units": { "coordinates": "dms" }`
- **THEN** la latitude 48,4442 s'affiche `48°26'39,12" N`, et les autres angles restent dans l'unité du modèle

#### Scenario: Écriture imposée à une colonne
- **WHEN** la colonne `latitude` déclare `"unit": "dms"`, et que l'utilisateur choisit `rad` pour les coordonnées
- **THEN** la colonne reste en `dms`

#### Scenario: DMS pour un angle ordinaire
- **WHEN** la colonne `azimut`, dont le type n'est pas une coordonnée, déclare `"unit": "dms"`
- **THEN** la vérification échoue avec une erreur qui cite `azimut` et `dms`

#### Scenario: Grandeur réservée
- **WHEN** `units.quantities` déclare une grandeur `coordinate`
- **THEN** la vérification échoue avec une erreur qui cite `coordinate`
