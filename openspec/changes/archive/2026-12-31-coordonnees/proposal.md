# Coordonnées géographiques

## Why

Une latitude et une longitude sont des angles, mais on ne les lit pas comme une direction de vent : on les écrit en degrés décimaux, en radians, ou en degrés, minutes et secondes avec leur hémisphère. Et l'une ne change jamais d'écriture sans l'autre. C'est le dernier des quatre changements du thème « Unités » de la feuille de route.

## What Changes

- **Modèle** : un type de donnée peut déclarer `"coordinate": "latitude"` ou `"longitude"`. Son type de base est `Float`, et l'unité de ses attributs `deg` ou `rad`.
- **Une grandeur à part**, `coordinate`, aux trois unités `deg`, `rad` et `dms` : changer l'écriture des coordonnées ne change pas celle des autres angles, et inversement. Le menu des unités la montre sous « Coordonnées ».
- **Degrés, minutes, secondes** : `48°26'39,12" N`, `4°24'43,92" W`. La saisie accepte cette écriture, des nombres séparés par des espaces, ou des degrés décimaux.
- **Changées ensemble** : dans un formulaire, la liste d'unités d'une coordonnée change toutes les coordonnées de la vue, tables comprises.
- **Précision** : en DMS, le nombre de décimales déclaré donne la précision équivalente en secondes ; sans lui, deux décimales de seconde au plus.
- **Écriture par défaut** d'une application : `"units": { "coordinates": "dms" }`.
- **Export CSV** : des degrés décimaux, jamais du DMS.
- Mode design : la coordonnée d'un type se choisit dans sa fiche, l'écriture par défaut dans celle des unités.
- **BREAKING** : `app.json` passe au format 0.69, les modèles au format 0.13. Une application ne peut pas déclarer une grandeur nommée `coordinate`.

**Fini quand** : dans « Réseau de stations météo », choisir `DMS` dans la liste de la latitude d'une station change aussi sa longitude, et l'azimut d'un capteur reste en degrés décimaux.

**Hors périmètre** : les degrés et minutes décimales (`48°26,652'`) à l'affichage ; les systèmes de référence et les projections ; un widget unique pour les deux coordonnées ; déduire la coordonnée d'un schéma JSON.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `metamodel`, `model-editor` : coordonnée d'un type de donnée, version du format.
- `units` : grandeur des coordonnées, écriture, saisie, précision, bornes d'un filtre.
- `app-config`, `config-schemas`, `configuration-editor` : écriture par défaut, version du format.
- `form-view`, `session-state` : coordonnées d'une vue changées ensemble, choix gardé.
- `table-export` : coordonnées en CSV.
- `validation` : borne citée en DMS.

## Impact

- `ortelia-model` : `coordinate`, vérification, erreurs, format 0.13 ; métamodèle.
- `ortelia-config` : grandeur `coordinate`, `units.coordinates`, format 0.69 ; schémas ; `app.model.json`.
- `ortelia-service` : fragment d'un modèle importé, application de design.
- `ortelia-presentation` : module `format::dms`, `units`, formulaires, état de session, textes.
- `examples/reseau-meteo`, guide, architecture, feuille de route, historique.
- Aucune bibliothèque nouvelle.
