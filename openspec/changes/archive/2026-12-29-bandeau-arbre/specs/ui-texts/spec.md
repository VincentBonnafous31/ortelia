## ADDED Requirements

### Requirement: Noms des boutons de dépliage
Les boutons d'un arbre qui déplient et replient tout SHALL avoir pour nom d'accessibilité et pour infobulle `Tout déplier` et `Tout replier` en français, `Expand all` et `Collapse all` en anglais.

#### Scenario: Boutons en anglais
- **WHEN** l'arbre de l'annuaire déclare `expandAll` et `collapseAll`, et que la langue est l'anglais
- **THEN** ses boutons se nomment `Expand all` et `Collapse all`
