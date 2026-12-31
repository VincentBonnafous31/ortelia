## ADDED Requirements

### Requirement: Unité d'un champ enregistrée
L'état de session SHALL contenir, pour chaque vue formulaire désignée par son identifiant, les unités choisies dans les listes de ses champs : la classe qui déclare l'attribut, le nom de l'attribut et celui de l'unité. Un champ à son unité par défaut n'y est pas. Elles SHALL être rétablies à l'ouverture ; une classe, un attribut ou une unité qui n'existe plus SHALL être ignoré, sans erreur ni avertissement.

#### Scenario: Unité retrouvée
- **WHEN** on choisit `km` dans la liste de l'altitude, que l'on ferme l'application et qu'on la rouvre
- **THEN** l'altitude est en kilomètres dans cette vue

#### Scenario: Aucun choix
- **WHEN** l'utilisateur n'a rien choisi dans les listes d'un formulaire
- **THEN** l'état de session ne contient pas d'unité pour cette vue

#### Scenario: Unité disparue
- **WHEN** l'état de session donne à l'altitude l'unité `ft`, que l'application ne connaît pas
- **THEN** l'ouverture réussit, et l'altitude a son unité par défaut
