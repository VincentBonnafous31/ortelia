## MODIFIED Requirements

### Requirement: Barre de menus de l'éditeur
L'éditeur de modèles SHALL déclarer sa barre de menus : le menu « Fichier », avec Nouveau modèle (Ctrl+N), Ouvrir un modèle… (Ctrl+O), Recharger le modèle, un séparateur, Enregistrer (`SaveAll`, Ctrl+S), Enregistrer sous… (Ctrl+Maj+S), un séparateur et Quitter (`Quit`), puis le menu « Affichage », avec le sous-menu « Langue ». Ses textes SHALL être des libellés de son `app.json`, en français et en anglais, sauf ceux de `SaveAll` et `Quit`, textes d'Ortelia.

#### Scenario: Barre en anglais
- **WHEN** l'éditeur de modèles est ouvert, puis passe à `en`
- **THEN** la présentation fournit les menus `File` puis `View` ; `File` a les entrées `New model`, `Open a model…`, `Reload the model`, un séparateur, `Save`, `Save as…`, un séparateur, puis `Quit` ; `View` a le sous-menu `Language`

#### Scenario: Entrées actives à l'ouverture
- **WHEN** l'éditeur de modèles est ouvert en français, sans modification
- **THEN** dans le menu `Fichier`, `Enregistrer` est grisée, et `Nouveau modèle`, `Ouvrir un modèle…`, `Recharger le modèle`, `Enregistrer sous…` et `Quitter` sont actives

## ADDED Requirements

### Requirement: Actions de la source du modèle
Nouveau modèle, Ouvrir un modèle…, Recharger le modèle et Enregistrer sous… de l'éditeur SHALL être des actions de source qui nomment la source `modele` (`NewSource`, `OpenSource`, `ReloadSource`, `SaveSourceAs`). La source `modele` SHALL avoir pour libellé « Modèle » (« Model »).

#### Scenario: Actions de l'éditeur
- **WHEN** le système lit `examples/model-editor/app.json`
- **THEN** les actions `nouveau-modele`, `ouvrir-modele`, `recharger-modele` et `enregistrer-sous` nomment la source `modele`, de libellé `source.modele`

### Requirement: Modèle construit de zéro
Dans l'éditeur, un modèle commencé par Nouveau modèle, complété par les actions de création et le formulaire, puis enregistré par Enregistrer sous…, SHALL donner un fichier de modèle que l'application qui le cite lit tel quel.

#### Scenario: Modèle de l'annuaire réenregistré
- **WHEN** dans une copie de `examples`, l'éditeur ouvre par Ouvrir un modèle… `annuaire/annuaire.model.json`, puis l'enregistre par Enregistrer sous… dans `annuaire/copie.model.json`, et que l'annuaire de la copie cite ce fichier au lieu de `annuaire.model.json`
- **THEN** l'annuaire s'ouvre sans erreur, avec ses dix personnes

#### Scenario: Modèle neuf enregistré
- **WHEN** dans l'éditeur, on choisit Nouveau modèle, crée un package `essai` puis une classe `Chose` concrète, nomme les deux, puis Enregistrer sous… dans un dossier temporaire
- **THEN** le fichier écrit se compile comme modèle, avec le format `0.4`, le package `essai` et la classe `Chose`
