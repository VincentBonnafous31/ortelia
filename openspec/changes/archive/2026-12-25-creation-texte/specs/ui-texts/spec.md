# Spec Delta

## ADDED Requirements

### Requirement: Textes de la boîte de création
La boîte de création (voir `object-creator`) SHALL avoir, dans la langue courante, les boutons `Créer` (`Create`) et `Annuler` (`Cancel`). Son titre et le nom du bouton qui l'ouvre viennent de `app.json`.

#### Scenario: Boîte en français
- **WHEN** l'on ouvre la boîte de création d'un texte en français
- **THEN** la boîte a pour titre `Nouveau texte` et pour boutons `Créer` et `Annuler`

#### Scenario: Boîte en anglais
- **WHEN** la langue courante est `en`, et que l'on ouvre la même boîte
- **THEN** la boîte a pour titre `New text` et pour boutons `Create` et `Cancel`
