## MODIFIED Requirements

### Requirement: Clé qui ne désigne rien
Au lancement, une clé de `labels` qui ne désigne aucune classe, aucun attribut ni aucun littéral du modèle, qu'aucun formulaire ne cite, qui n'est pas le titre de la fenêtre, qui n'est le libellé d'aucune action, qui n'est le gabarit d'aucun libellé, qui n'est le texte d'aucune valeur décrite et qui n'est le message d'aucune contrainte du modèle, SHALL produire un avertissement qui cite la clé et la langue, sans empêcher l'ouverture.

#### Scenario: Faute de frappe
- **WHEN** le groupe `fr` contient la clé `Personne.nmo`
- **THEN** l'application s'ouvre, avec un avertissement qui cite `Personne.nmo` et `fr`

#### Scenario: Clé citée par un formulaire
- **WHEN** le groupe `fr` contient la clé `Personne.identite`, citée comme titre d'un groupe d'un formulaire
- **THEN** l'application s'ouvre sans avertissement pour `Personne.identite`

#### Scenario: Clé du titre de la fenêtre
- **WHEN** le groupe `fr` contient la clé `annuaire.titre`, citée comme titre de la fenêtre
- **THEN** l'application s'ouvre sans avertissement pour `annuaire.titre`

#### Scenario: Clé du libellé d'une action
- **WHEN** le groupe `fr` contient la clé `action.ajouter-personne`, libellé de l'action `ajouter-personne`
- **THEN** l'application s'ouvre sans avertissement pour `action.ajouter-personne`

#### Scenario: Clé d'un gabarit et clé du texte d'une valeur
- **WHEN** le groupe `fr` contient la clé `libelle.personne`, gabarit du libellé de `Personne`, et la clé `enfants.aucun`, texte d'une valeur du descripteur de `nombre_enfants`
- **THEN** l'application s'ouvre sans avertissement pour `libelle.personne` ni pour `enfants.aucun`

#### Scenario: Clé du message d'une contrainte
- **WHEN** le groupe `fr` contient la clé `contrainte.bornes`, message de la contrainte `bornes` du modèle
- **THEN** l'application s'ouvre sans avertissement pour `contrainte.bornes`

## ADDED Requirements

### Requirement: Clé libre du message d'une contrainte
Une clé citée comme message d'une contrainte d'un fichier de modèle SHALL pouvoir être libre, sans rien désigner du modèle (`contrainte.bornes`).

#### Scenario: Message en anglais
- **WHEN** le groupe `en` de `examples/model-editor/app.json` contient la clé `contrainte.bornes` de texte `The lower bound exceeds the upper bound.`, citée comme message de la contrainte `bornes` du métamodèle
- **THEN** le message anglais d'un problème `bornes` est `The lower bound exceeds the upper bound.`

### Requirement: Libellé manquant du message d'une contrainte
Au lancement, le message de chaque contrainte du modèle SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, qu'un objet viole la contrainte ou non, avec les mêmes règles que les autres libellés manquants : une fois par clé, journalisé au niveau `WARN`, recalculé au changement de langue, et montré `#clé#`.

#### Scenario: Message d'une contrainte manquant
- **WHEN** l'éditeur de modèles est ouvert, et que la clé `contrainte.bornes`, message de la contrainte `bornes` du métamodèle, manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `contrainte.bornes` et `fr`, et le message d'un problème `bornes` est `#contrainte.bornes#`
