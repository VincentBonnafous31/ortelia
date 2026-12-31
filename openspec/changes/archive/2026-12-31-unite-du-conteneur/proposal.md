# Unité du conteneur

## Why

Dans « Réseau de stations météo », tous les relevés ont le même attribut `valeur`, mais une température, une vitesse de vent et une pluie n'ont pas la même unité : c'est le capteur qui la connaît. Le modèle ne sait pas le dire, et la table des mesures montre des nombres sans unité. C'est le deuxième des quatre changements du thème « Unités » de la feuille de route.

## What Changes

- **Modèle** : un attribut peut dire où lire son unité, `"unitFrom": { "of": "Capteur", "path": "unite" }` : l'attribut `unite` du plus proche conteneur de classe `Capteur`.
- **Table** : l'unité, qui change d'une ligne à l'autre, est écrite dans la cellule (`10,1 °C`, `9,9 m/s`), pas dans l'en-tête. Le tri groupe les lignes par grandeur, puis compare les valeurs converties. Les bornes d'un filtre sont proposées quand les lignes gardées par les autres filtres ont toutes la même grandeur.
- **Formulaire** : l'unité reste dans le libellé, `Valeur (°C)`, selon l'objet montré.
- **Menu des unités** : le choix vaut aussi pour ces valeurs.
- **Export CSV** : le nombre seul, qui se calcule.
- **Nouveau widget `UnitField`** : la liste des unités connues, groupées par grandeur, pour un attribut `String`.
- **Nouvelle grandeur d'Ortelia** : la vitesse (`m/s`, `km/h`, `kn`).
- Mode design : `unitFrom` se saisit dans la fiche d'un attribut, par des boîtes de choix.
- **BREAKING** : les modèles passent au format 0.12, `app.json` au format 0.67. Une application qui déclare une grandeur avec une unité nommée `m/s`, `km/h` ou `kn` doit la retirer.

**Fini quand** : dans « Réseau de stations météo », la table des mesures montre `10,1 °C` et `9,9 m/s` ; choisir `km/h` dans Affichage → Unités → Vitesse change les seules vitesses ; et l'unité d'un capteur se choisit dans une liste de sa fiche.

**Hors périmètre** : une unité portée par l'objet lui-même, à côté de sa valeur ; l'unité et le nombre de décimales propres à un champ ou à une colonne ; les degrés, minutes et secondes. Changer l'unité d'un capteur ne convertit pas ses mesures : c'est dire autrement ce que signifient les nombres déjà enregistrés.

## Capabilities

### New Capabilities

- `unit-field` : liste des unités dans un formulaire.

### Modified Capabilities

- `units` : grandeur « vitesse », unité lue sur un conteneur, menus, tri, bornes, formulaire, CSV.
- `metamodel` : `unitFrom`, version du format.
- `app-config`, `config-schemas` : widget `UnitField`, version du format.
- `session-state` : unité des bornes d'un filtre.
- `validation` : bornes citées dans l'unité de l'objet.
- `model-editor`, `configuration-editor` : saisie de `unitFrom`, widget proposé.

## Impact

- `ortelia-model` : `AttributeDef`, compilation, analyse, métamodèle, format 0.12.
- `ortelia-config` : catalogue, widget, format 0.67 ; schémas.
- `ortelia-service` : application de design.
- `ortelia-presentation` : `units`, `labels`, tables, filtres, formulaires.
- `ortelia-ui-egui` : titres de groupe dans une liste, libellé d'un champ calculé, invitation à filtrer.
- `examples/reseau-meteo`, guide, architecture, feuille de route, historique.
- Aucune bibliothèque nouvelle.
