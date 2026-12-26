# Tâches : un seul nœud pour les icônes, avec leur table

## 1. Format 0.37 (`ortelia-config`, `ortelia-model`, `ortelia-service`)

- [x] 1.1 `IconsDef` et `AppFile.icons` obligatoire ; positions `icons.items[i]` (vérification, fichiers d'icônes de la configuration éditée) ; `ContentTableDef.objectIcon`, porté par le widget vérifié ; tests des scénarios d'`app-config` et d'`icons`
- [x] 1.2 Version du format, annuaire, contenu de départ d'une application neuve, applications d'essai des tests, `table-bench` et `xtask` ; classe `Icons` et `ContentTable.objectIcon` dans `app.model.json` ; `cargo xtask gen-schemas` ; table d'`app_schema.rs`
- [x] 1.3 Application de design (D340) : présentation d'`Icons`, sélecteur `icone`, action `nouvelles-icones`, libellés français et anglais (le test des libellés manquants les nomme)

## 2. Présentation (`ortelia-presentation`)

- [x] 2.1 `Images::of` avec le dossier de l'appelant ; `FormRef::row_icons` pour un objet du document ou du brouillon ; tests : image d'une ligne, fichier changé avant Appliquer, ligne ajoutée, classe sans icône, table sans l'option
- [x] 2.2 Identifiant donné par le fichier choisi (D339) ; tests : ligne neuve, identifiant déjà saisi, nom pris dans le document, nom pris par une autre ligne de la copie
- [x] 2.3 Tests de l'éditeur sur l'annuaire en mode design : nœud unique, table, ajout depuis la bibliothèque, renommage suivi par les présentations, suppression d'une icône citée, clic sur un problème d'icône, application neuve ; tests existants qui sélectionnaient une icône dans l'arbre, repris

## 3. Interface (`ortelia-ui-egui`)

- [x] 3.1 Colonne des images d'une table de contenu (D338) ; tests egui_kittest : image à gauche de la première cellule, en-têtes et cellules alignés, clic qui sélectionne, Tab qui passe
- [x] 3.2 Capture `design_icons` ; autres captures de la fenêtre de design changées par l'arbre, regardées une à une

## 4. Fin du changement

- [x] 4.1 Documents : `CLAUDE.md` (état, formats, conventions egui), `docs/architecture-couches.md` (D334 à D340), `docs/feuille-de-route.md` et `docs/feuille-de-route-annuaire-design.md` (quatre changements dans l'incrément des icônes)
- [x] 4.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier`
- [x] 4.3 Test manuel par l'utilisateur, sur une copie de l'annuaire en mode design : « Fini quand » de la proposition
