# Export d'une table

## Why

Les données d'une application ne sortent d'Ortelia que par « Enregistrer sous », qui réécrit une source entière. Pour les reprendre dans un tableur ou dans un autre programme, il faut pouvoir exporter ce qu'une table montre : c'est le dernier sujet du thème « Table » de la feuille de route.

## What Changes

- Trois genres d'action, `ExportCsv`, `ExportJson` et `ExportXml`, exportent **ce que montre la table** qui les propose : ses colonnes montrées, dans leur ordre, et ses lignes filtrées et triées. Elles demandent le fichier à écrire.
- Le **CSV** est fait pour un tableur : en-têtes et libellés affichés. `separator` choisit le séparateur (point-virgule, virgule ou tabulation), et `decimalSeparator` celui des décimales (virgule ou point) ; par défaut, ceux de la langue courante.
- Le **JSON** et le **XML** sont faits pour un programme : noms du modèle et valeurs brutes.
- Un export ne remplace jamais un fichier de l'application (`app.json`, modèle, source).
- Les **réglages d'une vue table** proposent les trois exports avec les autres actions.
- L'exemple `examples/reseau-meteo` gagne un menu « Exporter » dans ses tables.
- **Changement cassant** : le format de `app.json` passe à 0.65, sans migration.

## Fini quand

Dans le réseau de stations météo, on filtre les interventions sur une station, on les exporte en CSV, et le fichier s'ouvre dans un tableur en français avec ses accents, ses nombres et ses dates ; la même table s'exporte en JSON et en XML.

## Hors périmètre

- Exporter un arbre, la table d'un formulaire, ou seulement les lignes sélectionnées.
- Demander les options du CSV au moment de l'export : elles se déclarent dans l'action. Deux actions `ExportCsv` peuvent avoir des options différentes.
- Le format d'un tableur (`.xlsx`), et l'export d'un modèle en JSON Schema.
- Relire un fichier exporté.

## Capabilities

### New Capabilities

- `table-export` : ce qu'un export contient, dans chaque format, et son écriture.

### Modified Capabilities

- `app-config` : genres d'action, options du CSV, version du format.
- `config-schemas` : ces genres dans le schéma et dans `ortelia:app`.
- `view-configuration` : exports proposés par une table.
- `file-chooser` : demande du fichier d'un export.

## Impact

- `ortelia-config` : `app/actions.rs`, `check/actions.rs`, `check/checked.rs`, `check/window.rs`, `view_data.rs`, format 0.65 ; `schemas/app.schema.json`, `app.model.json`.
- `ortelia-service` : nouveau module `export` (écriture des trois formats) ; application de design.
- `ortelia-presentation` : `table/export.rs`, `actions.rs`, `sources.rs`, `view_config/actions.rs`, textes.
- `ortelia-ui-egui` : rien, l'interface dessine déjà les actions et ouvre déjà la boîte de fichier.
- `examples/reseau-meteo`, guide, architecture, feuille de route, historique.
