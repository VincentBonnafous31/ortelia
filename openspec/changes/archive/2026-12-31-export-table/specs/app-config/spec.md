## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.65`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.64"`
- **THEN** la lecture échoue avec une erreur qui cite `0.64` et `0.65`

### Requirement: Actions déclarées
`app.json` SHALL avoir une clé obligatoire `actions`, un objet dont la liste facultative `items` déclare les actions, chacune polymorphe par `_type_` (`Create`, `Delete`, `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`, `SaveAll`, `Quit`, `ToggleDesign`, `SyncLabels`, `SyncPresentations`, `ImportModel`, `ExportCsv`, `ExportJson` ou `ExportXml`), avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`). Deux actions MUST NOT avoir le même identifiant : sinon, la vérification échoue avec une erreur qui cite l'identifiant.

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

## ADDED Requirements

### Requirement: Actions d'export vérifiées
Une action `ExportCsv`, `ExportJson` ou `ExportXml` SHALL avoir les clés facultatives `label` et `shortcut`. `ExportCsv` SHALL avoir de plus les clés facultatives `separator` (`semicolon`, `comma` ou `tab`) et `decimalSeparator` (`comma` ou `point`). Toute autre clé ou valeur MUST être refusée par la lecture, avec une erreur qui la cite. Une vue table peut citer ces actions, la barre de menus et le bandeau d'un contenu non ; une vue arbre qui en cite une MUST faire échouer la vérification, avec une erreur qui cite la vue et l'action.

#### Scenario: Export déclaré
- **WHEN** le bandeau d'une table cite `{ "_type_": "ExportCsv", "id": "exporter", "separator": "tab", "decimalSeparator": "point" }`
- **THEN** la vérification réussit, et l'action garde ces deux options

#### Scenario: Option du CSV sur un autre format
- **WHEN** une action `ExportJson` déclare `"separator": "comma"`
- **THEN** la lecture échoue avec une erreur qui cite `separator`

#### Scenario: Séparateur inconnu
- **WHEN** une action `ExportCsv` déclare `"separator": "pipe"`
- **THEN** la lecture échoue avec une erreur qui cite `pipe`

#### Scenario: Export dans un arbre
- **WHEN** le menu contextuel de la vue arbre `arbre` cite l'action `exporter`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `exporter`

#### Scenario: Export dans la barre de menus
- **WHEN** un menu de `window.menu` cite l'action `exporter`
- **THEN** la vérification échoue avec une erreur qui cite `exporter`
