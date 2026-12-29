# Onglet de l'objet sélectionné

## Why

Dans le réseau de stations météo, l'arbre montre les stations et les zones d'alerte, et chacune a sa table, dans une pile d'onglets. Quand on sélectionne une alerte dans l'arbre, la table des alertes la sélectionne aussi, mais reste cachée sous l'onglet des stations : il faut encore cliquer sur son onglet. C'est le dernier sujet de l'étape « Travail sur l'arbre » de la feuille de route.

## What Changes

- Une pile d'onglets peut déclarer `followSelection` : à la réception d'une sélection, elle montre l'onglet qui a l'objet.
- L'onglet courant reste s'il montre déjà l'objet, ou si la sélection vient de lui.
- La table ou l'arbre ainsi montré défile jusqu'à l'objet.
- Dans la fenêtre de design, une case « Montrer l'onglet de l'objet sélectionné » dans le formulaire de la pile.
- **BREAKING** : format 0.50 de `app.json`.

Fini quand : dans l'exemple `reseau-meteo`, cliquer sur une zone d'alerte dans l'arbre montre l'onglet Alertes, sa ligne sélectionnée et visible, et cliquer sur une station ramène l'onglet Stations.

Hors périmètre : les onglets d'un formulaire ; l'ouverture d'une vue qui n'est pas dans la fenêtre ; un bouton pour suspendre ce suivi en cours d'utilisation.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : clé `followSelection` d'une pile d'onglets, version du format.
- `tab-stacks` : onglet montré par une sélection reçue.
- `table-view`, `tree-view` : défilement quand la pile montre la vue.
- `configuration-editor` : case du formulaire d'une pile.
- `layout-editor` : option gardée quand deux piles se fondent.

## Impact

`ortelia-model` (modèle d'`app.json`), `ortelia-config` (format, vérification), `ortelia-presentation` (livraison des événements, pile d'onglets), application de design, schéma, exemple `reseau-meteo` et guide. L'interface ne change pas.
