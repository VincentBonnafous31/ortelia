## MODIFIED Requirements

### Requirement: Bouton de choix d'un champ
Le champ d'une propriété dont le descripteur cite un sélecteur (voir `class-presentations`) SHALL avoir, après son widget, un bouton `…` qui ouvre la boîte de choix (voir `object-chooser`), la boîte d'images d'un sélecteur `ImageChooser` (voir `image-chooser`), ou la boîte de fichier du système pour un sélecteur `FileChooser` (voir `file-chooser`), dans le formulaire de l'objet montré comme dans une ligne de contenu. Le bouton SHALL être désactivé sans objet montré, pour une source en lecture seule, ou quand le sélecteur n'a pas d'objet source. Pour un sélecteur `ImageChooser`, il SHALL l'être aussi quand sa liste n'existe pas dans le document ou que la source qui la tient n'a pas d'emplacement ; et, pour une référence, quand cette liste est en lecture seule ou pleine, ou que le formulaire a des changements non appliqués dans un contenu qui la comprend. Pour un sélecteur `FileChooser`, il SHALL l'être aussi quand la source qui tient l'objet n'a pas d'emplacement. La saisie dans le champ reste possible, sauf pour un champ non modifiable.

#### Scenario: Super-classe
- **WHEN** l'éditeur de modèles montre la classe `Personne`
- **THEN** le champ `Super-classe` a sa liste et, après elle, un bouton de choix actif

#### Scenario: Icône par défaut
- **WHEN** l'annuaire est en mode design, et que l'on montre la section icône de la présentation de `Personne`
- **THEN** le champ `Icône par défaut` a sa liste et, après elle, un bouton de choix actif

#### Scenario: Images sans emplacement
- **WHEN** la source qui tient la liste d'un sélecteur d'images n'a encore été ni lue ni enregistrée dans un fichier
- **THEN** le bouton de choix d'un champ qui cite ce sélecteur est désactivé

#### Scenario: Formulaire sans objet
- **WHEN** la vue formulaire de l'éditeur ne montre aucun objet
- **THEN** aucun bouton de choix n'est actif

#### Scenario: Source en lecture seule
- **WHEN** un champ dont la propriété cite un sélecteur montre un objet d'une source en lecture seule
- **THEN** son bouton de choix est désactivé

#### Scenario: Fichier sans emplacement
- **WHEN** un champ qui cite un sélecteur de fichier montre un objet d'une source qui n'a encore été ni lue ni enregistrée dans un fichier
- **THEN** son bouton de choix est désactivé, et le champ se saisit au clavier
