## MODIFIED Requirements

### Requirement: Noms de la configuration
Dans `app.json`, un nom de classe (racine, présentation, formulaire, action, sélecteur, condition) SHALL se résoudre par la règle parmi les classes de tous les modèles chargés, le modèle racine et ceux qu'il importe de proche en proche. Un nom de classe inconnu ou ambigu MUST être une erreur de configuration qui cite le nom, et pour un nom ambigu les noms complets des classes qui conviennent.

#### Scenario: Présentation d'une classe qualifiée
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, et que `app.json` déclare une présentation de la classe `rh.Personne`
- **THEN** l'application s'ouvre, et la présentation vaut pour la classe `Personne` du package `rh`

#### Scenario: Classe ambiguë dans la configuration
- **WHEN** le modèle a les classes `annuaire.Personne` et `rh.Personne`, et que `app.json` déclare une présentation de la classe `Personne`
- **THEN** l'ouverture échoue avec une erreur qui cite `Personne`, `annuaire.Personne` et `rh.Personne`

#### Scenario: Classe d'un modèle importé indirectement
- **WHEN** le modèle racine de l'application importe `a.model.json`, qui importe `b.model.json`, seul à déclarer la classe `Forme`, et que `app.json` déclare une présentation de la classe `Forme`
- **THEN** l'application s'ouvre, et la présentation vaut pour la classe `Forme` de `b.model.json`
