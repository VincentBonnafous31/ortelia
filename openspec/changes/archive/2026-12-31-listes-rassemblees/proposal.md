# Listes rassemblées

## Why

Une table montre une seule liste : celle de la racine, ou celle de l'objet sélectionné. L'application « Réseau de stations météo » demande une vue des interventions de **toutes** les stations, avec pour chacune sa station : c'est le sujet « Listes rassemblées » du thème « Table » de la feuille de route. Rien ne permet aujourd'hui de traverser une liste, ni de montrer dans une ligne une propriété de l'objet qui la contient.

## What Changes

- Le chemin de données d'une table peut **traverser des listes** : `/stations/interventions` montre les interventions de toutes les stations, dans l'ordre des stations.
- Une colonne et un critère de tri peuvent être **lus sur un conteneur** : `{ "of": "Station", "path": "nom" }`, ou `{ "of": "Station" }` pour son libellé. La colonne se trie, se filtre et se règle comme les autres.
- Depuis une telle table, **ajouter** vise la station des lignes sélectionnées ; l'action est grisée sans sélection, ou si elles sont de plusieurs stations.
- Dans la table d'un formulaire, les colonnes d'un conteneur ne sont pas montrées.
- Le **mode design** propose ces chemins et ces colonnes : boîte des données, boîte du chemin d'une colonne, réglages d'une vue.
- L'exemple `examples/reseau-meteo` gagne une vue **Interventions**.
- **Changement cassant** : le format de `app.json` passe à 0.64, sans migration.

Dans la feuille de route, « Regroupement des lignes » passe du thème « Table » au thème « Arbre à colonnes », qui repose sur le même composant.

## Fini quand

L'onglet « Interventions » du réseau de stations météo montre les interventions de toutes les stations, avec la station de chacune ; on les trie et les filtre par station, on ajoute une panne à la station de la ligne sélectionnée ; et une telle vue se refait entièrement en mode design.

## Hors périmètre

- Traverser une référence déclarée par une sous-classe : `/stations/equipements/mesures`, où `mesures` est une référence de `Capteur`.
- Regrouper les lignes sous des titres, et l'arbre à colonnes.
- Modifier dans la table une propriété du conteneur.
- Une cible de source, ou les données d'un arbre, à travers une liste.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : chemin de données à travers des listes, clé `of` d'une colonne et d'un critère de tri, version du format.
- `table-view` : listes rassemblées, colonne lue sur un conteneur, son en-tête.
- `actions` : objet visé par une création dans des listes rassemblées.
- `session-state` : colonnes d'un conteneur enregistrées.
- `form-contents` : colonnes d'un conteneur absentes d'un formulaire.
- `config-schemas` : clé `of` dans le schéma et dans `ortelia:app`.
- `configuration-editor` : conteneur et chemin d'une colonne, données d'une table.
- `view-configuration` : données proposées à travers des listes.

## Impact

- `ortelia-config` : `check/paths.rs`, `check/window.rs`, `check/presentations.rs`, `shown.rs`, `view_data.rs`, format 0.64 ; `schemas/app.schema.json`, `app.model.json`.
- `ortelia-presentation` : `table.rs` et ses sous-modules, `actions.rs`, `session.rs`, `form/content.rs`, `view_config.rs`.
- `ortelia-service` : application de design.
- `ortelia-ui-egui` : rien, l'interface dessine déjà ce que donne la présentation.
- `examples/reseau-meteo`, guide, architecture, feuille de route, historique.
