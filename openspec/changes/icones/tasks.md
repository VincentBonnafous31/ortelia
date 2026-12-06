# Tâches : icones

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Essai technique : SVG par egui_extras

- [x] 1.1 Activer la feature `svg` d'`egui_extras` dans `ortelia-ui-egui` et ajouter `usvg` au workspace à la version qu'utilise resvg dans egui_extras 0.37 (0.45, `default-features = false`), dépendance de `ortelia-service` (design.md, D1). Vérifier : `cargo tree -d -p ortelia` ne montre qu'une copie de usvg et de resvg, `cargo tree -p ortelia-service -i fontdb` ne trouve rien, et `cargo xtask check-layers` se termine avec le code 0.
- [x] 1.2 Dessiner une première icône (`examples/model-editor/icons/classe.svg`) et écrire un test egui_kittest jetable qui l'enregistre par `ctx.include_bytes` et la dessine par `egui::Image` à 16 points. Vérifier, et noter dans `docs/essais/icones.md` (conditions, résultats, choix) :
  - l'image est prête dès la première image (`ImagePoll::Ready`, aucune image d'attente) ;
  - deux rendus successifs sous lavapipe sont identiques au pixel près ;
  - à l'échelle 2, la texture fait 32 pixels de côté ;
  - l'icône reste lisible sur le fond sombre et sur le fond clair d'egui (deux rendus regardés) ;
  - un élément `<text>` est ignoré sans les polices : les icônes n'utilisent que des formes.
  Le test jetable est retiré à la fin de la tâche ; les tests définitifs viennent avec l'arbre (tâche 5.2).

## 2. Conditions structurées (format 0.13)

- [x] 2.1 Passer au format 0.13 : `APP_FORMAT_VERSION` à `0.13` avec tous les textes `app.json` des tests du workspace, `examples/annuaire/app.json` et `examples/model-editor/app.json` au format 0.13 ; `CLAUDE.md` mis à jour (formats cités). Vérifier : un test par scénario de l'exigence « Version du format » du delta d'`app-config`, et tous les tests existants passent.
- [x] 2.2 Lire et vérifier les conditions (design.md, D3) : `ConditionDef`, `CompareOp` (module `app`), `CheckedCondition` (nouveau module `condition` de `ortelia-config`), valeur lue par `parse_canonical` et gardée en `OwnedValue` ; nouvelles variantes de `ConfigError` avec leur bras dans `user_message()`, leur exemple dans `message::samples()` et leur message dans `locales/fr/config.ftl` et `locales/en/config.ftl`. La vérification se teste par une fonction du module, sur une classe donnée, en attendant la section `icon` (tâche 3.1). Vérifier :
  - un test par scénario des exigences « Conditions structurées » et « Conditions vérifiées contre la classe » de `conditions` ;
  - les tests de couverture des catalogues (`texts`) passent.
- [x] 2.3 Évaluer les conditions (design.md, D4) : module `condition` de `ortelia-presentation`, `holds(condition, store, obj)`. Vérifier : un test par scénario de l'exigence « Évaluation d'une condition » de `conditions`, sur l'annuaire et sur l'éditeur de modèles ouverts par `AppState::open`, ou sur un petit modèle de test.

## 3. Icônes de l'application et section `icon`

- [x] 3.1 Lire et vérifier les icônes et la section `icon` (design.md, D3) : `AppFile::icons`, `IconDef`, `PresentationDef::icon`, `IconSectionDef`, `IconRuleDef`, `DecorationDef`, `Corner` ; `CheckedApp::icons`, `IconId`, `CheckedIconSection`, `CheckedPresentation::icon`, `CheckedApp::icon_of` par `nearest_section` (nouveau module `icon` de `ortelia-config`) ; avertissement `ConfigWarning::UnusedIcon` ; nouvelles variantes de `ConfigError` (messages, exemples et catalogues comme en 2.2). Régénérer les schémas (`cargo xtask gen-schemas`) et adapter leurs tests (`xtask/src/schemas.rs`). Vérifier :
  - un test par scénario des exigences « Section `icon` vérifiée » et du scénario « Présentation avec icône seule » du delta d'`app-config` ;
  - les scénarios « Identifiant en double », « Icône inconnue » et « Icône inutilisée » de `icons` ;
  - un test par scénario de l'exigence « Sections héritées une à une » de `class-presentations`, sur `icon_of` pour les deux nouveaux scénarios ;
  - les scénarios « Icône d'une présentation » et « Conditions polymorphes » de `config-schemas`, le scénario « Clés du schéma de `app.json` » pour `icons`, et `cargo xtask gen-schemas --check` se termine avec le code 0.
