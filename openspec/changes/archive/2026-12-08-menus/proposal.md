# Proposition : menus

## Why

Les opérations à venir sur les sources (créer, ouvrir, recharger, enregistrer une source) seront des actions, et une application doit pouvoir les placer où elle veut : dans le menu principal, le bandeau d'une table, le menu contextuel d'une table ou d'un arbre. Aujourd'hui, le menu principal est écrit en dur (« Fichier » avec Enregistrer et Quitter, « Affichage » avec Langue), et les widgets ne citent que des listes plates d'actions, sans séparateur ni sous-menu. Le menu contextuel de l'arbre de l'éditeur de modèles aligne ainsi dix entrées sans structure.

Ce changement est le premier de l'**incrément 12** de `docs/feuille-de-route-editeur-modeles.md` (« Sources, menus et fichiers »). Il pose la forme des menus avant les actions de source (changement `sources`), qui s'y placeront sans changer le format. Critère « Fini quand » de l'incrément : *dans l'éditeur, « Fichier > Nouveau modèle », le modèle de l'annuaire construit de zéro sans problème de validation, puis « Enregistrer sous » : le fichier obtenu est utilisé tel quel par l'application 1 ; le `*` du nœud du modèle et l'état des entrées du menu suivent les modifications*. Ce changement n'en remplit aucun point seul : il fournit le menu « Fichier » déclaré où les actions de source prendront place.

Décisions prises le 2026-12-08 :
- le menu principal est **entièrement déclaré** dans `app.json` ; sans déclaration, Ortelia donne le menu d'aujourd'hui ;
- **les actions sont des verbes, les menus de la structure** : une action est déclarée une fois et citée par son identifiant ; un menu contient ses entrées, et un sous-menu est contenu dans son menu, ce qui rend la récursion lisible dans le fichier ;
- la même forme d'entrées sert à la barre de menus, au bandeau d'une table et aux menus contextuels ;
- `Ctrl+S` n'est plus réservé par Ortelia : c'est le raccourci de l'action qui le déclare.

## What Changes

- **Entrées de menu** : une entrée est un objet polymorphe par `_type_` :
  - `Menu` : une clé de libellé (`label`) et des entrées (`entries`), donc des sous-menus à toute profondeur ;
  - `Item` : cite une action par son identifiant (`action`) ; son libellé et son raccourci sont ceux de l'action ;
  - `Separator` ;
  - `Languages` : se déplie en une entrée par langue de `languages`, la langue courante marquée ; permis seulement dans un `Menu`.
- **Barre de menus déclarée** : `window.menu`, une liste de `Menu`. Sans elle, la barre est celle d'aujourd'hui : « Fichier » (Enregistrer, Ctrl+S ; Quitter) et « Affichage » (Langue), aux textes d'Ortelia.
- **Bandeau et menus contextuels** : **BREAKING** : `toolbar` (table) et `contextMenu` (table, arbre) deviennent des listes d'entrées, et non plus d'identifiants. Dans le bandeau, un `Item` reste un bouton, un `Separator` un trait vertical, et un `Menu` un bouton déroulant. Dans un menu contextuel, un `Menu` est un sous-menu.
- **Affichage des entrées** : dans la barre de menus et le bandeau, une entrée dont l'action ne s'applique pas est grisée, et un sous-menu dont aucune entrée ne peut être choisie est grisé. Dans un menu contextuel, comme aujourd'hui, seules les entrées qui s'appliquent sont montrées : un sous-menu sans entrée montrée disparaît, et les séparateurs en tête, en fin ou à la suite sont retirés.
- **Actions de la fenêtre** : deux nouveaux genres d'action, `SaveAll` (enregistrer les sources modifiées, l'actuel « Fichier > Enregistrer ») et `Quit` (la demande de fermeture, avec la boîte des modifications non enregistrées). Ils ne dépendent d'aucune sélection, se citent partout, et leur libellé est facultatif : par défaut, les textes d'Ortelia `Enregistrer` et `Quitter`. `Create` et `Delete`, qui ont besoin de la sélection d'un widget, sont refusés dans la barre de menus.
- **Raccourcis** : le raccourci d'une action de la fenêtre agit partout, hors d'une boîte, dès que l'action est citée par une entrée. Il ne peut être celui d'aucune autre action. Le raccourci d'une action d'un widget agit comme aujourd'hui, quand le widget qui la propose a le focus, et reste unique parmi les actions de ce widget. Les raccourcis sont montrés dans la barre de menus comme dans les menus contextuels.
- **Vérification** : une entrée `Item` cite une action déclarée, au plus une fois dans une même liste d'entrées ; un `Menu` a au moins une entrée ; le premier niveau de `window.menu` n'a que des `Menu` ; `Languages` n'est permis que dans un `Menu`. Une erreur cite l'endroit (la vue, ou la barre de menus) et l'action ou l'entrée fautive.
- **Libellés** : la clé d'un `Menu` et celle d'une action de la fenêtre sont des clés libres, signalées si elles manquent, et comptées comme citées.
- **Format** : **BREAKING** : `app.json` passe au **format 0.17**.
- **Exemples** :
  - l'annuaire réécrit son bandeau et ses menus contextuels dans la nouvelle forme et garde la barre de menus par défaut ;
  - l'éditeur de modèles déclare sa barre de menus (« Fichier » : Enregistrer, séparateur, Quitter ; « Affichage » : Langue) et range les créations de son menu contextuel dans un sous-menu « Nouveau », suivi d'un séparateur et de « Supprimer ».
