## ADDED Requirements

### Requirement: Réglages d'unité dans le schéma
Le schéma de `app.json` SHALL décrire `unit`, `decimals` et `unitPlace` pour le widget `NumberField`, `unit` et `decimals` pour une colonne, et énumérer les valeurs de `unitPlace`.

#### Scenario: Place inconnue
- **WHEN** on valide avec le schéma un `app.json` dont un widget `NumberField` déclare `"unitPlace": "before"`
- **THEN** la validation échoue
