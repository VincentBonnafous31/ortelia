# app-config

## ADDED Requirements

### Requirement: Action de synchronisation des présentations
Une action `SyncPresentations` SHALL avoir pour seules clés facultatives `label` et `shortcut`, comme `SyncLabels` ; toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite. Elle est une action de la fenêtre : elle ne dépend d'aucune sélection.

#### Scenario: Action de synchronisation déclarée
- **WHEN** `app.json` déclare `{ "_type_": "SyncPresentations", "id": "synchroniser-presentations" }`
- **THEN** la vérification réussit, et l'action est de genre `SyncPresentations`

#### Scenario: Clé en trop de la synchronisation
- **WHEN** cette action déclare `"class": "Personne"`
- **THEN** la lecture échoue avec une erreur qui cite `class`

### Requirement: Liste dont les objets ne se suppriment pas
Un descripteur de propriété SHALL accepter une clé facultative `removable`, un booléen, vrai par défaut. `false` interdit de supprimer un à un les objets d'une liste (voir `actions` et `form-contents`). La clé MUST n'être déclarée que pour une référence contenante multiple ; sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Liste contenante
- **WHEN** la présentation de `Annuaire` déclare `"features": [ { "path": "personnes", "removable": false } ]`
- **THEN** la vérification réussit

#### Scenario: Attribut
- **WHEN** la présentation de `Personne` déclare `{ "path": "nom", "removable": false }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Référence contenante simple
- **WHEN** la présentation de `Racine` déclare `{ "path": "annuaire", "removable": false }`
- **THEN** la vérification échoue avec une erreur qui cite `Racine` et `annuaire`

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.61`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.60"`
- **THEN** la lecture échoue avec une erreur qui cite `0.60` et `0.61`

### Requirement: Actions déclarées
`app.json` SHALL avoir une clé obligatoire `actions`, un objet dont la liste facultative `items` déclare les actions, chacune polymorphe par `_type_` (`Create`, `Delete`, `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`, `SaveAll`, `Quit`, `ToggleDesign`, `SyncLabels`, `SyncPresentations` ou `ImportModel`), avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`). Deux actions MUST NOT avoir le même identifiant : sinon, la vérification échoue avec une erreur qui cite l'identifiant.

#### Scenario: Actions de l'annuaire
- **WHEN** le système lit `test-data/annuaire/app.json`
- **THEN** il obtient deux actions, `ajouter-personne` puis `supprimer-personne`

#### Scenario: Identifiant en double
- **WHEN** `actions.items` contient deux actions d'identifiant `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite `supprimer-personne`

#### Scenario: Application sans action
- **WHEN** `app.json` déclare `"actions": {}`
- **THEN** la vérification réussit, et l'application n'a pas d'action

#### Scenario: Clé absente ou liste
- **WHEN** `app.json` n'a pas de clé `actions`, ou lui donne une liste d'actions
- **THEN** la lecture échoue avec une erreur qui cite `actions`, ou qui dit qu'un objet est attendu

#### Scenario: Genre inconnu
- **WHEN** une action déclare `"_type_": "Move"`
- **THEN** la lecture échoue avec une erreur qui cite `Move`

#### Scenario: Actions de la fenêtre de l'éditeur
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient, après les actions `Create` et `Delete`, l'action `recharger-modele` de genre `ReloadSource`, de source `modele`, l'action `enregistrer` de genre `SaveAll`, de raccourci `Ctrl+S`, l'action `quitter` de genre `Quit`, puis l'action `mode-design` de genre `ToggleDesign`, de raccourci `Ctrl+Shift+D`

#### Scenario: Actions de la fenêtre de l'éditeur d'essai
- **WHEN** le système lit le `app.json` de l'éditeur d'essai
- **THEN** il obtient, après les actions `Create` et `Delete`, l'action `nouveau-modele` de genre `NewSource`, de source `modele`, de raccourci `Ctrl+N`, l'action `ouvrir-modele` de genre `OpenSource`, de raccourci `Ctrl+O`, l'action `recharger-modele` de genre `ReloadSource`, l'action `enregistrer` de genre `SaveAll`, de raccourci `Ctrl+S`, l'action `enregistrer-sous` de genre `SaveSourceAs`, de raccourci `Ctrl+Shift+S`, ces trois-là de source `modele`, l'action `quitter` de genre `Quit`, puis l'action `mode-design` de genre `ToggleDesign`

### Requirement: Descripteurs de propriété vérifiés
Chaque entrée de `features` SHALL avoir une propriété (`path`) et, optionnels, une modifiabilité (`editable`, vrai par défaut), une suppression permise (`removable`, voir « Liste dont les objets ne se suppriment pas »), des valeurs (`values`), chacune une valeur (`value`) et une clé de texte (`label`), un sélecteur (`chooser`) et un créateur (`creator`). Le `path` MUST désigner un attribut de la classe, hérité compris, ou une référence citée avec `chooser`, `creator` ou `removable`, une seule fois. Des `values` MUST être celles d'un entier, d'un décimal, d'une date ou d'une date-heure. Une erreur cite la classe et le chemin.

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

### Requirement: Référence non contenante montrée par une présentation
Là où la configuration désigne un attribut à montrer, elle SHALL accepter aussi une référence non contenante de la classe, héritée comprise, simple ou multiple : le `path` d'un libellé, un attribut cité par un gabarit de libellé, le `path` d'une colonne et celui d'un champ, et le `path` d'une condition `IsSet`. Le champ d'une référence non contenante simple MUST avoir le widget `ComboBox` (une liste des cibles, par défaut) ou `TextField` (un texte non modifiable) ; celui d'une référence multiple MUST avoir le widget `TextField`, déclaré ou par défaut. Un autre widget fait échouer la vérification, avec une erreur qui cite le chemin et le widget. Un descripteur de propriété (`features`) MUST NOT déclarer `editable` ni `values` pour une référence.

#### Scenario: Gabarit de l'éditeur
- **WHEN** `ortelia:design/app.json` est vérifié, dont le gabarit `libelle-attribut` cite `{type}`, une référence non contenante de `Attribute`
- **THEN** la vérification réussit

#### Scenario: Case pour une référence
- **WHEN** un champ du formulaire de `Class` a pour chemin `superClass` et pour widget `CheckBox`
- **THEN** la vérification échoue avec une erreur qui cite `superClass` et `CheckBox`

#### Scenario: Liste ou texte pour une référence simple
- **WHEN** un formulaire de `Class` a un champ de chemin `superClass` de widget `ComboBox`, et un autre de même chemin de widget `TextField`
- **THEN** la vérification réussit

#### Scenario: Liste pour une référence multiple
- **WHEN** dans une application d'essai, un champ du formulaire d'un article a pour chemin la référence multiple `uses` et pour widget `ComboBox`
- **THEN** la vérification échoue avec une erreur qui cite `uses` et `ComboBox`

#### Scenario: Descripteur d'une référence
- **WHEN** la présentation de `Class` décrit la propriété `superClass` avec `editable: false`
- **THEN** la vérification échoue avec une erreur qui cite `Class` et `superClass`
