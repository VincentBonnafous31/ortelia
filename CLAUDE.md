# CLAUDE.md

Ce fichier guide Claude Code (claude.ai/code) dans ce dépôt.

@docs/cadrage-prive/CLAUDE-prive.md

## Projet

**Ortelia** : outil desktop (Windows, Linux) pour construire **sans code** des applications de visualisation et d'édition de données structurées. Un ingénieur métier décrit, dans un mode design, un modèle de données (métamodèle inspiré d'Ecore), les sources, la disposition des fenêtres et les vues ; le mode run exécute l'application. Le code spécifique (imports de fichiers particuliers, calculs) passe par des plugins natifs.

**Priorités** : rapidité et faible consommation mémoire. Fichiers jusqu'à environ 500 Mo, tables jusqu'à 100 000 lignes.

**État** : incrément 0 terminé (changement OpenSpec `socle-workspace`) : workspace Cargo en couches, crates presque vides, fenêtre principale minimale, version Windows validée dans le bac à sable. Incrément 1 (application 1 « Annuaire des personnes ») terminé, en deux changements OpenSpec, tous deux archivés. Le premier, `stockage-dynamique` (essai S1 : métamodèle, Store, constructeur, lecteur JSON, mesures), est terminé et archivé (spécifications `metamodel`, `object-store`, `data-loading`, `storage-benchmark`) : le Store retenu est un bloc de valeurs typées par objet (`docs/essais/s1-stockage.md`). Le second, `modele-et-donnees` (spécifications `change-tracking`, `app-config`, `app-context`, `config-schemas`), apporte `app.json` (format 0.3, `ortelia-config`), Document avec révision et journal des changements, fragments greffés sur une branche, erreurs rassemblées et diagnostics, ouverture d'une application (`AppContext::open`, `ortelia-service`), JSON Schema des fichiers de configuration (`schemas/`). Incrément 2 (vue avec une table) terminé, en trois changements OpenSpec. Le premier, `captures-images`, est terminé et archivé (spécification `ui-snapshots`, delta de `continuous-integration`) ; il retient lavapipe sous Linux pour les captures d'images (`docs/essais/captures-images.md`). Le deuxième, `vue-table`, est terminé et archivé (spécifications `table-view`, `labels`, `value-formats`, deltas de `app-config`, `app-context`, `app-launch`, `config-schemas`, `continuous-integration`, `storage-benchmark` et `ui-snapshots`) : `app.json` au format 0.4 (langues, libellés, présentations, fenêtre), table de l'annuaire (tri, filtre, colonnes, formats), boîtes d'erreur, barre des avertissements, `ortelia [chemin]`. Le troisième, `etat-de-session`, est terminé et archivé (spécification `session-state`, deltas de `table-view` et `app-launch`) : il enregistre à la fermeture la taille de la fenêtre et la disposition de la table dans `app.session.json`, à côté de `app.json`, et la restaure à l'ouverture. Incrément 3 (split et panneau de propriétés en lecture seule) terminé, en trois changements OpenSpec. Le premier, `conteneur-split`, est terminé et archivé (spécification `window-layout`, deltas de `app-config`, `session-state`, `app-launch`, `config-schemas` et `ui-snapshots`) : essai S3 (`docs/essais/s3-conteneurs.md`, egui_tiles retenu), `app.json` au format 0.5 (container `Split`, widget `Empty`), table de l'annuaire à gauche et vue vide à droite, parts des splits dans l'état de session. Le deuxième, `formulaire`, est terminé et archivé (spécifications `grid-layout` et `form-view`, deltas de `app-config`, `app-launch`, `config-schemas`, `labels`, `ui-snapshots` et `window-layout`) : `app.json` au format 0.6 (formulaire `form` d'une présentation, éléments `Field`, `Group`, `Separator` et `Text`, huit widgets de champ, widget de vue `Form`), grille en flux dans la présentation, formulaire résolu par classe ou déduit du modèle, dessiné en lecture seule ; la vue de droite de l'annuaire montre le formulaire vide de `Personne`. Le troisième, `broker-selection`, est terminé et archivé (spécification `event-broker`, deltas de `app-config`, `config-schemas`, `form-view`, `session-state`, `table-view` et `ui-snapshots`) : `app.json` au format 0.7 (la vue n'a plus que son identifiant et son widget, qui porte `data` et ses canaux ; canaux `channels`, `send` et `receive` ; classe facultative du widget `Form`), broker d'événements sans état dans la présentation, sélection dans la table (clic, Ctrl+clic, Maj+clic, flèches), formulaire qui montre l'objet sélectionné ; dans l'annuaire, un clic sur une personne l'affiche dans le formulaire. Incrément 4 (choix de la langue) terminé, en deux changements OpenSpec. Le premier, `choix-langue`, est terminé et archivé (spécifications `ui-language` et `ui-texts`, deltas de `app-config`, `app-launch`, `labels`, `session-state` et `ui-snapshots`) : `app.json` au format 0.8 (titre de la fenêtre en clé de libellé), une seule langue courante (choix enregistré dans `app.session.json`, sinon langue du système, sinon la première de `languages`), menu « Affichage > Langue » et changement de langue à chaud, textes d'Ortelia par Fluent (catalogues français et anglais), journal en anglais. Le second, `messages-traduits`, est terminé et archivé (spécification `error-messages`, delta de `ui-texts`) : les erreurs, avertissements et diagnostics de la configuration, des modèles, des données et du système donnent un identifiant et des paramètres (`ToUserMessage`), rendus dans la langue courante par la présentation ; erreurs JSON reconnues par les phrases de serde (`JsonError`), erreurs système par leur genre, boîte d'erreur d'ouverture traduite ; journal et sortie d'erreur en anglais. Incrément 5 (éditer et enregistrer) terminé, en deux changements OpenSpec. Le premier, `edition-formulaire`, est terminé et archivé (spécifications `form-editing` et `date-picker`, deltas de `form-view`, `value-formats`, `ui-texts` et `ui-snapshots`) : le formulaire édite une copie de travail de l'objet montré (valeurs changées seulement, saisie d'un nombre ou d'une date gardée en texte et lue au départ du champ), boutons Appliquer et Annuler sous le formulaire, une transaction du Document par Appliquer et la table recalculée, lecture des textes saisis (`ValueFormat::read`, motifs de date réversibles), calendrier propre à Ortelia dans la langue courante, boîte « Modifications non appliquées » quand la sélection change avec une copie modifiée. Le second, `enregistrement`, est terminé et archivé (spécifications `data-saving` et `unsaved-changes`, deltas de `ui-texts` et `ui-snapshots`) : écriture JSON en flux symétrique de la lecture (indentée, une clé par ligne, ordre du modèle) par un fichier temporaire renommé (`ortelia_service::fs::write_atomically`, partagé avec l'état de session), révision enregistrée de chaque source et sources modifiées déduites du journal du Document (`AppContext::modified_sources`, `AppContext::save`), menu « Fichier » (Enregistrer, Ctrl+S ; Quitter), boîte « Enregistrement impossible », astérisque devant le titre de la fenêtre, boîte « Modifications non enregistrées » à la fermeture. Incrément 6 (arbre) terminé, en un changement OpenSpec, `arbre` (spécifications `tree-view` et `object-labels`, deltas de `app-config`, `config-schemas`, `labels`, `session-state`, `ui-snapshots`, `ui-texts` et `window-layout`) : `app.json` au format 0.9 (libellé `label` et enfants `tree` d'une présentation, widget `Tree` de `data`, `expandLevels`, `send` et `receive`), libellé d'un objet préparé par classe (module `object_label`), arbre aux lignes visibles recalculées à chaque révision ou pliage (module `tree`), sélection partagée avec la table (module `selection`), dessin en table d'une colonne ; dans l'annuaire, le split `general` met l'arbre à gauche de la table et du formulaire, et les trois se suivent. L'application 1 est terminée. Incrément 7 (métamodèle décrit avec lui-même) terminé, en un changement OpenSpec, `metamodele` (deltas de `metamodel`, `app-config` et `config-schemas`) : fichiers de modèle au format 0.2 (littéraux d'un énuméré en objets, plus de `baseType` sur un énuméré, sévérité d'une contrainte `ERROR`, `WARNING` ou `INFO`), `app.json` au format 0.10, clé `$schema` refusée dans les deux, schémas associés aux fichiers par leur nom (`.vscode/settings.json`) ; le métamodèle se compile, les trois fichiers de modèle des exemples se lisent, s'écrivent et se relisent comme ses données, et un test le garde conforme au schéma des fichiers de modèle. Incrément 8 (ajouter et supprimer une personne) terminé, en un changement OpenSpec, `actions` (spécification `actions`, deltas de `app-config`, `config-schemas`, `labels`, `form-editing`, `data-saving`, `ui-texts` et `ui-snapshots`) : `app.json` au format 0.11 (liste `actions` d'actions `Create` et `Delete`, polymorphes par `_type_`, avec libellé et raccourci ; citées par le bandeau `toolbar` et le menu `contextMenu` d'une table, et par le menu `contextMenu` d'un arbre), applicabilité et cible déduites par la présentation de la définition et de la sélection (module `actions`), création en une transaction (filtre effacé, parent déplié, objet créé sélectionné et montré), suppression après une boîte de confirmation, objet qui prend la place sélectionné, menu contextuel calculé pour la sélection du clic droit, raccourcis lus quand la table ou l'arbre a le focus, avant Ctrl+S, source vidée quand l'objet qui tient sa branche est supprimé ; dans l'annuaire, `ajouter-personne` (Ctrl+N) et `supprimer-personne` (Suppr) dans le bandeau et le menu de la table et dans le menu de l'arbre. Incrément 9 (lisibilité de l'arbre et du formulaire) en cours, en deux changements OpenSpec. Le premier, `libelles-et-descripteurs`, est terminé et archivé (spécifications `class-presentations` et `model-editor`, deltas de `app-config`, `config-schemas`, `form-editing`, `form-view`, `labels`, `object-labels`, `table-view`, `tree-view` et `ui-snapshots`) : `app.json` au format 0.12, chaque section d'une présentation (libellé, table, formulaire, arbre) prise à la classe la plus proche qui la déclare, libellé par gabarit (`text`, vérifié à l'ouverture dans chaque langue), descripteurs de propriété `features` hérités attribut par attribut (champ non modifiable, valeurs montrées et saisies par un texte), `examples/model-editor/app.json` (éditeur de modèles construit sans code). Le second, `icones`, est à venir.


## Documents

| Fichier | Contenu |
|---|---|
| `docs/feuille-de-route.md` | Vue d'ensemble : socle (terminé), applications jalons, métamodèle décrit avec lui-même (incrément 7), pistes après l'application 2 (mode design, globe 3D en bibliothèque séparée…) |
| `docs/feuille-de-route-annuaire.md` | Application 1 « Annuaire des personnes » : incréments 1 à 6 (terminés) et 8 (ajouter et supprimer une personne, terminé) |
| `docs/feuille-de-route-editeur-modeles.md` | Application 2 « Éditeur de modèles » : incréments 9 à 12 (lisibilité de l'arbre et du formulaire, références non contenantes, fichiers et validation, contraintes) ; l'éditeur sera inclus dans Ortelia pour le mode design |
| `docs/architecture-couches.md` | Couches, couche de présentation sans dépendance UI, interfaces egui / GPUI interchangeables (D25–D27) ; lecture des données : lecteur de format, correspondance, constructeur, fragment greffé sur sa branche (D28–D30) ; Document seul à modifier le Store (D31) ; racine et sources de `app.json` (D32) ; broker d'événements à canaux nommés, vue conteneur de son widget, formulaires déclarés par classe (D33–D35) ; langue courante unique et textes d'Ortelia par Fluent, journal en anglais (D36–D37) ; messages des couches basses par identifiant et paramètres (D38) ; copie de travail d'un formulaire et boîte des modifications non appliquées (D39) ; écriture des données et révision enregistrée par source (D40) ; libellé d'un objet préparé par classe, arbre aux lignes visibles recalculées à la révision et dessiné comme une table d'une colonne (D41–D42) ; métamodèle décrit avec lui-même, littéraux en objets et garde par le schéma, pas de `$schema` dans les fichiers (D43–D44) ; actions déclarées et citées par les widgets, applicabilité et cible déduites par la présentation, exécution par `AppState`, source vidée par la suppression de l'objet qui la tient (D45–D46) ; présentation d'une classe : sections héritées chacune de la classe la plus proche qui la déclare, gabarit d'un libellé vérifié à l'ouverture, descripteurs de propriété hérités attribut par attribut (champ non modifiable, valeurs montrées et saisies par un texte) (D47) |
| `examples/annuaire/` | Application 1 : `app.json` (format 0.12 : modèle, langues `fr` et `en`, libellés, titre de la fenêtre `annuaire.titre`, racine `Racine`, source `personnes` de cible `/annuaire/personnes`, canal `personne`, présentations de `Racine` et de `Annuaire` (enfants de l'arbre) et de `Personne` (libellé `nom`, table et formulaire), fenêtre partagée par le split `general` entre la vue arbre `arbre`, depuis la racine, deux niveaux dépliés, et le split `principal` de la vue table `personnes` et de la vue formulaire `proprietes` ; l'arbre et la table envoient leur sélection sur le canal `personne` et le reçoivent, le formulaire le reçoit ; actions `ajouter-personne` (`Create` d'une personne dans l'annuaire, Ctrl+N) et `supprimer-personne` (`Delete` de personnes, Suppr), dans le bandeau et le menu contextuel de la table et dans le menu contextuel de l'arbre), `annuaire.model.json` (format 0.2), `personnes.json` (10 personnes, dans la forme qu'écrit Ortelia) |
| `schemas/` | JSON Schema (draft 7) de `app.json` et des `*.model.json`, générés par `cargo xtask gen-schemas` ; associés aux fichiers par leur nom dans `.vscode/settings.json` |
| `examples/model-editor/metamodel.model.json` | Métamodèle décrit avec lui-même (format 0.2, racine `Model`) : décrit exactement le format des fichiers de modèle, et les trois fichiers de modèle des exemples se lisent comme ses données (application 2) |
| `examples/model-editor/app.json` | Application 2 « Éditeur de modèles » (format 0.12) : modèle `metamodel.model.json`, racine `Model`, source `modele` qui lit `../annuaire/annuaire.model.json` à la racine, langues `fr` et `en` ; split `general` entre la vue arbre `arbre` (depuis la racine, deux niveaux dépliés, sélection envoyée sur le canal `selection`) et la vue formulaire `proprietes` sans classe (formulaire déduit de la classe de l'objet montré) ; un gabarit de libellé par classe nommée (`Classe : {name}`, `Attribut {name} : {type}`…), `name` pour un littéral ; descripteurs : `Model.formatVersion` non modifiable, `Feature.upperBound` de valeur -1 montrée `*` ; une action `Create` par référence de contenance et une `Delete` sans classe, dans le menu contextuel de l'arbre |
| `docs/essais/s1-stockage.md` | Essai S1 : conditions, mesures des deux Stores comparés, analyse, seuils et choix du Store |
| `docs/essais/s3-conteneurs.md` | Essai S3 : egui_tiles pour les conteneurs de la fenêtre, critères et tests qui les vérifient, écarts rencontrés, choix d'egui_tiles |
| `docs/essais/captures-images.md` | Essai des captures d'images : quatre configurations de la CI, pixels fautifs par seuil, choix de lavapipe sous Linux (`ubuntu-26.04`) |
| `examples/reseau-meteo/` | Essai S1 : modèle d'essai `reseau.model.json` (réseau de stations météo, profondeur 4, listes polymorphes, zones découpées en mailles) et petit fichier conforme `reseau-exemple.json` |

`docs/cadrage-prive/` contient des notes de conception privées : ne jamais le versionner, ne jamais citer son contenu dans un fichier versionné.

## Workspace Cargo

```
Cargo.toml              workspace virtuel : versions, dépendances et lints communs
Cargo.lock              versionné (application)
rust-toolchain.toml     version de Rust fixée (1.99), avec rustfmt et clippy
.cargo/config.toml      alias `cargo xtask`
crates/
  ortelia-model/        couche 0 : métamodèle, stockage dynamique (Store), Document, constructeur
  ortelia-config/       couche 1 : format de app.json, vérification contre le modèle
  ortelia-expr/         couche 1 : expressions
  ortelia-service/      couche 2 : ouverture d'une application, sources (lecteur JSON), plus tard tâches de fond et plugins
  ortelia-presentation/ couche 3 : view-models, logique d'affichage
  ortelia-ui-egui/      couche 4 : dessin egui
  ortelia/              couche 5 : exécutable (ligne de commande, journalisation)
xtask/                  outil du dépôt : vérification des couches, générateur de données d'essai, JSON Schema, tableau de couverture
schemas/                JSON Schema générés (versionnés)
```

- Une crate hérite des réglages communs (`version.workspace = true`, `[lints] workspace = true`…) et déclare ses dépendances par `nom.workspace = true` : les versions ne s'écrivent que dans le `Cargo.toml` racine.
- `unsafe_code = "deny"` pour tout le workspace : une exception éventuelle s'écrit localement avec `#![allow(unsafe_code)]`.
- Pour changer de version de Rust : modifier `rust-toolchain.toml` et `rust-version` dans un même commit.

## JSON Schema des fichiers de configuration

- `cargo xtask gen-schemas` écrit `schemas/app.schema.json` et `schemas/model.schema.json`, générés par schemars depuis les types serde qui lisent ces fichiers (`AppFile`, `ModelFile`). Après toute modification de ces types, le relancer et versionner le résultat.
- `cargo xtask gen-schemas --check` compare sans écrire : code 1 en citant le fichier périmé, 0 sinon. La CI (Linux) et `tools/check.sh` le lancent.
- Les dérivations `JsonSchema` sont derrière la feature `json-schema` de `ortelia-model` et `ortelia-config`, que seul `xtask` active : l'exécutable est compilé sans schemars (`cargo tree -p ortelia -i schemars` ne le trouve pas).
- Les commentaires de doc (`///`) des types de fichiers deviennent les descriptions des schémas, montrées par l'éditeur : les écrire pour l'utilisateur, et mettre les détails d'implémentation en commentaires `//`.
- Les fichiers ne désignent pas leur schéma : `app.json` et les `*.model.json` refusent la clé `$schema`. Dans le dépôt, `.vscode/settings.json` (`json.schemas`) associe tout `app.json` à `schemas/app.schema.json` et tout `*.model.json` à `schemas/model.schema.json` ; hors du dépôt, l'utilisateur fait la même association dans les réglages de son éditeur.
- Le métamodèle (`examples/model-editor/metamodel.model.json`) décrit exactement le format des fichiers de modèle : un test de `ortelia-model` (`tests/metamodel_schema.rs`) le compare à `schemas/model.schema.json` (mêmes clés par classe, hérités compris ; clé obligatoire pour une borne inférieure de 1 ; liste pour une référence multiple ; une nouvelle définition d'objet du schéma doit avoir sa classe). Un changement des types de `ortelia-model::metamodel::file` se reporte donc dans le métamodèle, après `cargo xtask gen-schemas`.

## Langue et textes d'Ortelia

- Une seule langue courante, l'une des `languages` de `app.json` : libellés, textes d'Ortelia et conventions des valeurs (module `language` de `ortelia-presentation`). Changée par l'intention `SetLanguage`, depuis le menu « Affichage > Langue ».
- Seul l'exécutable lit les langues du système (`sys-locale`, dans `crates/ortelia/src/main.rs`) et les passe à `AppState::open_with_session(chemin, langues)`, en journalisant `system languages` et `current language`. `AppState::open` n'en reçoit aucune : les tests, les captures et `table-bench` s'ouvrent dans la première langue, quel que soit le poste.
- Les textes propres à Ortelia (boîtes, filtre, barre d'état, menu, cadres des avertissements) sont des messages Fluent : `crates/ortelia-presentation/locales/fr/ui.ftl` et `en/ui.ftl`, inclus dans l'exécutable, et l'enum `Message` du module `texts`. Un nouveau message s'ajoute dans les deux catalogues, avec les mêmes paramètres, dans `Message` (`id`, `args`) et dans `Message::samples` (tests) : les tests de `texts` échouent sinon. Aucun texte affiché n'est écrit en dur dans le code.
- Les erreurs, avertissements et diagnostics des couches basses implémentent `ToUserMessage` (module `message` de `ortelia-model`) : un identifiant et ses paramètres, rendus par `Catalog::user_text`. Leurs messages sont dans `locales/<langue>/config.ftl`, `model.ftl`, `data.ftl` et `system.ftl`. Une nouvelle variante demande : son bras dans `user_message()` (le `match` exhaustif l'impose), un exemple dans les exemples de sa crate (`message::samples()` de `ortelia-model` et de `ortelia-config`, `message_samples()` de `ortelia-service`, derrière la feature `test-support`), et son message dans les deux langues. Le test de couverture de `texts` échoue si un exemple n'a pas son message, avec les mêmes paramètres, ou si un message ne sert à aucun exemple ; il ne voit pas une variante sans exemple. Le `Display` anglais reste le texte du journal et ne cite jamais une valeur des données. Seuls les séparateurs des listes de noms techniques (`` `a`, `b` ``, et ` -> ` d'un cycle d'héritage) sont écrits dans le code, communs aux deux langues.
- Français pour une langue courante française (`fr`, `fr-CA`…), anglais pour toute autre. Le journal, la sortie d'erreur et la ligne de commande restent en anglais.

## Lancer Ortelia

```bash
ortelia [chemin]
```

- `chemin` : un dossier qui contient un `app.json`, ou le fichier `app.json` lui-même ; sans argument, le `app.json` du dossier courant. `tools/launch.sh` (skill `/lancer`) ouvre `examples/annuaire` par défaut, et `tools/launch.sh -- <chemin>` une autre application (chemin relatif à la racine du dépôt).
- Une application qui ne s'ouvre pas affiche ses erreurs dans une boîte (bouton « Quitter »), les écrit sur la sortie d'erreur et dans le journal, et le code de sortie est 1.
- État de session : à la fermeture normale de la fenêtre, la taille de la fenêtre (ni maximisée, ni en plein écran ; suivie à partir de la première action de l'utilisateur dans la fenêtre, pour ne pas retenir une taille provisoire), pour chaque table l'ordre et la largeur des colonnes, le tri et le filtre, les parts de chaque split, et la langue si l'utilisateur l'a choisie dans le menu (clé `language`) sont écrits dans le fichier d'état, à côté du fichier de l'application : `app.session.json` pour `app.json` (`.json` devient `.session.json`). Il est restauré à l'ouverture suivante ; `app.json` n'est jamais écrit. Les fichiers `*.session.json` sont ignorés par git ; supprimer `app.session.json` ramène la disposition de `app.json`. Format, lecture et écriture : module `session` de `ortelia-presentation`.
- Enregistrement : « Fichier > Enregistrer » (Ctrl+S) réécrit les fichiers des sources modifiées depuis leur lecture, dans la forme d'Ortelia (indentée, une clé par ligne, ordre du modèle) ; la mise en page d'origine est perdue au premier enregistrement. Pour essayer sans toucher au dépôt, ouvrir une copie : `cp -r examples/annuaire ~/annuaire-copie && tools/launch.sh -- ~/annuaire-copie` (chemin hors du dépôt : absolu). Les tests qui enregistrent travaillent sur une copie dans un dossier temporaire.
- Éditeur de modèles : `tools/launch.sh -- examples/model-editor`. Il édite `examples/annuaire/annuaire.model.json` (source `../annuaire/annuaire.model.json`) : l'enregistrer depuis `examples/model-editor` réécrit ce fichier du dépôt dans la forme d'Ortelia. Pour essayer, ouvrir une copie de tout `examples`, où le chemin relatif reste valable : `cp -r examples ~/examples-copie && tools/launch.sh -- ~/examples-copie/model-editor`.

## Annuaire généré et mesure de la table

```bash
cargo xtask gen-data --model annuaire --count 100000 --out ~/annuaire-100k
cargo run --release -p ortelia-presentation --example table-bench -- ~/annuaire-100k
```

- `gen-data --model annuaire` écrit dans le dossier `--out` (créé au besoin) une application complète : `app.json` et `annuaire.model.json` recopiés de `examples/annuaire`, et `personnes.json` de `--count` personnes (noms accentués, particules, attributs facultatifs absents). `--seed` (1 par défaut) : mêmes options, mêmes fichiers.
- `table-bench` ouvre l'application, puis mesure le tri initial, le tri par `nom`, la préparation du filtre, le filtre `dup`, le dépliage de l'annuaire dans l'arbre (replié d'abord), et l'écriture de la première source dans un dossier temporaire (jamais dans son propre fichier), dans un tableau Markdown. Toujours en release ; seuils de la spécification : tri, filtre et dépliage sous 200 ms, préparation du filtre sous une seconde (dépliage de 100 000 personnes mesuré : moins d'une milliseconde dans WSL2) ; objectif de l'écriture : sous une seconde pour 100 000 personnes (mesuré : environ 40 ms dans WSL2). `cargo test` exécute son test sur `examples/annuaire`.
- Pour voir 50 000 personnes : `cargo xtask gen-data --model annuaire --count 50000 --out ~/annuaire-50k`, puis `tools/launch.sh --release -- ~/annuaire-50k`.

## Essai S1 : données générées et mesures

Générateur de fichiers conformes au modèle d'essai `examples/reseau-meteo/reseau.model.json` :

```bash
mkdir -p ~/s1
cargo xtask gen-data --size 10M --out ~/s1/reseau-10M.json
```

- `--size` (obligatoire) : taille visée, avec les suffixes `K`, `M` et `G` (puissances de 1024). Le fichier la dépasse de moins d'un objet.
- `--out` (obligatoire) : fichier à écrire.
- `--seed` (1 par défaut) : graine ; les mêmes options donnent un fichier identique, octet pour octet.
- `--text` (1.0 par défaut) : facteur sur la longueur des textes longs (`description`, `compte_rendu`, `texte`) ; à 0, ils sont omis (profil « numérique »).
- `--late-type` (0.0 par défaut) : part d'objets des listes polymorphes dont `_type_` vient après le premier attribut (ils passent par un arbre intermédiaire à la lecture).
- Les fichiers vont dans `~/s1/`, dans le système de fichiers Linux de WSL2, et jamais sous `/mnt/c` : le disque Windows y est lent (il fausserait les temps de chargement), et des fichiers de 500 Mo n'ont rien à faire dans le dépôt.

Programme de mesure (exemple `s1` de `ortelia-service`), toujours en compilation release :

```bash
cargo run --release -p ortelia-service --example s1 -- all ~/s1/reseau-10M.json
```

- `all <fichier> [--only floor,v0,store]` : lance chaque cas dans un processus à part (le programme se relance lui-même), pour que le pic de mémoire d'un cas ne fausse pas le suivant, puis affiche un tableau Markdown (une ligne par mesure et par implémentation). `--only floor,store` écarte V0, qui prend environ 11 fois la taille du fichier en mémoire.
- `case <floor|v0|store> <stream|buffer|count> <fichier>` : un seul cas, une ligne par mesure. `stats <fichier>` : nombre d'objets par classe.
- Implémentations : plancher (`IgnoredAny`, sans construction), V0 (`serde_json::Value`, point de repère), et le Store. Le second Store comparé par l'essai a été supprimé ; ses mesures restent dans `docs/essais/s1-stockage.md`. Mesures : C (chargement), M (mémoire, lue dans `/proc/self/status`, « non disponible » hors Linux), A (accès et navigation), E (modification) ; leur liste est dans `crates/ortelia-service/examples/s1/`.
- `cargo test` exécute aussi les tests de l'exemple, sur `examples/reseau-meteo/reseau-exemple.json`.

## Règles

### Langues

- Code, identifiants et commentaires du code : **anglais**.
- Spécifications et documents de conception : **français**.
- Interface d'Ortelia : français et anglais, au choix de l'utilisateur.

### Architecture

- Règle des couches (`docs/architecture-couches.md`) : `ortelia-model` ← `ortelia-config` / `ortelia-expr` ← `ortelia-service` ← `ortelia-presentation` ← `ortelia-ui-*` ← `ortelia`. Aucune crate sous `ortelia-ui-*` ne dépend d'egui ou de GPUI.
- Vérification : `cargo xtask check-layers` (depuis la racine, dans WSL2 avec `CARGO_TARGET_DIR=~/target/ortelia`, et dans la CI). Code 0 sans violation, 1 sinon. Elle signale :
  - une dépendance (normale, de développement ou de compilation) vers une crate du workspace de même niveau ou de niveau supérieur ;
  - une crate d'une couche qui dépend d'un outil (`xtask`) ;
  - une crate du workspace absente de la table des couches ;
  - une crate des couches 0 à 3 qui atteint, même indirectement, une bibliothèque d'interface (préfixes `egui`, `eframe`, `epaint`, `winit`, `gpui`), avec le chemin de dépendance.
- Table des couches : constantes `LAYERS`, `UI_CRATE_PREFIX` et `TOOLS` de `xtask/src/layers.rs`. Niveaux : 0 `ortelia-model` ; 1 `ortelia-config`, `ortelia-expr` ; 2 `ortelia-service` ; 3 `ortelia-presentation` ; 4 `ortelia-ui-*` ; 5 `ortelia`. Une nouvelle crate (`ortelia-plugin-sdk`…) doit y être ajoutée en même temps qu'au workspace.
- Toute la logique d'affichage (tri, filtre, formulaires générés, broker, intentions, formats, état de session, mode design) va dans `ortelia-presentation`, testée sans interface.
- Les formats de configuration doivent être descriptibles par le métamodèle : contenance, références par nom (`refersTo`), polymorphisme par `_type_`, pas de dictionnaires.

### Tests de l'interface

egui décrit chaque widget dans un arbre d'accessibilité (AccessKit) : l'interface se teste dans le processus de test, sans fenêtre ni GPU. Cinq niveaux :

| Niveau | Ce qu'il vérifie | Où |
|---|---|---|
| 1. Tests de `ortelia-presentation` | toute la logique d'affichage | tests unitaires, sans interface |
| 2. egui_kittest sans rendu | l'interface affiche le view-model ; les clics et les touches produisent les bonnes intentions | tests de `ortelia-ui-egui` (`Harness::new_eframe`, `get_by_label`) |
| 3. Captures d'images | le rendu réel, comparé à une image de référence | tests de capture de `ortelia-ui-egui` (`src/snapshot_tests.rs`, références dans `tests/snapshots/`), sous Linux avec lavapipe |
| 4. Test de fumée de l'exécutable | la vraie fenêtre s'ouvre et dessine sans erreur | `crates/ortelia/tests/smoke.rs` |
| 5. Test manuel | l'impression générale, la version Windows | WSLg (`/lancer`) ; bac à sable Windows (`/bac-a-sable`, ou `powershell -ExecutionPolicy Bypass -File tools\sandbox\test-windows.ps1` : exécutable de la CI pour la branche courante, annuaire copié dans `tools/sandbox/app`, bilan du journal et du fichier d'état ; vGPU désactivé car il fait planter wgpu) |

- Toute logique se teste dans `ortelia-presentation`.
- Les tests de l'interface, les captures d'images et `table-bench` ouvrent les applications par `AppState::open`, sans état de session : ils ne dépendent jamais d'un `app.session.json` laissé dans `examples/` par `/lancer`, et n'y écrivent rien. Seul l'exécutable utilise `AppState::open_with_session` ; les tests de l'état de session travaillent sur une copie de l'annuaire dans un dossier temporaire, comme le test de fumée.
- Chaque widget de `ortelia-ui-egui` a ses tests egui_kittest : affichage du view-model et, dès qu'il y a des intentions, traduction des interactions en intentions.
- Les tests de l'interface ne recalculent rien : ils vérifient ce qui est affiché et ce qui est émis.
- Test de fumée : marqué `#[ignore]` (il faut un affichage), donc absent de `cargo test`. Le lancer avec `cargo test -p ortelia --test smoke -- --ignored` : dans WSLg en local, sous `xvfb-run -a` dans la CI Linux. Il attend `main window shown` dans le journal (20 s au plus) puis vérifie qu'Ortelia n'y a écrit aucune ligne `ERROR` (les lignes relayées des bibliothèques tierces ne comptent pas).
- Les tests qui lancent l'exécutable sans argument (`crates/ortelia/tests/startup.rs`) ne tournent que sous Linux, sans affichage : sous Windows, la fenêtre s'ouvrirait vraiment.
- Captures d'images (egui_kittest, features `wgpu` et `snapshot`) : chaque capture rend l'interface à 640 × 400, échelle 1, thème sombre, et la compare à `tests/snapshots/<nom>.png`, versionnée. Elles ne sont comparées que sous Linux, avec lavapipe (rendu logiciel Vulkan de Mesa), où le rendu est identique entre WSL2 et le runner `ubuntu-26.04` de la CI (`docs/essais/captures-images.md`). Ailleurs, elles sont signalées comme ignorées. Dans WSL2, lavapipe vient du paquet `mesa-vulkan-drivers`, comme dans la CI, et la version de Mesa doit rester celle d'Ubuntu 26.04.
- Tolérances : `kittest.toml` à la racine (seuil par pixel 0,6, aucun pixel fautif ; sections `[windows]`, `[mac]`, `[linux]`, mais pas `[macos]`, qui fait échouer la lecture du fichier par egui_kittest). Un test vérifie que ce fichier est bien celui qu'egui_kittest utilise, et refuse un seuil au-delà de 0,6 ou plus de 10 pixels fautifs tolérés.
- Mettre à jour une référence, dans WSL2 :
  ```bash
  UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui      # remplace les références en échec
  UPDATE_SNAPSHOTS=force cargo test -p ortelia-ui-egui  # les remplace toutes (montée de version d'egui)
  ```
  Regarder la nouvelle image avant de la versionner. L'ancienne est gardée en `<nom>.old.png` et l'écart en `<nom>.diff.png`. Un échec écrit `<nom>.new.png`, plus `<nom>.diff.png` si la taille n'a pas changé. Ces trois sortes d'images sont ignorées par git. Après un échec dans la CI : `gh run download <id> -n snapshots-linux`. Si une capture échoue en local alors que la CI passe, ou l'inverse, comparer d'abord les versions de Mesa (`dpkg-query -W mesa-vulkan-drivers`).
- `tracing` met en cache l'intérêt de chaque point de journalisation : les tests qui vérifient un événement émis par du code que d'autres tests exécutent en parallèle sans subscriber doivent être sérialisés (voir `APP_TESTS` dans `ortelia-ui-egui`). Dans `ortelia-presentation`, `capture_log` installe d'abord un subscriber global qui ne garde rien et répond « parfois » à chaque point (`AskEachTime`, module `test_support`) : aucun point ne retient « jamais », et les tests qui capturent le journal se sérialisent seulement entre eux (`lock_log_tests`).

### Journalisation

- Seul l'exécutable `ortelia` initialise la journalisation (`crates/ortelia/src/logging.rs`) ; les bibliothèques n'utilisent que les macros de `tracing` (`info!`, `warn!`…).
- Un fichier par jour, `ortelia.<AAAA-MM-JJ>.log` (date UTC), 7 fichiers conservés au plus, horodatages UTC. Dossier :
  - Linux : `$XDG_STATE_HOME/ortelia/logs` (par défaut `~/.local/state/ortelia/logs`) ;
  - Windows : `%LOCALAPPDATA%\ortelia\logs` ;
  - `ORTELIA_LOG_DIR`, si elle est définie et non vide, remplace ce dossier.
- `ORTELIA_LOG` règle le niveau : `info` par défaut, `debug`, ou par crate (`ortelia_service=trace`, les autres crates restant en `info`). Une valeur invalide est ignorée, avec un avertissement dans le journal.
- Les avertissements et erreurs des bibliothèques qui passent par la crate `log` (eframe, wgpu…) sont relayés dans le même journal ; leurs messages `info` ne le sont pas.
- `--version` et `--help` ne journalisent rien. Si le dossier est inutilisable, un avertissement s'affiche sur la sortie d'erreur et l'application continue sans journal fichier. Les paniques sont journalisées au niveau `ERROR`.
- **Confidentialité** : jamais de valeur de donnée de l'utilisateur dans les journaux (contenu des fichiers chargés, valeurs saisies). Types, identifiants techniques, chemins de fichiers et compteurs sont permis.

### Style Rust

Le porteur du projet débute en Rust et connaît bien C, C++ et Java.
- Écrire un Rust idiomatique mais lisible : pas de généricité ni de macros superflues, et des commentaires sur ce qui n'est pas évident.
- Expliquer les choix par analogie avec C++ ou Java quand c'est utile.

### Documentation des bibliothèques

Toujours consulter **Context7** (serveur MCP déclaré dans `.mcp.json`) avant d'écrire du code qui utilise une bibliothèque. En particulier, egui 0.37 est plus récent que les connaissances du modèle et son API change à chaque version mineure.

## Méthode : OpenSpec

- Développement piloté par les spécifications avec **OpenSpec** 2.x (`npm install -g @fission-ai/openspec`), initialisé par `openspec init --tools claude --language "French (fr-FR)" --scope project --profile core`. Les skills sont dans `.claude/skills/` (copie dans `.agents/skills/`) ; `openspec update` les régénère.
- `openspec/config.yaml` déclare le français pour les artefacts, en gardant en anglais les titres structurels (`### Requirement:`, `#### Scenario:`) et les mots-clés `SHALL` / `MUST`. Il porte aussi le contexte du projet et des règles par artefact.
- Cycle d'un incrément : `/openspec-explore` (réfléchir), `/openspec-propose <nom>` (proposition, spécifications, conception, tâches, à faire valider), `/openspec-apply-change` (réaliser), `/openspec-archive-change` (fusionner dans `openspec/specs/`). Autres skills : `/openspec-update-change` (modifier les artefacts d'un changement), `/openspec-sync-specs` (fusionner sans archiver).
- Après une modification non triviale, et avant de la considérer terminée : `/code-review` sur le diff, puis `/simplify`, puis `/verifier`.

### Skills du projet

Dans `.claude/skills/`, à côté de ceux d'OpenSpec :

| Skill | Rôle |
|---|---|
| `/verifier` | les vérifications de la CI en local (`tools/check.sh`), avec un bilan : avant chaque commit ou push |
| `/lancer` | compiler et lancer Ortelia, pour le montrer ou pour vérifier qu'il démarre sans erreur (`tools/launch.sh`) |
| `/bac-a-sable` | tester l'exécutable Windows de la CI dans le bac à sable Windows |

Sous Windows, les deux scripts tournent dans WSL2 : `wsl -- bash -l tools/check.sh`.

## Git

- Branche `main`, dépôt public `https://github.com/VincentBonnafous31/ortelia` (remote `origin`).
- CI GitHub Actions (`.github/workflows/ci.yml`), à chaque poussée sur `main`, à chaque pull request vers `main` et à la demande :
  - job `checks`, sous Linux (image fixée `ubuntu-26.04`, pour les captures d'images) et Windows, tout en `--locked` : `cargo fmt --all --check` (Linux), `cargo clippy --workspace --all-targets --locked -- -D warnings`, installation du rendu logiciel (Linux : lavapipe, Xvfb, Mesa), `cargo test --workspace --locked` (captures d'images comprises sous Linux ; après un échec, leurs images forment l'artefact `snapshots-linux`, 30 jours), `cargo xtask check-layers`, `cargo xtask gen-schemas --check` (Linux), puis le test de fumée (Linux sous Xvfb, bloquant ; Windows non bloquant) ;
  - job `coverage`, sous Linux (`ubuntu-26.04`, avec lavapipe), non bloquant pour les autres jobs : couverture du code par les tests, mesurée par cargo-llvm-cov. Le tableau par crate (lignes, fonctions, régions des fichiers de `src/`, modules de tests compris) s'affiche dans le résumé de l'exécution ; le rapport HTML, par fichier et par ligne, est l'artefact `coverage-html` (30 jours). Pas de seuil pour l'instant.
  - job `binaries`, hors pull requests : compilation release, `ortelia --version`, puis artefacts `ortelia-linux-x86_64` et `ortelia-windows-x86_64` (30 jours), téléchargeables depuis la page de l'exécution (`gh run download <id>`). C'est la seule source de la version Windows.
  - Seul `main` enregistre le cache Cargo (`Swatinem/rust-cache`).
- Avant de pousser, lancer la même séquence en local : `tools/check.sh` (skill `/verifier`). Il vérifie aussi les lints propres à Windows (code réservé à Linux par `#[cfg]`, donc mort sous Windows) par Clippy pour la cible `x86_64-pc-windows-msvc`, sans édition de liens, donc sans les outils MSVC. La cible s'installe une fois : `rustup target add x86_64-pc-windows-msvc`.
- Couverture en local (dans WSL2), après une installation unique (`rustup component add llvm-tools` et `cargo install cargo-llvm-cov --locked`) :
  ```bash
  cargo llvm-cov --workspace --locked --no-report
  cargo llvm-cov report --json --summary-only --output-path ~/target/ortelia/coverage.json
  cargo xtask coverage ~/target/ortelia/coverage.json   # tableau Markdown par crate
  cargo llvm-cov report --html                          # détail dans $CARGO_TARGET_DIR/llvm-cov/html
  ```
- `gh` (GitHub CLI) est installé et connecté.
- Ne committer ou pousser que sur demande.

## Conventions egui 0.37

L'API d'egui change à chaque version mineure : vérifier dans Context7 ou dans les sources des crates (`~/.cargo/registry/src/*/egui-0.37.*`) plutôt que de supposer.

- Mode immédiat : l'interface est redessinée à chaque image par `eframe::App::ui(&mut self, ui, frame)` (et non plus `update(ctx)`). L'état vit dans l'application, pas dans les widgets.
- Panneaux : `egui::Panel::left(..)` / `Panel::bottom(..)` puis `CentralPanel`, tous affichés avec `.show(ui, ..)`. `SidePanel`, `TopBottomPanel` et `show_inside` sont obsolètes.
- Table : `egui_extras::TableBuilder`. `body.rows(..)` ne dessine que les lignes visibles (testé avec 50 000 lignes). egui mémorise les largeurs sous l'`id_salt` de la table et repart de `Column::initial` quand le nombre de colonnes change.
- Sélection dans une table (module `table`) : lignes cliquables par `TableBuilder::sense(Sense::click())` ; `row.set_selected(..)` avant les cellules de la ligne (le surlignage vaut pour les cellules ajoutées après), puis `row.response().clicked()` après elles. Les textes des cellules sont des `Label::selectable(false)` : un label sélectionnable capte le clic, pour la sélection de son texte, et la ligne ne le voit pas. Les modificateurs du clic se lisent avant que `TableBuilder::new` emprunte le `Ui` ; Ctrl est `modifiers.command`. Dans les tests, un modificateur se tient par `harness.event(Event::ModifiersChanged(..))` dans une image à part : `Node::click_modifiers` le relâche dans la même image, avant que l'interface le lise. Le texte d'une cellule est la valeur (`value()`) de son nœud d'accessibilité, non son libellé.
- Focus d'une table ou d'un arbre (module `rows`, partagé) : une zone focalisable qui ne sent pas les clics (`ui.interact(rect, id, Sense::focusable_noninteractive())`) est enregistrée à chaque image, sinon egui retire le focus à un identifiant qu'aucun widget n'utilise (`Focus::end_pass`) ; un clic sur une ligne lui donne le focus (`Memory::request_focus`). Tant qu'elle l'a, `Memory::set_focus_lock_filter(id, EventFilter { vertical_arrows: true, .. })` garde les flèches pour elle (sinon egui s'en sert pour passer le focus au widget voisin) ; le filtre ne prend effet qu'une image après la prise du focus. Défilement jusqu'à la ligne courante : `TableBuilder::scroll_to_row(row, None)`, une fois, quand le compteur `cursor_moves` de la présentation change.
- Arbre (module `tree`) : une table d'une colonne (`Column::remainder().clip(false)`, dans une `ScrollArea::horizontal` : la colonne prend au moins la largeur du plus long libellé des lignes dessinées, et un libellé trop long fait défiler l'arbre sur le côté au lieu d'être coupé), dont la cellule porte le retrait de la profondeur, le triangle (`⏷` déplié, `⏵` replié ; un bouton sans cadre, nommé `Replier` ou `Déplier` par `accessible_name`, ou une place vide de même largeur pour une feuille) et le libellé, un `Label::extend().selectable(false)`. Le bouton garde son clic : la ligne ne le voit pas, et le triangle émet `Toggle` sans sélection. Le double-clic d'une ligne (`Response::double_clicked`) émet aussi `Toggle`. L'arbre garde les quatre flèches (`Arrows::All` : `EventFilter { horizontal_arrows: true, vertical_arrows: true, .. }`). Il est dessiné dans un nœud de rôle `Tree` (`UiBuilder::accessibility_role`) : les tests y cherchent ses lignes (`get_by_role(Role::Tree).get_by_label("Dupont")`), car la table montre les mêmes noms. Dans un test, egui_kittest joue une image par événement, au pas de 0,25 s par défaut : un double-clic demande `with_step_dt(0.05)`, sinon les deux clics sont trop éloignés (0,3 s au plus).
- Conteneurs de la fenêtre : `egui_tiles` 0.18 (sans la feature `serde`), dans `ortelia-ui-egui` seulement (module `layout`). L'arbre `Tree<Pane>` est construit une fois, à l'ouverture, depuis la disposition de la présentation, qui reste la référence. `is_tile_draggable` renvoie faux et `simplification_options` renvoie `SimplificationOptions::OFF` (sinon egui_tiles fusionne deux splits imbriqués de même direction ou supprime un split d'un seul enfant). L'intention `SplitResized` n'est émise que si les parts d'egui_tiles diffèrent de celles de la présentation : egui_tiles signale un redimensionnement à chaque image tant que la séparation est tenue. Sa documentation n'est pas dans Context7 : lire les sources (`~/.cargo/registry/src/*/egui_tiles-0.18.*`).
- Formulaire (module `form`) : chaque cellule est dessinée dans un `Ui` enfant (`new_child`, qui ne réserve aucune place), et la place de toute la grille est réservée à la fin par `allocate_rect`, pour la zone de défilement. `TextEdit::horizontal_align` est obsolète : `align(Align2::..)`. Le formulaire est dans un nœud d'accessibilité de rôle `Form`, sans rectangle : les tests y cherchent ses widgets (`get_by_role(Role::Form).get_by_role_and_label(..)`), car les cases de la table portent le nom de leur colonne. Les boutons Appliquer et Annuler sont dans un `Panel::bottom` de la vue, hors de ce nœud.
- Saisie dans le formulaire : un `TextEdit` travaille sur une copie locale du texte que donne la présentation (`let mut text = value`), avec un `id_salt` stable (egui garde le curseur sous l'identifiant) ; `changed()` émet `Type` avec le nouveau texte, `lost_focus()` (aussi à Entrée sur une ligne) émet `Commit`. La présentation applique l'intention avant l'image suivante : la frappe ne saute pas. Les widgets sont désactivés sans objet (`add_enabled_ui`). Les intentions se construisent par les méthodes de `FormRef` (`type_intent`, `toggle_intent`, `choose_intent`…) : l'interface ne calcule pas la valeur suivante d'une case.
- Un bouton sans texte (le `📆` du calendrier) et l'entrée vide d'une liste se nomment pour l'accessibilité par `Response::accessible_name` : egui_kittest refuse un bouton ou une liste sans nom. Dans un test, un nœud sans rectangle (un bouton radio) se clique par `click_accesskit`.
- Calendrier (module `calendar`) : `egui::Popup::from_response(&bouton)` avec `open_bool`, dont l'état vient de la présentation ; l'interface émet `CloseCalendar` quand egui le met à faux (Échap). `PopupCloseBehavior::IgnoreClicks`, et le clic dehors est détecté à part (`layer_id_at` sous l'ordre `Foreground`) : sinon un clic dans la liste d'une `ComboBox` du calendrier, autre popup, le fermerait. Le `DatePickerButton` d'egui_extras est écarté : ses textes sont en anglais dans la bibliothèque. Glyphes des mois voisins : `⏴`, `⏵`.
- Actions (module `actions`, `ViewActions`) : le bandeau d'une table est dessiné sur la ligne du filtre, avant lui, dans un `ui.horizontal_wrapped` (dans une vue étroite, un bouton qui ne tient pas passe à la ligne au lieu d'être coupé, et le filtre suit) ; un bouton grisé est un `ui.add_enabled(false, ..)`, son raccourci en infobulle. Le menu contextuel d'une ligne est calculé par la présentation pour la sélection que le clic droit va produire (`AppState::context_menu(view, Some(row))`), seulement au clic droit (`Response::secondary_clicked`) ou tant qu'il est ouvert (`context_menu_opened`), et attaché par `Response::context_menu` seulement s'il n'est pas vide : aucun menu vide ne s'ouvre. Le clic droit émet aussi `ContextClick` ; une zone `Sense::click()` sous les lignes porte le menu hors des lignes (`row` à `None`). Une entrée est un `Button::new(..).shortcut_text(..)` : son nom d'accessibilité est `Supprimer Suppr`. Dans un test, `Node::click_secondary`, puis deux images avant de chercher le menu.
- Raccourcis des actions : lus dans `draw_main_window` avant Ctrl+S, pour la table ou l'arbre dont la zone de focus a le focus (`table::focus_id(view)`, `tree::focus_id(view)`), et pas pendant une boîte ; `AppState::shortcuts(view)` les donne du plus précis au moins précis, car `consume_shortcut` ignore la Maj et l'Alt en trop (`Modifiers::matches_logically` : `Delete` est aussi pris par Maj+Suppr). Un champ de saisie qui a le focus ne déclenche rien. La traduction en `KeyboardShortcut` passe par `Key::from_name` (`A`, `7`, `F4`), Ctrl étant `Modifiers::COMMAND`.
- Pour un test d'interface qui dure plusieurs images (plusieurs caractères tapés), `dispatcher_of` (module `tests`) applique les intentions après chaque image ; `recorder_of` les enregistre seulement.
- `egui::Id::new` est obsolète : `Id::unique` pour un identifiant global (table, arbre des tuiles).
- Les polices emoji et symboles (⏷, 📆…) ne sont plus incluses par défaut : activer la feature `monochrome_emoji_fonts` de la crate `egui`, sinon elles s'affichent en carrés vides sous Linux/WSL. Même avec elle, certains symboles manquent (`▲`, `▼`) et egui_kittest panique sur un glyphe absent : vérifier la police (`fc-query` sur les polices de `epaint_default_fonts`). Les indicateurs de tri sont `⏶` et `⏷`.
- Décorations de fenêtre natives ; titre initial via `ViewportBuilder::with_title`. Après un changement de langue, `ctx.send_viewport_cmd(ViewportCommand::Title(..))`, une fois par changement (`TitleTracker` du module `menu`) ; dans un test, les commandes de la dernière image se lisent dans `harness.output().viewport_output`.
- Barre de menus (module `menu`) : `egui::Panel::top(..)` avec `egui::MenuBar::new().ui(..)`, dessiné avant les autres panneaux. Dans un menu, `ui.menu_button` donne un sous-menu, ouvert au survol ou au clic (un `Node::click` suffit dans egui_kittest) ; `ui.close()` ferme tout le menu. Elle décale le contenu de la fenêtre : les tests lisent les positions dans les rectangles des nœuds, jamais en partant du haut de la fenêtre.
- Menu « Fichier » : une entrée avec raccourci est un `egui::Button::new(..).shortcut_text("Ctrl+S")`, ajouté par `ui.add_enabled(..)` ; son nom d'accessibilité est `Enregistrer Ctrl+S`. Le raccourci se lit hors du menu, une fois par image, par `ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::S)))`, seulement si l'entrée est active ; dans un test, `harness.key_press_modifiers(Modifiers::COMMAND, Key::S)`.
- Fermeture interceptée (`OrteliaApp::intercept_close`) : au début de l'image, si `ctx.input(|i| i.viewport().close_requested())` sans `close_sent` et avec des modifications non enregistrées, envoyer `ViewportCommand::CancelClose` et émettre `RequestClose`. Une fermeture demandée par la présentation (`ViewportCommand::Close`, `close_sent`) n'est jamais annulée. Dans un test, la demande du système s'injecte par `harness.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close)`.
