## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.50`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.49"`
- **THEN** la lecture échoue avec une erreur qui cite `0.49` et `0.50`

### Requirement: Pile d'onglets
Un contenu de la fenêtre dont `_type_` vaut `TabStack` SHALL être une pile d'onglets : un identifiant (`id`), un poids optionnel (`weight`), un titre optionnel (`title`) et des enfants (`children`), au moins deux, chacun une vue, un split ou une pile. Elle MAY déclarer un booléen `followSelection`, `false` par défaut : elle montre alors l'onglet de l'objet sélectionné (voir `tab-stacks`). Avec moins de deux enfants, la lecture échoue avec une erreur qui cite la pile et leur nombre.

#### Scenario: Pile de deux vues
- **WHEN** `window.content` vaut une pile `fiches` de la vue table `personnes` et de la vue formulaire `proprietes`
- **THEN** la lecture réussit, et le contenu est la pile `fiches`, avec ses deux vues dans cet ordre

#### Scenario: Pile dans un split
- **WHEN** le second enfant d'un split est une pile dont un enfant est un split de deux vues
- **THEN** la lecture réussit, et les vues de la fenêtre sont toutes trouvées, dans l'ordre de `app.json`

#### Scenario: Un seul onglet
- **WHEN** la pile `fiches` n'a qu'un enfant
- **THEN** la lecture échoue avec une erreur qui cite `fiches` et `1`

#### Scenario: Clé d'un split
- **WHEN** la pile `fiches` déclare la clé `direction`
- **THEN** la lecture échoue avec une erreur qui cite `direction`

#### Scenario: Pile qui suit la sélection
- **WHEN** la pile `fiches` déclare `"followSelection": true`, puis ne le déclare pas
- **THEN** la lecture réussit, et la pile suit la sélection dans le premier cas seulement
