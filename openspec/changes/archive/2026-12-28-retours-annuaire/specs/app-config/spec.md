## MODIFIED Requirements

### Requirement: Colonnes choisies d'un contenu en table vérifiées
La clé facultative `columns` d'un widget `ContentTable` SHALL être une liste d'objets de clé `path`, le nom d'un attribut, d'une référence non contenante ou d'une liste d'objets contenus d'au moins une des classes concrètes de la liste, que le formulaire d'une de ces classes montre, pour une liste d'objets contenus par le widget `ContentColumns`. Un même nom MUST NOT y être deux fois, et `columns` MUST NOT accompagner `rowPer`, ni être déclaré pour une liste que le même formulaire montre dans un autre champ, onglets et groupes compris. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le champ et la raison. Une liste vide vaut une liste absente.

#### Scenario: Colonnes connues
- **WHEN** dans une application d'essai, le champ d'une liste de deux classes déclare `"columns": [ { "path": "nom" }, { "path": "rang" } ]`, dont la seconde propriété n'est que dans une des deux classes
- **THEN** la vérification réussit

#### Scenario: Nom inconnu
- **WHEN** ce champ cite `noms`, qu'aucune des classes n'a
- **THEN** la vérification échoue avec une erreur qui cite le champ et `noms`, à la position `….widget.columns[0]`, clé `path`

#### Scenario: Référence de contenance
- **WHEN** ce champ cite une référence de contenance simple
- **THEN** la vérification échoue avec une erreur qui cite cette référence

#### Scenario: Colonne en double
- **WHEN** ce champ cite deux fois `nom`
- **THEN** la vérification échoue avec une erreur qui cite `nom`

#### Scenario: Propriété sans champ
- **WHEN** ce champ cite un attribut que les formulaires déclarés de ces classes ne montrent pas
- **THEN** la vérification échoue avec une erreur qui cite cet attribut

#### Scenario: Avec une ligne par objet désigné
- **WHEN** un champ déclare `rowPer` et `columns`
- **THEN** la vérification échoue avec une erreur qui cite le champ

#### Scenario: Liste montrée deux fois
- **WHEN** un formulaire montre la même liste dans deux champs, dont l'un déclare `columns`
- **THEN** la vérification échoue avec une erreur qui cite ce champ, à la position `….widget`, clé `columns`

#### Scenario: Contenu en colonnes
- **WHEN** ce champ cite la liste d'objets contenus `textes`, que le formulaire d'une des classes montre par `ContentColumns`
- **THEN** la vérification réussit

#### Scenario: Liste montrée autrement
- **WHEN** ce champ cite `textes`, qu'aucun formulaire de ces classes ne montre par `ContentColumns`
- **THEN** la vérification échoue avec une erreur qui cite `textes`
