# Listes de valeurs simples

## Why

Un fichier qui contient `"tags": ["cote", "vent"]` ne s'ouvre pas dans Ortelia : le modèle refuse un attribut à plusieurs valeurs, l'import écarte la clé, et la lecture rejette la clé inconnue. Ces listes sont courantes en JSON : les messages de cargo, exemple de la prochaine application de la feuille de route, en ont (`"kind": ["lib"]`). C'est le point « Attributs multivalués » du thème « Modèle », et le premier de trois changements : lire, montrer et enregistrer ces listes ; les modifier ; cocher plusieurs littéraux d'un énuméré.

## What Changes

- **Modèle** : un attribut peut avoir plusieurs valeurs, comme dans Ecore, par sa borne supérieure : `{ "name": "tags", "type": "String", "upperBound": -1 }`. Ses bornes sont libres, comme celles d'une référence.
- **Valeurs distinctes** : une nouvelle clé `unique`, fausse par défaut, signale une valeur en double. Ecore la met à vrai ; ici, `[1.2, 1.2]` est une liste de mesures ordinaire.
- **Lecture et écriture** : un tableau JSON de valeurs du type de l'attribut. Une liste vide vaut une absence de valeur, et n'est pas écrite.
- **Validation** : nombre de valeurs, facettes de chaque valeur, doublons si `unique`. Ce sont des problèmes, jamais un refus de lecture.
- **Import** d'un fichier JSON ou d'un JSON Schema : une liste de valeurs simples devient un attribut, et le fichier devient une source.
- **Conditions** : `IsSet`, `CONTAINS` (la liste a cette valeur) et `In` (elle a l'une de ces valeurs). Les autres comparaisons sont refusées.
- **Affichage** : valeurs séparées par des virgules dans une cellule, un libellé ou un champ. Une table se trie sur ces colonnes, et les filtre valeur par valeur. Les exports les écrivent.
- **Mode design** : la borne supérieure `*` est acceptée pour un attribut, et la case « Valeurs distinctes » paraît alors. L'aperçu garde les valeurs quand un attribut devient une liste.
- **BREAKING** : les fichiers de modèle passent au format 0.14, sans migration. `app.json` ne change pas.

**Fini quand** : un fichier de stations avec des listes de textes, de nombres et de codes s'importe dans un dossier vide, devient une source, se montre dans une table que l'on trie et filtre par une valeur, et se réécrit avec les mêmes listes.

**Hors périmètre** :
- modifier ces listes dans un formulaire, où leur champ n'est pas modifiable, et la clé `ordered` d'un attribut, qui ne sert qu'à cela : changement suivant ;
- les cases d'un énuméré à plusieurs valeurs : changement d'après ;
- les listes de listes (coordonnées GeoJSON), et `null` dans une liste ;
- la courbe d'un attribut à plusieurs valeurs ;
- les identifiants entiers, les objets à clés libres et les descriptions, ajoutés à la feuille de route.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `metamodel` : attribut à plusieurs valeurs, bornes, clé `unique`, version du format.
- `default-values` : pas de valeur par défaut pour une liste.
- `object-store`, `change-tracking` : liste de valeurs d'un attribut, et son changement dans le journal.
- `data-loading`, `data-saving` : tableau de valeurs lu et écrit.
- `validation` : nombre de valeurs, facettes, doublons.
- `conditions`, `typed-comparisons` : conditions permises sur une liste, et leur saisie en mode design.
- `json-model-deduction`, `json-schema-model`, `model-from-file` : listes reprises par l'import.
- `model-analysis` : exemples d'erreurs de compilation, qui citaient un attribut à plusieurs valeurs.
- `model-preview` : valeurs gardées quand un attribut devient une liste, ou l'inverse.
- `model-editor` : champ de `unique`.
- `ui-snapshots` : fichier montré par la capture de la boîte d'import.
- `value-formats` : texte d'une liste de valeurs.
- `table-view`, `table-export` : colonne, tri, filtre et export.
- `form-view`, `app-config`, `presentation-editor` : champ non modifiable, endroits où une liste est permise ou refusée, et champ sans widget dans un formulaire prérempli.

## Impact

- `ortelia-model` : compilation, `Value`, Store, Document, validation, conditions, analyse, conversion ; métamodèle intégré.
- `ortelia-config` : vérification des attributs cités.
- `ortelia-service` : lecteur et écriture JSON, import, application de design.
- `ortelia-presentation` : textes, tables, filtres, exports, conditions en mode design.
- `ortelia-ui-egui` : rien de prévu, une liste s'y montre comme un texte.
- Fichiers de modèle du dépôt (format 0.14), schémas, guide, architecture, feuille de route, historique.
- Aucune bibliothèque nouvelle.
