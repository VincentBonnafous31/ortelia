## ADDED Requirements

### Requirement: Textes de la boîte de choix
La boîte de choix (voir `object-chooser`) SHALL avoir, dans la langue courante, les boutons `Choisir` (`Choose`) et `Annuler` (`Cancel`), et le bouton de choix d'un champ (voir `form-view`) SHALL être nommé `Choisir…` (`Choose…`) pour l'accessibilité et en infobulle. Le titre de la boîte est le libellé du champ.

#### Scenario: Boîte en français
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, que l'on sélectionne la contrainte `facetteMotif`, et que l'on ouvre la boîte du champ `Chemin` de la ligne `Comparaison`
- **THEN** la boîte a pour titre `Chemin` et pour boutons `Choisir` et `Annuler`, et le bouton qui l'a ouverte s'appelle `Choisir…`

#### Scenario: Boîte en anglais
- **WHEN** la langue courante est `en`, et que l'on ouvre la même boîte
- **THEN** la boîte a pour titre `Path` et pour boutons `Choose` et `Cancel`, et le bouton qui l'a ouverte s'appelle `Choose…`
