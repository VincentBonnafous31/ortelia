## MODIFIED Requirements

### Requirement: Texte des en-têtes
L'en-tête d'une colonne SHALL être le libellé de son attribut, cherché pour la classe affichée si elle a cet attribut, sinon pour la première classe qui l'a. Si l'attribut a une unité, celle qui est affichée (voir `units`) SHALL suivre le libellé entre parenthèses, par son symbole ; dans une colonne partagée, seulement si toutes les classes ont la même unité affichée. L'en-tête d'une colonne lue sur un conteneur SHALL commencer par le libellé de la classe que déclare `of`, suivi de deux-points et de celui de la propriété ; sans `path`, c'est le libellé de la classe seul.

#### Scenario: En-tête avec unité
- **WHEN** la colonne `taille`, d'unité `m`, a pour libellé `Taille`
- **THEN** son en-tête est `Taille (m)`

#### Scenario: Unités différentes
- **WHEN** deux sous-classes ont chacune un attribut `valeur`, l'un en `mm`, l'autre en `degC`, qui partagent une colonne
- **THEN** son en-tête n'a pas d'unité

#### Scenario: En-tête d'une colonne de conteneur
- **WHEN** la table des interventions a les colonnes `{ "of": "Station" }` et `{ "of": "Station", "path": "altitude" }`, d'unité `m`
- **THEN** leurs en-têtes sont `Station` et `Station : Altitude (m)` ; en anglais, le deux-points n'a pas d'espace devant lui

#### Scenario: Unités différentes affichées dans la même
- **WHEN** deux sous-classes ont chacune un attribut `portee`, l'un en `m`, l'autre en `km`, qui partagent une colonne, et que les distances s'affichent en `km`
- **THEN** son en-tête se termine par `(km)`

### Requirement: Tri d'une colonne partagée
Une ligne sans valeur dans la colonne triée, parce que sa classe n'a pas la propriété ou qu'elle n'est pas renseignée, SHALL être à la fin, dans les deux sens. Des valeurs de types différents SHALL être groupées par type. Des nombres dont l'unité du modèle diffère d'une classe à l'autre SHALL être comparés dans l'unité affichée, quand il y en a une, entiers et décimaux ensemble ; de même dans la table d'un formulaire.

#### Scenario: Tri sur l'attribut d'une sous-classe
- **WHEN** on trie la table des mesures par `valeur`, croissant puis décroissant
- **THEN** les relevés sont dans l'ordre demandé, et les lacunes restent à la fin

#### Scenario: Types différents
- **WHEN** une colonne partagée montre un entier pour une classe et une date pour l'autre, et qu'on la trie
- **THEN** les entiers sont ensemble, dans l'ordre, et les dates aussi

#### Scenario: Énumérés différents
- **WHEN** une colonne partagée montre un énuméré pour une classe et un autre pour la seconde, et qu'on la trie
- **THEN** les littéraux de chaque énuméré sont ensemble, dans l'ordre de leur déclaration

#### Scenario: Tri de deux unités du modèle
- **WHEN** une colonne partagée montre 1250 m pour une classe et 12 km pour l'autre, que les distances s'affichent en `km`, et qu'on la trie
- **THEN** `1,25` est avant `12`

## ADDED Requirements

### Requirement: Bornes d'une colonne à plusieurs unités
Les bornes du filtre d'une colonne partagée dont l'unité du modèle diffère d'une classe à l'autre SHALL valoir, pour toutes ses lignes, dans l'unité affichée, quand il y en a une.

#### Scenario: Bornes de deux unités du modèle
- **WHEN** une colonne partagée montre `1,25`, stocké en mètres, et `12`, stocké en kilomètres, et que l'on saisit la borne basse `5`
- **THEN** seule la ligne de `12` est gardée
