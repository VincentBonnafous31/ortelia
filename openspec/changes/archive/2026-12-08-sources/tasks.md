# Tâches : sources

## 1. Format : source polymorphe, actions de source, `app.json` 0.18

- [x] 1.1 `ortelia-config` (D95) : `SourceDef` en enum `File(FileSourceDef)` marquée par `_type_`, `file` et `label` facultatifs ; `CheckedSource` avec `file: Option<String>` et `label: Option<String>` ; `APP_FORMAT_VERSION` à `0.18`. Les deux exemples, les `app.json` et les textes des tests sont réécrits (`_type_: "File"`). `ortelia-service` lit pour l'instant `file` obligatoirement, par un `expect` remplacé en 2.2. Tests : « Source sans genre », « Genre inconnu » (source), « Ancienne version » (`0.17` refusée), « Source sans fichier » (lecture), « Application de l'annuaire ».
- [x] 1.2 Actions de source (D96) :
  - `SourceActionDef`, les cinq variantes de `ActionDef`, `SourceOp`, `CheckedActionKind::Source { op, source }` et `needs_widget()` étendue ;
  - barre de menus et unicité des raccourcis de la fenêtre, fondées sur `needs_widget()` ;
  - erreur `UnknownActionSource`, avec son bras dans `user_message()`, son exemple dans `message::samples()` et son message dans `config.ftl` (fr, en) ;
  - la présentation ignore encore ces actions (jamais applicables).
  
  Tests : « Source sur Tout enregistrer », « Ouvrir sans libellé », « Classe sur Recharger », « Source inconnue », « Action de source sans source dans la barre », « Ctrl+N de Nouveau modèle ».
- [x] 1.3 `cargo xtask gen-schemas`, puis `cargo xtask gen-schemas --check` passe.

## 2. Modèle et service : branche vide et opérations par source

- [x] 2.1 `ortelia-model` (D98) : `Edit::reset(target)` (liste vidée ; référence simple ou racine avec un objet de tête neuf et ses valeurs par défaut si la classe est concrète ; `Change::Replaced`). Tests : liste vidée et liens non résolus, référence simple avec valeurs par défaut, racine remplacée, classe abstraite laissée vide.
- [x] 2.2 `ortelia-service` (D97) : `SourceState` avec `location` et `default_file` ; source sans `file` remise à vide pendant l'ouverture ; `is_source_modified(i)`, avec `modified_sources()` fondé dessus ; `save(i)` à l'emplacement. Tests : « Source de l'annuaire », « Source sans fichier », « Modèle vide de l'éditeur », « Une source modifiée sur deux » ; tests d'enregistrement existants au vert.
- [x] 2.3 Opérations (D97) : `reset_source`, `load_source_from`, `reload_source`, `save_source_as`, avec leur journal. Tests de service :
  - branche, emplacement et état après chaque opération ;
  - échec de lecture qui ne change rien ;
  - relecture des types de base qui raccroche les références sans rendre `modele` modifiée ;
  - écriture ailleurs ;
  - échec de l'écriture ;
  - lignes du journal sans valeur des données.
- [x] 2.4 `AppContext::open_with(path, emplacements)` et `missing_files()` (D97). Tests : emplacement donné lu à la place de `file`, fichier disparu qui reprend `file`, source inconnue ignorée.

## 3. Présentation : actions de source, demande de fichier, boîtes

- [x] 3.1 Source déduite et applicabilité (D99) : `actions::source_of`, `ActionTarget::Source`, applicabilité par opération ; grisé dans la barre et le bandeau, élagué dans un menu contextuel. Tests : « Source nommée », « Personne sélectionnée », « Objet qui tient la liste », « Objet hors de toute source », « Types de base en lecture seule », « Enregistrer sans modification », « Recharger sans emplacement ».
- [x] 3.2 Suivi des modifications par source (D100, dernier point) : `modified: Vec<bool>`, recalcul par révision des seules sources non modifiées, remise à faux par les opérations ; titre inchangé. Tests `unsaved-changes` existants au vert.
- [x] 3.3 Demande de fichier (D101) : `FileRequest`, `FileMode`, `AppState::file_request()`, `Intent::FileChosen`, demande comptée comme une boîte, dossier et nom de départ, réponse périmée ignorée, fermeture qui abandonne la demande. Tests : « Demande d'Ouvrir un modèle », « Demande d'Enregistrer sous », « Raccourci pendant la demande », « Réponse sans demande », « Fermeture pendant Enregistrer sous ».
- [x] 3.4 Exécution (D100) :
  - `Intent::WindowAction`, `run_source_action` ;
  - Nouveau, Ouvrir, Recharger, Enregistrer et Enregistrer sous ;
  - boîtes `SaveSourceFirst` (intentions `SaveSourceFirst`, `DiscardSourceChanges`) et `SourceOpenFailed` ;
  - sélections et copie de travail après un remplacement.
  
  Tests de `data-sources` : « Nouveau modèle », « Modèle ouvert », « Boîte annulée », « Fichier invalide », « Modifications abandonnées », « Une source écrite », « Enregistrer sous », « Échec de l'écriture », « Ne pas enregistrer », « Annuler », « Enregistrer d'abord », « Source non modifiée », « Types de base relus », « Sélection abandonnée », « Ouverture journalisée ». Tests « Recharger depuis la barre » et « Recharger depuis le menu de la table » (`actions`).