- [x] 3.2 Lire les fichiers d'icônes à l'ouverture (design.md, D1 et D2) : `ortelia-service` lit et analyse chaque SVG après la vérification de `app.json`, `AppContext::icons()`, `OpenError::Icons(Vec<IconError>)` avec son message (`system.ftl` et `config.ftl`, deux langues) et ses exemples dans `message_samples()`, journal en anglais sans donnée de l'utilisateur. Dessiner les icônes de l'annuaire (`examples/annuaire/icons/annuaire.svg`, `personne.svg`, design.md, D7) et les déclarer dans `examples/annuaire/app.json`, avec les sections `icon` de `Annuaire` et `Personne` (vérifiées depuis la tâche 3.1, elles ne changent encore aucun affichage, et l'annuaire s'ouvre sans avertissement). Mettre à jour la ligne `examples/annuaire/` de `CLAUDE.md`. Vérifier :
  - un test par scénario de l'exigence « Fichiers d'icônes lus à l'ouverture » de `icons`, sur une copie de l'annuaire dans un dossier temporaire ;
  - le scénario « Icônes de l'annuaire » de l'exigence « Icônes de l'application » ;
  - la boîte d'erreur d'ouverture montre l'erreur d'une icône absente (test egui_kittest).
- [x] 3.3 Recopier les icônes dans `xtask gen-data --model annuaire`. Vérifier : un test par scénario de l'exigence « Générateur de l'annuaire » du delta de `storage-benchmark`, dont « Icônes recopiées » ; `table-bench` s'exécute sans erreur sur une application générée.

## 4. Icône d'un objet et arbre

- [x] 4.1 Calculer l'icône d'un objet (design.md, D5) : module `object_icon` de `ortelia-presentation`, `ObjectIcon`, `ObjectIcons::new` et `icon`. Vérifier :
  - un test par scénario des exigences « Icône d'un objet » et « Décorations d'une icône » de `icons`, sur l'annuaire et sur de petits `app.json` de test ;
  - le scénario « Application de l'annuaire » du delta d'`app-config`.
