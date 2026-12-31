## ADDED Requirements

### Requirement: Écriture des coordonnées d'une vue enregistrée
L'état de session SHALL contenir, pour chaque vue formulaire où l'utilisateur en a choisi une, l'unité de ses coordonnées. Elle SHALL être rétablie à l'ouverture ; un nom inconnu SHALL être ignoré, sans erreur ni avertissement.

#### Scenario: Écriture retrouvée
- **WHEN** on choisit `DMS` dans la liste d'une latitude, que l'on ferme l'application et qu'on la rouvre
- **THEN** les coordonnées de cette vue sont en `dms`

#### Scenario: Écriture inconnue
- **WHEN** l'état de session donne `utm` pour les coordonnées d'une vue
- **THEN** l'ouverture réussit, et ses coordonnées ont leur unité par défaut
