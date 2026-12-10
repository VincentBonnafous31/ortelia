## ADDED Requirements

### Requirement: Bouton de choix d'un champ
Le champ d'une propriété dont le descripteur cite un sélecteur (voir `class-presentations`) SHALL avoir, après son widget, un bouton `…` qui ouvre la boîte de choix (voir `object-chooser`), dans le formulaire de l'objet montré comme dans une ligne de contenu. Le bouton SHALL être désactivé sans objet montré, pour une source en lecture seule, ou quand le sélecteur n'a pas d'objet source. La saisie dans le champ reste possible, sauf pour un champ non modifiable.

#### Scenario: Super-classe
- **WHEN** l'éditeur de modèles montre la classe `Personne`
- **THEN** le champ `Super-classe` a sa liste et, après elle, un bouton de choix actif

#### Scenario: Formulaire sans objet
- **WHEN** la vue formulaire de l'éditeur ne montre aucun objet
- **THEN** aucun bouton de choix n'est actif

#### Scenario: Source en lecture seule
- **WHEN** un champ dont la propriété cite un sélecteur montre un objet d'une source en lecture seule
- **THEN** son bouton de choix est désactivé

### Requirement: Champ non modifiable avec un sélecteur
Un champ non modifiable (`editable: false`, voir `form-editing`) dont le descripteur cite un sélecteur SHALL garder son bouton de choix actif : sa valeur ne se change que par la boîte.

#### Scenario: Chemin d'une comparaison
- **WHEN** l'éditeur de modèles montre la contrainte `facetteMotif` de `DataType`
- **THEN** le champ `Chemin` de la ligne `Comparaison` est désactivé, avec le texte `baseType.name`, et son bouton de choix est actif ; une saisie dans ce champ ne change rien

### Requirement: Affichage du bouton de choix
L'interface SHALL dessiner le bouton de choix après le widget du champ, sur la même ligne, nommé « Choisir… » pour l'accessibilité et en infobulle, et SHALL émettre, au clic, l'intention qui ouvre la boîte de ce champ.

#### Scenario: Clic sur le bouton
- **WHEN** on clique sur le bouton de choix du champ `Chemin` d'une ligne de condition
- **THEN** l'interface émet l'intention qui ouvre la boîte de choix de ce champ et de cette ligne
