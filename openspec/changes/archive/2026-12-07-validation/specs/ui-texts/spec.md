# Spec Delta

## MODIFIED Requirements

### Requirement: Cadres des avertissements et des erreurs traduits
Le texte qu'Ortelia ajoute autour d'un avertissement ou d'une erreur SHALL être traduit : le libellé manquant, le nom de la source en tête de ses erreurs, et le nombre des erreurs d'une source qui ne sont pas listées. Le détail de l'erreur, rédigé à partir de sa forme structurée, SHALL être traduit lui aussi, selon la capacité `error-messages`.

#### Scenario: Libellé manquant
- **WHEN** la clé `Personne.prenom` manque dans les libellés de la langue courante
- **THEN** l'avertissement est ``libellé manquant : `Personne.prenom` (fr)`` en français, et ``missing label: `Personne.prenom` (en)`` en anglais

#### Scenario: Erreurs nombreuses d'une source
- **WHEN** la source `personnes` est refusée avec 105 erreurs, dont les 100 premières sont gardées
- **THEN** la dernière ligne de la liste des erreurs des sources est ``source `personnes` : 5 autres erreurs`` en français, et ``source `personnes`: 5 more errors`` en anglais

#### Scenario: Détail traduit
- **WHEN** la source `personnes` est refusée parce que son fichier n'est pas du JSON valide, et l'annuaire est ouvert en français
- **THEN** la ligne de son erreur commence par ``source `personnes` : ``, et la suite est en français

## ADDED Requirements

### Requirement: Textes de la validation
Les textes de la validation SHALL suivre la règle du pluriel de leur langue. Le nombre d'erreurs (barre d'état, bandeau) est `✖ n erreur(s)` ou `✖ n error(s)` ; le titre de la boîte `Erreurs de validation` ou `Validation errors` ; une ligne de la boîte `{objet} — {propriété} : {message}` (en anglais, sans espace avant les deux-points) ; une ligne du bandeau `{propriété} : {message}` ; la suite d'une liste trop longue `… et n autre(s)` ou `… and n more`.

#### Scenario: Barre d'état en français et en anglais
- **WHEN** l'annuaire a deux erreurs de validation et aucun avertissement
- **THEN** la barre d'état indique `✖ 2 erreurs` en français, et `✖ 2 errors` en anglais

#### Scenario: Une erreur
- **WHEN** l'annuaire a une seule erreur de validation
- **THEN** la barre d'état indique `✖ 1 erreur` en français, et `✖ 1 error` en anglais

#### Scenario: Ligne d'un problème
- **WHEN** dans une copie de l'annuaire dont le modèle donne à `nombre_enfants` un type de donnée de `max` 10, la personne `Dupont` a 12 enfants, en français
- **THEN** la ligne de la boîte commence par `Dupont — Enfants : `

#### Scenario: Titre de la boîte en anglais
- **WHEN** l'annuaire, avec une erreur de validation, est en anglais, et qu'on ouvre la boîte des erreurs de validation
- **THEN** la boîte a pour titre `Validation errors` et pour bouton `Close`

#### Scenario: Ligne du bandeau en anglais
- **WHEN** l'annuaire est en anglais, et que la vue `proprietes` montre une personne créée par `ajouter-personne`
- **THEN** la ligne de son problème dans le bandeau commence par `Last name: `
