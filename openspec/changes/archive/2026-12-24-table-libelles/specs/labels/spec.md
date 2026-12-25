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
- **WHEN** `labels` est une liste de libellés, comme au format 0.30, et que `formatVersion` vaut `0.31`
- **THEN** la lecture échoue avec une erreur qui donne la ligne de `labels`
