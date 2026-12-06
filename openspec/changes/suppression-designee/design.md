# Conception : suppression d'un objet désigné

## Context

Ce qui existe aujourd'hui (voir proposal.md, Why) :

- `Edit::delete` et `Edit::delete_many` (`ortelia-model`, `document.rs`) appellent `Store::delete` / `Store::delete_many`. Ceux-ci appellent d'abord `Store::unlink_deleted` (`store/links.rs`). Cette méthode rassemble les objets désignables parmi les descendants des objets supprimés, parcourt tous les emplacements de liens du Store (`link_slots`) et transforme chaque lien vers l'un d'eux en référence non résolue, avec son identifiant. Rien n'est écrit dans le journal, et elle ne fait rien si le modèle n'a pas de référence non contenante (`Model::has_links`).
- Le journal connaît `Change::Linked` (une référence simple change de lien, depuis `choix-reference`), mais aucun changement d'une liste de liens.
- `AppContext::modified_sources` (`ortelia-service`) déduit les sources modifiées du journal (`touches`). Un `Linked` touche la source de l'objet qui porte la référence. `AppContext::is_read_only(obj)` dit si un objet est dans une source en lecture seule.
- La présentation (`ortelia-presentation`, `actions.rs`) ouvre la boîte : `PendingDeletion { view, objects }`, `DialogKind::ConfirmDelete`, puis `deletion_lines` (une ligne, la question). `confirm_deletion` (intention `Intent::ConfirmDelete`) calcule l'objet de remplacement, supprime en une transaction, puis sélectionne. Le view-model de la boîte (`lib.rs`) prend ses lignes (au plus `MAX_DIALOG_LINES` = 20) et ses boutons ; l'interface egui dessine les boutons qu'on lui donne.

## Goals / Non-Goals

**Goals :**
- Les références qui désignent un objet supprimé sont trouvées par le Store, dans l'ordre du document, et sans aucun coût pour un modèle sans liens.
- Vider une référence passe par le journal : la règle « seul le Document modifie le Store, et tout changement visible dans un fichier est dans le journal » reste vraie.
- La présentation garde tout le contrôle de la boîte : l'interface egui ne change pas, sauf pour sa capture.

**Non-Goals :**
- Index inverse des liens (cible → références) maintenu en continu : la recherche ne se fait qu'à une suppression (voir D1).
- Rejouer ou annuler le retrait d'un lien : le changement porte de quoi le faire, mais aucune commande ne l'utilise.

## Decisions

### D1. Recherche des références par un parcours du document (`ortelia-model`)

Une nouvelle méthode publique, `Store::referrers(heads: &[ObjectId]) -> Referrers`, rend :
- `targets` : l'ensemble (`HashSet<ObjectId>`) des objets à supprimer, descendants compris, qu'une référence peut désigner (les cibles à retirer des références trouvées) ;
- `found` : la liste des couples `(objet, référence)` dont la référence non contenante désigne au moins un objet de `targets`, portés par un objet que la suppression ne retire pas.

Le parcours suit l'ordre du document (`descendants(root)`, en profondeur), puis l'ordre des références de la classe, comme le demande la spécification. `link_slots` parcourt le Store dans l'ordre de stockage, qui diffère de celui du document dès qu'un objet est créé après l'ouverture : ce n'est pas l'ordre voulu. Si `Model::has_links()` est faux, ou si aucun objet de `deleted` n'est d'une classe désignable (`Model::is_designable`), la méthode ne parcourt rien et rend une liste vide : supprimer des personnes dans l'annuaire, même 100 000, ne coûte que le calcul de `deleted`, déjà fait pour la sélection qui suit la suppression.

Pourquoi pas un index inverse ? Il faudrait le tenir à jour à chaque création, suppression, changement de lien et intégration de fragment, pour un seul usage, rare et suivi d'une boîte. Un parcours en O(n) à la suppression, de l'ordre de la milliseconde pour 100 000 objets, suffit. L'index pourra venir avec un « où est utilisé cet objet ? » fréquent.

