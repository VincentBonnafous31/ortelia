# Conception : actions

## Context

Motivation et périmètre : voir `proposal.md`. Exigences : voir `specs/actions/spec.md` et les deltas.

Ce qui existe déjà et que le changement réutilise :
- **Document** (`ortelia-model`) : `Edit::create_child(parent, reference, position, class)` et `Edit::delete_many(objs)` enregistrent `Change::Created` et `Change::Deleted` dans le journal. La racine n'est pas supprimable (`StoreError::RootNotDeletable`).
- **Vues** (`ortelia-presentation`) : la table recalcule sa liste et son ordre à chaque révision ; l'arbre recalcule ses lignes et garde ses nœuds dépliés vivants ; la sélection (`selection::RowSelection`) est un ensemble d'objets, avec une ancre et une ligne courante (`cursor`) par objet, et un compteur `cursor_moves` qui fait défiler l'interface une fois.
- **Formulaire** : `FormRef::modified()` vaut faux quand l'objet montré est mort ; la sélection suivante remplace donc la copie sans boîte. L'exigence « Objet montré supprimé » est déjà tenue par le code : elle demande des tests, pas de code.
- **Enregistrement** (`ortelia-service`) : `AppContext::modified_sources` reconnaît une création ou une suppression dans une branche (`touches`). En revanche, `write_source` lit `store.children(parent, reference)`, qui panique si `parent` est mort.
- **Boîtes** : `DialogKind` dans `AppState`, et les intentions de la fenêtre sont ignorées tant qu'une boîte est ouverte (`dialog_shown`).

API d'egui vérifiée dans les sources d'egui 0.37.0 (la version du workspace) :
- `Response::context_menu(|ui| ..)`, construit sur `Popup::context_menu(response)` : le menu s'ouvre au clic droit (`secondary_clicked`), à la position du pointeur, et se ferme au clic gauche ;
- `InputState::consume_shortcut(&KeyboardShortcut)` compare les modificateurs par `Modifiers::matches_logically`, qui **ignore les Maj et Alt en trop** : il faut tester les raccourcis les plus précis d'abord.

Aucune nouvelle dépendance.

## Goals / Non-Goals

