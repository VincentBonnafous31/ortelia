# Réglages d'unité d'un champ et d'une colonne

## Why

L'unité affichée se choisit aujourd'hui pour toute une grandeur : une altitude en kilomètres met aussi les portées en kilomètres. Et un nombre converti s'affiche avec tous ses chiffres : `0,770101 rad`, `293,25 K`. Une fiche ou une table a besoin de réglages à elle. C'est le troisième des quatre changements du thème « Unités » de la feuille de route.

## What Changes

- **Unité imposée** : un champ ou une colonne peut déclarer son unité, `"unit": "km"`. Le menu des unités ne la change plus.
- **Nombre de décimales** : `"decimals": 2` arrondit l'affichage et garde les zéros (`1,20`). Le champ montre la valeur au complet pendant qu'on le modifie.
- **Place de l'unité** d'un champ, `"unitPlace"` : `label`, dans le libellé (par défaut) ; `after`, après la valeur ; `list`, dans une liste après la valeur.
- **Liste** : elle propose les unités de la grandeur et ne change que ce champ. « Unité par défaut » revient à l'unité imposée, ou à celle du menu. Le choix est gardé d'une session à l'autre.
- **Survol** : une valeur arrondie ou convertie montre sa valeur au complet, puis sa valeur d'origine dans l'unité du modèle.
- **Messages** : une borne dépassée est citée avec son unité, puisque le champ peut en montrer une autre.
- **Export CSV** : l'unité imposée, avec toutes les décimales.
- Mode design : ces réglages se saisissent dans la fiche du widget et dans celle de la colonne.
- **BREAKING** : `app.json` passe au format 0.68.

**Fini quand** : dans « Réseau de stations météo », la fiche d'une station montre l'altitude suivie d'une liste d'unités, choisir `km` n'y change que ce champ, et la table des mesures montre une décimale.

**Hors périmètre** : une liste d'unités par ligne dans une table ; une unité imposée à un attribut qui lit la sienne sur un conteneur ; le séparateur des milliers ; les degrés, minutes et secondes, changement suivant.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `units` : unité imposée, décimales, bornes d'un filtre, valeur au survol.
- `app-config`, `config-schemas` : options de `NumberField` et d'une colonne, version du format.
- `form-view` : place de l'unité, liste, valeur au complet pendant la saisie.
- `table-view` : unité et décimales d'une colonne partagée.
- `table-export` : nombres d'une colonne réglée.
- `session-state` : unité choisie dans un champ.
- `validation` : unité d'une borne citée.
- `configuration-editor` : saisie des réglages.

## Impact

- `ortelia-config` : options, vérification, erreurs, format 0.68 ; schémas ; `app.model.json`.
- `ortelia-model` : unité dans le message d'une borne.
- `ortelia-service` : application de design.
- `ortelia-presentation` : `format`, `units`, tables, filtres, formulaires, état de session.
- `ortelia-ui-egui` : liste et texte après un champ, infobulles.
- `examples/reseau-meteo`, guide, architecture, feuille de route, historique.
- Aucune bibliothèque nouvelle.
