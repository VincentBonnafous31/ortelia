# Un seul nœud pour les actions, avec leur table

## Why

En mode design, chaque action est un nœud de l'arbre. Pour les deux actions de l'annuaire, il faut passer par un sous-menu de onze genres, puis aller d'un nœud à l'autre pour comparer les libellés et les raccourcis. Supprimer une action laisse en outre, dans les bandeaux et les menus, des entrées qui ne désignent plus rien : autant d'erreurs à corriger à la main.

Premier changement de l'incrément 23 de `docs/feuille-de-route-annuaire-design.md` (« Actions, menus et jalon »), qui en compte quatre : `table-actions`, `actions-vue` (les actions d'une vue cochées dans sa configuration), `menus-arbre` (bandeaux, menus et barre édités en arbre), `jalon-annuaire`.

## What Changes

- **BREAKING** `app.json` au format 0.42 : `actions` devient un objet obligatoire, dont la liste `items` est facultative (`"actions": {}`), comme `icons` et `presentations`. L'ancien format n'est plus lu.
- L'arbre de la fenêtre de design a un seul nœud « Actions », sans enfant. Son formulaire montre les actions en table : une icône qui dit leur genre, l'identifiant, le libellé et le raccourci, avec un filtre.
- Sous la table, le formulaire de l'action sélectionnée montre ses autres réglages : classe du contenant, référence et classe d'une création, classe d'une suppression, source d'une action de source.
- Un bouton d'ajout propose les onze genres. Les onze entrées de « Nouveau > Nouvelle action » disparaissent.
- Retirer une action retire aussi, à Appliquer et dans la même transaction, les entrées de menu et de bandeau qui la citent, et les menus que cela vide.
- Un contenu en table (`ContentTable`) peut choisir ses colonnes (`columns`) : les autres propriétés d'une ligne se montrent alors dans son formulaire, sous la table.

**Fini quand** : dans une copie de l'annuaire en mode design, on ajoute une action de suppression depuis la table, on lui donne un libellé créé par le bouton `+` et un raccourci, on applique, on enregistre, et l'annuaire rouvert n'a pas d'erreur ; on retire ensuite `supprimer-personne`, et ses entrées disparaissent du bandeau et des menus sans laisser d'erreur.

**Hors périmètre** : proposer et cocher les actions d'une vue (`actions-vue`) ; éditer les bandeaux et les menus autrement que par les formulaires actuels (`menus-arbre`) ; signaler dans la table les raccourcis pris par une autre action avant Appliquer (la vérification le fait après).

## Capabilities

### New Capabilities

- `action-editor` : les actions d'une application réglées en un seul endroit de la fenêtre de design, une table et le formulaire de l'action sélectionnée, et les entrées de menu qui suivent une action retirée.

### Modified Capabilities

- `app-config` : `actions` en objet, format 0.42, `columns` d'un `ContentTable` vérifié, positions `actions.items[i]`.
- `config-schemas` : `actions` et `columns` dans le schéma et dans le modèle `ortelia:app`.
- `configuration-editor` : un seul nœud pour les actions, plus de création d'une action par le menu de l'arbre.
- `form-contents` : contenu en table aux colonnes choisies, avec le formulaire de la ligne sélectionnée.
- `new-application` : contenu de départ, avec `actions` vide.
- `ui-snapshots` : capture de la table des actions.

## Impact

- `ortelia-config` : `ActionsDef`, `ContentTableDef.columns`, erreur `ContentColumns`, positions.
- `ortelia-model` : `app.model.json` (classe `Actions`, `ContentTable.columns`).
- `ortelia-service` : application de design (icônes des genres, présentations, actions, libellés), contenu de départ.
- `ortelia-presentation` : contenu en table à formulaire (généralise `rowPer`), entrées de menu retirées avec leur action (module `menu_entries`, partagé avec la configuration d'une vue).
- `ortelia-ui-egui` : titre du formulaire de la ligne, genre en infobulle de son icône.
- `examples/annuaire/app.json`, `schemas/app.schema.json`, applications d'essai des tests, `xtask`.
