# Spec Delta

## ADDED Requirements

### Requirement: Onglets d'un formulaire déclarés
Un élément `Tabs` SHALL avoir une liste `tabs` d'un onglet au moins et, optionnels, une cellule (`cell`) et une condition (`visible`). Un onglet SHALL avoir une clé de titre (`label`) et, optionnels, une grille (`columns`) et des éléments (`elements`, aucun par défaut). Ses éléments MUST être vérifiés comme ceux d'un groupe, et leurs erreurs situées dans leur onglet.

#### Scenario: Deux onglets
- **WHEN** le formulaire de `Personne` a un élément `Tabs` de deux onglets, chacun avec un titre et un champ
- **THEN** la vérification réussit

#### Scenario: Aucun onglet
- **WHEN** un élément `Tabs` a pour `tabs` une liste vide
- **THEN** la vérification échoue avec une erreur qui cite `tabs`

#### Scenario: Onglet sans titre
- **WHEN** un onglet n'a pas de clé `label`
- **THEN** la lecture échoue avec une erreur qui cite `label`

#### Scenario: Erreur dans un onglet
- **WHEN** le deuxième élément du formulaire de `Personne` est un élément `Tabs`, dont le premier onglet a pour troisième élément un champ de chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `form.elements[1].tabs[0].elements[2]` et `prenon`

#### Scenario: Attribut montré dans deux onglets
- **WHEN** deux onglets d'un même formulaire ont chacun un champ de chemin `nom`
- **THEN** la vérification réussit, comme pour deux champs `nom` dans deux groupes

### Requirement: Contenu qui se montre en formulaire
Le widget `ContentForm` MUST désigner une référence de contenance simple, qui accepte une classe concrète au moins. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison. Une classe dont le formulaire se montre ainsi lui-même, directement ou non, SHALL être acceptée.

#### Scenario: Référence simple
- **WHEN** le formulaire de `Racine` a le champ `annuaire` au widget `{ "_type_": "ContentForm" }`
- **THEN** la vérification réussit

#### Scenario: Liste
- **WHEN** le formulaire de `Annuaire` a le champ `personnes` au widget `ContentForm`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire`, `form.elements[0]` et `personnes`

#### Scenario: Classe qui se contient
- **WHEN** dans une application d'essai, une classe a une référence simple de contenance vers elle-même, que son formulaire montre par le widget `ContentForm`
- **THEN** l'application s'ouvre, et le formulaire d'un objet qui en contient un autre montre les deux

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.38`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.37"`
- **THEN** la lecture échoue avec une erreur qui cite `0.37` et `0.38`

### Requirement: Éléments d'un formulaire
Les éléments d'un formulaire, d'un groupe ou d'un onglet (`elements`) SHALL être des objets polymorphes dont `_type_` vaut `Field` (un champ), `Group` (un groupe), `Separator` (un séparateur), `Text` (un texte fixe) ou `Tabs` (des onglets). Un `_type_` inconnu MUST être refusé, avec une erreur qui le cite.

#### Scenario: Formulaire de l'annuaire
- **WHEN** le système lit la présentation de `Personne` de `examples/annuaire/app.json`
- **THEN** son formulaire a pour éléments un groupe de clé `personne-identite` avec trois champs, cinq champs, un séparateur et un champ `notes`

#### Scenario: Élément inconnu
- **WHEN** un élément de formulaire a pour `_type_` `Button`
- **THEN** la lecture échoue avec une erreur qui cite `Button`

### Requirement: Grille d'un formulaire
La grille d'un formulaire, d'un groupe ou d'un onglet (`columns`) SHALL être une liste de colonnes, chacune avec un poids optionnel (`grow`), un nombre fini positif ou nul. Sans `columns`, ou avec une liste vide, la grille SHALL avoir deux colonnes : la première sans poids, la seconde de poids 1. Une cellule (`labelCell`, `cell`) a une étendue optionnelle (`span`) et une demande de nouvelle ligne optionnelle (`newRow`, faux par défaut).

#### Scenario: Grille par défaut
- **WHEN** un formulaire ne déclare pas de `columns`
- **THEN** sa grille a deux colonnes, de poids 0 et 1

#### Scenario: Grille vide
- **WHEN** un formulaire déclare `"columns": []`
- **THEN** la vérification réussit, et sa grille est la grille par défaut, de poids 0 et 1

#### Scenario: Poids négatif
- **WHEN** une colonne de la grille d'un groupe déclare `"grow": -1`
- **THEN** la vérification échoue avec une erreur qui cite `grow`

### Requirement: Condition de visibilité d'un élément de formulaire
Un champ, un groupe, un séparateur, un texte fixe et un élément `Tabs` SHALL accepter une clé facultative `visible`, une condition (voir `conditions`). Sans elle, l'élément est toujours visible.

#### Scenario: Groupe visible selon le type de base
- **WHEN** un groupe du formulaire de `DataType` déclare `"visible": { "_type_": "Compare", "path": "baseType.name", "op": "EQ", "value": "String" }`
- **THEN** la vérification réussit, et le groupe a cette condition

#### Scenario: Élément sans condition
- **WHEN** un élément `Separator` ne déclare pas de clé `visible`
- **THEN** la lecture réussit, et le séparateur n'a pas de condition de visibilité

#### Scenario: Condition mal formée
- **WHEN** un champ déclare `"visible": { "_type_": "Compare", "path": "nom" }`
- **THEN** la lecture de `app.json` échoue avec une erreur qui cite `op`

### Requirement: Widget d'un contenu
Un champ qui désigne une référence de contenance SHALL accepter pour widget `ContentTable`, qui montre son contenu en table, avec un filtre si sa clé facultative `filter` est vraie, `ContentColumns`, qui le montre en colonnes d'une table, ou `ContentForm`, qui montre le formulaire complet de l'objet d'une référence simple (voir `form-contents`) ; sans widget, son contenu se montre en lignes. Un autre widget sur une référence de contenance, ou l'un de ces trois widgets sur un attribut ou une référence non contenante, MUST faire échouer la vérification, avec une erreur située dans le formulaire, qui cite le chemin du champ.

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
