# Spec Delta

## MODIFIED Requirements

### Requirement: Identifiants donnés
Une vue, un split et une pile d'onglets ajoutés SHALL recevoir un identifiant : `vue-`, `split-` ou `onglets-` en français, `view-`, `split-` ou `tabs-` en anglais, suivi du plus petit nombre à partir de 1 qu'aucun contenu d'aucune fenêtre de l'application n'a déjà.

#### Scenario: Premier nombre libre
- **WHEN** la configuration a déjà les vues `vue-1` et `vue-3`, et qu'on ajoute une vue en français
- **THEN** elle a pour identifiant `vue-2`

#### Scenario: Nombre pris dans une autre fenêtre
- **WHEN** la fenêtre principale a la vue `vue-1`, qu'une fenêtre secondaire a la vue `vue-2`, et qu'on ajoute une vue en français dans la fenêtre principale
- **THEN** elle a pour identifiant `vue-3`
