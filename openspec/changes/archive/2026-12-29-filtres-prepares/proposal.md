# Filtres préparés

## Why

Les mêmes questions reviennent : les stations en service, les alertes en cours. Un utilisateur les refait à la main, colonne par colonne, et certaines ne tiennent pas dans le filtre d'une colonne (« orange ou rouge, et sans date de fin »). Celui qui conçoit l'application les connaît. Thème « Table » de la feuille de route, sujet « Filtres », seconde partie.

## What Changes

- La section table d'une classe peut déclarer des filtres préparés, `preparedFilters` : chacun a un nom, un libellé et une condition, celle des icônes et des contraintes.
- Une vue table qui en a montre leur liste dans son bandeau, après « Toutes les lignes ». L'utilisateur en choisit un seul à la fois.
- L'un d'eux peut être actif à l'ouverture (`active`).
- Le filtre choisi s'ajoute au filtre de texte et à ceux des colonnes. « Effacer tous les filtres » et une création l'enlèvent, comme les autres.
- L'état de session garde le choix, selon l'option `keepSettings`.
- En mode design, l'onglet **Table** range les colonnes, les filtres préparés et le tri dans trois onglets, sous les cases : la section ne prend pas plus de hauteur qu'avant.
- **BREAKING** : le format d'`app.json` devient 0.56, sans migration ; changer `formatVersion` suffit.

Fini quand : dans l'exemple `reseau-meteo`, la table des alertes s'ouvre sur les alertes en cours, l'utilisateur passe à « Orange ou rouge » d'un choix, et ces filtres se déclarent en mode design, sans écrire de JSON.

Hors périmètre : les tables d'un formulaire, qui montrent une copie de travail ; plusieurs filtres préparés à la fois (un `And` les réunit) ; des dates relatives (« les sept derniers jours ») ; un filtre enregistré par l'utilisateur lui-même ; le nombre de lignes de chaque filtre dans la liste.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : liste `preparedFilters` de la section table, ses vérifications, version du format.
- `config-schemas` : la même liste dans le schéma et dans le modèle de la configuration.
- `table-view` : choix d'un filtre préparé, bandeau, compteur, mesure.
- `session-state` : filtre préparé enregistré et restauré.
- `configuration-preview` : choix gardé quand la configuration change.
- `actions` : filtre préparé enlevé par une création.
- `form-contents` : liste sans effet dans un contenu en table.
- `presentation-editor` : onglets de la section table, filtres préparés.

## Impact

`ortelia-model` (modèle `ortelia:app`), `ortelia-config` (section table, vérification, schéma), `ortelia-service` (application de design), `ortelia-presentation` (vue table, état de session, textes), `ortelia-ui-egui` (bandeau), exemples, données de test, programme de mesure, guide.
