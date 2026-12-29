## ADDED Requirements

### Requirement: Filtres préparés déclarés
La section `table` d'une présentation SHALL accepter une liste facultative `preparedFilters`, vide par défaut. Chaque filtre SHALL avoir un nom `name`, une clé de texte `label` et une condition `when` sur la classe de la présentation, obligatoires, et un booléen facultatif `active`, faux par défaut : le filtre est alors actif à l'ouverture. Le nom MUST NOT être vide, ni celui d'un autre filtre de la liste, et un seul filtre au plus MUST être actif. La condition SHALL être vérifiée comme celles des icônes. L'ordre de la liste est celui dans lequel l'utilisateur la voit.

#### Scenario: Filtres déclarés
- **WHEN** la section table de `Personne` déclare les filtres `joignables`, sur `contact_autorise` à vrai, et `maries`, sur `situation` égale à `MARIE` et `active`
- **THEN** la vérification réussit, et la table des personnes a ces deux filtres, dans cet ordre, le second actif à l'ouverture

#### Scenario: Nom en double
- **WHEN** deux filtres de la section table de `Personne` ont le nom `maries`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `maries`, située au nom du second

#### Scenario: Nom vide
- **WHEN** un filtre de la section table de `Personne` a un nom vide
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, située à ce nom

#### Scenario: Deux filtres actifs
- **WHEN** les filtres `joignables` et `maries` de `Personne` sont tous deux `active`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `maries`, située à la clé `active` du second

#### Scenario: Condition fausse
- **WHEN** la condition du second filtre compare un attribut `surnom`, que `Personne` n'a pas
- **THEN** la vérification échoue avec l'erreur d'une condition, située dans `table.preparedFilters[1].when`

#### Scenario: Libellé cité
- **WHEN** `labels` déclare un texte que seul le libellé d'un filtre cite
- **THEN** la vérification réussit, sans signaler ce texte comme inutilisé

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.56`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.55"`
- **THEN** la lecture échoue avec une erreur qui cite `0.55` et `0.56`
