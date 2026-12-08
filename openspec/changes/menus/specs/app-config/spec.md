# Spec Delta

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.17`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.16"`
- **THEN** la lecture échoue avec une erreur qui cite `0.16` et `0.17`

### Requirement: Actions déclarées
`app.json` SHALL pouvoir déclarer dans `actions` une liste d'actions, chacune polymorphe par `_type_` (`Create`, `Delete`, `SaveAll` ou `Quit`), avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`). Deux actions MUST NOT avoir le même identifiant : sinon, la vérification échoue avec une erreur qui cite l'identifiant.

#### Scenario: Actions de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient deux actions, `ajouter-personne` puis `supprimer-personne`

#### Scenario: Identifiant en double
- **WHEN** `actions` contient deux actions d'identifiant `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite `supprimer-personne`

#### Scenario: Genre inconnu
- **WHEN** une action déclare `"_type_": "Move"`
- **THEN** la lecture échoue avec une erreur qui cite `Move`

#### Scenario: Actions de la fenêtre de l'éditeur
- **WHEN** le système lit `examples/model-editor/app.json`
- **THEN** il obtient, après les actions `Create` et `Delete`, l'action `enregistrer` de genre `SaveAll`, de raccourci `Ctrl+S`, et l'action `quitter` de genre `Quit`

### Requirement: Clés d'une action
Une action `Create` SHALL avoir les clés obligatoires `label`, `owner` (une classe) et `reference` (une référence de cette classe), et la clé facultative `class`. Une action `Delete` SHALL avoir la clé obligatoire `label` et la clé facultative `class`. Une action `SaveAll` ou `Quit` SHALL avoir pour seules clés facultatives `label` et `shortcut`. Toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite.

#### Scenario: Création sans référence
- **WHEN** l'action `ajouter-personne` n'a pas de clé `reference`
- **THEN** la lecture échoue avec une erreur qui cite `reference`

#### Scenario: Référence sur une suppression
- **WHEN** l'action `supprimer-personne` déclare `"reference": "personnes"`
- **THEN** la lecture échoue avec une erreur qui cite `reference`

#### Scenario: Enregistrer sans libellé
- **WHEN** une action déclare `{ "_type_": "SaveAll", "id": "enregistrer" }`
- **THEN** la vérification réussit, et le libellé de l'action est le texte d'Ortelia `Enregistrer` (voir `ui-texts`)

#### Scenario: Classe sur Quitter
- **WHEN** une action `Quit` déclare `"class": "Personne"`
- **THEN** la lecture échoue avec une erreur qui cite `class`

### Requirement: Actions d'un widget
Le widget `Table` SHALL accepter `toolbar` et `contextMenu`, et le widget `Tree` `contextMenu`, des listes d'entrées de menu (voir « Entrées de menu »). Les widgets `Form` et `Empty`, et la vue, MUST NOT avoir ces clés : sinon, la lecture échoue avec une erreur qui cite la clé. Chaque entrée `Item` MUST désigner une action de `actions`, et une action MUST NOT être citée deux fois dans une même liste d'entrées : sinon, la vérification échoue avec une erreur qui cite la vue et l'action.

#### Scenario: Action inconnue
- **WHEN** le widget table de la vue `personnes` déclare `"toolbar": [{ "_type_": "Item", "action": "ajouter-personnes" }]`, et que `actions` ne contient pas cette action
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `ajouter-personnes`

#### Scenario: Action citée deux fois
- **WHEN** le menu contextuel du widget arbre de la vue `arbre` cite deux fois l'action `supprimer-personne` au même niveau
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `supprimer-personne`

#### Scenario: Même action dans deux sous-menus
- **WHEN** le menu contextuel de l'arbre cite l'action `supprimer-personne` au premier niveau et dans un sous-menu
- **THEN** la vérification réussit

#### Scenario: Bandeau d'un arbre
- **WHEN** le widget arbre de la vue `arbre` déclare `toolbar`
- **THEN** la lecture échoue avec une erreur qui cite `toolbar`

#### Scenario: Menu d'un formulaire
- **WHEN** le widget formulaire de la vue `proprietes` déclare `contextMenu`
- **THEN** la lecture échoue avec une erreur qui cite `contextMenu`

#### Scenario: Ancienne forme
- **WHEN** le widget table de la vue `personnes` déclare `"toolbar": ["ajouter-personne"]`
- **THEN** la lecture échoue

#### Scenario: Même action dans le bandeau et le menu
- **WHEN** le widget table de la vue `personnes` cite `ajouter-personne` dans `toolbar` et dans `contextMenu`
- **THEN** la vérification réussit

### Requirement: Raccourcis vérifiés
Le raccourci d'une action SHALL s'écrire avec, dans cet ordre et facultatifs, les modificateurs `Ctrl`, `Shift` et `Alt`, puis une touche : une lettre de `A` à `Z`, un chiffre, `F1` à `F12`, `Delete` ou `Insert`, le tout séparé par `+`. Un autre texte fait échouer la vérification avec une erreur qui cite l'action et le texte. Aucun raccourci n'est réservé par Ortelia.

