## MODIFIED Requirements

### Requirement: Pluriels selon la langue
Un texte qui porte un nombre SHALL suivre la règle du pluriel de sa langue : en français, le singulier pour 0 et 1 ; en anglais, le singulier pour 1 seulement. La barre d'état SHALL donner, pour les avertissements de la configuration, `⚠ n avertissement(s) de configuration` ou `⚠ n configuration warning(s)`, et la suite d'une liste trop longue `… et n autre(s)` ou `… and n more`.

#### Scenario: Un avertissement
- **WHEN** l'annuaire a un seul avertissement de configuration
- **THEN** la barre d'état indique `⚠ 1 avertissement de configuration` en français, et `⚠ 1 configuration warning` en anglais

#### Scenario: Plusieurs avertissements
- **WHEN** l'annuaire a trois avertissements de configuration
- **THEN** la barre d'état indique `⚠ 3 avertissements de configuration` en français, et `⚠ 3 configuration warnings` en anglais

#### Scenario: Suite d'une liste
- **WHEN** l'ouverture échoue avec 21 erreurs, puis avec 25
- **THEN** la boîte indique `… et 1 autre`, puis `… et 5 autres` en français, et `… and 1 more`, puis `… and 5 more` en anglais

### Requirement: Textes de la validation
Les textes de la validation SHALL suivre la règle du pluriel de leur langue. Les nombres de problèmes (barre d'état, bandeau) sont donnés par sévérité présente, séparés par ` · ` : `✖ n erreur(s)`, `⚠ n avertissement(s)`, `ℹ n information(s)` (`error(s)`, `warning(s)`, `notice(s)`). Le titre de la boîte est `Problèmes de validation` (`Validation problems`) ; une ligne du bandeau `{propriété} : {message}`, ou `{message}` ; la suite d'une liste `… et n autre(s)` (`… and n more`).

#### Scenario: Barre d'état en français et en anglais
- **WHEN** l'annuaire a deux erreurs de validation et aucun avertissement
- **THEN** la barre d'état indique `✖ 2 erreurs` en français, et `✖ 2 errors` en anglais

#### Scenario: Une erreur
- **WHEN** l'annuaire a une seule erreur de validation
- **THEN** la barre d'état indique `✖ 1 erreur` en français, et `✖ 1 error` en anglais

#### Scenario: Plusieurs sévérités
- **WHEN** l'éditeur a une erreur, deux avertissements et une information de validation
- **THEN** la barre d'état indique `✖ 1 erreur · ⚠ 2 avertissements · ℹ 1 information` en français, et `✖ 1 error · ⚠ 2 warnings · ℹ 1 notice` en anglais

#### Scenario: Avertissements seuls
- **WHEN** l'éditeur a un avertissement de validation et aucune erreur
- **THEN** la barre d'état indique `⚠ 1 avertissement` en français

#### Scenario: Ligne d'un problème
- **WHEN** dans une copie de l'annuaire dont le modèle donne à `nombre_enfants` un type de donnée de `max` 10, la personne `Dupont` a 12 enfants, en français
- **THEN** la ligne de la boîte commence par `✖ Dupont — Enfants : `

#### Scenario: Titre de la boîte en anglais
- **WHEN** l'annuaire, avec une erreur de validation, est en anglais, et qu'on ouvre la boîte des problèmes de validation
- **THEN** la boîte a pour titre `Validation problems` et pour bouton `Close`

#### Scenario: Ligne du bandeau en anglais
- **WHEN** l'annuaire est en anglais, et que la vue `proprietes` montre une personne créée par `ajouter-personne`
- **THEN** la ligne de son problème dans le bandeau commence par `Last name: `

## ADDED Requirements

### Requirement: Lignes de la boîte de validation
Une ligne de la boîte des problèmes de validation SHALL commencer par le symbole de la sévérité (`✖`, `⚠` ou `ℹ`), suivi de `{objet} — {propriété} : {message}`, ou de `{objet} : {message}` pour un problème sans propriété (en anglais, sans espace avant les deux-points).

#### Scenario: Ligne d'un problème sans propriété
- **WHEN** une contrainte `WARNING` sans `feature` de `Personne`, de message `contrainte.prenom-conseille`, n'est pas respectée par `Dupont`, en anglais
- **THEN** la ligne de la boîte commence par `⚠ Dupont: `

### Requirement: Message d'une contrainte sans message
Le problème d'une contrainte sans clé `message` SHALL avoir pour message ``Contrainte `{nom}` non respectée.`` en français et ``Constraint `{nom}` not satisfied.`` en anglais.

#### Scenario: Contrainte sans message
- **WHEN** une contrainte `bornes` sans `message` n'est pas respectée
- **THEN** le message de son problème est ``Contrainte `bornes` non respectée.`` en français, et ``Constraint `bornes` not satisfied.`` en anglais
