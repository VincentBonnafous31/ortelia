## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.45`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.44"`
- **THEN** la lecture échoue avec une erreur qui cite `0.44` et `0.45`

### Requirement: Barre de menus déclarée
`window.menu`, facultatif, SHALL être une liste d'entrées dont chacune est un `Menu` ; vide, elle vaut une clé absente (voir `menus`, « Barre de menus par défaut »). Elle MUST NOT citer, à aucun niveau, une action qui demande la sélection d'un widget : `Create`, `Delete`, `ImportModel`, ou une action de source sans clé `source`. Une action qu'elle cite MUST être déclarée. Sinon, la vérification échoue avec une erreur qui cite la barre de menus et l'entrée ou l'action fautive.

#### Scenario: Barre de l'éditeur de modèles
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la vérification réussit, avec les menus `menu-fichier` puis `menu-affichage`

#### Scenario: Barre vide
- **WHEN** l'annuaire déclare `"menu": []` et le raccourci `Ctrl+S` pour l'action `ajouter-personne`
- **THEN** la vérification échoue comme sans `window.menu`, avec une erreur qui cite `Ctrl+S`

#### Scenario: Entrée hors d'un menu
- **WHEN** `window.menu` contient directement une entrée `Item` de l'action `quitter`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus

#### Scenario: Suppression dans la barre
- **WHEN** un menu de `window.menu` cite l'action `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `supprimer-personne`

#### Scenario: Action de source sans source dans la barre
- **WHEN** un menu de `window.menu` cite l'action `recharger`, de genre `ReloadSource`, sans clé `source`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `recharger`

#### Scenario: Création d'un modèle dans la barre
- **WHEN** un menu de `window.menu` cite l'action `importer-modele`, de genre `ImportModel`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `importer-modele`

### Requirement: Action de création d'un modèle depuis un fichier
Une action `ImportModel` SHALL avoir pour seules clés facultatives `label` et `shortcut`, comme `SyncLabels` ; toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite. Elle agit sur la sélection du widget qui la propose, comme `Create` : une vue table ou arbre peut la citer, la barre de menus non.

#### Scenario: Action déclarée
- **WHEN** `app.json` déclare `{ "_type_": "ImportModel", "id": "importer-modele" }`
- **THEN** la vérification réussit, et l'action `importer-modele` est de genre `ImportModel`

#### Scenario: Clé en trop
- **WHEN** cette action déclare `"class": "Personne"`
- **THEN** la lecture échoue avec une erreur qui cite `class`