**Goals :**
- des actions générales, réutilisables telles quelles par l'éditeur de modèles (classe abstraite visée, plusieurs références, plusieurs classes) ;
- toute la décision dans `ortelia-presentation` (s'applique ou non, quoi créer ou supprimer, sélection après), testée sans interface ; l'interface ne fait que dessiner et émettre des intentions ;
- une transaction par action.

**Non-Goals :**
- un mécanisme d'annulation, un registre de commandes extensible par des plugins, des conditions écrites ;
- un bandeau générique pour tous les widgets : seule la table en a un.

## Decisions

### D1. Actions polymorphes à plat, citées par les widgets (`ortelia-config`)

Une action est un objet à plat, polymorphe par `_type_`, comme les conteneurs de la fenêtre :

```json
{ "_type_": "Create", "id": "ajouter-personne", "label": "action.ajouter-personne",
  "owner": "Annuaire", "reference": "personnes", "class": "Personne", "shortcut": "Ctrl+N" }
```

Côté Rust, `ActionDef` est une enum taguée (`#[serde(tag = "_type_")]`) de deux variantes, `Create(CreateActionDef)` et `Delete(DeleteActionDef)`. Chaque structure répète `id`, `label` et `shortcut`, et l'enum donne des accesseurs communs (`id()`, `label()`, `shortcut()`). Il n'y a pas de structure commune aplatie (`#[serde(flatten)]`) : serde ne sait pas la combiner avec `deny_unknown_fields`, qui refuse les clés inconnues. C'est l'équivalent d'une interface scellée Java implémentée par deux `record`.

Les widgets citent les actions par leur identifiant : `TableWidget::toolbar` et `TableWidget::context_menu`, `TreeWidget::context_menu`, des `Vec<String>` facultatifs (`#[serde(default, rename = "contextMenu")]`). `Form` et `Empty` ne les ont pas, et `deny_unknown_fields` les refuse.

*Écarté* :
- un objet imbriqué (`"do": { "_type_": "Create", .. }`) : une clé de plus sans gain ;
- des actions déclarées par la présentation d'une classe (P2) : il faut une liste par classe, et le bandeau de la table ne dépend pas d'un objet.

### D2. Actions vérifiées, raccourcis lus (`ortelia-config`)

La vérification (`check.rs`) produit `CheckedApp::actions: Vec<CheckedAction>` :

```rust
pub struct CheckedAction {
    pub id: String,
    pub label: String,              // the label key
    pub kind: CheckedActionKind,
    pub shortcut: Option<Shortcut>,
}
pub enum CheckedActionKind {
    Create { owner: ClassId, reference: RefId, class: ClassId }, // class resolved
    Delete { class: Option<ClassId> },
}
```

Les vues vérifiées (`CheckedTableView`, `CheckedTreeView`) reçoivent `toolbar` et `context_menu` sous forme d'indices dans `CheckedApp::actions`. Toutes les erreurs sont rassemblées, comme les autres erreurs de vérification. Chaque nouvelle variante de `ConfigError` a son message dans les deux langues et un exemple dans `message::samples()` :
- identifiant en double ;
- action inconnue, ou citée deux fois ;
- classe ou référence fautive d'un `Create` ;
- classe fautive d'un `Delete` ;
- action qui ne peut pas s'appliquer à la liste d'une table, ou à l'arbre ;
- raccourci illisible ou réservé ;
- raccourci en double dans un widget.

Un raccourci se lit en `Shortcut { ctrl, shift, alt, key: ShortcutKey }`, où `ShortcutKey` vaut `Letter(char)`, `Digit(u8)`, `F(u8)`, `Delete` ou `Insert`. C'est une donnée pure, sans egui : la présentation en tire le texte affiché, et l'interface la traduit en `egui::KeyboardShortcut`. La forme est unique (modificateurs dans l'ordre `Ctrl`, `Shift`, `Alt`), pour que deux écritures du même raccourci ne passent pas le contrôle des doublons. `Ctrl+S` est refusé, parce que « Fichier > Enregistrer » le prend.

Pour la vérification d'une action d'arbre, les enfants montrés pour `owner` suivent la règle de l'arbre : présentation de `owner` ou de sa classe mère la plus proche qui déclare `tree`, sinon toutes les contenances. La fonction qui les donne est commune à la vérification et à l'arbre.

### D3. Applicabilité calculée par la présentation, avec la cible (`ortelia-presentation`)

Un nouveau module `actions` tient les actions résolues (`Action` : id, clé et texte du libellé, genre, raccourci et son texte). Sa fonction centrale répond en une fois aux deux questions « s'applique-t-elle ? » et « sur quoi ? » :

```rust
pub(crate) enum ActionTarget {
    Create { parent: ObjectId, reference: RefId, class: ClassId, position: Position },
    Delete { objects: Vec<ObjectId> },
}
fn target(action: &Action, context: &ActionContext, document: &Document) -> Option<ActionTarget>
```

`ActionContext` décrit le widget :
- table : l'objet qui tient sa liste (déjà calculé par `TableView`), sa sélection et sa liste ;
- arbre : sa sélection.

`None` signifie que l'action ne s'applique pas. Le bandeau grise, le menu masque, et un raccourci ou une intention ne fait rien. Le même calcul sert à dessiner et à exécuter, si bien qu'un bouton actif fait toujours ce qu'il montre.

- **Place d'un `Create` dans une table** : juste après le dernier objet sélectionné dans l'ordre de la liste du document (parcours de la liste, en O(n) au déclenchement seulement), sinon `Position::End`.
- **Place dans un arbre** : `Position::End`.
- **Référence pleine** : une référence simple qui a déjà un objet, ou une liste dont `children().len()` a atteint la borne supérieure du modèle.

Le bandeau est préparé à chaque image. Pour un `Delete` avec `class`, c'est O(taille de la sélection) consultations de classe ; tout le reste est O(1).

### D4. Menu contextuel calculé pour la sélection que le clic droit va produire

Un clic droit émet `TableIntent::ContextClick { row }` (ou `TreeIntent::ContextClick { row }`) : la ligne devient la sélection si elle ne l'était pas (et la sélection est envoyée, comme pour un clic), sinon rien ne change. L'interface ouvre le menu dans la même image, avant que l'intention ne soit appliquée. La présentation donne donc le menu d'une ligne **pour la sélection qu'aura produite le clic droit** :

```rust
AppState::context_menu(view, row: Option<usize>) -> Vec<ActionItem>
```

`row` vaut `None` pour un clic droit hors des lignes. Le calcul ne modifie rien. L'interface n'attache `Response::context_menu` à une ligne que si le menu n'est pas vide : aucun menu vide ne s'ouvre, et le menu est juste dès sa première image.

- **Hors des lignes** : une zone qui sent les clics (`Sense::click()`) couvre la place sous les lignes ; c'est par elle qu'on ajoute dans une liste vide.
- **Choix d'une entrée** : il émet `Intent::Action { view, action }` puis `ui.close()`.

`ActionItem` porte l'identifiant, le libellé, le texte du raccourci et l'état actif ; le bandeau utilise le même type (`AppState::toolbar(view)`).

### D5. Exécution dans `AppState`, sélection et défilement par la vue

L'exécution a besoin du document, de la disposition (la vue qui agit) et du broker : elle va dans `AppState` (module `actions` pour la logique, appelé depuis `AppState::apply`). `Intent::Action` est ignorée quand une boîte est ouverte, ou quand `target` donne `None`.

- **Create** :
  1. une transaction `create_child` ;
  2. la vue est informée de l'objet créé : la table efface son filtre, sélectionne l'objet seul, en fait la ligne courante et incrémente `cursor_moves` ; l'arbre ajoute le parent à ses nœuds dépliés et fait de même ;
  3. la sélection est publiée sur le canal de la vue.

  À l'image suivante, la révision a changé : la table recalcule son ordre, et l'interface défile jusqu'à la ligne courante.
- **Delete** :
  1. la boîte `DialogKind::ConfirmDelete { view, objects }` s'ouvre, avec les objets figés : la sélection ne peut pas changer pendant la boîte ;
  2. sur `Intent::ConfirmDelete`, la vue calcule d'abord l'objet qui prend la place, tant que les objets existent encore : la table parmi ses lignes visibles, l'arbre parmi les frères du dernier objet supprimé dans l'ordre de l'arbre ;
  3. une transaction `delete_many` ;
  4. la vue sélectionne cet objet seul (ou rien), et la sélection est publiée.

  Le retrait des objets morts, à la préparation suivante, ne trouve plus rien à retirer et n'envoie pas d'événement en double.
- **Annuler** et Échap émettent `Intent::CloseDialog`. Contrairement à la boîte des modifications non appliquées, Échap ferme : c'est le choix sûr.

Un formulaire qui reçoit la sélection d'un objet créé, avec une copie modifiée, ouvre la boîte « Modifications non appliquées » par le mécanisme existant (`FormView::receive`). La copie concerne l'objet précédent, toujours vivant.

*Écarté* : laisser le retrait des objets morts choisir la sélection après une suppression. Il ne sait plus où étaient les lignes supprimées.

### D6. Textes de la boîte et des raccourcis (Fluent)

Nouveaux messages dans `ui.ftl` (français et anglais), dans `Message` et `Message::samples` :
- le titre et les boutons de la boîte ;
- quatre textes paramétrés : `{ $label }`, ou `{ $count }` (deux au moins), avec ou sans contenu ;
- les noms des modificateurs et des touches nommées (`Ctrl`, `Maj`/`Shift`, `Alt`, `Suppr`/`Delete`, `Inser`/`Insert`).

Le libellé d'un objet vient du module `object_label`. « Avec contenu » se décide par une référence de contenance non vide d'un objet supprimé. Le texte d'un raccourci est recalculé au changement de langue, comme les libellés des actions.

### D7. Raccourcis lus par l'interface, décidés par la présentation (`ortelia-ui-egui`)

Pour chaque table et chaque arbre qui a le focus (sa zone focalisable, module `rows`), l'interface lit les raccourcis de ses actions :
- donnés par la présentation (`AppState::shortcuts(view)`), triés du plus précis au moins précis (nombre de modificateurs décroissant) ;
- consommés par `consume_shortcut` ;
- chaque raccourci consommé émet `Intent::Action`.

Cette lecture a lieu avant celle de Ctrl+S, pour qu'un `Ctrl+Shift+S` déclaré ne soit pas pris par Enregistrer, puisque `matches_logically` ignore la Maj en trop. Un champ de saisie qui a le focus ne déclenche rien, car le focus n'est pas sur la zone de la table. La présentation revérifie l'applicabilité et l'absence de boîte.

### D8. Bandeau sur la ligne du filtre, menu par ligne

- **Bandeau** : `draw_filter_bar` dessine d'abord les boutons, `ui.add_enabled(item.enabled, Button::new(label))`, avec le raccourci en infobulle (`on_hover_text`). Viennent ensuite le filtre et le compteur, comme aujourd'hui. Le libellé est le nom d'accessibilité du bouton.
- **Menu** : sur `row.response()` dans la table, et sur la réponse de la ligne dans l'arbre, qui sentent déjà le clic. Chaque entrée est un `Button::new(label).shortcut_text(texte)`, comme « Enregistrer Ctrl+S ».

### D9. Source vidée par la suppression de l'objet qui tient sa branche (`ortelia-service`)

`AppContext` garde, par source, en plus de la révision enregistrée, un booléen : l'objet qui tient la branche était-il vivant au dernier enregistrement (vrai à l'ouverture) ?
- **Source modifiée** : son journal la touche, comme aujourd'hui, ou bien l'objet était vivant et il est mort.
- **Écriture** : avec un objet mort, `write_source` écrit une branche vide (`objects = &[]`), soit `[]` pour une liste, au lieu d'appeler `children` sur un objet mort.
- **Après l'écriture** : le booléen prend la valeur actuelle, et la source n'est plus modifiée.

Une référence simple vidée reste refusée par l'écriture (« Enregistrement impossible »), comme aujourd'hui.

*Écarté* : une garde qui interdirait de supprimer le squelette ou de créer hors d'une source. Le porteur du projet a choisi de ne pas en mettre (`proposal.md`, hors périmètre).

### D10. Annuaire

`examples/annuaire/app.json` passe au format 0.11 :
- **actions** :
  - `ajouter-personne` : `Create`, `owner` `Annuaire`, `reference` `personnes`, sans `class` puisque `Personne` est concrète, raccourci `Ctrl+N` ;
  - `supprimer-personne` : `Delete`, `class` `Personne`, raccourci `Delete` ;
- **libellés** `action.ajouter-personne` (`Ajouter une personne`, `Add a person`) et `action.supprimer-personne` (`Supprimer`, `Delete`) ;
- **table** : `toolbar` et `contextMenu` avec les deux actions ;
- **arbre** : `contextMenu` avec les deux actions.

`cargo xtask gen-data --model annuaire` recopie ce fichier, donc les annuaires générés ont aussi les actions.

## Risks / Trade-offs

- **[Objets cachés par le filtre supprimés avec la sélection]** La sélection garde les objets cachés : Suppr peut supprimer des personnes qu'on ne voit pas. → La boîte donne leur nombre (« Supprimer les 3 objets sélectionnés ? »). C'est la règle existante de la sélection ; à revoir si l'essai manuel la trouve piégeuse.
- **[Raccourci avec Maj ou Alt en trop]** `consume_shortcut` déclencherait `Ctrl+N` sur Ctrl+Maj+N. → Tri du plus précis au moins précis ; l'absence d'action sur Ctrl+Maj+N n'est pas garantie si seul `Ctrl+N` est déclaré. C'est la convention d'egui, acceptée.
- **[Coût du bandeau sur une très grande sélection]** Un `Delete` avec `class` parcourt la sélection à chaque image. → O(n) consultations de classe, de l'ordre de la milliseconde pour 100 000 objets. Un cache par révision et par changement de sélection est possible si l'essai sur 100 000 personnes le montre nécessaire.
- **[Pas de garde]** Supprimer l'annuaire vide la source, et l'enregistrement l'écrit. → C'est voulu. La boîte de confirmation dit « et tout son contenu ».
- **[Une image de retard entre le clic droit et la sélection]** → Le menu est calculé pour la sélection future (D4) ; seule la surbrillance de la ligne attend l'image suivante.
- **[Captures renouvelées en nombre]** Toutes les captures qui montrent la table changent avec le bandeau. → Elles sont regardées une à une avant d'être versionnées, comme à l'incrément 6.

## Migration Plan

- `app.json` passe au format 0.11, sans migration : tout fichier 0.10, ceux des tests compris, est refusé pour sa version, et chaque `app.json` des tests passe à 0.11.
- `schemas/app.schema.json` est régénéré.
- Retour arrière : revenir au commit précédent ; aucune donnée n'est convertie.
