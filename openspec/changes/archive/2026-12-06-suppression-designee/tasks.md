# Tâches

## 1. Recherche des références et retrait d'un lien (`ortelia-model`)

- [x] 1.1 Fonction privée commune aux deux usages : les objets supprimés (descendants compris) et, parmi eux, les désignables. `unlink_deleted` l'utilise ; ses tests restent verts.
- [x] 1.2 `Store::referrers(heads) -> Referrers { deleted, found }` (module `store/links.rs`) : parcours dans l'ordre du document, références portées par des objets non supprimés, une entrée par couple (objet, référence) ; rien parcouru sans liens dans le modèle ni objet désignable supprimé. Tests : classe désignée, objets désignants supprimés (package), plusieurs objets, modèle sans liens, ordre du document après une création.
- [x] 1.3 `Store::remove_link` (position refusée par `StoreError::PositionOutOfRange`, existante), `Change::Unlinked { obj, reference, index, old }`, `Edit::remove_link`. Tests du Document : scénarios de `change-tracking` (entrée retirée, non résolue retirée, position hors de la liste).
- [x] 1.4 `Edit::unlink_targets(obj, reference, targets)` : `Linked` vers rien pour une référence simple, `Unlinked` de la dernière position à la première pour une liste, entrées non résolues gardées. Tests : simple, liste avec deux entrées vers des objets supprimés, rejeu dans l'ordre qui redonne l'état final. `Edit::delete_many_clearing(objets, références, cibles)` : racine refusée avant tout changement, liens retirés puis objets supprimés dans une seule transaction (test du Document).

## 2. Sources modifiées (`ortelia-service`)

- [x] 2.1 `touches` traite `Change::Unlinked` comme `Change::Linked`. Test dans `app/tests/links.rs` : retrait d'une entrée de `uses` d'un article, seule la source des articles modifiée, fichier écrit sans l'entrée.

## 3. Boîte et suppression (`ortelia-presentation`)

- [x] 3.1 Messages Fluent `delete-referrers`, `delete-referrer`, `delete-referrer-read-only` (ligne « autres » : `dialog-more`, existant), `button-delete-clear`, `button-delete-keep`, en français et en anglais, dans `Message` et `Message::samples`. Les tests de `texts` passent.
- [x] 3.2 `PendingDeletion.referrers` (objet, référence, lecture seule), lignes de la boîte (question, annonce, au plus 10 références, « autres »), boutons selon les références ; `Intent::ConfirmDelete(LinkFate)`, la boîte sans références émettant `Keep`. Tests : scénarios de `ui-texts` (classe en français, énuméré en anglais, lecture seule avec libellé `Utilise`, douze articles), de `actions` (« Références qui désignent les objets supprimés », « Modèle sans référence non contenante ») ; les tests existants de la confirmation restent verts.
- [x] 3.3 `confirm_deletion(fate)` : références recalculées, `unlink_targets` hors lecture seule avec `Clear`, puis `delete_many`, dans une seule transaction. Tests : scénarios de `actions` (Annuler, une seule transaction, simple vidée, entrée retirée, sources modifiées avec `Clear` et avec `Keep`), de `object-references` et de `read-only-sources`, sur l'application d'essai de `links_tests.rs`.
- [x] 3.4 Scénarios de l'éditeur dans `model_editor_tests.rs` : `Personne` supprimée en vidant (libellé de la référence d'`Annuaire`, fichier enregistré sans la classe ni la clé `type` de `personnes`), `SituationFamiliale` supprimée en gardant (fichier enregistré avec `"type": "SituationFamiliale"`), `Personne` supprimée en gardant (le test existant passe par la réponse `Keep`).

## 4. Interface (`ortelia-ui-egui`)

- [x] 4.1 Mise à jour des émissions de `Intent::ConfirmDelete` dans les tests existants ; test egui_kittest : dans l'éditeur, boîte de la suppression de `Personne`, clic sur chacun des deux nouveaux boutons, réponse émise (scénarios « Réponses de la boîte à trois choix traduites en intentions »).
- [x] 4.2 Capture `model_editor_delete_designated` (sélection de `Classe : Personne`, clic droit, `Supprimer`) ; regarder l'image avant de la versionner ; `delete_confirmation` inchangée.

## 5. Documents

- [x] 5.1 `docs/architecture-couches.md` (D52 : références d'un objet supprimé trouvées par un parcours du document, vidées dans la transaction de la suppression et enregistrées dans le journal, ou gardées non résolues ; jamais vidées dans une source en lecture seule), `docs/feuille-de-route-editeur-modeles.md` (incrément 10 terminé, « Rempli »), `CLAUDE.md` (état, incrément 10 terminé, ligne de l'éditeur).

## 6. Vérifications

- [x] 6.1 Essai manuel, par l'utilisateur (`/lancer`, ou version Windows compilée en local), sur une copie de `examples` (`cp -r examples ~/examples-copie && tools/launch.sh -- ~/examples-copie/model-editor`) :
  - supprimer la classe `Personne`, lire la boîte, annuler ;
  - la supprimer en vidant les références, enregistrer, lire le fichier ;
  - sur une nouvelle copie, supprimer l'énuméré `SituationFamiliale` en gardant les identifiants, enregistrer, lire le fichier ;
  - supprimer le package `annuaire` : boîte sans références ;
  - ouvrir l'annuaire et supprimer une personne : boîte inchangée.
- [x] 6.2 Lancer `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée), et corriger ce qu'ils trouvent. Vérifier : `tools/check.sh` se termine sans erreur.

## Workflow follow-up

- Sur demande : commit, PR, puis `/openspec-archive-change suppression-designee` sur la même branche.
