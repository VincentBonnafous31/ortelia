# Tâches : des icônes dans les colonnes d'une table

## 1. Format 0.36 (`ortelia-config`, `ortelia-model`)

- [x] 1.1 `ColumnDef.icon` (`ColumnIconDef` : `ObjectIcon`, `ConditionalIcon`) et `ColumnDef.hideValue` ; vérification par `IconTable::check_section`, erreurs `EmptyColumnIcon` et `HiddenColumn`, positions sous `columns[i].icon` ; messages dans les deux `config.ftl` et exemples ; tests des scénarios d'`app-config` et d'`icons`
- [x] 1.2 Format 0.36 : version, annuaire, application de design, applications d'essai ; classes `ColumnIcon`, `ObjectIcon` et `ConditionalIcon`, `Column.icon` et `Column.hideValue` dans `app.model.json` ; `cargo xtask gen-schemas` ; table d'`app_schema.rs` ; libellés et descripteurs dans l'application de design (le test des libellés manquants les nomme)

## 2. Icônes des cellules (`ortelia-presentation`)

- [x] 2.1 Calcul d'une section `icon` partagé entre un objet et une colonne ; `CellIcons` par colonne ; `TableRef::cell` rend une `CellView` (icône, valeur, texte d'une valeur masquée) ; images des fichiers et catalogue donnés à `TableRef` ; tests : icône de l'objet, première règle, autre propriété, valeur modifiée, classe sans icône, table des problèmes
- [x] 2.2 Valeur masquée : texte de la cellule, booléen dans la langue courante, tri et filtre inchangés, alignement ; largeur par défaut augmentée ; tests
- [x] 2.3 Colonnes à `Unique` calculées dans `TableView::prepare` ; test qui compte les évaluations pour une plage de lignes ; mesure sur 100 000 personnes, notée dans `design.md`

## 3. Dessin dans la table (`ortelia-ui-egui`)

- [x] 3.1 Place réservée, icône, valeur alignée dans le reste, infobulle et nom d'une valeur masquée ; tests egui_kittest : textes et nombres alignés, image nommée, clic sur l'icône
- [x] 3.2 Capture `table_icons`, regardée avant d'être versionnée

## 4. Détail de la ligne sélectionnée

- [x] 4.1 `ortelia-config` : retirer `ContentRefusal::RowContent` et son message, garder le refus de la boîte de création ; tests
- [x] 4.2 `ortelia-presentation` : `FormRef::table_detail` (invite, libellés, lignes à la profondeur 0) ; problèmes portés par la ligne de table ; ligne d'un objet reçu montré par le détail ; texte d'invite dans les deux `ui.ftl` ; tests des scénarios de `form-contents`, sur une application d'essai
- [x] 4.3 `ortelia-presentation` et `ortelia-ui-egui` : bouton d'ajout nommé par sa liste quand un objet en ligne en montre plusieurs ; tests
- [x] 4.4 `ortelia-ui-egui` : dessin du détail sous la table, hauteur de la table limitée à la moitié de la vue ; tests egui_kittest

## 5. Réglage en mode design

- [x] 5.1 Tests sur l'annuaire en mode design : icône de l'objet choisie, règle et valeur masquée faites sans JSON puis enregistrées et rouvertes, aperçu à jour après Appliquer, attribut renommé suivi dans le chemin et la condition d'une règle, icône choisie dans la boîte d'images depuis le détail
- [x] 5.2 Capture `design_table_form` avec le détail d'une colonne ; autres captures changées par les boutons nommés, regardées une à une

## 6. Fin du changement

- [x] 6.1 Documents : `CLAUDE.md` (état, formats, conventions egui), `docs/architecture-couches.md` (section 49, D324 à D333), `docs/feuille-de-route-annuaire-design.md`
- [x] 6.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier`
- [x] 6.3 Test manuel par l'utilisateur, sur une copie de l'annuaire en mode design : les trois colonnes de « Fini quand », puis enregistrement et réouverture
