# Tâches : validation intégrée

## 1. Facettes des types de donnée (`ortelia-model`)

- [x] 1.1 Ajouter `regex` 1.12 au `Cargo.toml` racine et à `ortelia-model` (vérifier l'API dans Context7 avant d'écrire le code).
- [x] 1.2 `Facets` et `Attribute::facets()` : fusionner les facettes de la chaîne des types de donnée à la compilation (motifs compilés une fois, bornes les plus strictes), partagées par `Arc`.
- [x] 1.3 `ModelError::InvalidPattern { data_type, pattern }`, situé dans son fichier : bras de `user_message()`, exemple dans `message::samples()`, messages dans `model.ftl` en français et en anglais.
- [x] 1.4 Tests des scénarios de `metamodel` (« Facettes des types de donnée ») : `Identifier`, type dérivé d'un type dérivé, type de base sans facette, motif invalide.

## 2. Règles de validation (`ortelia-model`)

- [x] 2.1 Module `validation` : `Problem`, `Feature`, `ProblemKind`, `Problem::severity()` (réexport de `Severity`), `Display` sans valeur des données.
- [x] 2.2 `validate(store)` : parcours en profondeur depuis la racine ; borne inférieure des attributs et des références, facettes (longueurs en caractères), références non résolues avec leur position.
- [x] 2.3 Index des identifiants désignables (classes cibles des références non contenantes et sous-classes), identifiant en double signalé une fois par objet.
- [x] 2.4 `validate_object(store, obj, &Edits)` : règles propres à un objet sur la copie de travail.
- [x] 2.5 `ToUserMessage` pour `Problem` : huit identifiants `validation-*` dans `data.ftl` (français et anglais), exemples dans `message::samples()`.
- [x] 2.6 Tests des scénarios de `validation` au niveau du Store : personne sans nom, référence obligatoire vide, facettes (dont héritées et valeur absente), type de donnée nommé `String`, littéraux `AUTRE` dans deux énumérés, référence non résolue, ordre du document, copie de travail.

## 3. Nouvelle résolution des références (`ortelia-model`, `ortelia-service`)

- [x] 3.1 Compteur `unresolved_count` du Store, tenu à jour à chaque écriture et retrait d'une référence non résolue ; test qui le compare à un parcours complet après chaque genre d'opération (lecture, suppression d'une cible, vider, remplacement d'une branche, résolution).
- [x] 3.2 Résolution à la fin d'une transaction qui a changé quelque chose (`Edit::drop`), hors du journal, si le compteur n'est pas nul ; `resolve_links` rend un nombre.
- [x] 3.3 Suspendre la résolution de fin de transaction pendant l'ouverture (`Document::set_resolve_on_edit`), résoudre une fois après la dernière source dans `AppContext::open` ; journaliser le nombre de références non résolues, sans identifiant.
- [x] 3.4 Tests des scénarios ajoutés de `object-references` : classe recréée, ambiguïté levée, sans modification de source, lien inchangé.

## 4. Retrait des diagnostics de lecture

- [x] 4.1 Retirer `Diagnostic`, `DiagnosticKind` et leur production (builder, résolution) ; retirer `diagnostics` et `diagnostic_count` de `SourceStatus::Loaded`, les lignes des diagnostics des avertissements et `Message::MoreDiagnostics`.
- [x] 4.2 Retirer les messages `data-missing-required`, `data-unresolved-reference`, `data-ambiguous-reference`, `data-located` s'il ne sert plus, et le message des diagnostics en plus, des deux catalogues.
- [x] 4.3 Adapter les tests existants aux scénarios modifiés (`data-loading`, `app-context`, `object-references`, `data-saving`, `metamodel`, `model-editor`, `storage-benchmark`) : ce qui vérifiait un diagnostic vérifie un problème de validation ou l'absence d'erreur.

## 5. Présentation (`ortelia-presentation`)

- [x] 5.1 Module `validation` : `ValidationState` (problèmes, tranche par objet, objets marqués avec leurs ancêtres, nombre d'erreurs), `refresh_validation` après chaque intention, à chaque nouvelle révision ; journal `debug` (nombre et durée).
- [x] 5.2 Barre d'état : nombre d'erreurs (`validation-count`, pluriel), intention `ShowValidation`, boîte `DialogKind::Validation` (titre, lignes `{objet} — {propriété} : {message}`, libellé de la classe pour un objet sans libellé, 100 lignes puis la suite, « Fermer »), rendue de nouveau au changement de langue ou de révision.
- [x] 5.3 Bandeau : `Banner::marked`, `FormRef::problems()` (copie de travail pour les règles propres à l'objet, document pour les autres).
- [x] 5.4 Champs : `FormRef::field_problems(field)` et `FormRef::link_problems(cell)` (sévérité la plus grave et lignes) pour chaque genre de champ.
- [x] 5.5 Arbre : `TreeRef::marked(row)`.
- [x] 5.6 Nouveaux messages Fluent dans `ui.ftl` (nombre d'erreurs, titre de la boîte, lignes de la boîte et du bandeau), dans `Message` et `Message::samples`.
- [x] 5.7 Tests des scénarios de `validation` (révision, copie, jamais bloquante), `app-launch`, `form-view`, `tree-view`, `ui-texts`, `error-messages` et `model-editor` au niveau de la présentation.

## 6. Interface (`ortelia-ui-egui`)

- [x] 6.1 Dessiner l'icône d'erreur `icons/error.svg` pour Ortelia (lisible en thèmes sombre et clair, à 9 points), l'inclure et l'enregistrer avec les icônes de l'application.
- [x] 6.2 Marque d'erreur peinte au coin bas gauche dans l'arbre et sur l'icône du bandeau, après les décorations.
- [x] 6.3 Cadre d'un champ en erreur (`rect_stroke`, `error_fg_color`, `StrokeKind::Outside`) et infobulle ; nombre de problèmes et infobulle dans le bandeau (vérifier l'API d'egui 0.37 dans Context7 ou les sources).
- [x] 6.4 Second bouton de la barre d'état et boîte des erreurs de validation.
- [x] 6.5 Tests egui_kittest : affichage du bandeau et du champ, clic sur le nombre d'erreurs (intention, boîte, « Fermer »), texture de la marque chargée.
- [x] 6.6 Capture `model_editor_validation` (dans WSL2, `UPDATE_SNAPSHOTS=1`), image regardée avant de la versionner ; vérifier que les captures existantes ne changent pas.

## 7. Mesure et documents

- [x] 7.1 `table-bench` : ligne « validation », mesurée en release sur 100 000 personnes (seuil 200 ms), résultat noté dans `CLAUDE.md`.
- [x] 7.2 `docs/architecture-couches.md` : section validation (D53 à D61), nouvelle résolution, fin des diagnostics de lecture ; `CLAUDE.md` (état, conventions egui de la marque et du cadre) ; `docs/feuille-de-route-editeur-modeles.md` (avancement de l'incrément 11).

## 8. Revue et vérification

- [x] 8.1 `/code-review` sur le diff.
- [x] 8.2 `/simplify`.
- [x] 8.3 `/verifier` (`tools/check.sh` : format, clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée).
