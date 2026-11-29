# Tâches : enregistrement

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`. Consulter Context7 (ou les sources des crates) avant chaque usage nouveau de serde_json ou d'egui 0.37. Les tests qui écrivent travaillent sur une copie de l'annuaire dans un dossier temporaire, jamais dans `examples/`.

## 1. Écriture JSON (`ortelia-service`)

- [x] 1.1 Déplacer l'écriture par fichier temporaire renommé de `session` vers `ortelia-service` (module `fs`, `write_atomically`, décision 2), avec suppression du temporaire en cas d'échec et `sync_all` ; `session` l'utilise. Les tests de l'état de session restent au vert ; ajouter un test d'échec qui laisse le fichier d'origine intact et aucun temporaire.
- [x] 1.2 Ajouter `write_json` au module `json` (décision 1) : structures `Serialize` qui empruntent le Store, `PrettyFormatter` à deux espaces, `_type_` en premier si la classe déclarée a des sous-classes, ordre des clés du modèle (classe mère d'abord), valeurs absentes et listes vides omises. Vérifier « Personne écrite », « Texte accentué », « Valeurs de Dupont », « Liste polymorphe », « Annuaire relu », « Réseau météo relu » et « Écriture vers un flux » de `data-saving`, et qu'un décimal non fini ne peut pas venir d'une saisie (`ValueFormat::read` refuse `NaN` et `inf`).
- [x] 1.3 Révision enregistrée des sources (décision 3) : `saved_at` dans `SourceStatus::Loaded`, `AppContext::modified_sources()` (changements de `changes_since(saved_at)` qui touchent la branche), `AppContext::save(index)` par `write_atomically`, `SaveError` avec `ToUserMessage`, diagnostics gardés, journal `INFO` et `WARN` sans valeur des données. Ajouter un exemple de `SaveError` aux exemples de messages de la crate (`message_samples()`). Tests du service : source non modifiée, modifiée par un `Set`, par une création ou une suppression dans la branche, source en échec jamais rendue, `saved_at` avancé après l'écriture.
- [x] 1.4 Mesurer l'écriture dans `table-bench` (100 000 personnes, release) ; l'objectif est sous une seconde. Noter la mesure dans `CLAUDE.md`.

## 2. Enregistrer et modifications non enregistrées (`ortelia-presentation`)

- [x] 2.1 Ajouter les textes (décision 6) dans `locales/{fr,en}/ui.ftl`, l'enum `Message` et `Message::samples` ; les tests de `texts` restent au vert.
- [x] 2.2 État modifié, gardé avec la révision où il a été calculé, et titre avec astérisque (`WindowViewModel::title`). Vérifier « Annuaire ouvert », « Prénom appliqué », « Copie non appliquée », « Titre modifié » et « Titre en anglais » d'`unsaved-changes`.
- [x] 2.3 `Intent::Save` et boîte `SaveFailed` (décision 4). Vérifier « Prénom enregistré », « Rien à enregistrer », « Source en échec », « Personne sans nom », « Dossier en lecture seule » (deux scénarios, sous Linux seulement), « Ligne du journal » de `data-saving`, « Après l'enregistrement » et « Titre après l'enregistrement » d'`unsaved-changes` et « Boîte de l'échec en français » d'`ui-texts`.
- [x] 2.4 `Intent::RequestClose` et boîte `UnsavedChanges`. Vérifier les scénarios de « Boîte des modifications non enregistrées » et de « Réponses à la boîte des modifications non enregistrées » et « Fermeture sans modification » d'`unsaved-changes`, « Boîte de la fermeture en français » d'`ui-texts`, et que « Quitter avec une copie modifiée » de `form-editing` reste vrai.
- [x] 2.5 Menu « Fichier » dans `MenuViewModel`, avant « Affichage » : « Enregistrer » grisé sans modification, texte du raccourci, « Quitter » qui émet `RequestClose`. Vérifier « Menu de l'annuaire » de `data-saving` et « Menu en anglais » d'`ui-texts` ; les tests du menu de la langue restent au vert.

## 3. Interface (`ortelia-ui-egui`)

- [x] 3.1 Dessiner le menu « Fichier » (entrée grisée, texte du raccourci par `Button::shortcut_text`) et lire Ctrl+S (`consume_shortcut`) seulement si « Enregistrer » est actif. Vérifier « Ctrl+S » et « Clic sur Enregistrer » de `data-saving`, et que Ctrl+S sans modification n'émet rien.
- [x] 3.2 Fermeture interceptée (décision 5) : `close_requested` sans `close_sent` et application modifiée → `CancelClose` et `RequestClose`. Vérifier « Bouton de fermeture avec modification » et « Bouton de fermeture sans modification » d'`unsaved-changes` ; les tests de l'état de session à la fermeture restent au vert.
- [x] 3.3 Les nouvelles boîtes passent par le dessin existant des boîtes (liste de boutons) ; vérifier par egui_kittest qu'Échap ferme `UnsavedChanges` et que `Ne pas enregistrer` fait quitter.

## 4. Captures et documents

- [x] 4.1 Ajouter la capture `unsaved_changes` ; renouveler les références qui montrent la barre de menus (`UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui`), et regarder chaque image avant de la garder.
- [x] 4.2 Réécrire `examples/annuaire/personnes.json` dans la forme d'Ortelia (par l'écrivain, depuis une copie), sans changer son contenu : vérifier que les tests qui le lisent restent au vert.
- [x] 4.3 Mettre à jour `CLAUDE.md` (état : incrément 5 terminé ; enregistrement, fichier temporaire, menu « Fichier », fermeture interceptée et `CancelClose` dans les conventions egui ; mesure de l'écriture), `docs/feuille-de-route-annuaire.md` (incrément 5 terminé, critère « Fini quand » rempli) et `docs/architecture-couches.md` (écriture des données symétrique de la lecture, révision enregistrée par source, avec une décision numérotée).
- [x] 4.4 Essai manuel par `/lancer` sur une copie de l'annuaire (`tools/launch.sh -- <copie>`), ou par une compilation Windows : modifier et appliquer, voir `*Annuaire`, Ctrl+S, relire le fichier ; fermer avec une modification (Annuler, Ne pas enregistrer, Enregistrer) ; dossier en lecture seule.

## 5. Revue et vérification

- [x] 5.1 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy Linux et Windows, tests, règle des couches, JSON Schema, test de fumée) ; `openspec validate enregistrement --strict`.
