# Spec Delta

## ADDED Requirements

### Requirement: Canaux déclarés
`app.json` SHALL pouvoir déclarer les canaux de l'application dans `channels`, une liste optionnelle d'objets qui ont chacun un identifiant (`id`). Deux canaux MUST NOT avoir le même identifiant : sinon, la lecture échoue avec une erreur qui cite l'identifiant. Les identifiants des canaux ne se confondent pas avec ceux des vues et des splits.

#### Scenario: Canal de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient un seul canal, `personne`

#### Scenario: Canal en double
- **WHEN** `channels` contient deux fois le canal `personne`
- **THEN** la lecture échoue avec une erreur qui cite `personne`

#### Scenario: Canal du nom d'une vue
- **WHEN** `channels` contient le canal `personnes`, du même nom que la vue table de l'annuaire
- **THEN** la lecture réussit

### Requirement: Canaux d'un widget
Le widget d'une vue SHALL pouvoir déclarer un canal d'envoi (`send`), le nom d'un canal, et des canaux de réception (`receive`), une liste de noms de canaux. Chaque nom MUST désigner un canal de `channels`, et un canal MUST NOT figurer deux fois dans `receive`. Sinon, la lecture échoue avec une erreur qui cite la vue et le canal. Un widget SHALL pouvoir recevoir le canal sur lequel il envoie.

#### Scenario: Canal inconnu
- **WHEN** le widget table de la vue `personnes` déclare `"send": "persone"`, et que `channels` ne contient que `personne`
- **THEN** la lecture échoue avec une erreur qui cite `personnes` et `persone`

#### Scenario: Canal reçu deux fois
- **WHEN** le widget formulaire de la vue `proprietes` déclare `"receive": ["personne", "personne"]`
- **THEN** la lecture échoue avec une erreur qui cite `proprietes` et `personne`

#### Scenario: Canaux lus
- **WHEN** `channels` contient `c1` et `c2`, et que le widget table d'une vue `t` déclare `"send": "c1"` et `"receive": ["c1", "c2"]`
- **THEN** la lecture réussit, et le widget de `t` envoie sur `c1` et reçoit `c1` puis `c2`

#### Scenario: Widget sans canal
- **WHEN** le widget table d'une vue ne déclare ni `send` ni `receive`
- **THEN** la lecture réussit, et le widget n'a ni canal d'envoi ni canal de réception

### Requirement: Envoi et réception selon le widget
Le widget `Table` SHALL accepter `send` et `receive`. Le widget `Form` SHALL accepter `receive`, et MUST NOT avoir de `send`. Le widget `Empty` MUST NOT avoir de `send` ni de `receive`. La vue MUST NOT avoir de clé `send` ni `receive` : ses canaux sont ceux de son widget. Sinon, la lecture échoue avec une erreur qui cite la clé.

#### Scenario: Formulaire qui envoie
- **WHEN** le widget formulaire de la vue `proprietes` déclare `"send": "personne"`
- **THEN** la lecture échoue avec une erreur qui cite `send`

#### Scenario: Widget vide qui reçoit
- **WHEN** le widget `Empty` d'une vue déclare `"receive": ["personne"]`
- **THEN** la lecture échoue avec une erreur qui cite `receive`

#### Scenario: Canal déclaré sur la vue
- **WHEN** la vue `personnes` déclare `"send": "personne"` à côté de son widget, et non dans son widget
- **THEN** la lecture échoue avec une erreur qui cite `send`

### Requirement: Canaux inutilisés signalés
Au lancement, un canal reçu par au moins un widget, mais sur lequel aucun widget n'envoie, SHALL produire un avertissement qui cite le canal. Un canal déclaré qu'aucun widget n'envoie ni ne reçoit SHALL produire lui aussi un avertissement qui le cite. Ces avertissements MUST NOT empêcher l'ouverture.

#### Scenario: Canal sans émetteur
- **WHEN** le widget de la vue `proprietes` reçoit le canal `personne`, et qu'aucun widget n'envoie sur ce canal
- **THEN** l'application s'ouvre, avec un avertissement qui cite `personne`

#### Scenario: Canal inutilisé
- **WHEN** `channels` contient le canal `station`, qu'aucun widget n'envoie ni ne reçoit
- **THEN** l'application s'ouvre, avec un avertissement qui cite `station`

