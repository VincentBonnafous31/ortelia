# Spec Delta

## ADDED Requirements

### Requirement: Bouton de création d'un champ
Le champ d'une propriété dont le descripteur cite un créateur (voir `class-presentations`) SHALL avoir, après son widget et son éventuel bouton de choix, un bouton `+` qui ouvre la boîte de création (voir `object-creator`), dans le formulaire de l'objet montré comme dans une ligne de contenu. Le bouton SHALL être désactivé sans objet montré, pour un objet d'une source en lecture seule, ou quand la liste du créateur n'existe pas dans le document, est pleine ou est en lecture seule. Il SHALL l'être aussi tant que le formulaire a des changements non appliqués dans un contenu qui comprend cette liste : l'ajout les ferait abandonner.

#### Scenario: Libellé d'une action
- **WHEN** l'annuaire est en mode design et que l'on sélectionne l'action `ajouter-personne`
- **THEN** le champ `Libellé` a sa liste et, après elle, un bouton de création actif

#### Scenario: Modèle en lecture seule
- **WHEN** le modèle en mode design importe `ortelia:metamodel`, et que l'on sélectionne la contrainte `bornes` sous « Modèles importés »
- **THEN** le bouton de création du champ `Message` est désactivé

#### Scenario: Liste modifiée dans le formulaire
- **WHEN** un formulaire montre une liste en table, que le champ d'une ligne cite un créateur de cette même liste, et que l'on tape dans une cellule sans appliquer
- **THEN** le bouton de création de ce champ est désactivé, et redevient actif après Appliquer

#### Scenario: Sans configuration
- **WHEN** la fenêtre de design montre un modèle sans configuration, et que l'on sélectionne une contrainte de ce modèle
- **THEN** le bouton de création du champ `Message` est désactivé

### Requirement: Affichage du bouton de création
L'interface SHALL dessiner le bouton de création après le widget du champ, sur la même ligne, nommé par le libellé du créateur pour l'accessibilité et en infobulle, et SHALL émettre, au clic, l'intention qui ouvre la boîte de ce champ.

#### Scenario: Clic sur le bouton
- **WHEN** l'on clique sur le bouton de création du champ `Libellé` d'une action
- **THEN** l'interface émet l'intention qui ouvre la boîte de création de ce champ

#### Scenario: Nom du bouton
- **WHEN** la langue courante est `en`
- **THEN** ce bouton s'appelle `New text`
