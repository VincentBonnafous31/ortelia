# Spec Delta

## ADDED Requirements

### Requirement: Synchronisation dans le schéma
Le schéma de `app.json` SHALL décrire l'action `SyncLabels` et la clé `toolbar` du widget `ContentTable`, et le modèle `ortelia:app` SHALL les décrire de même.

#### Scenario: Application de design conforme
- **WHEN** on valide `ortelia:design/app.json`, dont la table des libellés déclare un bandeau, contre le schéma
- **THEN** elle est conforme

#### Scenario: Schéma et modèle d'accord
- **WHEN** on compare le modèle `ortelia:app` au schéma
- **THEN** ils ont les mêmes clés pour `SyncLabels` et `ContentTable`
