# Spec Delta

## MODIFIED Requirements

### Requirement: Cadres des avertissements et des erreurs traduits
Le texte qu'Ortelia ajoute autour d'un avertissement ou d'une erreur SHALL être traduit : le libellé manquant, le nom de la source en tête de ses erreurs et diagnostics, et le nombre des erreurs ou diagnostics d'une source qui ne sont pas listés. Le détail de l'erreur ou du diagnostic, rédigé à partir de sa forme structurée, SHALL être traduit lui aussi, selon la capacité `error-messages`.

#### Scenario: Libellé manquant
- **WHEN** la clé `Personne.prenom` manque dans les libellés de la langue courante
- **THEN** l'avertissement est ``libellé manquant : `Personne.prenom` (fr)`` en français, et ``missing label: `Personne.prenom` (en)`` en anglais

#### Scenario: Erreurs nombreuses d'une source
- **WHEN** la source `personnes` est refusée avec 105 erreurs, dont les 100 premières sont gardées
- **THEN** la dernière ligne de la liste des erreurs des sources est ``source `personnes` : 5 autres erreurs`` en français, et ``source `personnes`: 5 more errors`` en anglais

#### Scenario: Détail traduit
- **WHEN** la source `personnes` est refusée parce que son fichier n'est pas du JSON valide, et l'annuaire est ouvert en français
- **THEN** la ligne de son erreur commence par ``source `personnes` : ``, et la suite est en français

### Requirement: Catalogues complets
Les catalogues français et anglais SHALL contenir les mêmes messages, chacun avec les mêmes paramètres, et chaque message employé par Ortelia SHALL se rendre sans erreur dans les deux langues, y compris les messages des erreurs, avertissements et diagnostics des couches basses. Les textes rendus SHALL NOT contenir de marques de direction invisibles (U+2068, U+2069), que les polices de l'interface n'ont pas.

#### Scenario: Message absent d'un catalogue
- **WHEN** un message est ajouté au catalogue français seulement
- **THEN** un test du dépôt échoue, en citant le message et le catalogue anglais

#### Scenario: Paramètre rendu
- **WHEN** la barre d'état indique trois avertissements en français
- **THEN** son texte est exactement `⚠ 3 avertissements`, sans aucun autre caractère
