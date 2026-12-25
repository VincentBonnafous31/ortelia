# Spec Delta

## MODIFIED Requirements

### Requirement: Déclaration des libellés
`app.json` SHALL déclarer ses langues et ses libellés dans l'objet `labels` : les langues dans `languages`, une liste non vide d'objets de clé `code`, un code de langue, et les libellés dans `items`, une liste optionnelle d'objets polymorphes dont `_type_` vaut `ElementLabel` (le libellé d'un élément du modèle) ou `TextLabel` (un texte désigné par une clé). Chaque libellé SHALL avoir ses textes dans `texts`, une liste de paires `lang` / `text`, une par langue au plus.

#### Scenario: Libellés de l'annuaire
- **WHEN** on lit `examples/annuaire/app.json`
- **THEN** les langues sont `fr` puis `en`, et le libellé de l'élément `Personne.nom` a pour texte `Nom` en français et `Last name` en anglais

#### Scenario: Genre inconnu
- **WHEN** un libellé déclare `"_type_": "Label"`
- **THEN** la lecture échoue avec une erreur qui cite `Label`

#### Scenario: Ancienne forme
- **WHEN** `labels` est une liste de libellés, comme au format 0.30, et que `formatVersion` vaut `0.32`
- **THEN** la lecture échoue avec une erreur qui donne la ligne de `labels`

### Requirement: Texte désigné par une clé
La `key` d'un `TextLabel` SHALL désigner son texte partout où `app.json` ou un modèle cite un texte : titre de la fenêtre, libellé d'une action, d'un menu, d'une source, d'un champ ou d'un créateur, titre d'un groupe, texte fixe, gabarit d'un libellé, texte d'une valeur décrite, message d'une contrainte. Une clé citée SHALL NOT désigner un élément du modèle.

#### Scenario: Titre d'un groupe de formulaire
- **WHEN** le texte français de clé `personne-identite` est `Identité`, cité comme titre d'un groupe du formulaire de `Personne`
- **THEN** le titre français de ce groupe est `Identité`

#### Scenario: Titre de la fenêtre
- **WHEN** le texte anglais de clé `annuaire-titre` est `Directory`, cité comme titre de la fenêtre
- **THEN** le titre anglais de la fenêtre est `Directory`

#### Scenario: Libellé d'une action
- **WHEN** le texte anglais de clé `action-ajouter-personne` est `Add a person`, cité comme libellé de l'action `ajouter-personne`
- **THEN** le libellé anglais de l'action, dans le bandeau et le menu contextuel, est `Add a person`

#### Scenario: Libellé d'un menu
- **WHEN** dans l'application de design, le texte anglais de clé `menu-fichier` est `File`, cité comme libellé d'un menu de la barre
- **THEN** le menu a pour texte anglais `File`

#### Scenario: Élément cité comme un texte
- **WHEN** un groupe de formulaire a pour titre la clé `Personne`, qu'aucun `TextLabel` ne porte, alors que la classe `Personne` a un libellé
- **THEN** le groupe a pour titre `#Personne#`, avec un avertissement de libellé manquant

## ADDED Requirements

### Requirement: Libellé manquant d'un créateur
Au lancement, le `label` de chaque créateur SHALL produire un avertissement de libellé manquant s'il n'a pas de texte dans la langue courante, avec les mêmes règles que les autres libellés manquants.

#### Scenario: Titre manquant
- **WHEN** dans une copie de l'annuaire, un créateur a pour `label` la clé `nouvelle-personne`, sans texte
- **THEN** l'application s'ouvre, avec un avertissement qui cite `nouvelle-personne`, et le nom du bouton est `#nouvelle-personne#`
