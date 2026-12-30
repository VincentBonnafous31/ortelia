# Conception

## Context

La fenêtre de design est elle-même une application décrite par `crates/ortelia-service/builtin/design/app.json`. Les onglets (`Tabs`) et les groupes avec titre (`Group`) sont des éléments de formulaire que toute application peut utiliser.

## Goals / Non-Goals

**Goals :** plus de place pour les colonnes ; retrouver une option par son sujet.

**Non-Goals :** du code propre à ce formulaire.

## Decisions

1. **De la configuration seulement** : le formulaire de `TableSection` change dans `ortelia-service`, sans une ligne de code dans les autres crates.
2. **`Options` en dernier** : le premier onglet est celui qui s'ouvre. Les colonnes se modifient bien plus souvent que les options. Les onglets existants gardent aussi leur rang.
3. **Trois groupes** plutôt qu'une suite de douze options : ce que la table montre, ce qui l'entoure et la filtre, ce que l'utilisateur peut y changer. Chacun a sa grille de trois options par ligne.

## Risks / Trade-offs

- [Une option n'est plus visible dès l'ouverture de l'onglet `Table`] → un clic de plus, pour un réglage que l'on fait une fois ; le guide nomme l'onglet.
