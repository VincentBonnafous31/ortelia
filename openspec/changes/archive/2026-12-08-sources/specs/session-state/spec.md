## ADDED Requirements

### Requirement: Emplacement des sources enregistré
L'état de session SHALL contenir, pour chaque source désignée par son identifiant, son emplacement courant en chemin absolu, quand il existe et diffère du fichier `file` de la source résolu depuis le dossier de `app.json`. Une source sans emplacement, ou à l'emplacement de `app.json`, n'y figure pas.

#### Scenario: Modèle enregistré ailleurs
- **WHEN** dans l'éditeur, le modèle est enregistré sous `autre.model.json`, puis l'état de session est calculé
- **THEN** il donne pour la source `modele` le chemin absolu de `autre.model.json`, et rien pour la source `types-de-base`

#### Scenario: Emplacement de `app.json`
- **WHEN** l'état de session de l'éditeur est calculé sans opération sur ses sources
- **THEN** il ne contient aucune source

### Requirement: Emplacement des sources restauré
À l'ouverture avec état de session, chaque source qui y figure, désignée par son identifiant, SHALL être lue depuis l'emplacement enregistré, au lieu de son `file`. Une source enregistrée qui n'existe plus dans `app.json` SHALL être ignorée.

#### Scenario: Modèle retrouvé
- **WHEN** l'état de session d'une copie de l'éditeur donne pour la source `modele` le chemin de `autre.model.json`, qui existe, et que l'éditeur est ouvert avec état de session
- **THEN** la source `modele` est lue depuis `autre.model.json`, qui est son emplacement

### Requirement: Fichier enregistré disparu
Si le fichier enregistré pour une source n'existe plus, la source SHALL être lue depuis son `file`, ou démarrer vide sans `file`, et un avertissement SHALL citer la source et le fichier disparu dans la barre des avertissements. Un fichier qui existe mais ne se lit pas SHALL rendre la source en échec, comme à l'ouverture.

#### Scenario: Fichier supprimé
- **WHEN** l'état de session d'une copie de l'éditeur donne pour la source `modele` un fichier qui n'existe plus, et que l'éditeur est ouvert avec état de session
- **THEN** la source `modele` est lue depuis `../annuaire/annuaire.model.json`, et un avertissement cite `modele` et le fichier disparu
