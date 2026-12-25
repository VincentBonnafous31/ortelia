# Proposition : un nœud, un formulaire et une table pour les langues et les libellés

## Why

Dans la fenêtre de design, les libellés se créent et se traduisent un par un, chacun dans son nœud : 21 nœuds pour l'annuaire, 434 pour l'application de design. Aucune vue ne montre les textes de toutes les langues ensemble. Ce changement est le premier des trois de l'incrément 20 (`docs/feuille-de-route-annuaire-design.md`), consacré aux libellés ; les icônes passent dans un incrément à part.

## What Changes

- **BREAKING** `app.json` au format 0.31, sans migration : `labels` devient un objet, qui regroupe les langues (`languages`) et les libellés (`items`). La clé `languages` de l'application disparaît.
- **Un seul nœud « Libellés »** sous « Application », à la place d'un nœud par langue et par libellé.
- **Son formulaire** montre les langues, que l'on ajoute, retire et ordonne, puis tous les libellés dans une table : une ligne par libellé, une colonne par langue. Les textes se saisissent dans la table ; les boutons au-dessus d'elle ajoutent un libellé ou suppriment la ligne sélectionnée ; un clic sur un en-tête la trie. Tout passe par Appliquer.
- **Retirer une langue** retire aussi ses textes ; renommer son code, ou la clé d'un texte, garde ce qui les cite.
- **Contenu en table** (`ContentTable`) : une vraie table, comme celle des personnes, et non plus des champs empilés : lignes et colonnes séparées, colonnes redimensionnables, ligne sélectionnée, boutons au-dessus, défilement propre avec les en-têtes fixes. Elle accepte plusieurs classes, un filtre facultatif (`filter`) et, pour une liste sans ordre, le tri par les en-têtes. Toutes les tables de la fenêtre de design prennent cet aspect.
- **Nouveau widget de champ `ContentColumns`** : dans une table, montre un contenu en colonnes, une par objet désigné. Il est générique : une colonne par langue ici, une par mois ailleurs.

## Capabilities

### New Capabilities

- `label-editor` : nœud et formulaire des langues et des libellés dans la fenêtre de design.

### Modified Capabilities

- `app-config` : format 0.31, `labels` en objet, `ContentTable` et `ContentColumns` vérifiés.
- `labels` : déclaration des langues et des libellés.
- `form-contents` : table de plusieurs classes, colonnes par objet désigné, ligne sélectionnée et boutons au-dessus, tri, filtre, défilement propre, références gardées par Appliquer, ligne d'un objet reçu.
- `configuration-editor` : arbre, contenus montrés dans un formulaire, créations, chemins.
- `configuration-model` : version, configuration de l'annuaire en données.
- `config-schemas` : `labels`, `ContentTable`, `ContentColumns`.
- `app-context`, `new-application` : application vide au nouveau format.
- `form-view` : la liste d'une référence nomme par son nom qualifié une cible comme `Personne.nom`.
- `ui-snapshots` : capture du formulaire des libellés.

## Impact

- `ortelia-config` : types de `app.json`, vérification des deux widgets, positions des erreurs, messages dans les deux langues.
- `ortelia-model` : `app.model.json`, application des brouillons qui garde les références.
- `ortelia-service` : configuration de départ, application de design.
- `ortelia-presentation` : contenus d'un formulaire (`form::content`, `form::table`) : colonnes, filtre, tri, ligne sélectionnée, boutons.
- `ortelia-ui-egui` : dessin d'un contenu en table par `egui_extras::TableBuilder`, comme la table de la fenêtre.
- `examples/annuaire/app.json`, `schemas/app.schema.json` et les configurations des tests passent au format 0.31.
- Aucune dépendance nouvelle.

## Fini quand

- Dans l'annuaire en mode design, on traduit un libellé, on ajoute un texte et une langue, le tout dans un seul formulaire et sans JSON ; la fenêtre principale suit, et tout se rouvre.
- Une langue retirée part avec ses textes, sans laisser d'erreur.
- Le formulaire des 434 libellés de l'application de design reste fluide.

## Hors périmètre

- **Synchronisation avec le modèle**, bouton « Synchroniser », textes à traduire ou en trop, message d'une contrainte dont le texte manque, nom `{prenom}` suivi dans un gabarit : changement `synchro-libelles`.
- **Bouton `+` après un champ libellé** : changement `creation-texte`.
- **Icônes** : un autre incrément.
- **Clé citée par le message d'une contrainte** : c'est un texte du modèle ; renommer la clé ne le change pas, comme aujourd'hui.
