# Spec Delta

## MODIFIED Requirements

### Requirement: Type d'un attribut
Le type d'un attribut SHALL se déduire de toutes ses valeurs : `Boolean` ; `Int` si tous les nombres sont entiers, sinon `Float` ; `Date` ou `DateTime` si tous les textes se lisent comme tels par le lecteur de données ; sinon `String`. Une valeur `null` SHALL ne rien dire du type. Une clé qui contient des listes de valeurs simples SHALL donner un attribut de borne supérieure -1, dont le type se déduit de même de tous leurs éléments, énuméré compris ; `unique` n'est pas déduit. Aucun attribut n'est obligatoire ni identifiant.

#### Scenario: Types du réseau
- **WHEN** on déduit le modèle de `test-data/reseau-meteo/reseau-exemple.json`
- **THEN** dans `Station`, `altitude` est un `Int`, `latitude` un `Float`, `mise_en_service` une `Date`, `active` un `Boolean` et `description` un `String`, et `instant` de `Mesure` est un `DateTime`

#### Scenario: Entiers et décimaux
- **WHEN** les valeurs d'une clé sont `11`, `11.4` et `null`
- **THEN** l'attribut est un `Float`

#### Scenario: Date-heure sans décalage
- **WHEN** une des valeurs d'une clé est `2026-03-12T10:00:00`, que le lecteur de données refuse comme date-heure
- **THEN** l'attribut est un `String`

#### Scenario: Liste de textes
- **WHEN** les stations ont `"tags": ["cote", "vent"]`, puis `"tags": []`
- **THEN** `tags` est un attribut `String` de `Station`, de borne supérieure -1, et rien n'est écarté

#### Scenario: Listes de nombres et de codes
- **WHEN** les stations ont `"seuils": [1, 2.5]` et `"niveaux": ["JAUNE", "ORANGE"]`
- **THEN** `seuils` est une liste de `Float`, et `niveaux` une liste d'un énuméré de littéraux `JAUNE` et `ORANGE`

### Requirement: Contenu non repris
Une clé SHALL être écartée, et citée avec son chemin dans le fichier et sa raison, quand le modèle ne sait pas la représenter : liste de listes ; liste de valeurs simples dont un élément est `null` ; valeurs de genres différents, d'un objet à l'autre ou dans une liste (un objet ici, un texte là ; un nombre ici, un texte là ; une valeur seule ici, une liste là) ; clé qui n'est pas un identifiant (des lettres sans accent, des chiffres et `_`, sans chiffre au début) ; objets dont la clé `_type_` n'est pas un identifiant, ou est le nom d'un type de base ; clé répétée dans un même objet ; classes nommées par `_type_` qui hériteraient l'une de l'autre. Le reste du fichier SHALL être repris.

#### Scenario: Liste de textes
- **WHEN** les stations ont `"tags": ["cote", "vent"]`
- **THEN** rien n'est écarté : `tags` est un attribut à plusieurs valeurs de `Station` (voir « Type d'un attribut »)

#### Scenario: Liste de listes
- **WHEN** les stations ont `"contour": [[1.0, 2.0], [3.0, 4.0]]`
- **THEN** `Station` n'a pas de propriété `contour`, et le contenu écarté cite `stations.contour`, une liste de listes

#### Scenario: Élément nul
- **WHEN** une station a `"seuils": [1.5, null]`
- **THEN** le contenu écarté cite `stations.seuils`, une liste dont un élément est `null`

#### Scenario: Liste ou valeur seule
- **WHEN** `tags` vaut `"cote"` dans une station et `["cote", "vent"]` dans une autre
- **THEN** le contenu écarté cite `stations.tags`, de genres différents

#### Scenario: Clé avec un tiret
- **WHEN** les stations ont la clé `wind-speed`
- **THEN** le contenu écarté cite `stations.wind-speed`, qui ne peut pas être un nom

#### Scenario: Nombre ou texte
- **WHEN** `numero` vaut `12` dans une station et `"12 bis"` dans une autre
- **THEN** le contenu écarté cite `stations.numero`, de genres différents
