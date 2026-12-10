# Tâches : boîte de choix dans le modèle

## 1. Format 0.21 et enfants d'arbre par chemin (ortelia-config)

- [x] 1.1 `APP_FORMAT_VERSION` à `0.21` et `formatVersion` à `0.21` dans `examples/annuaire/app.json`, `examples/model-editor/app.json` et tous les tests qui citent `0.20` ; `TreeChildDef { path, inline, when }` à la place de `{ reference }`, et clé `reference` renommée en `path` dans les deux exemples et dans les tests ; un seul maillon pour l'instant, même sens qu'avant ; tests « Ancienne version » (`0.20` refusé) et « Ancienne clé » (`reference` refusée) ; `cargo test --workspace` au vert.
- [x] 1.2 Chemin d'un enfant à plusieurs maillons (références de la classe atteinte, toutes simples sauf la dernière), `inline` et `when` vérifiés (D134 ; `when` par `check_condition`, erreur située `tree.children[n].when`) ; `CheckedPresentation::tree` en `Vec<CheckedTreeChild>`, et `tree_children` qui rend le maillon de chaque enfant ; tests « Liste avant le dernier maillon », « Héritage déroulé », « Condition sur une propriété absente », et les scénarios existants de « Enfants d'un arbre vérifiés ».
- [x] 1.3 Enfants d'un arbre de la fenêtre limités aux références de contenance d'un maillon, sans `inline` ni `when` (D135) : erreur `ConfigError::WindowTreeChild { view, class, path }`, avec son message dans `config.ftl` (français et anglais) et son exemple dans `message::samples()` ; erreur « enfant non contenant » d'une présentation retirée ; tests « Héritage déroulé dans l'arbre de la fenêtre », « Enfant d'arbre non contenant » et « Enfant non contenant dans un jeu de choix » ; test de couverture des messages au vert.

## 2. Jeux de présentations (ortelia-config, puis ortelia-presentation)

- [x] 2.1 `presentationSets` (`name`, `extends`, `presentations`) lus et vérifiés (D132) : noms uniques, parent connu, pas de cycle, présentations de chaque jeu vérifiées comme celles du jeu par défaut, une présentation par classe et par jeu ; erreurs avec leurs messages et leurs exemples ; tests « Parent inconnu », « Cycle de parents », « Nom en double » et « Même classe dans deux jeux ».
- [x] 2.2 Recherche des sections et des descripteurs par jeu (`nearest_section` sur la chaîne des jeux, le jeu avant la classe ; accesseurs avec un `SetId`) ; tests de `ortelia-config` « Jeu avant classe », « Section prise au jeu parent », « Descripteur pris au jeu parent » et « Jeu dérivé d'un jeu nommé ».
- [x] 2.3 Clé `presentations` des widgets `Tree`, `Table` et `Form`, vérifiée (D133), et jeu de chaque vue passé à ses libellés, icônes, colonnes, formulaires, descripteurs, enfants et listes des références, gardé au changement de langue ; tests de `ortelia-presentation` « Formulaire d'un autre jeu », « Arbre d'un jeu nommé » et « Jeu inconnu » ; les tests existants de l'arbre, de la table et du formulaire restent au vert.
- [x] 2.4 `cargo xtask gen-schemas`, puis test du schéma « Enfant d'arbre dans le schéma » ; la clé `presentations` des widgets et `presentationSets` décrits.

## 3. Sélecteurs et descripteurs (ortelia-config)

