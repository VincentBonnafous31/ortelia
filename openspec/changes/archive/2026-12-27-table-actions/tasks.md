# Tâches : un seul nœud pour les actions, avec leur table

## 1. Format 0.42 (`ortelia-config`, `ortelia-model`, `ortelia-service`)

- [x] 1.1 `ActionsDef` et `AppFile.actions` obligatoire ; positions `actions.items[i]` ; version du format, annuaire, application de design (liste seulement), contenu de départ d'une application neuve, applications d'essai des tests, `table-bench` et `xtask` ; classe `Actions` dans `app.model.json` ; `cargo xtask gen-schemas` ; table d'`app_schema.rs` ; tests des scénarios d'`app-config`, de `config-schemas` et de `new-application`
- [x] 1.2 `ContentTableDef.columns` (D419) : résolution, erreurs et messages dans les deux langues, passe des formulaires de ligne ; classe et schéma ; tests des scénarios de vérification

## 2. Présentation (`ortelia-presentation`)

- [x] 2.1 `GridFor::Row` à propriétés absentes, tables à formulaire distinctes des tables à une ligne par objet (D420) ; colonnes choisies ; titre et texte sans autre réglage (D421) ; problèmes hors des colonnes ; tests des scénarios de `form-contents`, sur une application d'essai
- [x] 2.2 Module `menu_entries`, partagé avec la configuration d'une vue ; entrées retirées avec leur action à Appliquer (D422) ; tests : annuaire, menus vidés, séparateurs, bandeau d'un contenu en table, action remplacée, Annuler
- [x] 2.3 Application de design (D423) : icônes des genres, présentations, action `nouvelles-actions`, libellés ; tests de l'éditeur sur l'annuaire en mode design (scénarios d'`action-editor` et de `configuration-editor`) ; tests existants qui sélectionnaient une action dans l'arbre, repris

## 3. Interface (`ortelia-ui-egui`)

- [x] 3.1 Titre du formulaire de la ligne, genre en infobulle de l'icône ; tests egui_kittest : table, formulaire sous la table, saisie dans l'un et l'autre
- [x] 3.2 Capture `design_actions` ; autres captures de la fenêtre de design changées par l'arbre, regardées une à une

## 4. Fin du changement

- [x] 4.1 Documents : `CLAUDE.md` (état, formats, conventions egui), `docs/architecture-couches.md` (D418 à D423), `docs/feuille-de-route.md` et `docs/feuille-de-route-annuaire-design.md` (quatre changements dans l'incrément 23)
- [x] 4.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier`
- [x] 4.3 Test manuel par l'utilisateur, sur une copie de l'annuaire en mode design : « Fini quand » de la proposition