- **Schéma et documents** : JSON Schema de `app.json` régénéré, `CLAUDE.md`, `docs/architecture-couches.md` (actions et menus), `docs/feuille-de-route-editeur-modeles.md` (avancement de l'incrément 12).

### Hors périmètre

- Les actions de source (`NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`) et la boîte de choix de fichier : changements suivants de l'incrément 12.
- Le menu d'une vue, et le bandeau d'un arbre ou d'un formulaire : la forme des entrées le permettra, quand une application en aura besoin.
- Les entrées dynamiques autres que `Languages` (fichiers récents d'une source).
- Les icônes dans les entrées de menu et les cases à cocher.
- Une entrée de menu qui porterait son propre libellé à la place de celui de l'action.

## Capabilities

### New Capabilities
- `menus` : entrées de menu (`Menu`, `Item`, `Separator`, `Languages`), barre de menus déclarée ou par défaut, entrées grisées ou masquées, sous-menus et boutons déroulants, interactions traduites en intentions.

### Modified Capabilities
- `actions` : bandeau et menu contextuel faits d'entrées ; actions de la fenêtre `SaveAll` et `Quit` ; raccourci d'une action de la fenêtre, qui agit partout ; raccourcis montrés dans la barre de menus.
- `app-config` : format 0.17 ; genres d'action `SaveAll` et `Quit` ; `toolbar` et `contextMenu` en entrées ; `window.menu` ; vérification des entrées ; `Ctrl+S` libre ; raccourci d'une action de la fenêtre unique parmi toutes les actions.
- `data-saving` : « Fichier > Enregistrer » devient l'action `SaveAll` du menu par défaut.
- `ui-language` : le sous-menu « Langue » devient l'entrée `Languages`, placée par la barre de menus.
- `ui-texts` : textes du menu par défaut, libellés par défaut de `SaveAll` et `Quit`.
- `labels` : clés libres des menus et des actions de la fenêtre.
- `model-editor` : barre de menus déclarée, sous-menu « Nouveau » du menu contextuel de l'arbre.
- `ui-snapshots` : capture du sous-menu « Nouveau » de l'éditeur.

## Impact

- `ortelia-config` : types de `app.json` (`ActionDef` avec `SaveAll` et `Quit`, `MenuEntryDef`, `WindowDef::menu`, `toolbar` et `contextMenu` des widgets), vérification des entrées et des raccourcis, nouvelles erreurs et leurs messages (`config.ftl`), fin de l'erreur `ReservedShortcut`.
- `ortelia-presentation` : modèle de menu générique (barre, bandeau, menu contextuel), menu par défaut, raccourcis de la fenêtre, exécution de `SaveAll` et `Quit`, libellés des menus.
- `ortelia-ui-egui` : dessin récursif des entrées (barre de menus, bandeau avec bouton déroulant, menu contextuel avec sous-menus), raccourcis de la fenêtre à la place du seul Ctrl+S.
- `schemas/app.schema.json`, `examples/annuaire/app.json`, `examples/model-editor/app.json`, `xtask` (`gen-data` recopie `app.json` de l'annuaire, sans changement de code).
- Aucune nouvelle dépendance.
