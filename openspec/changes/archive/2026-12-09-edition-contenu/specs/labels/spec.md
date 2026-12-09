## MODIFIED Requirements

### Requirement: Clé qui ne désigne rien
Au lancement, une clé de `labels` qui ne désigne aucune classe, aucun attribut, aucune référence ni aucun littéral du modèle, qu'aucun formulaire ne cite, qui n'est pas le titre de la fenêtre, qui n'est le libellé d'aucune action, d'aucun menu ni d'aucune source, qui n'est le gabarit d'aucun libellé, qui n'est le texte d'aucune valeur décrite et qui n'est le message d'aucune contrainte du modèle, SHALL produire un avertissement qui cite la clé et la langue, sans empêcher l'ouverture.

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

#### Scenario: Clé du libellé d'un menu
- **WHEN** le groupe `fr` de l'éditeur de modèles contient la clé `menu.nouveau`, libellé du sous-menu `Nouveau` du menu contextuel de l'arbre
- **THEN** l'application s'ouvre sans avertissement pour `menu.nouveau`

#### Scenario: Clé citée par une source
- **WHEN** le groupe `fr` de l'éditeur de modèles contient la clé `source.modele`, libellé de la source `modele`
- **THEN** cette clé ne produit aucun avertissement

#### Scenario: Clé d'un champ de contenu
- **WHEN** le groupe `fr` de l'éditeur de modèles contient la clé `Constraint.condition`, libellé du champ de contenu `Condition` du formulaire d'une contrainte
- **THEN** cette clé ne produit aucun avertissement
