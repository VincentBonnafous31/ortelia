## MODIFIED Requirements

### Requirement: Taille des listes enregistrée
L'état de session SHALL contenir, pour chaque vue formulaire désignée par son identifiant, la taille de chaque liste que l'utilisateur a changée : la classe qui déclare sa référence, le nom de cette référence, et la hauteur ou la largeur, en points. Une liste à sa taille de départ n'y est pas. La clé `design` SHALL contenir de même les tailles des listes de la fenêtre de design. Elles SHALL être restaurées à l'ouverture de l'application, et à chaque entrée en mode design. Une taille enregistrée pour une vue, une classe ou une référence qui n'existe plus, ou qui n'est pas un nombre fini strictement positif, SHALL être ignorée, sans erreur ni avertissement.

#### Scenario: Taille retrouvée
- **WHEN** dans une application d'essai dont la vue formulaire `fiche` montre la liste `interventions` avec sa fiche, on donne à cette liste la hauteur 200, que l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** la liste `interventions` a la hauteur 200

#### Scenario: Aucune taille changée
- **WHEN** l'état de session de la même application est calculé sans aucune interaction
- **THEN** il ne contient rien pour la vue `fiche`

#### Scenario: Fenêtre de design
- **WHEN** en mode design, on donne à la table des colonnes d'une présentation la hauteur 150, que l'application est fermée puis rouverte avec son état de session, et que l'on entre en mode design
- **THEN** la table des colonnes a la hauteur 150

#### Scenario: Mode design quitté puis repris
- **WHEN** l'on donne à la table des colonnes d'une présentation la hauteur 150, que l'on quitte le mode design, puis que l'on y revient
- **THEN** la table des colonnes a la hauteur 150

#### Scenario: Configuration appliquée
- **WHEN** la liste `interventions` a la hauteur 200 dans la fenêtre principale, et que l'on applique en mode design un autre titre pour la fenêtre
- **THEN** elle a encore la hauteur 200

#### Scenario: Tailles sans objet
- **WHEN** l'état enregistré donne une hauteur à une liste d'une classe `Disparue`, la hauteur -5 à la liste `interventions`, et une hauteur à une vue `ancienne`, que l'application n'a pas
- **THEN** l'application s'ouvre sans erreur ni avertissement, et la liste `interventions` a sa taille de départ
