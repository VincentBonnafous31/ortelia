# Spec Delta

## ADDED Requirements

### Requirement: Noms des triangles de l'arbre
Le triangle d'un nœud dépliable de l'arbre SHALL avoir un nom pour l'accessibilité, dans la langue courante : `Replier` pour un nœud déplié et `Déplier` pour un nœud replié en français, `Collapse` et `Expand` en anglais.

#### Scenario: Triangles en français
- **WHEN** l'annuaire est ouvert en français, la racine et l'annuaire dépliés, puis qu'on replie l'annuaire
- **THEN** le triangle de la racine a pour nom `Replier`, et celui de l'annuaire `Déplier`

#### Scenario: Triangles en anglais
- **WHEN** l'annuaire est ouvert, puis passe à `en`
- **THEN** les triangles de la racine et de l'annuaire, dépliés, ont pour nom `Collapse`
