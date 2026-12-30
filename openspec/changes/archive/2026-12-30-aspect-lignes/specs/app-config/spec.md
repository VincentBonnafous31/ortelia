## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.63`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.62"`
- **THEN** la lecture échoue avec une erreur qui cite `0.62` et `0.63`

### Requirement: Options d'une table déclarées
La section `table` d'une présentation SHALL accepter douze clés facultatives. Onze sont des booléens : `filter`, `columnFilter`, `counter`, `objectIcon` et `columnChoice`, faux par défaut ; `header`, `sortable`, `resizable`, `movable`, `keepSettings` et `striped`, vrais par défaut. `rowHeight` SHALL valoir `normal`, sa valeur par défaut, `compact`, `medium` ou `large` ; une autre valeur MUST être refusée. Une table sans en-tête MUST NOT se trier, ni laisser filtrer, déplacer ou choisir ses colonnes, quelles que soient ces clés. Elles valent pour les vues table et pour les contenus en table (voir `table-view` et `form-contents`). Le widget `ContentTable` MUST NOT avoir de clé `filter` ni `objectIcon`. Une classe sans icône MUST NOT être une erreur.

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
- **THEN** ses tables se trient, leurs colonnes s'élargissent et se déplacent, leurs réglages sont gardés, et leurs colonnes ne sont ni filtrées ni au choix

#### Scenario: Gestes sans en-tête
- **WHEN** la section table de `Personne` déclare `"header": false`, `"columnFilter": true` et `"columnChoice": true`
- **THEN** la vérification réussit, et ses tables ne se trient pas et ne laissent ni filtrer, ni déplacer, ni choisir leurs colonnes

#### Scenario: Aspect des lignes déclaré
- **WHEN** la section table de `Personne` déclare `"rowHeight": "large"` et `"striped": false`
- **THEN** la vérification réussit, et ses tables ont de grandes lignes, sans fond alterné

#### Scenario: Aspect des lignes par défaut
- **WHEN** la section table de `Personne` ne déclare ni `rowHeight` ni `striped`
- **THEN** ses tables ont des lignes de hauteur normale, au fond alterné

#### Scenario: Hauteur inconnue
- **WHEN** la section table de `Personne` déclare `"rowHeight": "huge"`
- **THEN** la lecture échoue avec une erreur qui cite `huge`
