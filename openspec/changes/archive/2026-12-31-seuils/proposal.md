# Seuils

## Why

La courbe montre une forme, mais rien ne dit si une valeur est normale : ni le niveau du gel, ni la plage de mesure du capteur, ni quelles mesures sont douteuses. C'est le troisième changement de l'étape « Courbe » de la feuille de route.

## What Changes

- **`thresholds`** : les seuils d'une courbe, des lignes de niveau tiretées avec leur libellé et leur valeur. Deux sortes :
  - `FixedThreshold`, une valeur écrite dans `app.json` avec son unité, comme 0 °C pour le gel. Il n'est tracé que sur les courbes de la même grandeur ;
  - `AttributeThreshold`, un attribut d'un objet qui contient les mesures, comme la plage de mesure du capteur. Chaque capteur a le sien.
- **Axe des valeurs** : il s'étend jusqu'à un seuil si la courbe garde au moins la moitié de la hauteur. Un seuil plus lointain n'est pas tracé.
- **`style` d'une série** : la couleur d'un point selon sa mesure, par les mêmes règles et les mêmes styles nommés qu'une colonne de table. Un point coloré est toujours dessiné, même quand la courbe est trop dense pour montrer ses points.
- **Mode design** : la fiche d'une courbe a une table des seuils, celle d'une série ses règles de couleur.
- L'exemple « Réseau de stations météo » montre le gel, la plage de mesure des thermomètres et les mesures douteuses ou fausses.
- **BREAKING** : `app.json` passe au format 0.72.

**Fini quand** : dans « Réseau de stations météo », la courbe d'un thermomètre montre le gel et ses mesures douteuses ; abaisser le maximum du capteur dans sa fiche fait apparaître sa ligne ; la courbe d'un anémomètre ne montre pas le gel.

**Hors périmètre** : zones colorées entre deux seuils ; seuils qui varient dans le temps ; légende des couleurs, qui viendra avec plusieurs courbes (d'ici là, un clic sur le point montre sa mesure dans la fiche) ; alerte à la saisie d'une valeur hors des seuils, qui est le rôle des contraintes du modèle.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `chart-view` : seuils tracés, axe étendu, texte d'un seuil, couleur des points.
- `app-config` : clés `thresholds` du widget `Chart` et `style` d'une série, version du format.
- `styles` : un style cité par une courbe.
- `configuration-editor` : fiche des seuils et des règles de couleur.
- `view-configuration` : seuils perdus quand les données d'une courbe changent.

## Impact

- `ortelia-config` : `ChartWidget`, vérification, styles transmis à la vérification de la fenêtre, format 0.72 ; schémas.
- `ortelia-model` : `app.model.json`.
- `ortelia-service` : application de design (fiches, boîtes de choix, libellés).
- `ortelia-presentation` : `chart` (seuils, axe, points colorés), configuration d'une vue.
- `ortelia-ui-egui` : lignes, textes et points colorés.
- `examples/reseau-meteo`, guide, architecture, feuille de route, historique. Aucune bibliothèque nouvelle.