`unlink_deleted` prend les objets désignables supprimés d'une fonction privée (`designable_descendants`) ; `referrers`, qui a besoin de tous les objets supprimés, les filtre dans l'ensemble qu'elle construit.

### D2. Retrait d'une entrée d'une liste dans le journal (`ortelia-model`)

Nouvelle variante :

```rust
/// An entry was removed from a list of non-containment references; `index` is its position
/// before the removal, in the list as the previous changes of the transaction left it.
Change::Unlinked { obj: ObjectId, reference: RefId, index: usize, old: OwnedLink },
```

Nouvelle opération `Edit::remove_link(obj, reference, index) -> Result<(), StoreError>`. Elle refuse une position hors de la liste par `StoreError::PositionOutOfRange`, qui existe déjà pour les listes de contenance (erreur interne, sans nouveau message) et panique sur une référence de contenance ou simple, comme `set_link` pour une liste (erreur de programmation).

L'index est relatif à l'état laissé par les changements précédents, et non à l'état d'avant la transaction comme pour les `Deleted` d'une suppression en lot. Les retraits se font donc de la dernière position à la première, pour que chaque index reste celui de la liste lue. Rejouer les changements dans l'ordre suffit alors à les refaire, et les défaire dans l'ordre inverse suffit à les annuler.

Une opération de plus haut niveau évite à la présentation d'avoir à connaître les emplacements :

```rust
/// Empties the single reference, or removes from the list every entry that designates an object
/// of `targets`, recording one `Linked` or one `Unlinked` per entry.
pub fn unlink_targets(&mut self, obj: ObjectId, reference: RefId, targets: &HashSet<ObjectId>)
```

Les entrées non résolues d'une liste ne sont pas touchées : elles ne désignent aucun objet supprimé.

Le parallèle avec Java : `Change` est une hiérarchie scellée de « commandes » au sens d'EMF (`SetCommand`, `RemoveCommand`), exprimée par un `enum` dont le `match` exhaustif oblige chaque consommateur (`touches` du service, tests) à traiter la nouvelle variante.

### D3. Source modifiée (`ortelia-service`)

Dans `touches`, `Change::Unlinked` se traite comme `Change::Linked` : il touche la branche de l'objet qui porte la liste, s'il est vivant. Aucun identifiant ne change, donc aucune autre source n'est touchée. Avec « garder les identifiants », il n'y a ni `Linked` ni `Unlinked` : seule la source de l'objet supprimé, par son `Deleted`, est modifiée, comme aujourd'hui.

### D4. Suppression en attente et réponses (`ortelia-presentation`)

