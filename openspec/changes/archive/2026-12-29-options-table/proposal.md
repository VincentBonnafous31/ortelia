# Options d'une table dans la section table

## Why

Une vue table a toujours un filtre et un compteur, même sur trois lignes ; une table de formulaire les a par une option de son widget, à répéter dans chaque formulaire. La même liste a donc deux réglages, à deux endroits. Les colonnes, elles, se déclarent une fois, dans la section table de la présentation : les options y ont leur place. Thème « Table » de la feuille de route, premier sujet.

## What Changes

- La section table d'une classe a quatre options, pour les vues comme pour les formulaires : filtre, nombre d'éléments, icône de l'objet, en-tête.
- **BREAKING** : `filter` et `objectIcon` quittent le widget `ContentTable`. Une vue table n'a plus de filtre ni de compteur sans ces options. Le format d'`app.json` devient 0.53, sans migration.
- Une section table sans colonne est permise : ses colonnes sont celles d'une classe sans section.
- Dans une liste de plusieurs classes, une seule section donne les options : celle de la classe de la liste, sinon la première trouvée. Une table à une ligne par objet désigné les lit aussi.
- En mode design, la section table se règle par quatre cases ; cocher « Table » écrit le filtre et le nombre d'éléments.
- Deux écarts disparaissent : une table de formulaire a tout le tri initial d'une vue table, et ne montre plus l'unité d'une colonne dont les classes n'ont pas la même.

Fini quand : dans l'exemple `reseau-meteo`, une seule case retire le filtre des stations, et les interventions ont les mêmes options dans un formulaire et dans une vue.

Hors périmètre : trier, redimensionner, déplacer une colonne ou garder ces réglages au choix (sujet « Colonnes au choix de l'utilisateur ») ; aspect des lignes (sujet « Styles ») ; tri à plusieurs colonnes à la souris dans un formulaire.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : options de la section table, colonnes facultatives, options retirées du widget, version du format.
- `config-schemas` : les mêmes clés dans le schéma et dans le modèle de la configuration.
- `table-view` : options d'une vue table, icône de l'objet, en-tête masqué, bandeau absent.
- `form-contents` : options d'un contenu en table, tri initial, unité d'une colonne partagée.
- `session-state` : filtre, tri et ordre enregistrés que la table n'offre plus.
- `presentation-editor` : cases des options, section préremplie.

## Impact

`ortelia-model` (modèle `ortelia:app`), `ortelia-config` (section table, vérification, schéma), `ortelia-service` (application de design), `ortelia-presentation` (vue table, contenu en table, préremplissage), `ortelia-ui-egui` (bandeau, en-tête, icônes), exemples, données de test, guide.
