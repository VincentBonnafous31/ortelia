# Spec Delta

## MODIFIED Requirements

### Requirement: Entrée en mode design et sortie
Une application SHALL pouvoir entrer en mode design par l'action de la fenêtre `ToggleDesign` (voir `app-config`), ou dès son ouverture par l'option `--design` (voir `app-launch`). En mode design, la présentation SHALL tenir, à côté de l'application, l'application de design ouverte sur son modèle ; hors du mode design, elle n'en tient aucune. L'action `ToggleDesign` SHALL indiquer si le mode design est actif (une case cochée dans un menu), et faire sortir du mode design quand il l'est. L'action `ToggleDesign` MUST être grisée quand l'application n'a pas de fichier de modèle à éditer : elle ne déclare pas `model`, ou son modèle racine est un nom réservé (`ortelia:…`).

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
- **WHEN** une application qui ne déclare pas `model` est ouverte
- **THEN** l'entrée « Mode design » est grisée

## ADDED Requirements

### Requirement: Application sans racine en mode design
Une application qui déclare un modèle sans `model.root` SHALL pouvoir entrer en mode design et éditer ce modèle. Elle SHALL suivre le modèle édité comme une autre application (voir `model-preview`), sans objet à convertir.

#### Scenario: Classe ajoutée sans racine
- **WHEN** une application qui déclare une copie du modèle de l'annuaire, sans `model.root` ni contenu de fenêtre, est en mode design, et qu'on y crée et nomme une classe `Adresse`
- **THEN** le modèle que suit l'application a la classe `Adresse`, la fenêtre principale reste vide, et la barre d'état ne montre pas « Aperçu non à jour »
