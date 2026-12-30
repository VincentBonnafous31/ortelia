## ADDED Requirements

### Requirement: Boutons des listes de la fenêtre de design
Dans la fenêtre de design, les listes qui ont une fiche, et celles qui occupent seules un formulaire ou un onglet, SHALL avoir leurs boutons en colonne à gauche. Les listes courtes placées entre d'autres champs, et les tables qui ont une ligne par classe, SHALL les garder au-dessus. Le formulaire d'un widget `ContentTable` ou `ContentTree` SHALL proposer la place des boutons.

#### Scenario: Colonnes d'une présentation
- **WHEN** dans un test sans écran, l'onglet « Table » d'une présentation est montré en mode design
- **THEN** les boutons de la liste des colonnes sont en colonne à sa gauche

#### Scenario: Place choisie
- **WHEN** dans le formulaire d'une présentation, le widget d'un champ est une table du contenu, et que l'on choisit « À gauche » pour ses boutons, puis que l'on applique
- **THEN** la configuration a `"buttons": "left"` dans ce widget, et l'aperçu montre la colonne
