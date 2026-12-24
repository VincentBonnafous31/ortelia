## ADDED Requirements

### Requirement: Bouton de réparation
Le bouton de la boîte d'erreur d'une application réparable SHALL avoir pour texte `Ouvrir en mode design` en français et `Open in design mode` en anglais.

#### Scenario: Bouton en anglais
- **WHEN** une application réparable ne s'ouvre pas, avec la langue du système `en-US`
- **THEN** la boîte a les boutons `Open in design mode` et `Quit`
