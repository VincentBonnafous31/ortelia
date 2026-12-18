# Spec Delta

## MODIFIED Requirements

### Requirement: Erreurs de lecture des fichiers importés
Le chargement SHALL rendre l'erreur de lecture (syntaxe, clé inconnue, version, import introuvable) de chaque fichier atteint qui en a une, chacune citant son fichier ; les imports d'un fichier illisible ne sont pas suivis. Les fichiers ne SHALL être compilés que si tous ont été lus.

#### Scenario: Version d'un fichier importé
- **WHEN** `app.model.json`, au format 0.9, importe `base.model.json`, qui déclare `"formatVersion": "0.8"`
- **THEN** le chargement échoue avec une erreur qui cite `base.model.json`, `0.8` et `0.9`, et aucune erreur de compilation

#### Scenario: Deux fichiers importés illisibles
- **WHEN** `app.model.json` importe `b.model.json`, qui s'arrête au milieu d'une classe, et `c.model.json`, qui contient la clé `atributes`
- **THEN** le chargement rend deux erreurs, l'une qui cite `b.model.json`, la ligne et la colonne, l'autre qui cite `c.model.json` et la clé `atributes`
