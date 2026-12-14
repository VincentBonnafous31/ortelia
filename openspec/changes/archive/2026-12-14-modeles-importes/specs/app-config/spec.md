## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.25`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.24"`
- **THEN** la lecture échoue avec une erreur qui cite `0.24` et `0.25`

### Requirement: Genre d'une source
Une source SHALL déclarer son genre par `_type_` : `File` ou `ModelImports`. Une source `File` SHALL avoir les clés obligatoires `id`, `format` et `target`, et les clés facultatives `file`, `label` et `readOnly`. Une source `ModelImports` SHALL avoir les clés obligatoires `id`, `of` et `target`, et la clé facultative `label` ; elle n'a ni `file`, ni `format`, ni `readOnly` (elle est toujours en lecture seule). Un autre genre, une clé manquante ou une clé en trop MUST être refusé par la lecture, avec une erreur qui le cite.

#### Scenario: Source sans genre
- **WHEN** une source n'a pas de clé `_type_`
- **THEN** la lecture échoue avec une erreur qui cite `_type_`

#### Scenario: Genre inconnu
- **WHEN** une source déclare `"_type_": "Rest"`
- **THEN** la lecture échoue avec une erreur qui cite `Rest`

#### Scenario: Fichier d'une source des modèles importés
- **WHEN** une source `ModelImports` déclare `"file": "a.model.json"`
- **THEN** la lecture échoue avec une erreur qui cite `file`

### Requirement: Source d'une action vérifiée
La clé `source` d'une action de source MUST désigner une source `File` de `sources`. Sinon, la vérification échoue avec une erreur qui cite l'action et la source.

#### Scenario: Source inconnue
- **WHEN** l'action `ouvrir-modele` déclare `"source": "modeles"`
- **THEN** la vérification échoue avec une erreur qui cite `ouvrir-modele` et `modeles`

#### Scenario: Source des modèles importés
- **WHEN** l'action `recharger-modele` déclare `"source": "modeles-importes"`, une source `ModelImports`
- **THEN** la vérification échoue avec une erreur qui cite `recharger-modele` et `modeles-importes`

## ADDED Requirements

### Requirement: Source des modèles importés vérifiée
La clé `of` d'une source `ModelImports` MUST désigner une source `File` dont la cible est de la classe `Model` du métamodèle intégré, ou d'une de ses sous-classes, ce qui demande que le modèle de l'application importe `ortelia:metamodel`. Sa cible MUST être une référence de contenance multiple dont le type est cette classe `Model`, ou une de ses classes parentes. Sinon, la vérification échoue avec une erreur qui cite la source et la clé en cause. Une source `ModelImports` suit les règles d'une branche de « Un fichier, une branche ».

#### Scenario: Source suivie inconnue
- **WHEN** la source `modeles-importes` déclare `"of": "modeles"`, qu'aucune source ne déclare
- **THEN** la vérification échoue avec une erreur qui cite `modeles-importes` et `of`

#### Scenario: Source suivie qui ne lit pas un modèle
- **WHEN** la source `modeles-importes` déclare `"of": "types-de-base"`, de cible `/baseTypes/types`
- **THEN** la vérification échoue avec une erreur qui cite `modeles-importes` et `of`

#### Scenario: Cible simple
- **WHEN** la source `modeles-importes` a pour cible `/model`, une référence simple
- **THEN** la vérification échoue avec une erreur qui cite `modeles-importes` et `target`

#### Scenario: Source de l'éditeur
- **WHEN** le système vérifie `examples/model-editor/app.json`
- **THEN** la source `modeles-importes` suit `modele` et a pour cible `/imported/models`, sans erreur
