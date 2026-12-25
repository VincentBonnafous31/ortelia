# Spec Delta

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.32`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.31"`
- **THEN** la lecture échoue avec une erreur qui cite `0.31` et `0.32`

### Requirement: Descripteurs de propriété vérifiés
Chaque entrée de `features` SHALL avoir une propriété (`path`) et, optionnels, une modifiabilité (`editable`, vrai par défaut), des valeurs (`values`), chacune une valeur (`value`) et une clé de texte (`label`), un sélecteur (`chooser`) et un créateur (`creator`). Le `path` MUST désigner un attribut de la classe, hérité compris, ou une référence citée avec `chooser` ou `creator`, une seule fois. Des `values` MUST être celles d'un entier, d'un décimal, d'une date ou d'une date-heure. Une erreur cite la classe et le chemin.

#### Scenario: Descripteurs valides
- **WHEN** la présentation de `Personne` déclare `"features": [ { "path": "nombre_enfants", "values": [ { "value": "0", "label": "enfants.aucun" } ] } ]`
- **THEN** la vérification réussit

#### Scenario: Attribut inconnu
- **WHEN** une entrée des descripteurs de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Attribut décrit deux fois
- **WHEN** les descripteurs de `Personne` ont deux entrées de chemin `nom`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Valeurs d'un texte
- **WHEN** l'entrée `nom` des descripteurs de `Personne` déclare des `values`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Entrée sans attribut
- **WHEN** une entrée des descripteurs n'a pas de clé `path`
- **THEN** la lecture échoue avec une erreur qui cite `path`

#### Scenario: Référence avec un sélecteur
- **WHEN** dans l'éditeur, la présentation de `Class` déclare `{ "path": "superClass", "chooser": "classe" }`
- **THEN** la vérification réussit

#### Scenario: Référence avec un créateur
- **WHEN** dans l'application de design, la présentation de `Create` décrit `{ "path": "label", "creator": "nouveau-texte" }`
- **THEN** la vérification réussit

#### Scenario: Référence non modifiable
- **WHEN** la présentation de `Class` déclare `{ "path": "superClass", "editable": false }`
- **THEN** la vérification échoue avec une erreur qui cite `Class` et `superClass`

### Requirement: Sélecteur d'un descripteur vérifié
Le `chooser` d'un descripteur SHALL nommer un sélecteur déclaré. Un sélecteur `Path` ou `DataPath` MUST décrire un attribut de type texte ; un sélecteur `Objects`, une référence non contenante simple, dont la classe cible MUST être chaque classe choisissable ou une de ses classes mères. Une entrée qui décrit une référence MUST n'avoir que `chooser`, `creator` ou les deux. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et le sélecteur.

#### Scenario: Sélecteur inconnu
- **WHEN** la présentation de `Compare` décrit `{ "path": "path", "chooser": "chemin" }`, et qu'aucun sélecteur ne s'appelle `chemin`
- **THEN** la vérification échoue avec une erreur qui cite `Compare`, `path` et `chemin`

#### Scenario: Chemin pour une référence
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "chemin-attribut" }`, sélecteur de réponse `Path`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `chemin-attribut`

#### Scenario: Classe choisie hors de la cible
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "attribut" }`, sélecteur de réponse `Objects` qui accepte `Attribute`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `attribut`

## ADDED Requirements

### Requirement: Créateurs déclarés
`app.json` SHALL pouvoir déclarer dans `creators` des créateurs, chacun avec :
- un identifiant (`id`), unique ;
- une clé de texte (`label`), titre de sa boîte et nom de son bouton ;
- un jeu de présentations facultatif (`presentations`), qui MUST nommer un jeu déclaré ;
- une liste (`target`), un chemin `/r1/…/rn` depuis la racine ;
- la classe des objets créés (`class`).

Une erreur cite le créateur.

#### Scenario: Créateur lu
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient le créateur `nouveau-texte`, de liste `/application/labels/items` et de classe `TextLabel`

#### Scenario: Application sans créateur
- **WHEN** `app.json` n'a pas de clé `creators`
- **THEN** la vérification réussit, et aucun champ n'a de bouton de création

#### Scenario: Identifiant en double
- **WHEN** deux créateurs ont l'identifiant `nouveau-texte`
- **THEN** la vérification échoue avec une erreur qui cite `nouveau-texte`

#### Scenario: Jeu inconnu
- **WHEN** un créateur a pour jeu de présentations `creations`, qui n'est pas déclaré
- **THEN** la vérification échoue avec une erreur qui cite le créateur et `creations`

### Requirement: Liste et classe d'un créateur vérifiées
La liste d'un créateur SHALL être vérifiée comme les données d'une table : des références simples de contenance depuis la classe de la racine, puis une liste de contenance. Sa classe MUST être une classe concrète du modèle, celle des objets de la liste ou une de ses sous-classes, et MUST avoir un identifiant. Son formulaire dans le jeu du créateur, déclaré ou déduit, MUST NOT montrer un contenu en lignes ou en table : la boîte de création n'aurait pas de champ pour lui. Sinon, la vérification échoue avec une erreur qui cite le créateur, et la liste ou la classe.

#### Scenario: Liste sur une référence simple
- **WHEN** un créateur de l'annuaire a pour liste `/annuaire`
- **THEN** la vérification échoue avec une erreur qui cite le créateur et `/annuaire`

#### Scenario: Classe hors de la liste
- **WHEN** un créateur de l'annuaire a pour liste `/annuaire/personnes` et pour classe `Annuaire`
- **THEN** la vérification échoue avec une erreur qui cite le créateur et `Annuaire`

#### Scenario: Classe abstraite
- **WHEN** un créateur de l'application de design a pour liste `/application/labels/items` et pour classe `Label`, abstraite
- **THEN** la vérification échoue avec une erreur qui cite le créateur et `Label`

#### Scenario: Contenu en lignes dans la boîte
- **WHEN** le formulaire de la classe d'un créateur montre une référence de contenance sans le widget `ContentColumns`
- **THEN** la vérification échoue avec une erreur qui cite le créateur et ce contenu

#### Scenario: Classe sans identifiant
- **WHEN** un créateur a pour classe une classe concrète de sa liste, sans attribut identifiant
- **THEN** la vérification échoue avec une erreur qui cite le créateur et cette classe

### Requirement: Créateur d'un descripteur vérifié
Le `creator` d'un descripteur SHALL nommer un créateur déclaré. Il MUST décrire un attribut de type texte, ou une référence non contenante simple dont la classe cible est la classe du créateur ou une de ses classes mères. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et le créateur.

#### Scenario: Créateur inconnu
- **WHEN** la présentation de `Create` décrit `{ "path": "label", "creator": "texte" }`, et qu'aucun créateur ne s'appelle `texte`
- **THEN** la vérification échoue avec une erreur qui cite `Create`, `label` et `texte`

#### Scenario: Créateur d'une autre classe
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "creator": "nouveau-texte" }`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `nouveau-texte`

#### Scenario: Attribut entier
- **WHEN** une présentation cite un créateur pour un attribut entier
- **THEN** la vérification échoue avec une erreur qui cite la classe, l'attribut et le créateur
