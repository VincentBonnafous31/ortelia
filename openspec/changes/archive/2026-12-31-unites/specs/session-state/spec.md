## ADDED Requirements

### Requirement: Unités choisies enregistrées
L'état de session SHALL contenir, pour chaque grandeur dont l'utilisateur a choisi l'unité affichée, son nom et celui de l'unité, ou l'absence d'unité pour celle du modèle. Une grandeur jamais choisie SHALL NOT être enregistrée. À l'ouverture, ces unités SHALL être rétablies ; une grandeur ou une unité qui n'existe plus SHALL être ignorée.

#### Scenario: Unité gardée d'une session à l'autre
- **WHEN** l'utilisateur choisit `km` pour les distances, ferme l'application et la rouvre
- **THEN** les distances s'affichent en kilomètres

#### Scenario: Aucun choix
- **WHEN** l'utilisateur n'a choisi aucune unité
- **THEN** le fichier d'état ne contient pas de clé `units`

#### Scenario: Unité disparue
- **WHEN** l'état de session donne pour les distances l'unité `ft`, que l'application ne déclare plus
- **THEN** l'ouverture réussit, et les distances s'affichent comme sans choix