- À l'ouverture de la boîte, `PendingDeletion` reçoit aussi `referrers: Vec<Referrer>`, chacun avec l'objet, la référence et un indicateur « en lecture seule » (`AppContext::is_read_only`). La liste vient de `Store::referrers` (D1).
- Les lignes de la boîte (`deletion_lines`) sont la question, puis, si `referrers` n'est pas vide, l'annonce, au plus 10 lignes de références et la ligne « autres ». Une ligne prend le libellé de l'objet (`ObjectLabels`, comme pour la question, préparé pour les classes des objets qui désignent) et le libellé de la propriété (`LabelLookup::shown`, celui du formulaire). Le plafond de 10 est propre à cette liste. Le plafond général de 20 lignes de la boîte ne l'atteint pas (13 lignes au plus).
- Les messages Fluent nouveaux (`ui.ftl`, `fr` et `en`, variantes de `Message` et `Message::samples`) : `delete-referrers`, `delete-referrer`, `delete-referrer-read-only`, `button-delete-clear`, `button-delete-keep`. La ligne « autres » réutilise `dialog-more` (`Message::MoreLines`), dont le texte est déjà `… et {n} autres`.
- L'intention `Intent::ConfirmDelete` prend un paramètre : `Intent::ConfirmDelete(LinkFate)`, avec `enum LinkFate { Clear, Keep }`. La boîte sans références émet `ConfirmDelete(LinkFate::Keep)`, ce qui revient au même car il n'y a rien à garder. Un seul `DialogKind::ConfirmDelete` : le choix des boutons dépend de `referrers` ; si toutes les références trouvées sont en lecture seule, les deux réponses feraient la même chose, et la boîte garde les boutons simples. Une seule intention paramétrée plutôt que deux variantes, pour que `confirm_deletion` reste une seule fonction.
- À l'ouverture de la boîte, `PendingDeletion` garde les références trouvées (avec l'indicateur « en lecture seule ») et `targets`. Aucune action ne s'exécute pendant une boîte : le document ne change pas, et la confirmation reprend ce qui a été gardé sans refaire le parcours. `confirm_deletion(fate)` : avec `Clear`, les références hors lecture seule sont passées à `Edit::delete_many_clearing(objets, références, targets)`, opération du modèle qui refuse la racine avant tout changement (il n'y a pas de retour arrière), retire les liens (`unlink_targets`), puis supprime (`delete_many`), dans une seule transaction. Avec `Keep`, la liste passée est vide. Les références laissées sont rendues non résolues par `unlink_deleted`, comme avant.

Comme `Edit` emprunte le Document de façon exclusive (`&mut`, à la manière d'un verrou tenu pendant la transaction), `is_read_only`, qui lit le contexte, est appelé à l'ouverture de la boîte, et la liste des références à vider est préparée avant d'ouvrir la transaction. Le modèle ne connaît pas les sources : c'est l'appelant qui écarte les références qu'il garde.

### D5. Interface (`ortelia-ui-egui`, egui 0.37.0)

Aucun code nouveau : la boîte dessine les lignes et les boutons de `DialogViewModel`. Un test egui_kittest vérifie que les deux nouveaux boutons émettent `ConfirmDelete(Clear)` et `ConfirmDelete(Keep)`. La capture `model_editor_delete_designated` ouvre l'éditeur, sélectionne `Classe : Personne` (dépliage de `Modèle` puis du package si nécessaire, comme dans `model_editor`), clic droit puis `Supprimer`. Aucune API d'egui nouvelle n'est utilisée.

### D6. Tests

- `ortelia-model` : `referrers` (classe utilisée, objets désignants supprimés, modèle sans liens qui ne parcourt rien, ordre du document après une création), `remove_link` (retrait, non résolue, position refusée), `unlink_targets` (simple, liste avec plusieurs entrées vers des objets supprimés, entrées non résolues gardées).
- `ortelia-service` : sources modifiées après un `Unlinked`, avec l'application d'essai des références (types et articles dans deux sources).
- `ortelia-presentation` : scénarios de `actions`, `ui-texts`, `object-references`, `read-only-sources` et `model-editor`, sur l'éditeur et sur l'application d'essai des références de `links_tests.rs` (douze articles pour la ligne « autres »).
- `ortelia-ui-egui` : boutons de la boîte à trois choix, capture.

## Risks / Trade-offs

- [Parcours O(n) à chaque suppression dans un modèle avec liens] → seulement si un objet supprimé est d'une classe désignable ; mesure possible dans `table-bench` plus tard si un modèle de données avec liens et 100 000 objets apparaît.
- [Libellé d'un objet qui désigne vide, ou identique pour deux objets] → la ligne reste lisible par la propriété ; la navigation depuis la boîte viendra plus tard.
- [Référence obligatoire vidée sans avertissement] → assumé ; la validation de l'incrément 11 la signalera.
- [Boutons longs dans une boîte étroite] → la boîte s'élargit à ses boutons ; vérifié par la capture.

## Migration Plan

Aucune migration : formats inchangés (`app.json` 0.14, modèles 0.3). La boîte sans références et la suppression hors boîte se comportent comme avant.
