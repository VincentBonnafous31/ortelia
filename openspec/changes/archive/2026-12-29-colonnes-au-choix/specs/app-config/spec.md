## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.54`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.53"`
- **THEN** la lecture échoue avec une erreur qui cite `0.53` et `0.54`

### Requirement: Colonnes vérifiées contre le modèle
Une colonne SHALL désigner par `path` un attribut monovalué de la classe de la présentation, hérité compris, et peut donner une largeur en points (`width`, entre 20 et 2 000), un alignement (`align` : `left`, `center` ou `right`), un format (`format`), une icône (`icon`), le masquage de sa valeur (`hideValue`, voir « Icône d'une colonne vérifiée ») et son masquage au départ (`hidden`, faux par défaut). Une liste de colonnes MUST NOT être toute masquée. Une liste de colonnes MUST NOT désigner deux fois le même attribut. Absente ou vide, les colonnes sont celles d'une classe sans section `table` (voir `table-view` et `form-contents`). Une erreur cite la classe et la colonne.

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

### Requirement: Options d'une table déclarées
La section `table` d'une présentation SHALL accepter neuf clés facultatives, des booléens : `filter`, `counter`, `objectIcon` et `columnChoice`, faux par défaut ; `header`, `sortable`, `resizable`, `movable` et `keepSettings`, vrais par défaut. Une table sans en-tête MUST NOT se trier, ni laisser déplacer ou choisir ses colonnes, quelles que soient ces clés. Elles valent pour les vues table et pour les contenus en table (voir `table-view` et `form-contents`). Le widget `ContentTable` MUST NOT avoir de clé `filter` ni `objectIcon`. Une classe sans icône MUST NOT être une erreur.

#### Scenario: Options déclarées
- **WHEN** la section table de `Personne` déclare `"filter": true` et `"header": false`
- **THEN** la vérification réussit, et ses tables ont un filtre, sans nombre d'éléments, sans icône de l'objet et sans en-tête

#### Scenario: Options du widget
- **WHEN** un champ `ContentTable` déclare `"filter": true`
- **THEN** la lecture échoue avec une erreur qui cite `filter`

#### Scenario: Table des icônes de l'application de design
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** les tables de `Icon` ont un filtre, le nombre d'éléments et l'icône de l'objet

#### Scenario: Gestes par défaut
- **WHEN** la section table de `Personne` ne déclare aucune option
- **THEN** ses tables se trient, leurs colonnes s'élargissent et se déplacent, leurs réglages sont gardés, et leurs colonnes ne sont pas au choix

#### Scenario: Gestes sans en-tête
- **WHEN** la section table de `Personne` déclare `"header": false` et `"columnChoice": true`
- **THEN** la vérification réussit, et ses tables ne se trient pas et ne laissent ni déplacer ni choisir leurs colonnes
