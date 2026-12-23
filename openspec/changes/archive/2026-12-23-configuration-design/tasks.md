# Tâches

## 1. Format 0.29 et widget `ContentTable` (`ortelia-config`, `ortelia-model`)

- [x] 1.1 Version `0.29` dans le code, `app.model.json`, les `app.json` du dépôt et les tests ; vérifier que toute la suite passe et qu'un fichier au format 0.28 est refusé en citant les deux versions.
- [x] 1.2 `FieldWidget::ContentTable`, sa vérification et ses messages dans les deux langues ; classe `ContentTable` dans `app.model.json`, schémas régénérés ; tests des scénarios de « Widget d'un contenu », « Contenu qui se montre en table » et « Contenu en table dans le schéma » (D237).

## 2. Contenu en table (`ortelia-presentation`, `ortelia-ui-egui`)

- [x] 2.1 Colonnes d'une `ContentCell`, cellules masquées, lignes d'un contenu imbriqué ; tests de `ortelia-presentation` des scénarios de « Contenu en table », « Modifier un contenu en table » et « Contenu en table dans une ligne » (D238).
- [x] 2.2 Dessin de la table dans `form::content` ; tests egui_kittest des scénarios d'« Affichage d'un contenu en table », et captures existantes inchangées.

## 3. Position des erreurs (`ortelia-config`)

- [x] 3.1 `Located`, `Location` et le collecteur, `check_located`, `check` à la signature inchangée ; étapes posées dans `check.rs` pour les langues, les sources, les canaux, les actions et la fenêtre ; tests des positions de ces erreurs, et suite existante inchangée (D239).
- [x] 3.2 Étapes des présentations et des jeux (libellé, table, formulaire, arbre, icône, descripteurs, gabarits), des sélecteurs et des libellés ; tests de leurs positions, dont les scénarios d'« Erreurs et avertissements situés dans la configuration ».
- [x] 3.3 Avertissements situés ; test qui échoue pour une variante d'erreur ou d'avertissement sans position testée.

## 4. Configuration dans l'application de design (`ortelia-service`, `ortelia-presentation`)

- [x] 4.1 `preview` et `design` nomment la source `modele` ; suite existante inchangée (D243).
- [x] 4.2 Import de `ortelia:app`, `Workspace.application`, source `application`, `open_design` avec la configuration, chemin de `app.json` gardé par `AppContext`, entrée en mode design ; tests des scénarios de « Configuration de l'application éditée », « Modèle et sources de l'éditeur » et de ceux modifiés d'`imported-models` et de `model-editor` (D235).
- [x] 4.3 Libellés, icônes, enfants d'arbre et formulaires des classes de la configuration ; tests des scénarios d'« Arbre de la configuration », « Sections d'une présentation dans l'arbre », « Formulaire d'une table » et « Contenus montrés dans un formulaire », aucun avertissement à l'ouverture dans les deux langues (D236).
- [x] 4.4 Actions de création, sous-menus et « Recharger la configuration » ; tests des scénarios de « Créer et supprimer dans la configuration », « Suppression d'une classe citée par la configuration » et « Barre de menus de l'éditeur » ; un test vérifie que chaque classe concrète d'une référence montrée dans l'arbre a son action (D245).

## 5. Vérification dans la fenêtre de design (`ortelia-model`, `ortelia-presentation`)

- [x] 5.1 `Model::builtin_class` et `ProblemKind::Configuration` ; tests unitaires, et classe d'un autre fichier de même nom jamais reconnue (D240, D242).
- [x] 5.2 Module `configuration` : écriture, lecture, vérification, position suivie jusqu'à l'objet, fichier de modèle comparé, message du fichier différent ; tests des scénarios de « Configuration vérifiée à chaque modification », « Problème de configuration situé », « Configuration incomplète » et « Fichier de modèle différent » (D240, D241).
- [x] 5.3 Erreurs de la configuration écartées du compte des modèles ; tests des scénarios de « Renommage suivi par la configuration » et du scénario « Configuration éditée en erreur » de `model-preview` (D243).
- [x] 5.4 Mesurer en release la durée de la vérification sur la configuration de l'application de design, la plus grande du dépôt, et noter la mesure dans `design.md` ; au-delà de 50 ms par modification, revoir D241 avant de continuer.

## 6. Enregistrement (`ortelia-presentation`, `ortelia-ui-egui`)

- [x] 6.1 Tests des scénarios de « Configuration enregistrée avec les modèles » et « Colonne déplacée et enregistrée », avec les corrections qu'ils demandent.
- [x] 6.2 Boîte `InvalidConfiguration`, phrase ajoutée aux boîtes qui enregistrent, textes dans les deux langues ; tests des scénarios d'« Enregistrer une configuration en erreur » et de « Textes d'une configuration en erreur », dessin de la boîte testé dans `ortelia-ui-egui` (D244).

## 7. Fin de l'éditeur d'essai

- [x] 7.1 Tests de l'éditeur d'essai portés sur la fenêtre de design (aller-retour des deux configurations, textes montrés, renommage), puis `test-apps/config-editor/`, `copy_config_editor*`, la commande `config-editor`, et sa capture supprimés, `ortelia-service` en dépendance de développement de `xtask` ; vérifier par une recherche qu'il n'en reste aucune mention dans le code (D246).
- [x] 7.2 Capture `design_table_form`, et captures existantes de l'éditeur refaites si leur contenu a changé ; chaque image regardée avant d'être versionnée.

## 8. Documentation

- [x] 8.1 `CLAUDE.md` (état, table des documents, formats, commande `config-editor` retirée, contenu en table), section 40 de `docs/architecture-couches.md` (D235 à D246), `docs/feuille-de-route-annuaire-design.md` (incrément 19 en quatre changements, points tranchés) ; vérifier par une recherche qu'aucun document courant ne cite le format 0.28, hors de l'historique des incréments.

## 9. Vérifications

- [x] 9.1 `cargo xtask gen-schemas --check`, `cargo xtask check-layers`, et `table-bench` sans régression sur 100 000 personnes.
- [x] 9.2 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 9.3 Test manuel par le porteur du projet, sous Windows et dans WSLg, sur une copie de l'annuaire : colonnes réglées dans la table du formulaire, classe renommée, erreur suivie depuis la table des problèmes, enregistrement, application rouverte.
