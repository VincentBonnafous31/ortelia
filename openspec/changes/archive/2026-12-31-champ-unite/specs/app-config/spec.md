## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.68`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.67"`
- **THEN** la lecture échoue avec une erreur qui cite `0.67` et `0.68`

### Requirement: Widgets d'un champ
Le widget d'un champ SHALL être un objet polymorphe dont `_type_` vaut `TextField`, `TextArea`, `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField`, `DateTimeField`, `ColorField`, `UnitField`, ou, pour un contenu, `ContentTable` ou `ContentColumns`. `TextArea` accepte un nombre de lignes (`rows`, de 1 à 50, 4 par défaut), `DateField` et `DateTimeField` un motif de date (`format`), vérifié comme celui d'une colonne de même type (voir `value-formats`). `NumberField` accepte une unité (`unit`), un nombre de décimales (`decimals`) et la place de l'unité (`unitPlace` : `label`, par défaut, `after` ou `list`) (voir « Réglages d'un nombre vérifiés »). Un `_type_` inconnu MUST être refusé.

#### Scenario: Zone de texte
- **WHEN** le champ `notes` a pour widget `{ "_type_": "TextArea", "rows": 6 }`
- **THEN** la lecture réussit, et la zone de texte a six lignes

#### Scenario: Nombre de lignes hors limites
- **WHEN** un widget `TextArea` déclare `"rows": 0`
- **THEN** la vérification échoue avec une erreur qui cite `rows` et 0

#### Scenario: Motif de date invalide
- **WHEN** le widget `DateField` du champ `date_naissance` déclare le format `dd/QQ/yyyy`
- **THEN** la vérification échoue avec une erreur qui cite `date_naissance` et `dd/QQ/yyyy`

#### Scenario: Heure dans un champ de date
- **WHEN** le widget `DateField` du champ `date_naissance` déclare le format `dd/MM/yyyy HH:mm`
- **THEN** la vérification échoue avec une erreur qui cite `date_naissance`

#### Scenario: Champ de couleur
- **WHEN** le champ `teinte`, de type `String`, a pour widget `{ "_type_": "ColorField" }`
- **THEN** la lecture réussit, et le champ est un champ de couleur

#### Scenario: Champ d'unité
- **WHEN** le champ `unite`, de type `String`, a pour widget `{ "_type_": "UnitField" }`
- **THEN** la lecture réussit

### Requirement: Colonnes vérifiées contre le modèle
Une colonne SHALL désigner par `path` un attribut monovalué de la classe de la présentation, hérité compris, ou, si elle déclare `of`, une propriété d'un conteneur (voir « Colonne d'un conteneur vérifiée »), et peut donner une largeur en points (`width`, entre 20 et 2 000), un alignement (`align` : `left`, `center` ou `right`), un format (`format`), une unité et un nombre de décimales (`unit`, `decimals`, voir « Réglages d'un nombre vérifiés »), une icône (`icon`), le masquage de sa valeur (`hideValue`, voir « Icône d'une colonne vérifiée »), un style (`style`, voir `styles`) et son masquage au départ (`hidden`, faux par défaut). Une liste de colonnes MUST NOT être toute masquée. Une liste de colonnes MUST NOT désigner deux fois le même attribut, ni deux fois le même `path` du même `of`. Absente ou vide, les colonnes sont celles d'une classe sans section `table` (voir `table-view` et `form-contents`). Une erreur cite la classe et la colonne.

#### Scenario: Attribut inconnu
- **WHEN** une colonne de la présentation de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Colonne en double
- **WHEN** la présentation de `Personne` a deux colonnes de chemin `nom`
- **THEN** la vérification échoue avec une erreur qui cite `nom`

#### Scenario: Alignement inconnu
- **WHEN** une colonne déclare `"align": "middle"`
- **THEN** la lecture échoue avec une erreur qui cite `middle`

#### Scenario: Section sans colonne
- **WHEN** la section table de `Personne` ne déclare que `"filter": true`
- **THEN** la vérification réussit

#### Scenario: Colonne masquée au départ
- **WHEN** la section table de `Personne` a les colonnes `nom` et `taille`, celle-ci avec `"hidden": true`, et trie par `taille`
- **THEN** la vérification réussit

#### Scenario: Colonnes toutes masquées
- **WHEN** la seule colonne de la section table de `Personne` déclare `"hidden": true`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

## ADDED Requirements

### Requirement: Réglages d'un nombre vérifiés
L'unité (`unit`) d'un champ ou d'une colonne MUST être une unité du catalogue, de la même grandeur que celle que le modèle donne à l'attribut. Elle MUST NOT être déclarée pour un attribut dont l'unité est lue sur un conteneur (`unitFrom`). Le nombre de décimales (`decimals`) MUST être compris entre 0 et 10. `unit` et `decimals` d'une colonne MUST NOT être déclarés pour autre chose qu'un attribut entier ou décimal. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et la valeur refusée.

#### Scenario: Unité d'une autre grandeur
- **WHEN** le champ `altitude`, en `m`, déclare `"unit": "K"`
- **THEN** la vérification échoue avec une erreur qui cite `altitude` et `K`

#### Scenario: Attribut sans unité connue
- **WHEN** la colonne `pression`, en `hPa`, absente du catalogue, déclare `"unit": "m"`
- **THEN** la vérification échoue avec une erreur qui cite `pression` et `m`

#### Scenario: Unité lue sur un conteneur
- **WHEN** la colonne `valeur`, qui déclare `unitFrom` dans le modèle, déclare `"unit": "K"`
- **THEN** la vérification échoue avec une erreur qui cite `valeur` ; avec `"decimals": 1` seul, elle réussit

#### Scenario: Trop de décimales
- **WHEN** un widget `NumberField` déclare `"decimals": 11`
- **THEN** la vérification échoue avec une erreur qui cite 11

#### Scenario: Décimales d'un texte
- **WHEN** la colonne `nom`, de type `String`, déclare `"decimals": 2`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `decimals`
