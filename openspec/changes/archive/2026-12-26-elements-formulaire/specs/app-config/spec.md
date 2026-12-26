# Delta : app-config

## ADDED Requirements

### Requirement: Contenu qui se montre en arbre
Le widget `ContentTree` MUST désigner une liste de contenance qui accepte une classe concrète au moins. Les enfants que la section `tree` des classes atteintes déclare MUST être des références de contenance d'un seul maillon, comme pour un arbre de la fenêtre. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison. Une classe qui se contient elle-même SHALL être acceptée.

#### Scenario: Liste de contenance
- **WHEN** le formulaire de `Annuaire` a le champ `personnes` au widget `{ "_type_": "ContentTree" }`
- **THEN** la vérification réussit

#### Scenario: Référence simple
- **WHEN** le formulaire de `Racine` a le champ `annuaire` au widget `ContentTree`
- **THEN** la vérification échoue avec une erreur qui cite `Racine`, `form.elements[0]` et `annuaire`

#### Scenario: Enfants à travers une référence
- **WHEN** la vue du formulaire a un jeu de présentations dont une classe atteinte a pour enfant d'arbre une référence non contenante
- **THEN** la vérification échoue avec une erreur qui cite cette classe et ce chemin

### Requirement: Objets manquants déclarés
La clé facultative `fill` d'un `ContentTree` SHALL avoir `label`, `class`, `attribute` et `chooser`, tous obligatoires. `label` MUST désigner un texte ; `class` une classe concrète que l'arbre peut montrer ; `attribute` un de ses attributs `String` ; `chooser` un sélecteur en arbre de réponse `Path`. Sinon, la vérification échoue avec une erreur située sur la clé fautive.

#### Scenario: Classe hors de l'arbre
- **WHEN** `fill.class` cite une classe que l'arbre ne peut pas montrer
- **THEN** la vérification échoue avec une erreur qui cite `fill.class` et cette classe

#### Scenario: Sélecteur d'objets
- **WHEN** `fill.chooser` cite un sélecteur de réponse `Objects`
- **THEN** la vérification échoue avec une erreur qui cite `fill.chooser` et ce sélecteur

#### Scenario: Attribut qui n'est pas un texte
- **WHEN** `fill.attribute` cite un attribut `Int` de la classe
- **THEN** la vérification échoue avec une erreur qui cite `fill.attribute`

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.39`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.38"`
- **THEN** la lecture échoue avec une erreur qui cite `0.38` et `0.39`

### Requirement: Widget d'un contenu
Un champ qui désigne une référence de contenance SHALL accepter pour widget `ContentTable`, qui montre son contenu en table, avec un filtre si sa clé facultative `filter` est vraie, `ContentColumns`, qui le montre en colonnes d'une table, `ContentForm`, qui montre le formulaire complet de l'objet d'une référence simple (voir `form-contents`), ou `ContentTree`, qui le montre en arbre (voir `content-tree`) ; sans widget, son contenu se montre en lignes. Un autre widget sur une référence de contenance, ou l'un de ces quatre widgets sur un attribut ou une référence non contenante, MUST faire échouer la vérification, avec une erreur située dans le formulaire, qui cite le chemin du champ.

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
