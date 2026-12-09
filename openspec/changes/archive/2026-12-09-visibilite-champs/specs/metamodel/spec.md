## MODIFIED Requirements

### Requirement: Contraintes du métamodèle sans problème sur les exemples
Le métamodèle SHALL déclarer les contraintes `bornes`, `cycleHeritage`, `packageUnique`, `identifiantObligatoire`, `facetteMotif`, `facetteLongueurMin`, `facetteLongueurMax`, `facetteMin` et `facetteMax`, chacune avec une clé de message. Les fichiers de modèle des exemples MUST les respecter.

#### Scenario: Exemples sans problème
- **WHEN** des copies de `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` sont chacune ouvertes comme données de l'éditeur
- **THEN** la validation ne donne aucun problème

## ADDED Requirements

### Requirement: Facettes selon le type de base dans les données
Les contraintes `facetteMotif` (propriété `pattern`), `facetteLongueurMin` (`minLength`) et `facetteLongueurMax` (`maxLength`) du métamodèle (classe `DataType`, sévérité `WARNING`) SHALL signaler une facette qui a une valeur alors que le type de base n'est pas `String`. Les contraintes `facetteMin` (`min`) et `facetteMax` (`max`) SHALL signaler une facette qui a une valeur alors que le type de base n'est ni `Int` ni `Float`. Une facette sans valeur n'est jamais signalée.

#### Scenario: Motif d'un texte
- **WHEN** un type de donnée de type de base `String` a un motif et une longueur maximale
- **THEN** ces contraintes ne donnent aucun problème pour lui

#### Scenario: Motif d'un entier
- **WHEN** un type de donnée de type de base `Int` a un motif
- **THEN** la contrainte `facetteMotif` donne un problème `WARNING` sur ce type de donnée et sa propriété `pattern`, et aucune autre contrainte de facette n'en donne

#### Scenario: Minimum d'une date
- **WHEN** un type de donnée de type de base `Date` a un minimum et un maximum
- **THEN** les contraintes `facetteMin` et `facetteMax` donnent chacune un problème `WARNING`, sur `min` et sur `max`

#### Scenario: Minimum d'un décimal
- **WHEN** un type de donnée de type de base `Float` a un minimum
- **THEN** la contrainte `facetteMin` ne donne aucun problème pour lui
