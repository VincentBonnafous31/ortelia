# Une table montre les colonnes de toutes ses classes

## Why

La table des mesures d'un capteur ne montre que l'instant : la valeur et la qualité sont des attributs de `Releve`, la cause un attribut de `Lacune`, et une table ne lit que la classe de sa liste, `Mesure`. Un contenu en table d'un formulaire réunit déjà les colonnes de toutes les classes de sa liste ; la même présentation donne donc deux tables différentes.

## What Changes

- Une vue table a les colonnes de chaque classe concrète que sa liste accepte : celles de la section table de sa présentation, à défaut ses attributs.
- Deux classes partagent la colonne d'une propriété de même nom. Une ligne dont la classe n'a pas la propriété a une cellule vide, triée à la fin.
- **BREAKING** : une table dont les sous-classes ont leurs propres attributs, ou leur propre section table, a des colonnes de plus. Pour les choisir, on déclare la section table de la classe mère, dont les sous-classes héritent, ou celle de chacune. Le format d'`app.json` ne change pas.

Fini quand : dans l'exemple `reseau-meteo`, la vue Mesures montre l'instant, la valeur, la qualité, la fin et la cause.

Hors périmètre : une colonne lue sur le parent ou un autre objet ; choisir les colonnes sans le mode design ; saisir dans une vue table.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `table-view` : colonnes de chaque classe de la liste, colonne partagée, tri, en-tête et tri initial.

## Impact

`ortelia-presentation` (colonnes, tri et filtre d'une table, icônes des cellules, clé de tri partagée avec le contenu en table), guide, architecture et feuille de route.
