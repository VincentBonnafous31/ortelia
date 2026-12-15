## MODIFIED Requirements

### Requirement: Clé libre du message d'une contrainte
Une clé citée comme message d'une contrainte d'un fichier de modèle SHALL pouvoir être libre, sans rien désigner du modèle (`contrainte.bornes`).

#### Scenario: Message en anglais
- **WHEN** le groupe `en` de `ortelia:design/app.json` contient la clé `contrainte.bornes` de texte `The lower bound exceeds the upper bound.`, citée comme message de la contrainte `bornes` du métamodèle
- **THEN** le message anglais d'un problème `bornes` est `The lower bound exceeds the upper bound.`

### Requirement: Libellé manquant d'une source
Le libellé d'une source absent de la langue courante SHALL produire l'avertissement de libellé manquant, et la source SHALL être nommée par `#clé#` dans les boîtes.

#### Scenario: Libellé de la source manquant
- **WHEN** l'éditeur d'essai, dont la clé `source.modele` manque en français, est modifié, puis qu'on choisit Nouveau modèle
- **THEN** il y a un avertissement de libellé manquant qui cite `source.modele` et `fr`, et la boîte nomme la source `#source.modele#`
