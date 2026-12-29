## MODIFIED Requirements

### Requirement: Widget d'un contenu
Un champ qui désigne une référence de contenance SHALL accepter pour widget `ContentTable`, qui montre son contenu en table, avec un filtre si sa clé facultative `filter` est vraie, `ContentColumns`, qui le montre en colonnes d'une table, `ContentForm`, qui montre le formulaire complet de l'objet d'une référence simple (voir `form-contents`), `ContentTree`, qui le montre en arbre (voir `content-tree`), ou `ContentWithForm`, qui le montre en table ou en arbre avec la fiche de l'objet sélectionné ; sans widget, son contenu se montre en lignes. Un autre widget sur une référence de contenance, ou l'un de ces cinq widgets sur un attribut ou une référence non contenante, MUST faire échouer la vérification, avec une erreur située dans le formulaire, qui cite le chemin du champ.

#### Scenario: Widget d'un contenu
- **WHEN** le formulaire de `Annuaire` a le champ `{ "_type_": "Field", "path": "personnes", "widget": { "_type_": "TextField" } }` en premier élément
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire`, `form.elements[0]` et `personnes`

#### Scenario: Contenu en table
- **WHEN** le même champ a pour widget `{ "_type_": "ContentTable" }`
- **THEN** la vérification réussit

#### Scenario: Contenu en table avec un filtre
- **WHEN** le même champ a pour widget `{ "_type_": "ContentTable", "filter": true }`
- **THEN** la vérification réussit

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
Le widget `ContentTable` MUST désigner une liste dont une classe concrète au moins convient. Le formulaire de chacune de ces classes, celui de sa présentation ou celui déduit du modèle, SHALL pouvoir avoir des champs de contenu : ceux de widget `ContentColumns` donnent des colonnes, les autres n'en donnent pas (voir `form-contents`). Si l'un d'eux a un tel contenu, l'un au moins MUST donner une colonne : sans cellule, aucune ligne ne se sélectionnerait. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison.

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

### Requirement: Colonnes choisies d'un contenu en table vérifiées
**Reason**: les colonnes d'un contenu en table viennent de la section table de la présentation de la classe des lignes, comme dans une vue table.
**Migration**: déclarer ces colonnes dans la section `table` de la présentation de la classe, et retirer la clé `columns` du widget.

## ADDED Requirements

### Requirement: Contenu et fiche vérifiés
Le widget `ContentWithForm` MUST avoir une clé `viewer`, un widget `ContentTable` ou `ContentTree`, vérifié comme s'il était celui du champ, et SHALL avoir une clé facultative `side`, `below` (par défaut) ou `right`, la place de la fiche.

#### Scenario: Table et fiche
- **WHEN** le champ `personnes` d'`Annuaire` a pour widget `{ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTable" }, "side": "right" }`
- **THEN** la vérification réussit

#### Scenario: Autre widget dans `viewer`
- **WHEN** `viewer` a pour `_type_` `ContentForm`
- **THEN** la lecture échoue avec une erreur qui cite `ContentForm`

#### Scenario: Référence simple
- **WHEN** un tel champ, avec un arbre, désigne la référence simple `annuaire` de `Racine`
- **THEN** la vérification échoue avec une erreur qui cite `annuaire`

#### Scenario: Erreur dans `viewer`
- **WHEN** la table de `viewer` déclare un `rowPer` inconnu
- **THEN** l'erreur est située à `….widget.viewer`, clé `rowPer`
