## ADDED Requirements

### Requirement: Icône d'une colonne vérifiée
Une colonne SHALL pouvoir déclarer une icône (`icon`), polymorphe par `_type_` : `ObjectIcon`, sans autre clé, l'icône de l'objet de la ligne ; ou `ConditionalIcon`, aux clés d'une section `icon` (`image`, `default`, `rules`, `decorations`), vérifiées comme elles contre la classe de la présentation (voir « Section `icon` vérifiée » et « Image d'une section `icon` vérifiée »). Un `ConditionalIcon` sans aucune de ces clés MUST être refusé, avec une erreur qui cite la classe et la colonne. Une colonne SHALL pouvoir masquer sa valeur (`hideValue`, `false` par défaut) ; `"hideValue": true` sans `icon` MUST être refusé, avec une erreur qui cite la classe et la colonne. Chaque erreur est située dans la colonne.

#### Scenario: Icônes selon des conditions
- **WHEN** la colonne `situation` de la présentation de `Personne` déclare `"icon": { "_type_": "ConditionalIcon", "rules": [ { "when": { "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIE" }, "icon": "personne" } ] }`
- **THEN** la vérification réussit, et la colonne a une règle, sans icône par défaut

#### Scenario: Icône inconnue
- **WHEN** la deuxième colonne de la table de la troisième présentation a pour icône par défaut `persone`, absente de `icons`
- **THEN** la vérification échoue avec une erreur qui cite `persone` et `Personne`, à la position `presentations[2].table.columns[1].icon`, clé `default`

#### Scenario: Condition fausse de forme
- **WHEN** la condition de la première règle de cette colonne a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `prenon`, à la position `presentations[2].table.columns[1].icon.rules[0].when`, clé `path`

#### Scenario: Aucune icône déclarée
- **WHEN** la colonne `nom` de `Personne` déclare `"icon": { "_type_": "ConditionalIcon" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Genre inconnu
- **WHEN** une colonne déclare `"icon": { "_type_": "Image" }`
- **THEN** la lecture échoue avec une erreur qui cite `Image`

#### Scenario: Colonne vide
- **WHEN** la colonne `nom` de `Personne` déclare `"hideValue": true` sans `icon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`, clé `hideValue`

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.36`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.35"`
- **THEN** la lecture échoue avec une erreur qui cite `0.35` et `0.36`

### Requirement: Colonnes vérifiées contre le modèle
Une colonne SHALL désigner par `path` un attribut monovalué de la classe de la présentation, hérité compris, et peut donner une largeur en points (`width`, entre 20 et 2 000), un alignement (`align` : `left`, `center` ou `right`), un format (`format`), une icône (`icon`) et le masquage de sa valeur (`hideValue`, voir « Icône d'une colonne vérifiée »). Une liste de colonnes MUST NOT être vide, ni désigner deux fois le même attribut. Une erreur cite la classe et la colonne.

#### Scenario: Attribut inconnu
- **WHEN** une colonne de la présentation de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Colonne en double
- **WHEN** la présentation de `Personne` a deux colonnes de chemin `nom`
- **THEN** la vérification échoue avec une erreur qui cite `nom`

#### Scenario: Alignement inconnu
- **WHEN** une colonne déclare `"align": "middle"`
- **THEN** la lecture échoue avec une erreur qui cite `middle`

### Requirement: Contenu qui se montre en table
Le widget `ContentTable` MUST désigner une liste dont une classe concrète au moins convient. Le formulaire de chacune de ces classes, celui de sa présentation ou celui déduit du modèle, SHALL pouvoir avoir des champs de contenu : ceux de widget `ContentColumns` donnent des colonnes, les autres se montrent sous la table, pour la ligne sélectionnée (voir `form-contents`). Si l'un d'eux a un tel contenu, l'un au moins MUST donner une colonne : sans cellule, aucune ligne ne se sélectionnerait. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison.

#### Scenario: Plusieurs classes
- **WHEN** dans une application d'essai, un champ `ContentTable` désigne une liste dont le type a deux sous-classes concrètes, sans référence de contenance
- **THEN** la vérification réussit

#### Scenario: Contenu en lignes dans une table
- **WHEN** l'une de ces classes a une référence de contenance, que son formulaire montre sans widget
- **THEN** la vérification réussit

#### Scenario: Contenu en lignes sans colonne
- **WHEN** les formulaires de toutes ces classes ne montrent aucun champ, et l'un d'eux un contenu sans widget
- **THEN** la vérification échoue avec une erreur située au widget de la table, qui cite ce contenu

#### Scenario: Contenu en colonnes dans une table
- **WHEN** le formulaire de cette classe montre cette référence par le widget `ContentColumns`
- **THEN** la vérification réussit, que ce formulaire soit déclaré avant ou après celui de la table

#### Scenario: Référence simple
- **WHEN** un champ `ContentTable` du formulaire de `Racine` désigne la référence simple `annuaire`
- **THEN** la vérification échoue avec une erreur qui cite `annuaire`
