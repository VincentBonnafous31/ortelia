# Proposition : configurer une vue à sa place

## Why

Un clic droit ajoute une vue dans la fenêtre de l'application, mais elle est vide : son widget, sa source et ses canaux se règlent ensuite un par un dans la fenêtre de design, et l'aperçu peut se figer entre deux étapes. Changer les données d'une vue existante demande le même détour. Les réglages essentiels d'une vue doivent se faire à sa place, dans la fenêtre de l'application, et s'appliquer ensemble.

Ce changement est le deuxième des quatre de l'incrément 22 (« Disposition à la souris », `docs/feuille-de-route-annuaire-design.md`), après `menu-disposition`. Il atteint le critère « Fini quand » de l'incrément.

## What Changes

- **Bandeau d'une vue**, en mode design seulement : son identifiant, et un bouton qui passe de la vue réelle à sa configuration, et retour.
- **Configuration d'une vue**, dessinée à la place de la vue :
  - le **genre** : table, arbre, formulaire ou vide ;
  - les **données** d'une table ou d'un arbre, dans la liste des chemins que le modèle permet ;
  - le **fichier** qui remplit ces données, si aucune source ne le fait : nouveau, existant ou aucun ;
  - la **sélection** : à part, ou partagée avec d'autres vues ;
  - l'**identifiant**.
- **Appliquer** écrit tout en une transaction, puis montre la vue réelle ; **Annuler** abandonne les réglages ; **Tout configurer…** montre la vue dans la fenêtre de design.
- **Une vue ajoutée** paraît tout de suite, vide, et montre sa configuration, déjà remplie de propositions.
- **Changer le genre** d'une vue remplace son contenu ; un avertissement le dit avant Appliquer.
- Le format de `app.json` ne change pas.

## Capabilities

### New Capabilities

- `view-configuration` : le bandeau d'une vue en mode design, et la configuration de la vue à sa place : genre, données, fichier, sélection partagée et identifiant.

### Modified Capabilities

- `window-layout` : une vue vide montre son identifiant dans son bandeau, et non plus en son centre.
- `file-chooser` : demande d'un fichier de données existant depuis la configuration d'une vue.
- `change-tracking` : ajout d'un lien à la fin d'une liste de références (les canaux reçus par une vue).
- `ui-snapshots` : capture de la configuration d'une vue.

## Impact

- `ortelia-model` : ajout d'un lien à une liste, dans le journal.
- `ortelia-config` : chemins de données possibles d'un modèle, sources qui remplissent une branche, actions qui conviennent à une table, par les règles de la vérification.
- `ortelia-presentation` : module de la configuration d'une vue, transaction dans `layout_editor`, textes dans les deux catalogues.
- `ortelia-ui-egui` : dessin du bandeau et de la configuration. Les captures du mode design changent, à cause du bandeau.
- Aucune dépendance nouvelle, aucun changement de format.

## Hors périmètre

- **Colonnes, actions, menus, niveaux dépliés, classe d'un formulaire, jeu de présentations, lien de sélection à sens unique** : dans la fenêtre de design, que « Tout configurer… » ouvre sur la vue. Les actions à la souris viennent à l'incrément 23 : une table ajoutée n'a pas de bouton.
- **Changer le fichier d'une source qui existe**, ou retirer une source devenue inutile : dans la fenêtre de design.
- **Modèle et classe racine** : ils se font dans la fenêtre de design avant de choisir une table ou un arbre.
- **Déplacer une vue par son bandeau**, et les piles d'onglets : changements `deplacer-vues` et `pile-onglets`.

## Fini quand

Sur une application sans contenu, dont le modèle et la classe racine sont ceux de l'annuaire : on refait la fenêtre de l'annuaire à la souris, arbre à gauche, table et formulaire à droite, sélection partagée entre les trois, avec un fichier de données nouveau. La fenêtre de design ne montre aucun problème nouveau. On enregistre, on ferme et on rouvre : les trois vues sont là et se suivent. De même avec le `personnes.json` existant, dont les dix personnes paraissent dès Appliquer. Dans l'annuaire, on change ensuite la table en arbre à sa place, après l'avertissement.
