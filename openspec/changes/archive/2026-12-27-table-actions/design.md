# Conception : un seul nœud pour les actions, avec leur table

## Context

Les libellés (D271), les icônes (D334) et les présentations (D366) ont déjà un nœud unique, dont le formulaire montre un contenu en table. Les actions n'entrent pas dans ce moule sans un complément : leurs onze classes ont, ensemble, huit propriétés, dont quatre propres à un ou deux genres. En colonnes, la table serait large et presque vide.

Ce qui existe et sert tel quel :
- le contenu en table, ses boutons d'ajout, son filtre, son tri et l'icône de ses lignes (`objectIcon`, D336) ;
- le formulaire de la ligne sélectionnée sous une table à `rowPer` (D369) : son placement, ses onglets, sa hauteur ;
- le retrait des entrées de menu d'une vue changée de genre (`remove_entries`, D397) ;
- la transaction d'Appliquer, qui remplace les branches copiées (`FormView::write`).

## Goals / Non-Goals

**Goals:** des colonnes choisies pour tout contenu en table, sans rien de propre aux actions dans `form` ; aucune entrée de menu orpheline après le retrait d'une action.

**Non-Goals:** voir « Hors périmètre » de la proposition.

## Decisions

### D418. `actions` devient un objet obligatoire

```json
"actions": { "items": [ { "_type_": "Create", "id": "ajouter-personne", … } ] }
```

`ActionsDef { items }` dans `ortelia-config`, classe `Actions` dans `app.model.json`, comme `icons` et `presentations` (D334, D366). La liste est sans ordre (`ordered: false`) : l'ordre d'un bandeau ou d'un menu est celui de ses entrées, celui des actions ne dit rien. `CheckedApp.actions` reste une liste : seule la lecture change.

### D419. Colonnes choisies : `columns`

`"columns": [ { "path": "id" }, { "path": "label" }, { "path": "shortcut" } ]` sur un `ContentTable`. Une liste d'objets, car un attribut multivalué n'existe pas dans le métamodèle (comme `languages`, D218). Un nom, et non une propriété : `Create.label` et `Quit.label` sont deux références, déclarées chacune dans sa classe, et une seule colonne. Le regroupement par clé de libellé (D273) demanderait un formulaire déclaré par genre.

La vérification résout chaque nom dans chaque classe concrète (`CheckedContentWidget::Table.columns : Vec<Vec<Feature>>`, une liste de propriétés par colonne) ; un nom qu'aucun formulaire de ligne ne montre est refusé dans la même passe que la table sans colonne (`check_table_rows`), une fois les présentations connues.

*Écarté* : marquer dans le formulaire de la classe les champs « de table » ; il faudrait le dire dans onze présentations, et l'ordre des colonnes serait celui des champs. *Écarté* : `rowPer` avec `columns` : aucun besoin, et la colonne de la cible devrait toujours y être.

### D420. Le formulaire de la ligne, généralisé

`GridFor::Row` portait la référence de `rowPer`, absente du formulaire ; il porte maintenant les propriétés que la table montre déjà (`Arc<[Feature]>`, partagé comme un `shared_ptr<const vector>`, gardé dans l'en-tête de la table, `TableHead.row_form`) : une seule pour `rowPer`, celles des colonnes sinon. Ce qui dépendait de « table à une ligne par objet » et ne concerne que le formulaire (choix de la ligne, placement, objet reçu, problèmes des lignes) dépend de « table à formulaire » ; la copie préparée reste propre à `rowPer`. Une table aux colonnes choisies n'est donc copiée qu'au premier changement, et sa ligne sélectionnée peut être un objet du document.

Comme pour `rowPer`, l'option ne vaut que dans le formulaire de l'objet montré. Colonnes, lignes et sélection sont gardées par liste, non par champ : la vérification refuse `columns` pour une liste que le formulaire montre deux fois.

### D421. Titre du formulaire de la ligne

Quand la liste accepte plusieurs classes, `TreeDetail::Object` porte le libellé de la classe, dessiné en titre ; c'est aussi l'infobulle de l'icône de la ligne. Sinon le genre d'une action ne se lirait nulle part. Si la grille est vide, un texte d'Ortelia le dit (`Message::NoOtherSetting`) : un vide passerait pour un oubli.

### D422. Entrées retirées avec leur action

Au moment d'Appliquer, la présentation cherche les actions que le brouillon de l'objet montré ne garde plus, et dont aucune action ajoutée ne reprend l'identifiant (une action renommée a déjà ses entrées), puis les entrées `Item` qui les désignent (`Store::referrers`). La transaction les retire avant de remplacer la branche des actions (`LostEntries`, dans l'écriture du formulaire, `FormView::write`) : après, elles ne désigneraient plus rien, et rien ne dirait lesquelles retirer. Le retrait est celui de la configuration d'une vue, déplacé dans un module commun (`menu_entries`) : l'entrée, puis les menus vidés, puis les séparateurs restés seuls.

Rien n'est demandé ni annoncé : une entrée sans action n'a pas de sens, et l'aperçu le montre aussitôt. *Écarté* : laisser une erreur par entrée, comme pour une icône citée ; une icône se remplace, une entrée de menu sans action ne se répare qu'en la supprimant. *Écarté* : la boîte à trois choix, faite pour une suppression immédiate dans l'arbre.

Le module ne connaît que `ortelia:app` : dans une autre application, un `Item` d'un autre modèle n'est pas concerné (`Model::builtin_class`).

### D423. Application de design

`Actions` a l'icône `action`, un arbre sans enfant et la table (`filter`, `objectIcon`, colonnes `id`, `label`, `shortcut`). Chaque genre a son icône, dessinée pour Ortelia. `Create` a un formulaire déclaré, pour que la classe du contenant vienne avant la référence, qui en dépend. Les onze actions `nouvelle-action-*`, leur sous-menu et leurs libellés disparaissent ; `nouvelles-actions` recrée l'objet s'il manque, comme `nouvelles-icones`.

egui et egui_extras restent en 0.37, sans API nouvelle : le titre est un `Label`, l'infobulle un `on_hover_text`.

## Risks / Trade-offs

- [Format incompatible] → pas de migration, comme pour les versions précédentes ; l'erreur cite la version attendue.
- [Une entrée retirée ne revient pas si l'on recrée l'action plus tard] → il faut la citer de nouveau ; `actions-vue` rendra ce geste court.
- [Onze icônes de 16 pixels à distinguer] → infobulle et titre disent le genre.
