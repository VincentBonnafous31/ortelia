## ADDED Requirements

### Requirement: Options d'une table déclarées
La section `table` d'une présentation SHALL accepter quatre clés facultatives, des booléens : `filter`, `counter` et `objectIcon`, faux par défaut, et `header`, vrai par défaut. Elles valent pour les vues table et pour les contenus en table (voir `table-view` et `form-contents`). Le widget `ContentTable` MUST NOT avoir de clé `filter` ni `objectIcon`. Une classe sans icône MUST NOT être une erreur.

#### Scenario: Options déclarées
- **WHEN** la section table de `Personne` déclare `"filter": true` et `"header": false`
- **THEN** la vérification réussit, et ses tables ont un filtre, sans nombre d'éléments, sans icône de l'objet et sans en-tête

#### Scenario: Options du widget
- **WHEN** un champ `ContentTable` déclare `"filter": true`
- **THEN** la lecture échoue avec une erreur qui cite `filter`

#### Scenario: Table des icônes de l'application de design
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** les tables de `Icon` ont un filtre, le nombre d'éléments et l'icône de l'objet

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.53`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.52"`
- **THEN** la lecture échoue avec une erreur qui cite `0.52` et `0.53`

### Requirement: Colonnes vérifiées contre le modèle
Une colonne SHALL désigner par `path` un attribut monovalué de la classe de la présentation, hérité compris, et peut donner une largeur en points (`width`, entre 20 et 2 000), un alignement (`align` : `left`, `center` ou `right`), un format (`format`), une icône (`icon`) et le masquage de sa valeur (`hideValue`, voir « Icône d'une colonne vérifiée »). Une liste de colonnes MUST NOT désigner deux fois le même attribut. Absente ou vide, les colonnes sont celles d'une classe sans section `table` (voir `table-view` et `form-contents`). Une erreur cite la classe et la colonne.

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

### Requirement: Tri initial vérifié
Chaque critère du `sort` d'une table SHALL désigner par `path` une colonne de cette table, ou, si elle ne déclare pas de colonne, un attribut de la classe, avec un sens (`order` : `asc`, par défaut, ou `desc`). Une colonne MUST NOT figurer deux fois dans le tri. Une erreur cite la classe et le chemin.

#### Scenario: Tri sur une colonne absente
- **WHEN** la table de `Personne` a les colonnes `nom` et `prenom`, et trie sur `date_naissance`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `date_naissance`

#### Scenario: Sens par défaut
- **WHEN** un critère de tri ne déclare pas de sens
- **THEN** il trie par ordre croissant

#### Scenario: Tri sans colonne déclarée
- **WHEN** la section table de `Personne` ne déclare qu'un tri sur `date_naissance`
- **THEN** la vérification réussit ; un tri sur `prenon` échouerait avec une erreur qui cite `Personne` et `prenon`

### Requirement: Widget d'un contenu
Un champ qui désigne une référence de contenance SHALL accepter pour widget `ContentTable`, qui montre son contenu en table, `ContentColumns`, qui le montre en colonnes d'une table, `ContentForm`, qui montre le formulaire complet de l'objet d'une référence simple (voir `form-contents`), `ContentTree`, qui le montre en arbre (voir `content-tree`), ou `ContentWithForm`, qui le montre en table ou en arbre avec la fiche de l'objet sélectionné ; sans widget, son contenu se montre en lignes. Un autre widget sur une référence de contenance, ou l'un de ces cinq widgets sur un attribut ou une référence non contenante, MUST faire échouer la vérification, avec une erreur située dans le formulaire, qui cite le chemin du champ.

#### Scenario: Widget d'un contenu
- **WHEN** le formulaire de `Annuaire` a le champ `{ "_type_": "Field", "path": "personnes", "widget": { "_type_": "TextField" } }` en premier élément
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire`, `form.elements[0]` et `personnes`

#### Scenario: Contenu en table
- **WHEN** le même champ a pour widget `{ "_type_": "ContentTable" }`
- **THEN** la vérification réussit

#### Scenario: Contenu en table avec un filtre
- **WHEN** la section table de `Personne` déclare `"filter": true`, puis que cette clé est écrite dans le widget `ContentTable` au lieu de la section
- **THEN** la vérification réussit d'abord, puis l'application n'est pas lue, avec une erreur qui cite `filter`

#### Scenario: Table pour un attribut
- **WHEN** le champ `nom` de `Personne` a pour widget `ContentTable`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `ContentTable`

#### Scenario: Formulaire pour un attribut
- **WHEN** le champ `nom` de `Personne` a pour widget `ContentForm`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `ContentForm`

#### Scenario: Arbre pour un attribut
- **WHEN** le champ `nom` de `Personne` a pour widget `ContentTree`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `ContentTree`

### Requirement: Contenu qui se montre en table
Le widget `ContentTable` MUST désigner une liste dont une classe concrète au moins convient. Le formulaire de chacune de ces classes, celui de sa présentation ou celui déduit du modèle, SHALL pouvoir avoir des champs de contenu : ceux de widget `ContentColumns` donnent des colonnes, les autres n'en donnent pas (voir `form-contents`). Si l'un d'eux a un tel contenu, l'un au moins, ou les colonnes d'une section `table`, MUST donner une colonne : sans cellule, aucune ligne ne se sélectionnerait. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison.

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

## REMOVED Requirements

### Requirement: Icône des lignes d'un contenu en table déclarée
**Reason**: l'option passe du widget `ContentTable` à la section `table` de la présentation, où elle vaut pour toutes les tables de la classe.
**Migration**: déplacer `objectIcon` du widget vers la section `table` de la classe des lignes (voir « Options d'une table déclarées »).
