## ADDED Requirements

### Requirement: Courbe dans le schéma
Le schéma de `app.json` SHALL décrire le widget `Chart`, ses séries et ses lacunes, avec les clés obligatoires de chacune, et le modèle de la configuration SHALL avoir les classes `Chart`, `Series` et `Gap`.

#### Scenario: Courbe du réseau de stations météo
- **WHEN** l'on valide `examples/reseau-meteo/app.json` contre le schéma
- **THEN** aucune erreur n'est signalée

#### Scenario: Série sans valeur
- **WHEN** une série n'a pas de clé `y`
- **THEN** le schéma la refuse
