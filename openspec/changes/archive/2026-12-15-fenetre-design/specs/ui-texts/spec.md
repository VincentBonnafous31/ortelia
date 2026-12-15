## ADDED Requirements

### Requirement: Textes du mode design
Les textes d'Ortelia du mode design SHALL être, en français et en anglais : le libellé par défaut de l'action `ToggleDesign` (`Mode design` ; `Design mode`) et le suffixe du titre de la fenêtre de design (`— Design` ; `— Design`), joint au titre de l'application par une espace.

#### Scenario: Entrée en anglais
- **WHEN** l'annuaire, en anglais, est ouvert sans interface
- **THEN** le menu `View` a l'entrée `Design mode`

## MODIFIED Requirements

### Requirement: Libellés par défaut des actions de source
Une action de source qui ne déclare pas `label` SHALL avoir pour texte, dans la langue courante :

| Action | Français | Anglais |
|---|---|---|
| `NewSource` | `Nouveau` | `New` |
| `OpenSource` | `Ouvrir…` | `Open…` |
| `ReloadSource` | `Recharger` | `Reload` |
| `SaveSource` | `Enregistrer` | `Save` |
| `SaveSourceAs` | `Enregistrer sous…` | `Save as…` |

#### Scenario: Enregistrer sous sans libellé
- **WHEN** une application déclare `{ "_type_": "SaveSourceAs", "id": "sous", "source": "personnes" }`, citée dans un menu de sa barre, et passe à `en`
- **THEN** l'entrée de l'action a pour texte `Save as…`

### Requirement: Textes de la demande d'enregistrement d'une source
La boîte de la demande d'enregistrement d'une source SHALL avoir pour titre `Enregistrer les modifications ?` (`Save the changes?`), pour texte `La source « {source} » a des modifications non enregistrées.` (`The source “{source}” has unsaved changes.`), où `{source}` est le libellé de la source dans la langue courante, sinon son identifiant, et pour boutons `Enregistrer`, `Ne pas enregistrer`, `Annuler` (`Save`, `Don't save`, `Cancel`).

#### Scenario: Boîte de l'éditeur en français
- **WHEN** dans l'éditeur d'essai modifié, on choisit Nouveau modèle
- **THEN** la boîte a pour titre `Enregistrer les modifications ?`, pour texte `La source « Modèle » a des modifications non enregistrées.`, et pour boutons `Enregistrer`, `Ne pas enregistrer` et `Annuler`

#### Scenario: Source sans libellé en anglais
- **WHEN** l'annuaire, en anglais, avec une action `NewSource` de la source `personnes`, sans libellé de source, est modifié, et qu'on choisit cette action
- **THEN** la boîte a pour texte `The source “personnes” has unsaved changes.`

### Requirement: Textes de l'échec de l'ouverture d'un fichier
La boîte de l'échec d'Ouvrir ou de Recharger SHALL avoir pour titre `Ouverture du fichier impossible` (`Cannot open the file`), les erreurs dans la langue courante, et pour bouton `Fermer` (`Close`).

#### Scenario: Boîte de l'échec en français
- **WHEN** dans l'éditeur d'essai, Ouvrir un modèle… rend un fichier qui n'existe pas
- **THEN** la boîte a pour titre `Ouverture du fichier impossible` et pour bouton `Fermer`

### Requirement: Nom du filtre de la boîte de choix
Le filtre de la boîte de choix d'une source au format `json` SHALL avoir pour nom `Fichiers JSON` (`JSON files`).

#### Scenario: Filtre en anglais
- **WHEN** l'éditeur d'essai, en anglais, demande un fichier par Ouvrir un modèle…
- **THEN** le filtre de la demande a pour nom `JSON files`
