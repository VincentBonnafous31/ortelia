# Spec Delta

## MODIFIED Requirements

### Requirement: Objet reçu montré en ligne d'un contenu
Un objet reçu par un formulaire, montré comme ligne d'un champ de contenu, ou par le formulaire d'un contenu, dans le formulaire de l'un de ses ancêtres (voir `form-contents`), quel que soit l'onglet courant, SHALL être remplacé par le plus proche de ces ancêtres, puis la même règle s'applique à cet ancêtre. Le formulaire de l'ancêtre est celui que la vue montrerait pour lui. Un objet qui n'est montré en ligne par aucun ancêtre est montré lui-même.

#### Scenario: Condition montrée par sa contrainte
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et que la vue `proprietes` reçoit un événement `Select` d'une `Comparaison` de la condition de la contrainte `bornes`, à la profondeur 1
- **THEN** le formulaire montre la contrainte `bornes`, et son champ `Condition` a la ligne de cette `Comparaison`

#### Scenario: Objet qui n'est pas montré en ligne
- **WHEN** dans l'éditeur, la vue `proprietes` reçoit un événement `Select` de l'attribut `nom` de `Personne`
- **THEN** le formulaire montre l'attribut `nom`

#### Scenario: Colonne montrée par sa présentation
- **WHEN** l'annuaire est en mode design, et que la vue `proprietes` reçoit un événement `Select` de la troisième colonne de la table de `Personne`
- **THEN** le formulaire montre la présentation de `Personne`, et la troisième ligne de ses colonnes est sélectionnée

### Requirement: Bouton de choix d'un champ
Le champ d'une propriété dont le descripteur cite un sélecteur (voir `class-presentations`) SHALL avoir, après son widget, un bouton `…` qui ouvre la boîte de choix (voir `object-chooser`), ou la boîte d'images d'un sélecteur `ImageChooser` (voir `image-chooser`), dans le formulaire de l'objet montré comme dans une ligne de contenu. Le bouton SHALL être désactivé sans objet montré, pour une source en lecture seule, ou quand le sélecteur n'a pas d'objet source. Pour un sélecteur `ImageChooser`, il SHALL l'être aussi quand sa liste n'existe pas dans le document ou que la source qui la tient n'a pas d'emplacement ; et, pour une référence, quand cette liste est en lecture seule ou pleine, ou que le formulaire a des changements non appliqués dans un contenu qui la comprend. La saisie dans le champ reste possible, sauf pour un champ non modifiable.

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
