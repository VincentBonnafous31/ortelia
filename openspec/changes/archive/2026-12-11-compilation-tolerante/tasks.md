# Tâches

## 1. Compilation tolérante (`ortelia-model`)

- [x] 1.1 Faire rendre à `compile` un `Compiled { model, errors }` : chaque passe pousse ses erreurs dans un `Vec` et continue selon la table de D3 ; `Model::compile` et `Model::load` rendent `Ok` sans erreur, sinon toutes les erreurs. Vérifier par les tests de `compile.rs` adaptés et les scénarios « Compilation tolérante » du delta `metamodel` (deux erreurs, attribut écarté, super-classe ignorée, cycle coupé, contrainte écartée, classe en double, pas d'erreur en cascade).
- [x] 1.2 Ajouter le site de chaque erreur (`Site`, clé en cause, D4) et une erreur par erreur de condition d'une contrainte ; tests : le site de chaque variante de `ModelError` désigne la bonne déclaration et la bonne clé, y compris dans une condition imbriquée.
- [x] 1.3 Lire tous les fichiers avant de compiler et rendre l'erreur de lecture de chacun (`Model::load` → `Vec<ModelLoadError>`) ; tests des scénarios « Erreurs de lecture de tous les fichiers ».
- [x] 1.4 Adapter `ortelia-service` (`OpenError::Model` à plusieurs erreurs, `user_messages`, `Display`) et la présentation ; test du scénario « Modèle à plusieurs erreurs » (`app-launch`) ; `cargo test --workspace` au vert.

## 2. Métamodèle intégré (`ortelia-model`, `ortelia-service`)

- [x] 2.1 Ajouter `metamodel::builtin` (`include_str!` du métamodèle, `BuiltinModel`, `by_name`), le champ `builtin` de `NamedModelFile`, les classes venues du métamodèle intégré dans `Model` (`Model::metamodel_class`) ; tests « Métamodèle intégré compilé » et « Classe homonyme d'un autre fichier ».
- [x] 2.2 Refuser le package `ortelia` dans un fichier qui n'est pas intégré (`ModelError::ReservedPackage`) et un modèle intégré cité deux fois (`BuiltinTwice`) ; messages dans `model.ftl` (français, anglais) et exemples de `message::samples()` ; tests « Package `ortelia` déclaré par une application », « Copie du métamodèle citée par son chemin » et test de couverture des textes au vert.
- [x] 2.3 Résoudre les noms réservés de `model.files` dans `AppContext::open_with` (`UnknownBuiltin` pour un nom inconnu, avec son message) ; tests du delta `app-config` (cité par son nom, nom inconnu, cité deux fois).
- [x] 2.4 Passer `examples/model-editor/app.json` à `ortelia:metamodel`, et les tests qui citent le métamodèle par son chemin dans `model.files` ; test « Métamodèle intégré cité » et scénarios d'ouverture de l'éditeur au vert ; captures inchangées.

## 3. Analyse du modèle du document (`ortelia-model`)

- [x] 3.1 Créer le module `analysis` : modèles reconnus par leur classe avec le parcours élagué (D6) ; tests « Modèle de l'éditeur reconnu », « Annuaire sans modèle » (aucun parcours) et « Classe homonyme d'une application ».
- [x] 3.2 Convertir un modèle du document en `ModelFile` avec ses `Origins` (D5), éléments incomplets omis ; dériver `PartialEq` sur les types de `metamodel::file` ; test d'égalité des trois exemples (`annuaire`, `reseau`, `metamodel`) lus comme données puis convertis, et test d'un attribut sans nom ni type omis.
- [x] 3.3 Compiler les modèles convertis et rattacher chaque erreur à son objet et à sa propriété (`analyze`, `ProblemKind::Compile`) ; tests des scénarios « Erreur de compilation située » (propriété déclarée deux fois, attribut multivalué, valeur par défaut, chemin d'une condition) sur un `Store` construit dans le test.
- [x] 3.4 Ajouter les problèmes de compilation au parcours de la validation, après ceux de chaque objet, sauf ceux de même propriété (`validate_with`) ; tests « La validation l'emporte » (super-classe introuvable, cycle, bornes, deux classes de même nom) et ordre des problèmes d'un objet.

## 4. Analyse dans la présentation (`ortelia-presentation`)

- [x] 4.1 Lancer l'analyse dans `ValidationState::refresh` à chaque révision, garder le modèle partiel (`AppState::analysis_model`), journaliser les nombres seulement ; tests « Erreur apparue après Appliquer », « Erreur corrigée », « Sans nouvelle révision » (compteur), « Deux erreurs à la fois », « Classe saine malgré une erreur », « Attribut créé sans nom ni type ».
- [x] 4.2 Vérifier l'affichage par les chemins existants : tests « Erreur montrée dans l'éditeur » (champ, bandeau, marques de l'arbre, barre d'état), « Message dans la langue courante », « Modèle fautif enregistré » (aucune boîte, fichier écrit).
- [x] 4.3 Tests du delta `model-editor` : « Modèles des exemples sans erreur de compilation » (annuaire, réseau météo, métamodèle), « Attribut qui redéclare un attribut hérité », « Motif invalide », « Classe cible sans identifiant », et « Métamodèle édité comme des données » (delta `metamodel`).
- [x] 4.4 Test d'interface (`ortelia-ui-egui`, egui_kittest) : dans l'éditeur, une propriété renommée en double puis appliquée encadre le champ `Nom` (description AccessKit = message de l'erreur) et marque la ligne de l'arbre.

## 5. Documentation

- [x] 5.1 Mettre à jour `CLAUDE.md` (métamodèle intégré et nom réservé `ortelia:metamodel`, analyse du modèle édité, état du projet) et `docs/feuille-de-route-annuaire-design.md` (incrément 15 : changement `compilation-tolerante`), et `docs/architecture-couches.md` (décisions de la conception : métamodèle intégré, compilation tolérante, analyse et problèmes de compilation) ; relire que les chemins et noms cités existent.

## 6. Vérifications

- [x] 6.1 `/code-review` sur le diff, puis `/simplify`.
- [x] 6.2 `/verifier` (`tools/check.sh` : format, Clippy Linux et Windows, tests, captures, règle des couches, schémas, test de fumée) au vert.

## Workflow follow-up

- Essai manuel dans l'éditeur (`/lancer` sur une copie de `examples/model-editor`) : propriété en double, chemin d'une condition après un renommage.
- Archiver le changement (`/openspec-archive-change`) après validation par le porteur du projet.
