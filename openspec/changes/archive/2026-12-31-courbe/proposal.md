# Courbe

## Why

Les mesures d'un capteur se lisent aujourd'hui dans une table : on y voit chaque valeur, mais ni la forme d'une journée, ni un pic, ni un trou. C'est l'étape « Courbe » de l'application 4 de la feuille de route, en quatre changements ; celui-ci apporte la vue elle-même.

## What Changes

- **Un nouveau widget de vue, `Chart`** : une courbe des objets d'une liste dans le temps. Il déclare, comme une table, `data`, `from` et `receive`.
- **`series`** : la classe des objets montrés, l'attribut de l'axe du temps (`x`) et celui de la valeur (`y`). Une seule série dans ce changement.
- **`gaps`** : la classe des objets qui déclarent une lacune, avec son début et, s'il est connu, sa fin. La courbe s'interrompt, et une bande marque la durée.
- **Lecture** : axe du temps gradué en heures, jours, mois ou années ; unité et décimales de la langue ; valeur de la mesure la plus proche du pointeur.
- **Zoom sur le temps seul** : la molette agrandit, le glissement déplace, le double-clic montre tout. L'axe des valeurs s'ajuste à ce qui est visible.
- **Unités** : les valeurs suivent l'unité choisie dans le menu, y compris quand elle est lue dans le capteur.
- **Mode design** : le genre « courbe » dans la configuration d'une vue, qui propose les listes où une courbe a un sens et remplit la série et la lacune ; la fiche du widget, dont chaque attribut se choisit et suit un renommage.
- L'exemple « Réseau de stations météo » a un onglet « Courbe », et un capteur a plusieurs jours de mesures.
- **BREAKING** : `app.json` passe au format 0.70.

**Fini quand** : dans « Réseau de stations météo », cliquer un capteur dans l'arbre montre ses mesures en courbe, lacunes comprises, et la molette agrandit une journée.

**Hors périmètre** : choisir un point, montrer la sélection reçue (changement suivant) ; seuils et couleur d'un point selon sa qualité ; plusieurs courbes et légende ; deux axes de valeurs, écartés : deux grandeurs se montrent dans deux vues ; signaler une mesure manquante sans lacune déclarée ; zoom au clavier ; axe horizontal autre que le temps.

## Capabilities

### New Capabilities

- `chart-view` : la vue courbe, ses points, ses lacunes, ses axes, son zoom et la valeur sous le pointeur.

### Modified Capabilities

- `app-config`, `config-schemas` : widget `Chart`, version du format.
- `configuration-editor` : fiche d'une courbe, choix et suivi de ses attributs.
- `view-configuration` : genre courbe, données proposées, série remplie.

## Impact

- `ortelia-config` : `ChartWidget`, vérification, erreurs, données proposées, format 0.70 ; schémas ; `app.model.json`.
- `ortelia-service` : application de design.
- `ortelia-presentation` : module `chart` ; le chemin d'une liste, avec l'objet reçu dont il part, sort de `table` dans un module partagé ; configuration d'une vue, aperçu, textes.
- `ortelia-ui-egui` : module `chart`.
- **Bibliothèque nouvelle : `egui_plot` 0.38.0**, pour les axes, la grille et le tracé. Elle ajoute 171 Kio à l'exécutable Windows, et ses dépendances sont déjà dans le projet.
- `examples/reseau-meteo`, guide, architecture, développement, conventions egui, feuille de route, historique.
