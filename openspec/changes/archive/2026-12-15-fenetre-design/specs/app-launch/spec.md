## ADDED Requirements

### Requirement: Ouverture en mode design
Avec l'option `--design`, avant ou après le chemin de l'application, l'exécutable SHALL ouvrir l'application en mode design (voir `design-mode`) : la fenêtre de design s'ouvre avec la fenêtre principale. Si l'application ne s'ouvre pas, ou si son modèle racine est un nom réservé, l'option est sans effet sur l'erreur affichée, et un avertissement en anglais le dit dans le journal.

#### Scenario: Annuaire en mode design
- **WHEN** on lance `ortelia --design examples/annuaire`
- **THEN** l'annuaire s'ouvre, et la présentation tient l'application de design ouverte sur `annuaire.model.json`

#### Scenario: Option après le chemin
- **WHEN** on lance `ortelia examples/annuaire --design`
- **THEN** l'annuaire s'ouvre en mode design

## MODIFIED Requirements

### Requirement: Aide de la ligne de commande
Avec l'option `--help`, l'exécutable SHALL écrire sur la sortie standard un court texte d'usage qui liste les options reconnues et l'argument de chemin de l'application, puis se terminer avec le code 0 sans ouvrir de fenêtre.

#### Scenario: Aide demandée
- **WHEN** on lance `ortelia --help`
- **THEN** la sortie standard mentionne `--version`, `--help`, `--design` et le chemin de l'application, et le code de sortie est 0

### Requirement: Argument non reconnu
Un argument qui commence par `-` et n'est pas une option reconnue, ou un second chemin de l'application, ou un argument après `--version` ou `--help`, MUST provoquer un message d'erreur sur la sortie d'erreur, qui cite l'argument et rappelle `--help`, et la fin du programme avec le code 2, sans ouvrir de fenêtre.

#### Scenario: Option inconnue
- **WHEN** on lance `ortelia --frobnicate`
- **THEN** la sortie d'erreur contient `--frobnicate` et `--help`, et le code de sortie est 2

#### Scenario: Deux chemins
- **WHEN** on lance `ortelia examples/annuaire autre`
- **THEN** la sortie d'erreur contient `autre` et `--help`, et le code de sortie est 2

#### Scenario: Deux chemins avec le mode design
- **WHEN** on lance `ortelia --design examples/annuaire autre`
- **THEN** la sortie d'erreur contient `autre` et `--help`, et le code de sortie est 2
