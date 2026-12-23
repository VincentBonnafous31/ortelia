## ADDED Requirements

### Requirement: Textes d'une configuration en erreur
Les textes d'Ortelia de l'enregistrement d'une configuration en erreur SHALL être, en français et en anglais : le titre de la boîte (`Configuration en erreur` ; `Configuration in error`), son texte (`L'application ne s'ouvrira plus avec cette configuration.` ; `The application will no longer open with this configuration.`) et son bouton (`Enregistrer quand même` ; `Save anyway`). Le même texte sert dans les boîtes qui proposent d'enregistrer.

#### Scenario: Boîte en anglais
- **WHEN** l'annuaire, en anglais et en mode design, a une colonne au chemin inconnu, et que l'on enregistre dans la fenêtre de design
- **THEN** la boîte a pour titre `Configuration in error`, et pour boutons `Save anyway` et `Cancel`
