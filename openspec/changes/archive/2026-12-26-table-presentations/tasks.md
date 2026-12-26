# Tâches : un seul nœud pour les présentations, avec la table des classes

## 1. Format 0.40 (`ortelia-config`, `ortelia-model`, `ortelia-service`)

- [x] 1.1 `PresentationsDef` et `AppFile.presentations` obligatoire ; positions `presentations.items[i]` ; clés `rowPer` et `prefill`, vérifiées ; messages français et anglais ; tests des scénarios d'`app-config`
- [x] 1.2 Version du format, annuaire, contenu de départ d'une application neuve, applications d'essai des tests, `table-bench` et `xtask` ; `app.model.json` ; `cargo xtask gen-schemas` ; `app_schema.rs`
- [x] 1.3 `Draft::graft` : copie d'un objet et de son contenu dans un brouillon ; tests

## 2. Présentation (`ortelia-presentation`)

- [x] 2.1 Copie préparée (D368) : objets vides, état non modifié, problèmes du document, objets sans contenu retirés à Appliquer, ligne gardée par sa cible ; tests
- [x] 2.2 Table à `rowPer` : ordre des lignes, colonnes de cases, boutons, formulaire de la ligne sélectionnée, objet reçu ; tests
- [x] 2.3 Module `prefill` (D371) : section héritée, d'un jeu parent, déduite ; tests
- [x] 2.4 Application de design (D373), libellés ; tests de l'éditeur sur l'annuaire, dont « Fini quand » ; tests existants qui sélectionnaient une présentation dans l'arbre, repris

## 3. Interface (`ortelia-ui-egui`)

- [x] 3.1 Cases, cellule de la classe et formulaire de la ligne (D372) ; tests egui_kittest
- [x] 3.2 Capture `design_presentations` ; autres captures changées, regardées une à une

## 4. Fin du changement

- [x] 4.1 Documents : `CLAUDE.md`, `docs/architecture-couches.md` (D366 à D373), feuilles de route
- [x] 4.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier`
- [x] 4.3 Test manuel par l'utilisateur, sur une copie de l'annuaire en mode design : « Fini quand » de la proposition
