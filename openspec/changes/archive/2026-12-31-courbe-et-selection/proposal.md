# Courbe et sélection

## Why

La courbe montre un pic ou un trou, mais on ne peut pas aller de ce point à sa mesure : il faut la rechercher dans la table à son instant, et rien ne montre sur la courbe la ligne choisie dans la table. C'est le deuxième changement de l'étape « Courbe » de la feuille de route.

## What Changes

- **Clic sur la courbe** : il sélectionne ce que le pointeur montre, la mesure la plus proche ou la lacune dont la bande est sous lui. Ctrl+clic ajoute ou retire, Maj+clic prend tout ce qui est entre deux instants, comme dans une table.
- **`send`** : le canal où la courbe envoie sa sélection.
- **Sélection reçue** : une courbe sélectionne les objets reçus qui sont dans sa liste, et les marque : un anneau autour d'un point (un point plein quand il y en a beaucoup), une bande plus forte pour une lacune, un trait à l'instant d'une mesure sans valeur.
- **`followSelection`** : le bouton « Suivre la sélection » d'une table et d'un arbre. Actif, il déplace la période juste assez pour montrer la mesure reçue, sans changer sa durée. Son état est gardé d'une session à l'autre.
- **Sélection vidée** : une table ou une courbe des mesures d'un capteur les garde quand une autre vue des mêmes mesures n'en a plus de sélectionnée. Aujourd'hui elle se vide, ce qu'un Ctrl+clic sur le seul point choisi rendrait gênant.
- **Période de départ** : elle va jusqu'aux mesures sans valeur et aux lacunes sans fin, pour que leur trait soit toujours visible.
- **Mode design** : la configuration d'une vue partage la sélection d'une courbe dans les deux sens et propose la case du bouton ; la fiche a les deux nouvelles clés.
- L'exemple « Réseau de stations météo » réunit la table des mesures et la courbe dans l'onglet « Mesures ».
- **BREAKING** : `app.json` passe au format 0.71.

**Fini quand** : dans « Réseau de stations météo », cliquer un pic de la courbe ouvre sa mesure dans la fiche et la sélectionne dans la table ; cliquer une ligne de la table marque son point, même hors de la période zoomée.

**Hors périmètre** : menu contextuel et actions sur une courbe ; sélection au clavier ; sélection d'une zone à la souris ; seuils, couleur d'un point selon sa qualité, plusieurs courbes (changements suivants).

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `chart-view` : sélection, envoi, réception, marques, suivi, période de départ.
- `table-view` : liste de l'objet reçu, gardée quand la sélection se vide.
- `app-config` : clés `send` et `followSelection` du widget `Chart`, version du format.
- `view-configuration` : sélection partagée d'une courbe, case du suivi.
- `session-state` : état du bouton d'une courbe.

## Impact

- `ortelia-config` : `ChartWidget`, vérification, format 0.71 ; schémas ; `app.model.json`.
- `ortelia-service` : fiche d'une courbe dans l'application de design.
- `ortelia-presentation` : `chart` reprend le module `selection` d'une table et d'un arbre ; intentions, fenêtre, état de session, configuration d'une vue.
- `ortelia-ui-egui` : clics, marques et bouton de la courbe.
- `examples/reseau-meteo`, guide, architecture, feuille de route, historique. Aucune bibliothèque nouvelle.