#### Scenario: Canal sans récepteur
- **WHEN** le widget de la vue `personnes` envoie sur le canal `personne`, et qu'aucun widget ne le reçoit
- **THEN** l'application s'ouvre, sans avertissement sur ce canal

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.7, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `model` (liste des fichiers de modèle, `files`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `presentations` (optionnel), `window`. Une source a un identifiant (`id`), un format (`json`), un fichier (`file`) et une cible (`target`). Les chemins de fichiers sont relatifs au dossier de `app.json`.

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - le fichier de modèle `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes` ;
  - le canal `personne` ;
  - une présentation de la classe `Personne`, avec une table et un formulaire ;
  - une fenêtre dont le contenu est le split horizontal `principal`, de poids `[65, 35]`, qui contient :
    - la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` ;
    - puis la vue `proprietes`, dont le widget est un formulaire de la classe `Personne`, qui reçoit ce canal.

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.7`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.6"`
- **THEN** la lecture échoue avec une erreur qui cite `0.6` et `0.7`

### Requirement: Contenu de la fenêtre
Le contenu de la fenêtre SHALL être un objet polymorphe dont `_type_` vaut `View` ou `Split`. Une vue a un identifiant (`id`) et un widget (`widget`, objet polymorphe dont `_type_` vaut `Table`, `Empty` ou `Form`), qui porte ses données et ses canaux. Un split a un identifiant (`id`), une direction (`direction`), des poids optionnels (`weights`) et des enfants (`children`), chacun une vue ou un split. Un `_type_` inconnu MUST être refusé, avec une erreur qui le cite.

#### Scenario: Vue table
- **WHEN** `window.content` vaut `{ "_type_": "View", "id": "personnes", "widget": { "_type_": "Table", "data": "/annuaire/personnes" } }`
- **THEN** la lecture réussit, et le contenu est la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`

#### Scenario: Split de deux vues
- **WHEN** `window.content` est un split `principal` de direction `horizontal`, de poids `[65, 35]`, dont les enfants sont une vue table `personnes` et une vue `proprietes` de widget `{ "_type_": "Empty" }`
- **THEN** la lecture réussit, et le contenu est le split `principal`, avec ses deux vues dans cet ordre

#### Scenario: Vue formulaire
- **WHEN** une vue `proprietes` a pour widget `{ "_type_": "Form", "class": "Personne" }`
- **THEN** la lecture réussit, et la vue `proprietes` est une vue formulaire de la classe `Personne`

#### Scenario: Conteneur inconnu
- **WHEN** `window.content` a pour `_type_` `Tabs`
- **THEN** la lecture échoue avec une erreur qui cite `Tabs`

#### Scenario: Widget inconnu
- **WHEN** le widget d'une vue a pour `_type_` `Chart`
- **THEN** la lecture échoue avec une erreur qui cite `Chart`

### Requirement: Données d'une vue vérifiées contre le modèle
Le chemin `data` du widget `Table` d'une vue SHALL suivre la forme d'une cible de source : `/r1/…/rn`, depuis la classe de la racine. Les références intermédiaires MUST être des contenances simples, et la dernière MUST être une contenance multiple ; la classe affichée est son type. Une erreur cite la vue et le segment. Chaque vue table de la fenêtre, à toute profondeur dans les splits, SHALL être vérifiée.

#### Scenario: Données de l'annuaire
- **WHEN** le widget d'une vue table a pour données `/annuaire/personnes`
- **THEN** la vérification réussit, et la classe affichée est `Personne`

#### Scenario: Données qui ne sont pas une liste
- **WHEN** le widget d'une vue table a pour données `/annuaire`
- **THEN** la vérification échoue avec une erreur qui cite la vue et indique que `annuaire` n'est pas une liste

#### Scenario: Vue table dans un split imbriqué
- **WHEN** le widget d'une vue table `b`, enfant d'un split lui-même enfant du split de la fenêtre, a pour données `/annuaire/persones`
- **THEN** la vérification échoue avec une erreur qui cite la vue `b` et `persones`

### Requirement: Données selon le widget
Le widget `Table` MUST avoir un chemin de données (`data`), et les widgets `Empty` et `Form` MUST NOT en avoir. La vue MUST NOT avoir de clé `data` : ses données sont celles de son widget. Sinon, la lecture échoue avec une erreur qui cite `data`.

#### Scenario: Table sans données
- **WHEN** le widget table de la vue `personnes` n'a pas de clé `data`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Vue vide avec des données
- **WHEN** le widget `Empty` de la vue `proprietes` a pour données `/annuaire/personnes`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Vue formulaire avec des données
- **WHEN** le widget formulaire de la vue `proprietes` a pour données `/annuaire/personnes`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Données sur la vue
- **WHEN** la vue `personnes` déclare `"data": "/annuaire/personnes"` à côté de son widget, comme au format 0.6
- **THEN** la lecture échoue avec une erreur qui cite `data`

### Requirement: Classe d'une vue formulaire vérifiée
La classe (`class`) d'un widget `Form` SHALL être facultative : sans elle, la vue montre le formulaire de la classe de l'objet reçu. Quand elle est déclarée, elle MUST être une classe du modèle, abstraite ou non ; une classe inconnue fait échouer la vérification, avec une erreur qui cite la vue et la classe.

#### Scenario: Formulaire sans classe
- **WHEN** le widget d'une vue `proprietes` est `{ "_type_": "Form" }`
- **THEN** la lecture réussit, et la vue `proprietes` est une vue formulaire sans classe déclarée

#### Scenario: Classe inconnue
- **WHEN** le widget formulaire de la vue `proprietes` déclare la classe `Persone`
- **THEN** la vérification échoue avec une erreur qui cite `proprietes` et `Persone`
