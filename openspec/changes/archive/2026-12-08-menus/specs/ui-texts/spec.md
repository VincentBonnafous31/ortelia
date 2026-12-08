# Spec Delta

## MODIFIED Requirements

### Requirement: Textes du menu « Fichier »
Le menu « Fichier » de la barre par défaut et ses entrées SHALL avoir pour textes ceux du tableau. Les textes des entrées SHALL aussi être les libellés par défaut des actions `SaveAll` et `Quit` qui ne déclarent pas `label`, dans toute barre ou tout menu.

| Texte | Français | Anglais |
|---|---|---|
| Menu | `Fichier` | `File` |
| Entrées | `Enregistrer`, `Quitter` | `Save`, `Quit` |

#### Scenario: Menu en anglais
- **WHEN** l'annuaire est ouvert, puis passe à `en`
- **THEN** la présentation fournit les menus `File` puis `View`, et le menu `File` a les entrées `Save` et `Quit`

#### Scenario: Action Quitter sans libellé
- **WHEN** une application déclare l'action `{ "_type_": "Quit", "id": "quitter" }`, citée dans un menu de sa barre, et passe à `en`
- **THEN** l'entrée de l'action a pour texte `Quit`
