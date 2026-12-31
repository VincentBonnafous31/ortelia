# Unités

## Why

Un attribut peut porter une unité (`degC`, `m`), mais ce n'est qu'un texte ajouté au libellé : une application ne sait pas montrer en kelvins une température enregistrée en degrés Celsius, ni en kilomètres une distance en mètres. C'est le thème « Unités » de la feuille de route, qui s'étale sur quatre changements ; celui-ci pose le socle.

## What Changes

- Un **catalogue de grandeurs** fourni par Ortelia : angle, distance, température, durée et surface, chacune avec ses unités, leur symbole et leur conversion. Une application peut l'étendre dans `app.json`.
- L'unité d'un attribut suffit à trouver sa grandeur. Un **type de donnée** peut aussi porter une unité, dont ses attributs héritent.
- L'entrée de menu `UnitMenus` montre un sous-menu par grandeur du modèle : l'utilisateur y choisit l'**unité d'affichage**, gardée dans l'état de session. `app.json` peut en déclarer une par défaut.
- Tables et formulaires **convertissent** à l'affichage et à la saisie, filtres compris ; le libellé montre le symbole de l'unité affichée. Les fichiers, les conditions et les contraintes gardent l'unité du modèle.
- Mode design : l'unité d'un attribut ou d'un type de donnée se **choisit dans un arbre** de grandeurs et d'unités ; un nœud « Unités » décrit celles de l'application.
- Un sélecteur en arbre peut donner l'**identifiant seul** de l'objet choisi (`Identifier`).
- **BREAKING** : `app.json` passe au format 0.66, les modèles au format 0.11.

**Fini quand** : dans « Réseau de stations météo », on choisit « km » dans Affichage → Unités → Distance ; les altitudes de la table et de la fiche changent, leur saisie aussi, et le fichier enregistré garde des mètres.

**Hors périmètre** : l'unité lue sur l'objet qui contient la valeur (celle d'un relevé, donnée par son capteur) ; l'unité et le nombre de décimales propres à un champ ou à une colonne ; les degrés, minutes et secondes. Ce sont les trois changements suivants.

## Capabilities

### New Capabilities

- `units` : catalogue, conversion, choix de l'unité d'affichage.

### Modified Capabilities

- `metamodel` : unité d'un type de donnée, version du format.
- `app-config` : section `units`, entrée `UnitMenus`, réponse `Identifier`, version du format.
- `config-schemas` : ces clés dans le schéma et dans `ortelia:app`.
- `value-formats` : nombre converti.
- `form-view`, `table-view` : unité affichée dans un libellé et un en-tête.
- `validation` : bornes citées dans l'unité affichée.
- `session-state` : unités choisies.
- `object-chooser` : réponse en identifiant.
- `model-editor`, `configuration-editor` : choix d'une unité, nœud « Unités ».

## Impact

- `ortelia-model` : `DataTypeDef`, métamodèle, format 0.11.
- `ortelia-config` : nouveau module `units`, catalogue `builtin/units.json`, format 0.66 ; schémas.
- `ortelia-service` : application de design, dont le catalogue est une source en lecture seule.
- `ortelia-presentation` : nouveau module `units`, `format.rs`, `labels.rs`, menus, état de session, sélecteurs.
- `ortelia-ui-egui` : rien de nouveau, une unité se dessine comme une langue dans un menu.
- `examples/reseau-meteo`, guide, architecture, feuille de route, historique.
- Aucune bibliothèque nouvelle.
