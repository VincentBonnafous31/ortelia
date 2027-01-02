# Spec Delta

## ADDED Requirements

### Requirement: Fenêtres secondaires dans le schéma
Le schéma de `app.json` SHALL décrire la liste facultative `windows`, les clés d'une fenêtre secondaire et l'action `OpenWindow`, et le modèle `ortelia:app` SHALL les décrire de même.

#### Scenario: Exemple conforme
- **WHEN** on valide `examples/reseau-meteo/app.json`, qui déclare une fenêtre secondaire et l'action qui l'ouvre, contre le schéma
- **THEN** il est conforme

#### Scenario: Barre de menus d'une fenêtre secondaire
- **WHEN** on valide une configuration dont une fenêtre de `windows` a la clé `menu`
- **THEN** le schéma la refuse
