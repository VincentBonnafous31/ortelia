# Tâches : messages-traduits

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`. Le `Display` des erreurs (journal, sortie d'erreur) ne change pas : les tests des couches basses qui le comparent restent tels quels.

## 1. Le message de couche basse et son rendu

- [x] 1.1 Dans `ortelia-model`, ajouter le module `message` : `UserMessage`, `MessageArg` (`Text`, `Count`, `List`, `Message`) et le trait `ToUserMessage` (D1), avec leur documentation (analogie avec `MessageSourceResolvable`). Ajouter la feature `test-support` à `ortelia-model`, `ortelia-config` et `ortelia-service`, et l'activer dans les dépendances de développement de `ortelia-presentation` ; vérifier que `cargo tree -p ortelia -e features` ne la montre pas.
- [x] 1.2 Dans `ortelia-presentation`, découper les catalogues en dossiers : `locales/fr/ui.ftl` et `locales/en/ui.ftl` (le contenu actuel), chargés dans un même bundle par langue (D7) ; adapter les tests de `texts` à la réunion des fichiers, et ajouter le test qui refuse un identifiant présent dans deux fichiers d'une même langue.
- [x] 1.3 Ajouter `Catalog::user_text` (D2) : paramètres convertis en `FluentArgs`, liste jointe en `` `a`, `b` ``, message imbriqué rendu d'abord, avertissement au journal pour un message ou un paramètre introuvable, sans valeur. Tests sur des messages de test : texte, nombre et pluriel, liste, imbrication, message inconnu.
- [x] 1.4 Ajouter le test de couverture (D8) sur la réunion des `message_samples()` des couches basses (vides à ce stade) : message dans les deux catalogues, avec exactement les paramètres de l'exemple, rendu sans erreur ; chaque message des fichiers `config`, `model`, `data` et `system` employé par un exemple. Vérifier les scénarios « Message absent pour un genre d'erreur », « Message sans exemple » et « Paramètre oublié » d'`error-messages` par des tests sur des catalogues et des exemples de test.

## 2. Couche 0 : modèle et données

- [x] 2.1 Ajouter `JsonError` (module `json_error`, D4) et `JsonError::from_serde`, qui remplace `without_position` : `SyntaxFault` pour les 23 phrases de syntaxe de serde_json 1.0.154, les six formes de données de serde 1.0.229, `Other` pour le reste ; `Display` identique à l'actuel. Un test par phrase de syntaxe et par forme, sur un vrai `serde_json::Error`, et un test d'une phrase inconnue (scénario « Phrase inconnue »).
- [x] 2.2 `ModelLoadErrorKind::Syntax` porte un `JsonError` ; `LoadErrorKind::Io` garde l'`io::ErrorKind` (D5) ; `LoadErrorKind::WrongStructure` prend un enum `Structure` (D6). Adapter le lecteur JSON de `ortelia-service` et les tests ; le `Display` ne change pas.
- [x] 2.3 Implémenter `ToUserMessage` pour `JsonError`, `ModelLoadError`, `ModelError`, `LoadError` (valeur, clé ou nom de classe réduits à 40 caractères, en paramètres ; `user_message()` anglais supprimé), `Diagnostic`, `IntegrateError` et `StoreError` (`internal-error`, D6), et pour l'`io::ErrorKind` (fonction partagée, D5). Écrire `message_samples()` de `ortelia-model`, et les catalogues `model.ftl`, `data.ftl` et `system.ftl` dans les deux langues (D9). Garder le test « Valeur fautive absente du journal » de `data-loading`, et vérifier que les paramètres de l'exemple d'une valeur fautive citent la valeur.

## 3. Couche 1 : configuration

- [x] 3.1 `ConfigError::Syntax` porte un `JsonError` ; adapter `ortelia-config` et ses tests (les tests des clés inconnues, absentes et des formats inconnus vérifient en plus la variante de `JsonErrorKind`).
- [x] 3.2 Implémenter `ToUserMessage` pour `ConfigError` (45 variantes), `ConfigWarning` et `PatternError` (imbriquée dans `InvalidPattern`) ; écrire `message_samples()` de `ortelia-config` et le catalogue `config.ftl` dans les deux langues.

## 4. Couche 2 : service

- [x] 4.1 `OpenError::Io` et `SourceError::Io` gardent l'`io::ErrorKind` (D5) ; implémenter `ToUserMessage` pour `OpenError` et `SourceError` (cadres `open-…` et `source-…`, erreurs imbriquées en `MessageArg::Message`) ; écrire `message_samples()` de `ortelia-service`. Tests : fichier introuvable pour un `app.json`, un modèle et une source.

## 5. Couche 3 : présentation

- [x] 5.1 `refresh_texts` rend les erreurs des sources, les avertissements de la configuration et les diagnostics par `Catalog::user_text`, dans les cadres existants. Passer au français les tests de la présentation qui comparaient des détails anglais. Vérifier : les scénarios « Avertissement de la configuration », « Diagnostic des données », « Erreur de données », « Fichier de données introuvable », « Objet à la place d'une liste » et « Avertissement après le passage à l'anglais » d'`error-messages`, et « Détail traduit » d'`ui-texts`.
- [x] 5.2 Garder l'`OpenError` dans `AppState` (D3) : boîte rendue par `refresh_texts`, une ligne par erreur de `app.json` dans le cadre `open-file-line` ; `open_errors()` rend les lignes anglaises du `Display` ; `with_open_errors` devient `with_open_error(OpenError, TextLanguage)`. Vérifier : « Racine inconnue en français », « Racine inconnue en anglais », « Virgule manquante », « Fichier tronqué », « Clé inconnue », « Clé obligatoire absente », « Valeur inconnue », « Valeur d'un type incorrect », « Modèle introuvable en anglais » et « Erreur interne en français ».

## 6. Interface, exécutable et captures

- [x] 6.1 Adapter les tests de `ortelia-ui-egui` (boîtes construites par `with_open_error`, textes d'erreur en français) ; renouveler la capture `open_error` (`UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui`) et la regarder avant de la garder ; les autres captures ne changent pas.
- [x] 6.2 Dans `crates/ortelia/tests/startup.rs`, ajouter le scénario « Erreur d'ouverture sur la sortie d'erreur » (`LANG=fr_FR.UTF-8`, `model.root` inconnu : `no class ` présent, `aucune classe` absent), et vérifier « Erreur de données journalisée » par un test de la présentation ou du service qui lit le journal.
- [x] 6.3 Essai manuel par `/lancer`, ou par une compilation Windows : annuaire avec un `personnes.json` cassé, puis avec un `app.json` fautif, en français puis en anglais (choix enregistré) ; journal en anglais, sans valeur des données. Fait par l'utilisateur avec un `app.json` fautif, en français ; les autres cas sont couverts par les tests de `error_message_tests.rs` et `startup.rs`.

## 7. Documents

- [x] 7.1 Mettre à jour `CLAUDE.md` (état : `messages-traduits` ; ajout d'un message de couche basse : variante, `user_message()`, exemple, deux catalogues), `docs/feuille-de-route-annuaire.md` (incrément 4 rempli) et `docs/architecture-couches.md` (§ 11 et décision D38 : messages des couches basses par identifiant et paramètres, rendus par la présentation).

## 8. Revue et vérification

- [x] 8.1 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy Linux et Windows, tests, règle des couches, JSON Schema, test de fumée) ; `openspec validate messages-traduits --strict`.