- [x] 3.1 `choosers` lus et vérifiés (D136) : identifiant unique, jeu connu, source (`.`, `..`, `/` ou chemin de références simples de contenance), classes choisissables et leurs conditions, `result` `Path` ou `Objects` ; erreurs avec leurs messages et leurs exemples ; tests « Identifiant en double », « Forme de réponse inconnue », « Source vers une liste », « Source relative inconnue », « Classe inconnue » et « Condition sur une propriété absente ».
- [x] 3.2 Descripteurs indexés par `Feature` (attribut ou référence) avec `chooser` ; une entrée de référence n'a que `chooser` ; compatibilité `Path` (attribut texte) et `Objects` (référence non contenante simple, classes choisissables sous sa classe cible) ; tests « Référence avec un sélecteur », « Référence non modifiable », « Sélecteur inconnu », « Chemin pour une référence » et « Classe choisie hors de la cible », et les scénarios existants des descripteurs.
- [x] 3.3 `cargo xtask gen-schemas`, puis test du schéma « Sélecteur dans le schéma » (`choosers`, `chooser` d'un descripteur).

## 4. Arbre de choix et boîte (ortelia-presentation)

- [x] 4.1 Module `chooser` : lignes de l'arbre de choix (D137) depuis une source, enfants par chemin, `inline` avec arrêt d'un cycle, `when`, enfants déduits sans section, lignes identifiées par chemin et dépliées à part, libellés et icônes préparés par sélecteur dans son jeu ; tests sur une copie de `examples` dont la source `modele` lit `metamodel.model.json` : « Propriétés d'une classe », « Cible d'une référence non contenante », « Propriétés héritées », « Héritage cyclique », « Référence multiple non dépliée » et « Classe atteinte deux fois ».
- [x] 4.2 Lignes choisissables, sélection, état de « Choisir », double-clic et Annuler ; intentions `Intent::OpenChooser` (propriétaire : objet montré ou ligne) et `Intent::Chooser` (D138), boîte gardée par `AppState` et lue par `ChooserRef` ; tests « Chemin d'une comparaison », « Conteneur de l'objet montré », « Chemin absolu », « Attribut seul choisissable », « Référence simple », « Choisir grisé », « Double-clic sur un attribut » et « Annuler ».
- [x] 4.3 Valeur actuelle à l'ouverture (D138 : segments par identifiant, cible par ses conteneurs) ; tests « Chemin pointé retrouvé », « Chemin introuvable » et « Classe actuelle ».
- [x] 4.4 Réponse écrite par les intentions existantes du champ (`Type` puis `Commit` ; choix de la cible), dans la copie de travail ou le brouillon d'un contenu ; tests « Chemin à travers une référence », « Propriété héritée », « Classe choisie », « Chemin choisi puis appliqué » et « Même valeur ».
- [x] 4.5 Bouton de choix d'un champ (`FormRef::chooser(cell)`) : actif selon l'objet montré, la source du sélecteur, la lecture seule et la modifiabilité du champ ; tests « Chemin d'une comparaison » (bouton actif, texte modifiable), « Super-classe », « Formulaire sans objet » et « Source en lecture seule » de `form-view`.
- [x] 4.6 Messages Fluent `Choisir`, `Annuler` et `Choisir…` (anglais `Choose`, `Cancel`, `Choose…`) dans les deux `ui.ftl`, dans `Message`, dans `Message::samples` et dans `UiTexts` (D140) ; tests de `texts` au vert, et tests « Boîte en français » et « Boîte en anglais » (titre et boutons lus par la présentation).

## 5. Dessin (ortelia-ui-egui)

- [x] 5.1 Dessin d'une ligne d'arbre partagé (`NodeView`) entre l'arbre de la fenêtre et la boîte, sans changement visible : tests egui_kittest de l'arbre et captures existantes inchangés.
- [x] 5.2 Bouton `…` après le widget d'un champ et d'une ligne de contenu (D139), nommé `Choisir…`, désactivé selon la présentation ; largeur d'un champ de ligne qui compte le bouton ; tests egui_kittest « Clic sur le bouton » (intention émise pour le champ et la ligne) et bouton désactivé sans objet.
- [x] 5.3 Boîte modale (`egui::Modal`, egui 0.37) : titre, lignes dans une zone de défilement, « Choisir » et « Annuler » ; raccourcis des vues et de la fenêtre non lus tant qu'elle est ouverte ; tests egui_kittest « Lignes de la boîte », « Triangle d'une ligne », clic, double-clic, « Choisir », « Annuler », Échap, et Ctrl+S sans effet pendant la boîte.

## 6. Éditeur de modèles (examples/model-editor)

- [x] 6.1 Jeux `choix-propriete`, `choix-propriete-directe` et `choix-classe`, sélecteurs et descripteurs de l'éditeur (D141) ; tests de `model_editor_tests.rs` : « Propriétés d'un type de donnée », « Arbre de la fenêtre inchangé », « Chemin d'un cycle », « Attribut d'un `Unique` », « Super-classe choisie dans l'arbre » et « Package non choisissable ».
- [x] 6.2 Test « Chemin pointé choisi et enregistré » (critère « Fini quand ») : sur une copie de `examples`, chemin `pattern` choisi dans la boîte pour la comparaison de `facetteMotif`, appliqué, enregistré, fichier compilé avec ce chemin.
- [x] 6.3 Capture `model_editor_chooser` (boîte de la contrainte `facetteMotif` ouverte), produite dans WSL2 par `UPDATE_SNAPSHOTS=1` et regardée avant d'être versionnée ; les captures qui montrent un champ équipé d'un bouton (formulaire d'une classe, d'une référence, d'une contrainte) sont regardées et mises à jour.

## 7. Documentation

- [x] 7.1 `docs/feuille-de-route-editeur-modeles.md` : incrément 14 réécrit selon les décisions (jeux de présentations, sélecteurs, boîte de choix) avec son « Fini quand », marqué fait ; `docs/feuille-de-route.md` si l'incrément y figure.
- [x] 7.2 `docs/architecture-couches.md` : paragraphe des jeux de présentations et de la boîte de choix, décisions D132 à D142 ; `CLAUDE.md` : état de `boite-de-choix`, format 0.21 dans le tableau des documents et des exemples, conventions egui de la boîte et du bouton d'un champ.

## 8. Vérifications finales

- [x] 8.1 `openspec validate boite-de-choix --strict` (seule l'exigence « Présentations vérifiées contre le modèle », déjà trop longue dans la spécification principale, est signalée), puis `/code-review` sur le diff, `/simplify`, et `/verifier` (`tools/check.sh` : format, clippy Linux et Windows, tests, règle des couches, schémas, test de fumée) au vert.
- [x] 8.2 Test manuel dans WSLg (`tools/launch.sh -- ~/examples-copie/model-editor`) : chemin d'une condition et super-classe choisis dans la boîte, appliqués, enregistrés. Fait par l’utilisateur le 2026-12-10 ; ses retours : le chemin ne doit pas se saisir (8.3) ; les comparaisons selon le type de l’attribut (opérateurs, widget de la valeur, même type des deux chemins) vont à un changement à part.
- [x] 8.3 Chemin non modifiable (retour du test manuel) : un descripteur `editable: false` qui cite un sélecteur garde le bouton actif, la réponse écrite par `FormIntent::Chosen` ; chemins des conditions de l'éditeur en `editable: false` ; scénarios de `form-view`, `form-editing`, `object-chooser`, `model-editor` et `validation` (« Objet d'un contenu ») ajustés ; capture `model_editor_constraint` (chemins grisés) ; `/verifier` au vert.

## Workflow follow-up

- Archiver le changement après le test manuel de l'utilisateur et sa validation.
- Committer, pousser et ouvrir la PR sur demande ; l'utilisateur la fusionne.
