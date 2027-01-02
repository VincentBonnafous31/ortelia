# Tâches

## 1. Modèle et Store (`ortelia-model`)

- [x] 1.1 Mesurer par `s1`, sur le fichier de 10 Mo, la mémoire, le chargement, l'accès et la navigation avant tout changement ; écrire les résultats dans `design.md`.
- [x] 1.2 `Value::List`, `OwnedValue::List`, `Values` et la table de listes du Store : lecture, remplacement, liste vide, types refusés, fusion d'un fragment ; un test par scénario d'`object-store`. Les `match` exhaustifs des autres crates compilent, sans encore montrer de liste.
- [x] 1.3 Compilation : bornes d'un attribut, `unique`, refus d'un identifiant, d'une valeur par défaut et d'un `unitFrom` à plusieurs valeurs ; `MultiValuedAttribute` retiré ; textes français et anglais ; un test par scénario de `metamodel` et `default-values`.
- [x] 1.4 Métamodèle intégré (`unique`, contrainte `valeursDistinctesSansListe`) et format 0.14, dans le code et tous les fichiers du dépôt ; schémas régénérés ; vérifié par le test de conformité, celui des exemples sans problème et `cargo xtask gen-schemas` sans différence.
- [x] 1.5 Document : une liste remplacée en un seul changement, liste égale ignorée ; tests de `change-tracking`.
- [x] 1.6 Validation : nombre de valeurs, facettes de chacune, doublons ; un test par scénario, et la durée de la validation mesurée comme avant.
- [x] 1.7 Conditions : `IsSet`, `CONTAINS` et `In` sur une liste, le reste refusé ; tests de `conditions`, avec une copie de travail.
- [x] 1.8 Analyse du modèle édité (`unique`, bornes) et conversion d'un modèle à l'autre ; tests de `model-analysis` et de `model-preview`.

## 2. Fichiers (`ortelia-service`)

- [x] 2.1 Lecture et écriture JSON des listes, erreurs situées par leur rang ; tests de `data-loading` et `data-saving`, dont l'aller-retour de chaque type.
- [x] 2.2 Refaire la mesure de 1.1 : au plus 5 % d'écart sur l'accès et la navigation, même mémoire. Au-delà, s'arrêter et en parler.
- [x] 2.3 Import d'un fichier JSON : listes reprises, listes de listes et `null` écartés ; tests de `json-model-deduction`.
- [x] 2.4 Import d'un JSON Schema : listes, bornes, `uniqueItems`, règles des éléments ; tests de `json-schema-model`, dont `schemas/app.schema.json` sans contenu écarté.

## 3. Configuration (`ortelia-config`)

- [x] 3.1 Une fonction commune cherche l'attribut à une valeur d'un chemin et refuse une liste, utilisée partout où une seule valeur est lue ; un test par endroit (série, lacune, seuil, sélecteur, créateur, boîte de choix).
- [x] 3.2 Colonnes, champs (`TextField` seul), libellés, gabarits et valeurs décrites acceptent une liste ; tests d'`app-config`.

## 4. Présentation (`ortelia-presentation`)

- [x] 4.1 Texte d'une liste : séparateurs, unité, cent valeurs ; cellules, libellés et champ non modifiable, gardé à l'application du formulaire ; tests de `value-formats` et `form-view`.
- [x] 4.2 Colonnes déduites, tri et filtre de texte ; tests de `table-view`.
- [x] 4.3 Filtre d'une colonne, valeur par valeur et par bornes, état de session compris ; tests, puis le programme de mesure de la table sur 100 000 lignes, sans dépasser ses limites.
- [x] 4.4 Exports CSV, JSON et XML ; tests de `table-export`.
- [x] 4.5 Conditions en mode design : opérateurs proposés et remis ; tests de `typed-comparisons`.

## 5. Mode design

- [x] 5.1 Application de design et éditeur d'essai : case « Valeurs distinctes » et ses textes ; tests de `model-editor`.
- [x] 5.2 Boîte de création d'un modèle : exemples de contenu écarté changés, capture `design_import_model` regardée puis mise à jour ; test de bout en bout de `model-from-file` : listes importées, montrées, filtrées, puis réécrites.

## 6. Documentation

- [x] 6.1 Guide (listes de valeurs, import), architecture (attributs, Store, conditions, limites), feuille de route et historique ; vérifié par relecture contre le code.

## 7. Vérification d'ensemble

- [x] 7.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` au vert.
- [x] 7.2 Essai à la main par le porteur du projet, sous Windows : importer dans un dossier vide un fichier de stations avec des listes de textes, de nombres et de codes ; montrer une table, la trier et la filtrer par une valeur ; ajouter une condition `contient` ; enregistrer et relire le fichier ; rendre un attribut multiple, puis simple.
