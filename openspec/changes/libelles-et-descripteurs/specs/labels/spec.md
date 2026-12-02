## MODIFIED Requirements

### Requirement: Clé qui ne désigne rien
Au lancement, une clé de `labels` qui ne désigne aucune classe, aucun attribut ni aucun littéral du modèle, qu'aucun formulaire ne cite, qui n'est pas le titre de la fenêtre, qui n'est le libellé d'aucune action, qui n'est le gabarit d'aucun libellé et qui n'est le texte d'aucune valeur décrite, SHALL produire un avertissement qui cite la clé et la langue, sans empêcher l'ouverture.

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

## ADDED Requirements

### Requirement: Clés libres des gabarits et des valeurs
Une clé citée comme gabarit du libellé d'une présentation, ou comme texte d'une valeur d'un descripteur, SHALL pouvoir être libre, sans rien désigner du modèle (`libelle.package`, `borne.illimitee`).

#### Scenario: Clé libre d'un gabarit
- **WHEN** le groupe `fr` contient la clé `libelle.personne` de texte `{prenom} {nom}`, citée comme gabarit du libellé de `Personne`
- **THEN** le libellé français de `Dupont` est `Marie Dupont`

#### Scenario: Clé libre du texte d'une valeur
- **WHEN** le groupe `fr` contient la clé `enfants.aucun` de texte `Aucun`, citée comme texte de la valeur `0` du descripteur de `nombre_enfants`
- **THEN** la cellule `nombre_enfants` de `Martin`, qui a 0 enfant, affiche `Aucun`

### Requirement: Texte manquant d'une valeur décrite
Au lancement, le texte d'une valeur décrite d'un attribut que montre une colonne ou un champ affiché SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, avec les mêmes règles que les autres libellés manquants : une fois par clé, journalisé au niveau `WARN`, recalculé au changement de langue, et montré `#clé#`.

#### Scenario: Texte d'une valeur manquant
- **WHEN** l'annuaire est ouvert, que le descripteur de `nombre_enfants`, montré par la table et le formulaire, cite la valeur `0` par la clé `enfants.aucun`, et que cette clé manque en français
- **THEN** il y a un seul avertissement de libellé manquant pour `enfants.aucun`, et la cellule `nombre_enfants` de `Martin` affiche `#enfants.aucun#`

### Requirement: Libellés manquants des gabarits d'un arbre
Au lancement, pour chaque arbre affiché, la clé du gabarit du libellé de chaque classe dont l'arbre peut montrer des objets, le libellé de chaque littéral d'un attribut énuméré cité par ce gabarit, et le texte de chaque valeur décrite d'un attribut cité par un libellé de ces classes, SHALL produire un avertissement de libellé manquant s'il manque dans la langue courante, avec les mêmes règles que les autres libellés manquants.

#### Scenario: Gabarit manquant
- **WHEN** le libellé de `Personne` est le gabarit `libelle.personne`, que l'annuaire a une vue arbre, et que la clé `libelle.personne` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `libelle.personne` et `fr`

#### Scenario: Littéral d'un attribut de gabarit
- **WHEN** le libellé de `Personne` est un gabarit qui cite `situation`, qu'aucune table ni aucun formulaire ne montre la situation, que l'annuaire a une vue arbre, et que la clé `SituationFamiliale.VEUF` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `SituationFamiliale.VEUF` et `fr`

#### Scenario: Texte d'une valeur d'un libellé
- **WHEN** le libellé de `Personne` est `nombre_enfants`, décrit avec la valeur `0` par la clé `enfants.aucun`, qu'aucune table ni aucun formulaire ne montre `nombre_enfants`, que l'annuaire a une vue arbre, et que la clé `enfants.aucun` manque en français
- **THEN** il y a un avertissement de libellé manquant qui cite `enfants.aucun` et `fr`
