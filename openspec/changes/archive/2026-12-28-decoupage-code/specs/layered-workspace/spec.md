## MODIFIED Requirements

### Requirement: Couches du workspace
Le workspace SHALL ranger ses crates en couches numérotées : 0 `ortelia-model` ; 1 `ortelia-config` ; 2 `ortelia-service` ; 3 `ortelia-presentation` ; 4 les crates `ortelia-ui-*` ; 5 l'exécutable `ortelia`. Les crates d'outillage du dépôt, qui ne font pas partie de l'application, sont déclarées comme outils.

#### Scenario: Le workspace livré respecte ses couches
- **WHEN** la vérification des couches est lancée sur le workspace de ce changement
- **THEN** elle ne signale aucune violation et se termine avec le code 0

### Requirement: Dépendances vers les couches inférieures uniquement
Une crate d'une couche MUST NOT dépendre d'une crate du workspace de même niveau ou de niveau supérieur. Elle peut dépendre de n'importe quelle couche inférieure, directement ou non. La règle vaut pour tous les types de dépendance : normale, de développement et de compilation.

#### Scenario: Dépendance vers une couche inférieure acceptée
- **WHEN** `ortelia-presentation` dépend de `ortelia-model`
- **THEN** la vérification ne signale rien pour cette dépendance

#### Scenario: Dépendance vers une couche supérieure refusée
- **WHEN** `ortelia-service` dépend de `ortelia-presentation`
- **THEN** la vérification signale une violation qui nomme les deux crates et leurs niveaux

#### Scenario: Dépendance entre crates de même niveau refusée
- **WHEN** `ortelia-ui-egui` dépend d'une autre crate `ortelia-ui-*`
- **THEN** la vérification signale une violation qui nomme les deux crates

#### Scenario: Dépendance de développement vers une couche supérieure refusée
- **WHEN** `ortelia-model` déclare `ortelia-service` comme dépendance de développement
- **THEN** la vérification signale une violation
