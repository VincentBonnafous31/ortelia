# Proposition : bandeaux, menus contextuels et barre de la fenêtre édités en arbre

## Why

Les menus d'une application se règlent aujourd'hui en lignes, dans le formulaire de la vue ou de la fenêtre : un sous-menu y est difficile à lire, et une entrée ne se déplace que d'un rang à la fois, dans sa propre liste. Pour ajouter un seul menu à la barre par défaut, il faut la reconstruire entière : trois actions, trois textes et cinq entrées.

Ce changement est le troisième des quatre de l'incrément 23 (« Actions, menus et jalon », `docs/feuille-de-route-annuaire-design.md`), après `table-actions` et `actions-vue`. Il avance vers son critère « Fini quand », le jalon de l'application 3.

## What Changes

- **Menus en arbre** : le bandeau d'une table, les menus contextuels et la barre de la fenêtre se montrent chacun en arbre, avec les boutons, les réglages du nœud sélectionné et le glisser-déposer déjà faits pour les éléments d'un formulaire.
- **Formulaire d'une vue** : son widget se montre par un formulaire complet, sous la liste de son genre ; une table a trois onglets (« Données », « Bandeau », « Menu contextuel »), un arbre deux.
- **Barre par défaut** : un bouton écrit dans `app.json` la barre qu'Ortelia montre sans `window.menu` : ses menus, ses actions et leurs textes. On part de cette copie pour la changer.
- **BREAKING** `app.json` au format 0.43, sans migration : clé facultative `prefill` d'un widget `ContentTree`, de valeur `ortelia:menu-bar`.

## Capabilities

### New Capabilities

- `menu-editor` : les menus de la configuration édités en arbre dans la fenêtre de design, et la barre par défaut écrite dans la configuration.

### Modified Capabilities

- `app-config` : format 0.43 ; `prefill` d'un `ContentTree` vérifié.
- `config-schemas` : cette clé dans le schéma et dans le modèle `ortelia:app`.
- `configuration-editor` : widget d'une vue montré par un formulaire complet.
- `object-creator` : scénario d'une ligne de contenu, pris hors de la barre de menus.
- `ui-snapshots` : capture de la barre de menus éditée.

## Impact

- `ortelia-config` : clé et vérification ; `ortelia-model` : `app.model.json` ; schéma régénéré.
- `ortelia-service` : application de design (formulaires d'une vue, d'une table, d'un arbre et de la fenêtre, icône d'un menu).
- `ortelia-presentation` : module `menu_bar_copy`, bouton d'un contenu en arbre, textes des deux catalogues.
- `ortelia-ui-egui` : ce bouton ; une capture.
- Aucune dépendance nouvelle.

## Hors périmètre

- **Bandeau d'un contenu en table** (`toolbar` d'un `ContentTable`) : il reste en lignes, dans les réglages d'un champ.
- **Déplacer une entrée d'un menu à un autre arbre** (du bandeau au menu contextuel) : les cases de la configuration d'une vue le font.
- **Classes proposées par « Ajouter » selon la place** : une entrée mise au premier niveau de la barre est signalée par la vérification.
- **Menus édités à leur place** dans la fenêtre principale.

## Fini quand

Dans une copie de l'annuaire en mode design : on sélectionne la fenêtre, « Barre par défaut » écrit les menus « Fichier » et « Affichage », et la barre de la fenêtre principale ne change pas. On ajoute un menu « Personnes », on y met une entrée, on la glisse dans « Fichier », on supprime le menu vide et on applique : la barre suit. On range de même le bandeau et le menu contextuel de la table. On enregistre et on rouvre, sans erreur.
