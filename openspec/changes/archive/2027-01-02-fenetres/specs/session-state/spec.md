# Spec Delta

## ADDED Requirements

### Requirement: Fenêtres secondaires enregistrées
L'état de session SHALL contenir, pour chaque fenêtre secondaire, désignée par son identifiant : si elle est ouverte, sa taille en points, et sa position quand le système la donne. Une fenêtre fermée SHALL garder la taille et la position qu'elle avait à sa fermeture. La taille SHALL être suivie comme celle de la fenêtre principale (voir « Taille de la fenêtre suivie »). L'état des vues, des splits et des piles SHALL être enregistré de même, quelle que soit leur fenêtre.

#### Scenario: Fenêtre ouverte et déplacée
- **WHEN** la fenêtre `fiches` mesure 700 × 400 points à la position (1950, 80), et que l'état de session est calculé
- **THEN** il donne pour `fiches` une fenêtre ouverte, de 700 × 400 points, à cette position

#### Scenario: Fenêtre fermée par l'utilisateur
- **WHEN** `fiches`, ouverte au démarrage, mesure 700 × 400 points, puis est fermée
- **THEN** l'état de session donne pour `fiches` une fenêtre fermée, de 700 × 400 points

#### Scenario: Application fermée avec ses fenêtres
- **WHEN** `fiches` est ouverte, et que la fenêtre principale est fermée
- **THEN** l'état de session enregistré donne `fiches` ouverte

#### Scenario: Table d'une fenêtre secondaire
- **WHEN** la table d'une fenêtre secondaire est triée par `nom` décroissant
- **THEN** l'état de session a ce tri pour cette vue

### Requirement: Fenêtres secondaires restaurées
À l'ouverture avec état de session, chaque fenêtre secondaire que l'application a encore SHALL être ouverte ou fermée comme elle l'était, à sa taille, ramenée dans les bornes de `windows`, et à sa position si une partie de sa barre de titre y est visible sur un écran ; sinon, le système la place. Une fenêtre absente de l'état SHALL suivre `app.json`, et une fenêtre que l'application n'a plus SHALL être ignorée, sans avertissement à l'écran.

#### Scenario: Fenêtre retrouvée
- **WHEN** l'état enregistré donne `fiches` ouverte, de 700 × 400 points, et que `fiches` ne déclare pas `openAtStart`
- **THEN** l'application s'ouvre avec la fenêtre `fiches`, de 700 × 400 points

#### Scenario: Fenêtre fermée retrouvée
- **WHEN** l'état enregistré donne `fiches` fermée, et que `fiches` déclare `openAtStart`
- **THEN** l'application s'ouvre sans la fenêtre `fiches`

#### Scenario: Fenêtre nouvelle
- **WHEN** l'état enregistré ne dit rien de `fiches`, ouverte au démarrage
- **THEN** l'application s'ouvre avec la fenêtre `fiches`, à sa taille déclarée

#### Scenario: Fenêtre disparue
- **WHEN** l'état enregistré décrit une fenêtre `carte`, que l'application n'a pas
- **THEN** elle est ignorée, et le reste de l'état est restauré

#### Scenario: Écran débranché
- **WHEN** la position enregistrée est hors de tous les écrans
- **THEN** la fenêtre est demandée sans position

#### Scenario: Taille illisible
- **WHEN** la taille enregistrée n'est pas un nombre positif
- **THEN** la fenêtre prend sa taille déclarée
