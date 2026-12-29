# Filtre par colonne

## Why

Le filtre d'une table cherche un texte dans toutes ses colonnes à la fois : il ne sait pas garder les seules stations synoptiques, ni celles au-dessus de 500 m, ni les capteurs sans mesure. Thème « Table » de la feuille de route, sujet « Filtres », première partie.

## What Changes

- Une vue table peut laisser filtrer chaque colonne, comme dans un tableur : un entonnoir dans l'en-tête, plein quand la colonne est filtrée, ouvre son filtre.
- Un texte, un énuméré, un booléen ou une référence se filtre par ses valeurs : une case par valeur présente, avec son nombre de lignes, et un champ pour les chercher.
- Un nombre, une date ou une date-heure se filtre par deux bornes, et une case pour les lignes sans valeur.
- Les filtres des colonnes et le filtre de texte s'ajoutent. Une colonne ne propose que les valeurs que laissent les autres filtres. Chaque changement agit aussitôt.
- La section table a une option de plus, `columnFilter`, fausse par défaut, avec sa case « Filtre par colonne » en mode design.
- L'état de session garde ces filtres, selon l'option `keepSettings`. `app.json` n'est pas modifié.
- Le libellé d'un en-tête trop long pour sa colonne est coupé par « … », au lieu de passer sous l'indicateur de tri.
- **BREAKING** : le format d'`app.json` devient 0.55, sans migration ; changer `formatVersion` suffit.

Fini quand : dans l'exemple `reseau-meteo`, un utilisateur ne garde que les stations d'une catégorie au-dessus d'une altitude, et retrouve ces filtres à l'ouverture suivante.

Hors périmètre : des filtres déclarés dans `app.json` à partir de conditions, seconde partie du sujet ; un filtre par colonne dans les tables de formulaire, dont les colonnes sont des champs de saisie ; un calendrier pour les bornes ; des dates relatives (« les sept derniers jours »).

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : option `columnFilter` de la section table, version du format.
- `config-schemas` : la même clé dans le schéma et dans le modèle de la configuration.
- `table-view` : filtre d'une colonne par ses valeurs ou par des bornes, fenêtre du filtre, compteur, mesures.
- `session-state` : filtres des colonnes enregistrés et restaurés.
- `configuration-preview` : filtres des colonnes gardés quand la configuration change.
- `actions` : filtres des colonnes effacés par une création.
- `form-contents` : option sans effet dans un contenu en table.
- `presentation-editor` : case de la nouvelle option.

## Impact

`ortelia-model` (modèle `ortelia:app`), `ortelia-config` (section table, vérification, schéma), `ortelia-service` (application de design), `ortelia-presentation` (vue table, formats, état de session, textes), `ortelia-ui-egui` (en-têtes, fenêtre du filtre, icônes), exemples, données de test, programme de mesure, guide.
