# Spec Delta

## ADDED Requirements

### Requirement: Liste sans valeur par défaut
Un attribut à plusieurs valeurs MUST NOT déclarer `defaultValue` ; sinon, la compilation échoue avec une erreur qui cite la classe et l'attribut. Un objet créé SHALL avoir cette liste vide.

#### Scenario: Valeur par défaut d'une liste
- **WHEN** l'attribut `tags` de `Station`, de borne supérieure -1, déclare `"defaultValue": "cote"`
- **THEN** la compilation échoue avec une erreur qui cite `Station` et `tags`, située sur `defaultValue`

#### Scenario: Objet créé
- **WHEN** une action crée une `Station`, dont l'attribut `tags` a plusieurs valeurs
- **THEN** la lecture de `tags` indique que l'attribut n'est pas renseigné
