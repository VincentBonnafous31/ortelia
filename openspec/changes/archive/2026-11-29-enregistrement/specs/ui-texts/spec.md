# ui-texts

## ADDED Requirements

### Requirement: Textes du menu « Fichier »
Le menu « Fichier » et ses entrées SHALL avoir pour textes :

| Texte | Français | Anglais |
|---|---|---|
| Menu | `Fichier` | `File` |
| Entrées | `Enregistrer`, `Quitter` | `Save`, `Quit` |

#### Scenario: Menu en anglais
- **WHEN** l'annuaire est ouvert, puis passe à `en`
- **THEN** la présentation fournit les menus `File` puis `View`, et le menu `File` a les entrées `Save` et `Quit`

### Requirement: Textes de la fermeture avec des modifications
La boîte des modifications non enregistrées SHALL avoir pour textes :

| Texte | Français | Anglais |
|---|---|---|
| Titre | `Modifications non enregistrées` | `Unsaved changes` |
| Texte | `Les modifications n'ont pas été enregistrées.` | `The changes have not been saved.` |
| Boutons | `Enregistrer`, `Ne pas enregistrer`, `Annuler` | `Save`, `Don't save`, `Cancel` |

#### Scenario: Boîte de la fermeture en français
- **WHEN** l'annuaire, modifié, reçoit une demande de fermeture
- **THEN** la boîte a pour titre `Modifications non enregistrées`, pour texte `Les modifications n'ont pas été enregistrées.`, et pour boutons `Enregistrer`, `Ne pas enregistrer` et `Annuler`

### Requirement: Textes de l'échec de l'enregistrement
La boîte de l'échec de l'écriture SHALL avoir pour titre `Enregistrement impossible` (`Cannot save`) et pour bouton `Fermer` (`Close`).

#### Scenario: Boîte de l'échec en français
- **WHEN** sous Linux, l'annuaire, ouvert depuis une copie dans un dossier passé en lecture seule, est modifié puis enregistré
- **THEN** la boîte a pour titre `Enregistrement impossible` et pour bouton `Fermer`
