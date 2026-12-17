# Spec Delta

## MODIFIED Requirements

### Requirement: Ouverture en mode design
Avec l'option `--design`, avant ou après le chemin de l'application, l'exécutable SHALL ouvrir l'application en mode design (voir `design-mode`) : la fenêtre de design s'ouvre avec la fenêtre principale. Si l'application ne s'ouvre pas, si elle ne déclare pas de modèle, ou si son modèle racine est un nom réservé, l'option est sans effet, et un avertissement en anglais le dit dans le journal.

#### Scenario: Annuaire en mode design
- **WHEN** on lance `ortelia --design examples/annuaire`
- **THEN** l'annuaire s'ouvre, et la présentation tient l'application de design ouverte sur `annuaire.model.json`

#### Scenario: Option après le chemin
- **WHEN** on lance `ortelia examples/annuaire --design`
- **THEN** l'annuaire s'ouvre en mode design

#### Scenario: Application sans modèle
- **WHEN** on lance `ortelia --design` sur une application qui ne déclare pas `model`
- **THEN** l'application s'ouvre hors du mode design, et le journal a un avertissement
