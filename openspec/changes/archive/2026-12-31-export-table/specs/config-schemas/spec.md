## ADDED Requirements

### Requirement: Exports dans le schéma
Le schéma de `app.json` SHALL décrire les actions `ExportCsv`, avec les valeurs permises de `separator` et de `decimalSeparator`, `ExportJson` et `ExportXml`, et le modèle `ortelia:app` SHALL les décrire de même.

#### Scenario: Exemple conforme
- **WHEN** on valide `examples/reseau-meteo/app.json`, qui déclare les trois exports, contre le schéma
- **THEN** il est conforme

#### Scenario: Schéma et modèle d'accord
- **WHEN** on compare le modèle `ortelia:app` au schéma
- **THEN** ils ont les mêmes clés pour les trois actions, et les mêmes valeurs pour les deux options
