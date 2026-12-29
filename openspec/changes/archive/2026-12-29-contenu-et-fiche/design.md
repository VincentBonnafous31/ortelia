# Conception : contenu et fiche

## Context

- Une table du contenu montre trois choses selon ses options : rien, un « détail » en lignes, ou le formulaire de la ligne (`columns`, `rowPer`). Ce formulaire n'existe que dans le formulaire de l'objet montré, jamais dans un formulaire imbriqué.
- Un arbre du contenu montre toujours le formulaire de son nœud, à toute profondeur.
- La section table d'une présentation est lue par les vues tables seulement.

## Goals / Non-Goals

**Goals :** une seule description des colonnes ; une fiche demandée, et placée.

**Non-Goals :** réglage de la séparation à la souris ; `rowPer` dans un formulaire imbriqué.

## Decisions

### Un widget qui en contient un autre

`ContentWithForm { viewer, side }`, où `viewer` est une table ou un arbre. Dans `app.model.json`, une classe abstraite `ContentViewer` est leur super-classe : le choix proposé en mode design en découle, sans code. Chaque option reste à sa place : le filtre dans la table, les objets manquants dans l'arbre.

*Alternative écartée :* une clé `form` dans la table et dans l'arbre. Deux fois la même option, et l'utilisateur ne voit pas deux widgets différents.

### La section table, sans option dans le widget

La table cherche la section comme une vue table, dans le jeu de présentations de la vue. Pour d'autres colonnes à un endroit, on déclare un autre jeu. Les contenus en colonnes (`ContentColumns`) suivent les colonnes de la section : une vue table ne sait pas les montrer, la section ne peut donc pas les citer.

*Alternative écartée :* garder `columns` en plus. Ce sont les deux descriptions que l'essai a reprochées.

### Les cellules restent les champs du formulaire

Le formulaire en ligne d'une classe (`RowForm`) garde ses champs, et gagne la liste de ceux que la table montre. Une propriété sans champ dans le formulaire reçoit un champ sans option, ignoré par l'affichage en lignes.

### Le détail disparaît, la fiche s'imbrique

La fiche est retrouvée par le chemin du contenu et par le conteneur de l'objet sélectionné, comme celle d'un nœud d'arbre : elle marche alors à toute profondeur. Le détail en lignes, son invitation et leurs cas particuliers sont supprimés. Après Appliquer, les états sont retrouvés du plus proche de l'objet montré au plus profond, car le contenu d'une fiche dépend de la ligne sélectionnée au-dessus.

### La fiche ne répète pas les colonnes

Elle montre ce que la table ne montre pas. C'est ce que fait déjà la fenêtre de design pour les actions et les libellés.

## Risks / Trade-offs

- **Une section table change aussi les tables du contenu** : c'est le but, mais la table des libellés et celle des actions de la fenêtre de design doivent avoir leur section.
- **À droite, la largeur manque** : le formulaire demande la largeur des deux, et défile de côté en dessous.
