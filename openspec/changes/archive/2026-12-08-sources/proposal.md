# Proposition : `sources`

## Why

Une application d'Ortelia lit ses sources une fois, à l'ouverture, depuis les fichiers que nomme `app.json`, et ne sait que les réécrire au même endroit. L'éditeur de modèles ne peut donc ni partir d'un modèle vide, ni ouvrir un autre fichier de modèle, ni enregistrer ailleurs : il reste attaché au fichier de l'annuaire. C'est le quatrième et dernier changement de l'incrément 12, « Sources, menus et fichiers » (`docs/feuille-de-route-editeur-modeles.md`). Les menus (`menus`), les valeurs par défaut (`valeurs-par-defaut`) et la boîte de choix de fichier native (`docs/essais/boite-fichier.md`) sont faits ; ce changement les assemble.

Critère « Fini quand » de l'incrément, repris ici : dans l'éditeur, « Fichier > Nouveau modèle », le modèle de l'annuaire construit de zéro sans problème de validation, puis « Enregistrer sous » ; le fichier obtenu est utilisé tel quel par l'application 1, ce qui ferme la boucle. Le `*` du nœud du modèle et l'état des entrées du menu suivent les modifications.

## What Changes

- **BREAKING** : `app.json` passe au format 0.18. Une source devient polymorphe par `_type_`, et `File` est le seul genre réalisé : un fichier de `format` `json`. Une source `File` a :
  - `file` facultatif : c'est le fichier ouvert au démarrage ; sans lui, la source démarre vide ;
  - une clé de libellé facultative `label`, qui nomme la source dans les boîtes.
  
  Les deux exemples sont réécrits.
- **État d'exécution d'une source**, gardé par `ortelia-service` :
  - l'emplacement courant, qui peut être absent ;
  - chargée ou en échec ;
  - modifiée ou non, pour chaque source et non plus pour toute l'application.
- **Cinq actions de source**, polymorphes par `_type_` comme `Create` et `Delete` :
  - `NewSource` vide la branche et crée l'objet de tête avec ses valeurs par défaut ;
  - `OpenSource` ouvre la boîte de choix, lit le fichier dans un fragment, et ne le greffe que si la lecture réussit ;
  - `ReloadSource` relit l'emplacement courant ;
  - `SaveSource` écrit à l'emplacement courant, ou fait comme `SaveSourceAs` s'il n'y en a pas ;
  - `SaveSourceAs` ouvre la boîte de choix, écrit, et prend le fichier choisi pour emplacement.
  
  La source visée est nommée par la clé `source` de l'action, et l'action est alors une action de la fenêtre, admise dans la barre de menus. Sans `source`, la source est déduite de la sélection du widget qui cite l'action. Chaque action est grisée, ou élaguée dans un menu contextuel, quand elle ne s'applique pas : par exemple une source en lecture seule, sans emplacement, ou non modifiée.
- **Boîte de choix de fichier native** (`rfd` 0.18 dans `ortelia-ui-egui`, appel asynchrone attaché à la fenêtre) :
  - la présentation émet une demande (ouvrir ou enregistrer, filtre du format, dossier et nom de départ) et la garde comme une boîte ;
  - l'interface ouvre la boîte et rend le chemin choisi, ou l'annulation, par une intention ;
  - les tests répondent sans boîte.
- **Demande d'enregistrement par source** : Nouveau, Ouvrir et Recharger sur une source modifiée demandent d'abord s'il faut l'enregistrer (Enregistrer, Ne pas enregistrer, Annuler).
- `SaveAll` et l'Enregistrer de la fermeture ouvrent la boîte de choix pour chaque source modifiée qui n'a pas d'emplacement, l'une après l'autre.
- **Emplacement dans l'état de session** :
  - l'emplacement courant de chaque source, s'il diffère du `file` de `app.json`, est retenu dans `app.session.json` et rouvert à l'ouverture suivante ;
  - si le fichier retenu a disparu, le `file` de `app.json` est repris, avec un avertissement.
