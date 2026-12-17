## MODIFIED Requirements

### Requirement: Barre de menus par défaut
Sans `window.menu`, la barre de menus SHALL être formée du menu « Fichier », avec l'entrée de l'action `SaveAll` (raccourci Ctrl+S) puis celle de l'action `Quit`, et du menu « Affichage », avec l'entrée de l'action `ToggleDesign` (case « Mode design », raccourci Ctrl+Maj+D) puis le sous-menu « Langue » qui contient la liste des langues. Leurs textes SHALL être ceux d'Ortelia (voir `ui-texts`).

#### Scenario: Barre de l'annuaire
- **WHEN** l'annuaire, qui ne déclare pas `window.menu`, est ouvert en français, sans interface
- **THEN** la présentation fournit les menus `Fichier` puis `Affichage` ; `Fichier` a les entrées `Enregistrer`, de raccourci `Ctrl+S`, et `Quitter` ; `Affichage` a l'entrée `Mode design`, de raccourci `Ctrl+Maj+D`, non cochée, puis le sous-menu `Langue`
