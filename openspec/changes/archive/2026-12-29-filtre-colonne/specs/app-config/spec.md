## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.55`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.54"`
- **THEN** la lecture échoue avec une erreur qui cite `0.54` et `0.55`

### Requirement: Options d'une table déclarées
La section `table` d'une présentation SHALL accepter dix clés facultatives, des booléens : `filter`, `columnFilter`, `counter`, `objectIcon` et `columnChoice`, faux par défaut ; `header`, `sortable`, `resizable`, `movable` et `keepSettings`, vrais par défaut. Une table sans en-tête MUST NOT se trier, ni laisser filtrer, déplacer ou choisir ses colonnes, quelles que soient ces clés. Elles valent pour les vues table et pour les contenus en table (voir `table-view` et `form-contents`). Le widget `ContentTable` MUST NOT avoir de clé `filter` ni `objectIcon`. Une classe sans icône MUST NOT être une erreur.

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
