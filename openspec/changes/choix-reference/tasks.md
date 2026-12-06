## 1. Changement de lien dans le Document (`ortelia-model`)

- [x] 1.1 `Store::set_link(obj, reference, target: Option<ObjectId>)` (`pub(crate)`, module `store/links.rs`) : panique pour une contenance ou une liste, `StoreError::DeadTarget { reference }` pour une cible supprimée, `StoreError::NonConformingClass` pour une cible d'une autre classe ; renvoie l'ancien lien. `DeadTarget` rendue comme les autres `StoreError` (erreur interne), avec son exemple dans `message::samples()`. Tests du Store.
- [x] 1.2 `OwnedLink` et `Change::Linked { obj, reference, old, new }`, `Edit::set_link` (rien d'enregistré pour un lien inchangé). Tests du Document : les scénarios de `change-tracking` (ancien et nouveau lien, non résolu remplacé, vidé, inchangé, cible refusée, cible supprimée).
- [x] 1.3 `touches` (`ortelia-service`) traite `Change::Linked` (source de l'objet seule). Test du scénario « Type changé dans une autre source » dans `app/tests/links.rs` (sources modifiées, fichier écrit).

## 2. Configuration (`ortelia-config`)

- [x] 2.1 `check_field` : widget par défaut `ComboBox` pour une référence non contenante simple, `TextField` pour une multiple ; `ComboBox` ou `TextField` acceptés pour une simple, `TextField` seul pour une multiple. Tests des scénarios de `app-config` (liste ou texte pour une simple, liste refusée pour une multiple, case refusée). Vérifier que `cargo xtask gen-schemas --check` ne signale rien.

## 3. Présentation (`ortelia-presentation`)

- [x] 3.1 `LinkCell` : `list` et `required` ; formulaire déduit avec `ComboBox` pour une référence simple. Tests : widget d'une référence simple et d'une multiple (`form-view`), champ multiple en texte désactivé (`object-references`).
- [x] 3.2 `ObjectNames` (libellés et icônes) préparé pour le bandeau et pour les classes conformes aux cibles des listes ; drapeau du bandeau ; `relabel` au changement de langue. Les tests du bandeau restent verts.
- [x] 3.3 Message `UnresolvedLink` (`form-unresolved-link`, fr et en, `Message::samples`) ; `LinkEntry`, `LinkTarget`, `FormRef::link_choice` et `FormRef::link_candidates` (candidats dans l'ordre du document, entrée vide si facultative, non résolu en tête). Tests sur l'application d'essai de `links_tests.rs`.
- [x] 3.4 Copie de travail : `link_edits`, `FormIntent::Link`, `FormRef::link_intent` et `link_editable` ; `modified`, `Cancel`, boîte des modifications non appliquées, `write` dans la même transaction ; intention ignorée en lecture seule ou hors d'une liste du formulaire. Tests : choix, Appliquer, Annuler, boîte, lecture seule (`read-only-sources`).
- [x] 3.5 Scénarios de l'éditeur dans `model_editor_tests.rs` : liste du type de `taille` (valeur, candidats, choix appliqué, libellé de l'arbre suivi), super-classe de `Personne` choisie puis vidée, type de base de `TexteLong`, référence non résolue après la suppression de `Personne` puis remplacée, type enregistré sur une copie de `examples` (fichier compilable, `base-types.json` inchangé) ; mise à jour de `class_selected` et `reference_selected`.

## 4. Interface (`ortelia-ui-egui`)

- [x] 4.1 Dessin de la liste d'une référence (module `form`) : `ComboBox` avec icône et libellé, entrées de `link_candidates`, entrée vide nommée, désactivée sans objet ou en lecture seule ; le texte désactivé reste pour `TextField`. Tests egui_kittest : valeur montrée, clic sur une entrée qui émet l'intention (« Choix depuis l'interface »), liste désactivée en lecture seule ; mise à jour des tests `reference_field_disabled` et `base_type_field_disabled`.
- [x] 4.2 Captures : mettre à jour `model_editor` et `model_editor_light`, ajouter `model_editor_reference_list` (liste du type de `taille` ouverte) ; regarder les images avant de les versionner.

## 5. Documents

- [x] 5.1 `docs/architecture-couches.md` (changement de lien dans le journal, candidats calculés par la présentation), `docs/feuille-de-route-editeur-modeles.md` (avancement de l'incrément 10), `CLAUDE.md` (état, lignes de l'éditeur, convention egui de la liste d'une référence).

## 6. Vérifications

- [x] 6.1 Essai manuel, par l'utilisateur (`/lancer`, ou version Windows compilée en local), sur une copie de `examples` (`cp -r examples ~/examples-copie && tools/launch.sh -- ~/examples-copie/model-editor`) :
  - choisir le type d'un attribut, la super-classe d'une classe et le type de base d'un type de donnée, avec leurs icônes ;
  - appliquer, annuler, voir la boîte des modifications non appliquées en changeant de sélection ;
  - enregistrer et lire le fichier de modèle ;
  - vérifier que la liste d'un type de base est désactivée ;
  - ouvrir l'annuaire et vérifier qu'il fonctionne comme avant.
- [x] 6.2 Lancer `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée), et corriger ce qu'ils trouvent. Vérifier : `tools/check.sh` se termine sans erreur.

## Workflow follow-up

- Sur demande : commit, PR, puis `/openspec-archive-change choix-reference` sur la même branche.
