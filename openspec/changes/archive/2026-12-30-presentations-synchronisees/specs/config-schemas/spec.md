# config-schemas

## ADDED Requirements

### Requirement: Synchronisation des présentations dans le schéma
Le schéma de `app.json` SHALL décrire l'action `SyncPresentations`, avec les mêmes clés que `SyncLabels`, et la clé facultative `removable` d'un descripteur de propriété, un booléen. Le modèle `ortelia:app` SHALL les décrire de même.

#### Scenario: Action et clé décrites
- **WHEN** on lit `schemas/app.schema.json` et le modèle `ortelia:app`
- **THEN** les deux ont l'action `SyncPresentations`, de clés `id`, `label` et `shortcut`, et la clé `removable` d'un descripteur