- [x] 3.5 File d'enregistrement (D100) : `Pending::SaveAll`, demandes une à une pour les sources sans emplacement, annulation, erreurs rassemblées, `close_after` ; boîte de fermeture. Tests : « Nouveau modèle enregistré », « Demande annulée », « Échec puis demande » (`data-saving`), « Nouveau modèle à la fermeture », « Nouveau modèle enregistré à la fermeture », tests existants de la boîte (`unsaved-changes`).
- [x] 3.6 Textes (D105) : messages de `ui.ftl` (fr, en), libellés par défaut des actions de source, libellé de source (`#clé#` et avertissement s'il manque, clé comptée comme utilisée). Tests de `ui-texts` : « Enregistrer sous sans libellé », « Boîte de l'éditeur en français », « Source sans libellé en anglais », « Boîte de l'échec en français », « Filtre en anglais ». Tests de `labels` : « Clé citée par une source », « Libellé de la source manquant ».
- [x] 3.7 Astérisque de l'arbre (D104) : objets qui tiennent les branches modifiées, préfixe `* ` de `TreeRef::label`. Tests : « Annuaire modifié », « Modèle de l'éditeur modifié puis enregistré », « Source en lecture seule » (`tree-view`).
- [x] 3.8 État de session (D103) : `SourceSession`, écriture des emplacements qui diffèrent de `file`, `open_with_session` qui les passe au service, avertissement `SourceFileMissing`. Tests : « Modèle enregistré ailleurs », « Emplacement de `app.json` », « Modèle retrouvé », « Fichier supprimé » (`session-state`), « Avertissement en français » (`ui-texts`).

## 4. Interface : boîte native et nouvelles boîtes

- [x] 4.1 Dépendances `rfd` 0.18 et `pollster` 1.0 (`Cargo.toml` racine, `ortelia-ui-egui`), après vérification de leur API dans Context7 ou dans les sources ; `cargo xtask check-layers`.
- [x] 4.2 Module `file_dialog` (D102) : trait `FileChooser`, `RfdChooser` (futur attendu sur un fil, canal, `request_repaint`), `ScriptedChooser` pour les tests ; `OrteliaApp` qui lance chaque demande une fois et émet `FileChosen`. Tests egui_kittest : « Demande ouverte une fois », « Réponse traduite en intention », « Annulation traduite en intention ».
- [x] 4.3 Dessin des boîtes `SaveSourceFirst` et `SourceOpenFailed` et des entrées des actions de source ; `Intent::WindowAction` par les entrées et les raccourcis de la fenêtre. Tests egui_kittest : boutons de la boîte traduits en intentions, « Ctrl+O dans l'éditeur ».

## 5. Exemples, captures et documents

- [x] 5.1 `examples/model-editor/app.json` (D105) : libellé `source.modele`, actions `nouveau-modele`, `ouvrir-modele`, `recharger-modele`, `enregistrer-sous`, menu « Fichier » réécrit, libellés fr et en ; l'éditeur s'ouvre sans avertissement. Tests : « Actions de la fenêtre de l'éditeur », « Libellé de la source de l'éditeur », « Actions de l'éditeur », « Barre en anglais », « Entrées actives à l'ouverture » (`model-editor`).
- [x] 5.2 Boucle de l'éditeur : tests « Modèle de l'annuaire réenregistré » et « Modèle neuf enregistré » (`model-editor`), sur une copie de `examples` dans un dossier temporaire.
- [x] 5.3 Captures : celles de l'annuaire et de l'éditeur sans modification inchangées ; les trois captures d'un état modifié (`unsaved_changes`, `model_editor_validation`, `model_editor_constraint_warning`) mises à jour pour l'astérisque de l'arbre ; nouvelles captures `model_editor_modified_source` et `model_editor_file_menu` (le menu ouvert couvre l'astérisque), dont les images sont regardées avant d'être versionnées.
- [x] 5.4 `docs/architecture-couches.md` : section « Sources » et décisions D95 à D105. `CLAUDE.md` : état, format 0.18 des exemples, éditeur de modèles (menu « Fichier », Nouveau modèle, Enregistrer sous), séparateur `* ` de l'arbre, conventions egui de la boîte de choix. `docs/feuille-de-route-editeur-modeles.md` : incrément 12 terminé.

## 6. Vérifications

- [x] 6.1 Essai manuel avec `/lancer`, sur une copie de `examples` (`zenity` dans WSLg) et sous Windows :
  - Nouveau modèle, construction d'un petit modèle, Enregistrer sous ;
  - Ouvrir un modèle et Recharger le modèle ;
  - `*` de l'arbre et entrées grisées ;
  - boîte « Enregistrer les modifications ? » ;
  - fermeture avec un modèle neuf ;
  - réouverture qui retrouve l'emplacement.
  
  Vérifier aussi les points que l'essai de la boîte n'a pas détaillés : filtre, dossier et nom de départ, chemin accentué, annulation, fenêtre redessinée pendant la boîte. Journal sans erreur.
- [x] 6.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, clippy Linux et Windows, tests, règle des couches, schémas, test de fumée) au vert.

## Workflow follow-up

- Commit sur la branche `sources` et pull request, à la demande du porteur du projet.
- Archivage du changement (`/openspec-archive-change`) après la fusion, puis vérification des spécifications fusionnées.