- **`*` dans l'arbre** devant le libellé du nœud qui tient la branche d'une source modifiée : la racine, l'objet de tête d'une référence simple, ou l'objet qui tient une liste.
- **Menu « Fichier » de l'éditeur de modèles** : Nouveau modèle (Ctrl+N), Ouvrir un modèle… (Ctrl+O), Recharger le modèle, un séparateur, Enregistrer (Ctrl+S), Enregistrer sous… (Ctrl+Maj+S), un séparateur, Quitter.
- Boîtes « Ouverture du fichier impossible » (échec d'Ouvrir ou de Recharger, branche intacte) et « Enregistrer les modifications ? ». Les textes correspondants sont en français et en anglais.

Hors périmètre :
- la vue des sources (bouton de la barre d'état, boîte ou widget `Sources`) ;
- les sources `Rest` et `Plugin`, et les sources dynamiques ;
- les fichiers récents ;
- la lecture en tâche de fond : un fichier ouvert ou rechargé est lu dans la boucle de l'interface, comme à l'ouverture ;
- un message à l'utilisateur quand, sous Linux, aucune boîte de choix n'est disponible (ni portail ni `zenity`) : ce cas se confond avec une annulation et paraît dans le journal ;
- les menus des autres widgets ou des vues ;
- le mode design, où les sources deviendront des objets du contexte.

## Capabilities

### New Capabilities
- `data-sources` : les opérations sur une source et son état d'exécution, c'est-à-dire :
  - l'emplacement, chargée ou en échec, modifiée ;
  - Nouveau, Ouvrir, Recharger, Enregistrer et Enregistrer sous ;
  - la source visée, nommée ou déduite de la sélection ;
  - l'applicabilité ;
  - la demande d'enregistrement par source et la boîte d'échec d'ouverture ;
  - le sort des références et de la sélection quand une branche est remplacée.
- `file-chooser` : la demande de fichier émise par la présentation, la boîte native ouverte par l'interface, la réponse par une intention, l'annulation, et les tests sans boîte.

### Modified Capabilities
- `app-config` :
  - format 0.18 ;
  - source polymorphe `File`, `file` facultatif, `label` ;
  - actions de source et leurs clés, admises dans la barre de menus si elles nomment leur source ;
  - unicité de leur raccourci.
- `actions` : les actions de source s'ajoutent aux actions de la fenêtre et des widgets.
- `data-saving` : `SaveAll` et une source sans emplacement ; l'enregistrement par source.
- `unsaved-changes` : modifications suivies par source ; Enregistrer de la fermeture avec des sources sans emplacement.
- `session-state` : emplacement des sources retenu et restauré, fichier disparu.
- `tree-view` : `*` devant le libellé du nœud qui tient la branche d'une source modifiée.
- `ui-texts` : textes des actions de source par défaut, de la boîte de demande d'enregistrement, de l'échec d'ouverture, des filtres de la boîte de choix et de l'avertissement d'un fichier disparu.
- `model-editor` : menu « Fichier » de l'éditeur et boucle Nouveau modèle, puis Enregistrer sous.
- `config-schemas` : une source décrite comme un objet `File`, `file` facultatif, `label`.
- `labels` : une clé de libellé citée par une source est utilisée ; libellé manquant d'une source.
- `ui-snapshots` : capture de l'éditeur avec un modèle modifié (`*` dans l'arbre).

## Impact

- `ortelia-config` :
  - `SourceDef` polymorphe et `file` facultatif ;
  - `ActionDef` et `CheckedActionKind` étendus ;
  - vérification des actions de source (source connue, place dans la barre de menus, raccourcis) ;
  - format 0.18 et schéma de `app.json` régénéré.
- `ortelia-model` : vider une branche et créer son objet de tête avec ses valeurs par défaut, dans une transaction.
- `ortelia-service` :
  - `SourceState` porte un emplacement facultatif ;
  - opérations par source (nouvelle, ouvrir, recharger, écrire ailleurs) et sources modifiées une à une ;
  - ouverture avec les emplacements de la session.
- `ortelia-presentation` :
  - exécution des actions de source et source déduite de la sélection ;
  - demande de fichier en attente, file des enregistrements ;
  - boîtes ;
  - `*` de l'arbre ;
  - emplacements dans l'état de session ;
  - nouveaux messages Fluent.
- `ortelia-ui-egui` :
  - dépendance `rfd` 0.18 ;
  - module de la boîte de choix, remplaçable dans les tests ;
  - dessin des nouvelles boîtes.
- Exemples : `examples/annuaire/app.json` et `examples/model-editor/app.json` au format 0.18, avec le menu « Fichier » de l'éditeur. `cargo xtask gen-data` recopie l'annuaire.
- Documents : `CLAUDE.md`, `docs/architecture-couches.md` (nouvelles décisions) et la feuille de route.
- Poste de développement : `zenity` reste nécessaire dans WSL2 pour voir la boîte.
