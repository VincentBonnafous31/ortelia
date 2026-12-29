# Une table et la sélection qu'elle reçoit

## Why

Dans le réseau de stations météo, on veut voir les mesures du capteur choisi dans l'arbre. Une table ne sait montrer qu'une liste partant de la racine : il faudrait une vue par capteur. C'est le début de l'étape « Table » de la feuille de route, qui rassemble la vue Mesures, la vue Interventions et les sujets de la table.

Une table qui reçoit une sélection ne défile pas non plus jusqu'à l'objet, même quand on montre son onglet : la ligne est sélectionnée, mais hors de vue.

## What Changes

- Une table peut déclarer `from`, une classe : ses données partent alors de l'objet de cette classe que la table reçoit. Elle est vide quand l'objet sélectionné n'en donne pas.
- Une table peut déclarer `followSelection`, comme un arbre : un bouton « Suivre la sélection » dans son bandeau, et la table défile jusqu'à l'objet reçu.
- Correction : une table ou un arbre caché dans un onglet défile jusqu'à sa ligne courante quand on le montre, si elle a changé entre-temps.
- Correction : dans une vue basse, une table ou un arbre défilait dans une zone plus haute que la vue, et ses dernières lignes restaient cachées.
- Une séparation s'arrête avant de cacher les deux dernières lignes visibles d'une table ou d'un arbre.
- Dans la configuration d'une vue, les listes de l'objet sélectionné se choisissent avec les autres données, et la case « Suivre la sélection » apparaît pour une table.
- **BREAKING** : format 0.51 de `app.json`.

Fini quand : dans l'exemple `reseau-meteo`, cliquer sur un capteur dans l'arbre montre l'onglet Mesures avec ses mesures, et cliquer sur une station montre l'onglet Stations.

Hors périmètre : les colonnes venant des sous-classes (la vue Mesures ne montre que l'instant pour le moment) ; les autres options d'une table ; une table qui rassemble les listes de plusieurs objets.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : clés `from` et `followSelection` d'une table, version du format.
- `table-view` : liste de l'objet reçu, suivi de la sélection, lignes dans la hauteur de la vue.
- `tree-view` : lignes dans la hauteur de la vue.
- `window-layout` : hauteur minimale d'une vue à lignes.
- `tab-stacks` : défilement d'une vue montrée, onglet d'une table qui part de l'objet.
- `session-state` : suivi d'une table.
- `actions` : création dans la liste de l'objet reçu.
- `view-configuration` : données de l'objet sélectionné, case du suivi.
- `configuration-editor`, `object-chooser` : choix d'un chemin depuis la classe de départ.

## Impact

`ortelia-model` (modèle d'`app.json`), `ortelia-config` (format, vérification, données proposées), `ortelia-presentation` (table, onglets, actions, configuration d'une vue), `ortelia-ui-egui` (bouton, défilement, séparations), application de design, schéma, exemple `reseau-meteo`, guide et feuille de route.
