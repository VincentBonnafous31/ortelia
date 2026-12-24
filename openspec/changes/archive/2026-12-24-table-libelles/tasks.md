# Tâches

## 1. Format 0.31 (`ortelia-config`, `ortelia-model`, `ortelia-service`)

- [x] 1.1 `labels` en objet (`languages`, `items`), version 0.31, positions des erreurs ; `app.model.json` (classe `Labels`) ; annuaire, application de design, configuration de départ et tests convertis ; `cargo xtask gen-schemas`. Tous les tests au vert, dont la conformité du modèle au schéma (D271).
- [x] 1.2 `ContentTable` : plusieurs classes, clé `filter`, vérification des formulaires des lignes après toutes les présentations ; messages dans les deux langues ; tests des scénarios d'`app-config` (D272).
- [x] 1.3 Widget `ContentColumns` : lecture, vérification, classe du modèle, messages ; tests des scénarios d'`app-config` (D273).

## 2. Références gardées (`ortelia-model`)

- [x] 2.1 `Edit::apply_drafts` : liens résolus avant le remplacement, références du document refaites vers les copies ; tests : objet renommé, retiré, désigné par un autre brouillon, liste de références (D275).
- [x] 2.2 Le formulaire applique par elle ; tests des scénarios de « Références gardées par Appliquer » (`form-contents`).

## 3. Contenu en table (`ortelia-presentation`)

- [x] 3.1 Colonnes de plusieurs classes, partagées ; tests des scénarios de « Contenu en table » (D272).
- [x] 3.2 Colonnes par objet désigné : valeur, saisie, cellule vidée, objets sans colonne et leurs problèmes ; tests (D273, D274).
- [x] 3.3 Objets d'une colonne retirée à Appliquer ; tests (D276).
- [x] 3.4 Filtre, ligne ajoutée et ligne d'un objet reçu ; tests (D277, D279). Mesurer sur les 434 libellés de l'application de design, en release, la première saisie et le filtre, et donner les chiffres.

## 4. Interface (`ortelia-ui-egui`)

- [x] 4.1 Dessin des seules lignes visibles, en-têtes en haut de la partie visible, largeurs gardées ; tests egui_kittest, dont une table de plusieurs centaines de lignes (D278).
- [x] 4.2 Champ de filtre et boutons d'ajout sur sa ligne, cellules des colonnes par objet, défilement jusqu'à une ligne ; tests egui_kittest.

## 5. Formulaire des libellés (application de design)

- [x] 5.1 Présentation de `Labels`, `ContentColumns`, actions et menus, libellés dans les deux langues ; tests des scénarios de `label-editor` et de `configuration-editor` (D280).
- [x] 5.2 Test de bout en bout : traduire un libellé, ajouter un texte et une langue, enregistrer, rouvrir ; retirer une langue.
- [x] 5.3 Capture `design_labels`, et captures existantes dont l'arbre change, regardées avant d'être versionnées.

## 6. Une vraie table (retour du premier test manuel)

- [x] 6.1 État d'une table dans la présentation : filtre, tri, ligne sélectionnée, gardé par Appliquer ; compteur ; tests des scénarios de « Ligne sélectionnée… », « Tri… » et « Filtre… » (D277, D282, D283).
- [x] 6.2 Boutons au-dessus de la table (`FormRef::table_buttons`), ligne ajoutée ou supprimée, libellé sur leur ligne ; tests des scénarios de « Boutons d'un contenu en table » (D282).
- [x] 6.3 Dessin par `TableBuilder` : hauteur, largeurs, cellules au repos, ligne sélectionnée, tri, focus et Tab ; tests egui_kittest (D278, D284).
- [x] 6.4 Application de design : « Élément », « Texte », « Classe » ; captures regardées ; mesures refaites sur les 434 libellés.

## 7. Documentation

- [x] 7.1 `CLAUDE.md`, `docs/architecture-couches.md` (D271 à D284), feuille de route : incrément 20 réduit aux libellés, en trois changements, et icônes dans un incrément à part.

## 8. Vérification

- [x] 8.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 8.2 Test manuel par le porteur du projet : dans une copie de l'annuaire en mode design, trier, filtrer, traduire, ajouter et retirer des libellés et une langue, enregistrer et rouvrir.
