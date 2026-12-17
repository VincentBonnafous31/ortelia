# Tâches : aperçu du modèle

Les commandes `cargo` se lancent dans WSL2 avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Identité des éléments et conversion (`ortelia-model`)

- [x] 1.1 `ModelElements` donné par l'analyse (classes, attributs, références, énumérés, littéraux vers leur objet) ; tests : modèle de l'annuaire, packages imbriqués, import, modèle intégré sans objet (D209).
- [x] 1.2 `ElementMap` : correspondance par identité puis par nom, et composition ; tests : renommage, attribut remonté dans la super-classe, noms échangés, modèle rechargé (D209).
- [x] 1.3 Module `convert` : objets, valeurs, changement de type, ordre et `lost` ; tests des scénarios « Valeurs d'un type changé » et « Liste devenue simple » (D210).
- [x] 1.4 Liens résolus et non résolus dans `convert` ; tests : identifiant d'une cible renommé, cible absente, référence qui change de contenance (D210).

## 2. Reconstruction du contexte (`ortelia-service`)

- [x] 2.1 `AppFile` gardé par `AppContext`, icônes partagées, `AppContext::rebuild` ; tests : attribut ajouté, `app.json` qui n'est plus valide (contexte inchangé), source en échec, source en lecture seule (D211).
- [x] 2.2 Drapeaux `edited` et `rewritten` d'une source, comptés par `is_source_modified` et remis à faux par l'enregistrement et la lecture ; tests : renommage, valeur absente, attribut ajouté, source déjà modifiée (D211).

## 3. Aperçu dans la présentation (`ortelia-presentation`)

- [x] 3.1 `Preview` dans `AppState`, `refresh_preview()` après chaque intention, attente quand la fenêtre principale est occupée ; tests des scénarios « Aperçu reconstruit à chaque modification » et « Reconstruction retardée » (D208, D212, D213).
- [x] 3.2 Vues reprises : état de session, sélection, pliage, objet montré ; tests des scénarios « État des vues gardé », pour une table, un arbre et un formulaire (D214).
- [x] 3.3 État de référence : avancée à la modification et à l'enregistrement des données, correspondance composée après Recharger ; tests des scénarios « Conversion depuis l'état de référence », « Modèle rechargé » et « Renommage puis retour » (D209, D212).
- [x] 3.4 Aperçu figé et valeurs absentes : raisons, `preview_stale()` et `preview_lost()`, boîte dans la fenêtre qui la demande, textes Fluent dans les deux langues et `Message::samples` ; tests des scénarios « Aperçu figé », « Raisons », « Nombre de valeurs absentes » et `ui-texts` (D213, D217).

## 4. Enregistrement, sortie et fermeture (`ortelia-presentation`)

- [x] 4.1 Boîtes d'enregistrement du modèle et des données, ordre des écritures, refus quand l'aperçu est figé, textes ; tests des scénarios des deux exigences, sur des copies rouvertes ensuite, et d'un modèle impossible à écrire (D215).
- [x] 4.2 Ouvrir et Recharger de l'application grisés tant que l'aperçu suit un modèle non enregistré ; test du scénario « Recharger grisé ».
- [x] 4.3 Sortie avec modèle abandonné et fermeture en deux temps ; tests des scénarios ajoutés à `design-mode` et `unsaved-changes`, et d'Annuler à la question des données (D216).

## 5. Interface et mesure

- [x] 5.1 Indicateurs de la barre d'état dans les deux fenêtres, boîtes, tuiles gardées à la reconstruction ; tests egui_kittest : affichage, clic qui ouvre la boîte, focus d'une table gardé (D214, D217).
- [x] 5.2 Capture de l'aperçu figé, regardée avant d'être versionnée (`ui-snapshots`).
- [x] 5.3 Ligne « reconstruction de l'aperçu » dans `table-bench` ; test sur `examples/annuaire`, et mesure de 100 000 personnes en release sous 500 ms, notée dans `CLAUDE.md`.

## 6. Documentation

- [x] 6.1 `CLAUDE.md` (état, mode design, table des documents), section 37 de `docs/architecture-couches.md` (D208 à D217), `docs/feuille-de-route-annuaire-design.md` (incrément 17, et conversion par identité à la place de l'aller-retour JSON) ; vérifier par une recherche qu'aucun texte ne dit plus qu'il faut rouvrir l'application pour voir le modèle.

## 7. Vérifications

- [x] 7.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 7.2 Test manuel par le porteur du projet, sous Windows et dans WSLg : attribut ajouté, renommage d'un nom cité par `app.json`, type changé puis remis, enregistrement du modèle puis des données, sortie sans enregistrer.
