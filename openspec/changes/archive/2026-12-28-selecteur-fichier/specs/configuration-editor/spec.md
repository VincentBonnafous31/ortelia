## ADDED Requirements

### Requirement: Fichier d'une source choisi
Dans la fenêtre de design, le champ `Fichier` d'une source de fichier SHALL avoir un bouton de choix, qui demande un fichier d'extension `json` (voir `file-chooser`). Il SHALL rester possible de saisir ce champ au clavier. Le champ `Fichier` du modèle SHALL NOT avoir de bouton : il ne peut pas désigner un autre fichier existant (voir « Fichier de modèle différent »).

#### Scenario: Source ajoutée sans saisir son chemin
- **WHEN** dans une copie de l'annuaire sans source, en mode design, on crée une source de fichier, remplit ses autres champs, choisit `personnes.json` par le bouton du champ `Fichier`, puis applique
- **THEN** la source a pour fichier `personnes.json`, et la table de la fenêtre principale montre les dix personnes

#### Scenario: Fichier qui n'existe pas encore
- **WHEN** l'on saisit `nouveau.json` dans le champ `Fichier` d'une source, puis applique
- **THEN** la source a pour fichier `nouveau.json`

#### Scenario: Fichier du modèle
- **WHEN** l'on montre le formulaire de l'application
- **THEN** le champ du fichier du modèle n'a pas de bouton de choix
