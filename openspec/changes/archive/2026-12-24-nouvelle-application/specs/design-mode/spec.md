## MODIFIED Requirements

### Requirement: Entrée en mode design et sortie
Une application SHALL pouvoir entrer en mode design par l'action de la fenêtre `ToggleDesign` (voir `app-config`), dès son ouverture par l'option `--design` (voir `app-launch`), ou depuis la boîte d'erreur d'une application réparable (voir `application-repair`). En mode design, la présentation SHALL tenir, à côté de l'application, l'application de design ouverte sur son modèle ; hors du mode design, elle n'en tient aucune. L'action `ToggleDesign` SHALL indiquer si le mode design est actif (une case cochée dans un menu), et faire sortir du mode design quand il l'est. L'action `ToggleDesign` MUST être grisée quand le modèle racine de l'application est un nom réservé (`ortelia:…`). Une application qui ne déclare pas `model` SHALL être éditée avec un modèle à créer, `<nom du dossier>.model.json`, lu s'il existe ; sa configuration MUST NOT être changée pour le citer.

#### Scenario: Entrée par la bascule
- **WHEN** l'annuaire est ouvert, sans interface, puis que l'action `ToggleDesign` est déclenchée
- **THEN** la présentation tient l'application de design ouverte sur `annuaire.model.json`, et l'entrée « Mode design » de la barre est cochée

#### Scenario: Sortie par la bascule
- **WHEN** l'annuaire est en mode design, sans modification de ses modèles, puis que l'action `ToggleDesign` est déclenchée
- **THEN** la présentation ne tient plus d'application de design, et l'entrée « Mode design » n'est plus cochée

#### Scenario: Modèle racine réservé
- **WHEN** une application dont `model.file` vaut `ortelia:metamodel` est ouverte
- **THEN** l'entrée « Mode design » est grisée

#### Scenario: Application sans modèle
- **WHEN** une application du dossier `essai` qui ne déclare pas `model` est ouverte, puis entre en mode design
- **THEN** la fenêtre de design montre un modèle vide, la configuration ne cite pas de modèle, et aucune des deux n'est modifiée

#### Scenario: Application sans modèle enregistrée
- **WHEN** ensuite on enregistre sans rien changer
- **THEN** aucun fichier de modèle n'est créé