- [x] 4.2 Fournir l'icône de chaque ligne de l'arbre (design.md, D6) : `ObjectIcons` dans `TreeView`, `TreeRef::icon(row)`. Vérifier : un test par scénario de l'exigence « Icône d'un nœud » du delta de `tree-view`, le second sur l'éditeur de modèles une fois ses sections écrites (tâche 6.1) ou sur un `app.json` de test équivalent.
- [x] 4.3 Documenter les icônes et les conditions dans `docs/architecture-couches.md` (nouvelle décision D48 : SVG lus et validés par le service, tramés par egui_extras ; conditions structurées vérifiées par la configuration et évaluées par la présentation ; icône d'un objet préparée par classe comme le libellé). Vérifier : le document cite les crates de chaque élément, et la ligne `docs/architecture-couches.md` du tableau des documents de `CLAUDE.md` mentionne D48.

## 5. Dessin des icônes

- [x] 5.1 Enregistrer les icônes et les dessiner (design.md, D1 et D6) : à la première image d'une application ouverte, `egui_extras::install_image_loaders` et `ctx.include_bytes` pour chaque icône de `AppState::icons()` ; nouveau module `icon` de `ortelia-ui-egui` (icône de base par `Image`, décorations par `Image::paint_at` dans leur coin, place réservée sans icône de base). Ajouter à `CLAUDE.md` (« Conventions egui 0.37 ») la convention des icônes : URI `bytes://ortelia/icon/<index>.svg`, chargeur synchrone, nœud `Image` sans nom. Vérifier : le scénario « Icône nette à l'échelle 2 » de `icons`, par un test qui lit la taille de la texture chargée.
- [x] 5.2 Dessiner l'icône dans l'arbre, entre le triangle et le libellé (module `tree` de `ortelia-ui-egui`). Régénérer les captures de l'annuaire qui montrent l'arbre (`UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui` dans WSL2) et regarder chaque image avant de la versionner. Vérifier :
  - les scénarios « Icônes affichées » et « Arbre de l'annuaire affiché » du delta de `tree-view`, et « Icône dans la première image » de `icons`, par des tests egui_kittest ;
  - le scénario « Fenêtre principale conforme » de `ui-snapshots`, et les autres captures passent avec leurs nouvelles références.

## 6. Bandeau du formulaire

- [x] 6.1 Calculer le bandeau (design.md, D6) : clé `banner` de `FormWidget` (`ortelia-config`, schéma régénéré), `ObjectLabels` et `ObjectIcons` dans la vue formulaire, relibellés au changement de langue, `FormRef::banner()` (`ortelia-presentation`). Vérifier :
  - un test par scénario de l'exigence « Bandeau d'un formulaire déclaré » du delta d'`app-config` ;
  - un test par scénario de l'exigence « Bandeau du formulaire » de `form-view`, « Changement de langue » une fois l'éditeur écrit (tâche 7.1) ou sur un `app.json` de test à gabarit ;
  - le scénario « Clés d'une vue et de ses widgets » de `config-schemas`, et `cargo xtask gen-schemas --check` se termine avec le code 0.
- [x] 6.2 Dessiner le bandeau : `Panel::top` de la vue formulaire, nœud de rôle `Banner`, icône par le module `icon`, libellé en texte fort, hauteur gardée sans objet (module `form` de `ortelia-ui-egui`). Ajouter la convention du bandeau à `CLAUDE.md` (« Formulaire »). Régénérer les captures concernées et regarder chaque image. Vérifier :
  - les scénarios « Bandeau de Dupont affiché » et « Bandeau vide affiché » de `form-view`, par des tests egui_kittest ;
  - le scénario « Formulaire conforme » de `ui-snapshots`, et les autres captures passent avec leurs nouvelles références.

## 7. Éditeur de modèles

- [x] 7.1 Dessiner les icônes de l'éditeur (`examples/model-editor/icons/` : `modele`, `package`, `classe`, `classe-abstraite`, `enumere`, `type-de-donnee`, `attribut`, `reference`, `contrainte`, `litteral`, `multiple`, design.md, D7) et écrire leurs déclarations et les sections `icon` de `examples/model-editor/app.json` (design.md, D8) ; mettre à jour sa ligne dans `CLAUDE.md`. Vérifier, par des tests de `ortelia-presentation` (`AppState::open`) :
  - l'ouverture sans erreur ni avertissement, en `fr` et en `en` (exigence « Application de l'éditeur de modèles ») ;
  - un test par scénario des exigences « Icônes de l'arbre de l'éditeur » et « Bandeau de l'éditeur » du delta de `model-editor`, « Classe rendue abstraite » sur une copie de `examples` dans un dossier temporaire ;
  - les scénarios reportés des tâches 4.2 et 6.1.
- [x] 7.2 Mettre à jour la capture `model_editor` et ajouter la capture `model_editor_light`, en thème clair (`src/snapshot_tests.rs`) ; regarder les deux images, et les icônes sur chaque fond, avant de les versionner. Compléter `docs/essais/icones.md` avec le résultat en situation (éditeur entier, deux thèmes). Vérifier : les scénarios « Éditeur conforme » et « Éditeur en thème clair conforme » de `ui-snapshots` passent.
- [x] 7.3 Mettre à jour `docs/feuille-de-route-editeur-modeles.md` (incrément 9 terminé, critère « Fini quand » rempli) et la ligne d'état de l'incrément 9 dans `CLAUDE.md`, ainsi que le tableau des documents (`docs/essais/icones.md`). Vérifier : les documents citent le format 0.13, les icônes et le bandeau, et `docs/essais/icones.md` figure dans le tableau.

## 8. Intégration

- [x] 8.1 Essai manuel, par l'utilisateur (`/lancer`, ou version Windows compilée en local), sur une copie de `examples` (`cp -r examples ~/examples-copie && tools/launch.sh -- ~/examples-copie/model-editor`) :
  - distinguer d'un coup d'œil, dans l'arbre, un package, une classe, un énuméré, un attribut simple et un attribut multiple ;
  - sélectionner des objets et lire le bandeau du formulaire, en français puis en anglais ;
  - rendre une classe abstraite et un attribut multiple, appliquer, et voir l'icône changer ;
  - ouvrir l'annuaire et voir les icônes de l'arbre et le bandeau de `Dupont` ;
  - vérifier la netteté des icônes sur un écran à l'échelle 1,5 ou 2 si possible (version Windows).
- [x] 8.2 Lancer `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée), et corriger ce qu'ils trouvent. Vérifier : `tools/check.sh` se termine sans erreur.

## Workflow follow-up

- Commit et pull request sur demande de l'utilisateur, puis archivage du changement (`/openspec-archive-change`) sur la même branche, avant la fusion de la pull request.
- Incrément suivant de l'éditeur de modèles : 10, références non contenantes.