#### Scenario: Raccourcis de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** la vérification réussit, avec `Ctrl+N` pour `ajouter-personne` et `Delete` pour `supprimer-personne`

#### Scenario: Touche inconnue
- **WHEN** l'action `supprimer-personne` déclare `"shortcut": "Suppr"`
- **THEN** la vérification échoue avec une erreur qui cite `supprimer-personne` et `Suppr`

#### Scenario: Modificateurs dans le désordre
- **WHEN** l'action `ajouter-personne` déclare `"shortcut": "Shift+Ctrl+N"`
- **THEN** la vérification échoue avec une erreur qui cite `ajouter-personne` et `Shift+Ctrl+N`

#### Scenario: Raccourci d'Ortelia
- **WHEN** une application déclare `window.menu`, sans action `SaveAll`, et `"shortcut": "Ctrl+S"` pour l'action `ajouter-personne`
- **THEN** la vérification réussit

### Requirement: Raccourci unique dans un widget
Deux actions proposées par un même widget, dans les entrées de son bandeau ou de son menu contextuel, sous-menus compris, MUST NOT avoir le même raccourci. Sinon, la vérification échoue avec une erreur qui cite la vue et le raccourci.

#### Scenario: Même raccourci
- **WHEN** les actions `ajouter-personne` et `supprimer-personne` déclarent toutes deux `"shortcut": "Delete"`, et que la table `personnes` les propose
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `Delete`

#### Scenario: Même raccourci dans un sous-menu
- **WHEN** les mêmes actions ont le même raccourci, et que la table `personnes` propose `supprimer-personne` dans un sous-menu de son menu contextuel
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `Delete`

## ADDED Requirements

### Requirement: Entrées de menu
Une entrée de menu SHALL être polymorphe par `_type_` : `Menu` (clé de libellé `label` et entrées `entries`, obligatoires), `Item` (identifiant d'action `action`, obligatoire), `Separator` ou `Languages`, sans autre clé. Un autre genre, une clé manquante ou une clé en trop MUST être refusé par la lecture, avec une erreur qui le cite.

#### Scenario: Genre inconnu
- **WHEN** une entrée déclare `"_type_": "Toggle"`
- **THEN** la lecture échoue avec une erreur qui cite `Toggle`

#### Scenario: Menu sans libellé
- **WHEN** une entrée `Menu` n'a pas de clé `label`
- **THEN** la lecture échoue avec une erreur qui cite `label`

### Requirement: Structure des menus vérifiée
Un `Menu` MUST avoir au moins une entrée, et `Languages` MUST être placée dans un `Menu`. Sinon, la vérification échoue avec une erreur qui cite l'endroit : la vue, ou la barre de menus.

#### Scenario: Menu vide
- **WHEN** le menu contextuel de la table `personnes` contient le menu `Plus`, sans entrée
- **THEN** la vérification échoue avec une erreur qui cite `personnes`

#### Scenario: Langues au premier niveau d'un menu contextuel
- **WHEN** le menu contextuel de l'arbre `arbre` contient directement une entrée `Languages`
- **THEN** la vérification échoue avec une erreur qui cite `arbre`

### Requirement: Barre de menus déclarée
`window.menu`, facultatif, SHALL être une liste d'entrées dont chacune est un `Menu`. Elle MUST NOT citer, à aucun niveau, une action `Create` ou `Delete`, qui demande la sélection d'un widget. Une action qu'elle cite MUST être déclarée. Sinon, la vérification échoue avec une erreur qui cite la barre de menus et l'entrée ou l'action fautive.

#### Scenario: Barre de l'éditeur de modèles
- **WHEN** le système lit `examples/model-editor/app.json`
- **THEN** la vérification réussit, avec les menus `menu.fichier` puis `menu.affichage`

#### Scenario: Entrée hors d'un menu
- **WHEN** `window.menu` contient directement une entrée `Item` de l'action `quitter`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus

#### Scenario: Suppression dans la barre
- **WHEN** un menu de `window.menu` cite l'action `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `supprimer-personne`

### Requirement: Raccourci d'une action de la fenêtre unique
Le raccourci d'une action `SaveAll` ou `Quit` MUST NOT être aussi celui d'une autre action, quelle qu'elle soit. Sans `window.menu`, la barre par défaut compte comme une action `SaveAll` de raccourci `Ctrl+S`. Sinon, la vérification échoue avec une erreur qui cite le raccourci et les actions qui le partagent.

#### Scenario: Ctrl+S pris deux fois
- **WHEN** l'action `enregistrer`, de genre `SaveAll`, et l'action `ajouter-personne` déclarent toutes deux `"shortcut": "Ctrl+S"`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S`, `enregistrer` et `ajouter-personne`

#### Scenario: Ctrl+S avec la barre par défaut
- **WHEN** l'annuaire, sans `window.menu`, déclare `"shortcut": "Ctrl+S"` pour l'action `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S` et `ajouter-personne`
