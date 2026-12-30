# Conception

## Context

Les boutons d'une liste sont donnés par la présentation (`TableButtons`, `TreeButtons`) et dessinés par l'interface dans la ligne qui porte aussi le libellé, le bandeau, le filtre et le nombre d'éléments (`form/table.rs`, `form/tree.rs` de `ortelia-ui-egui`). `form/split.rs` donne à la liste sa place, sa hauteur et celle de sa fiche.

## Goals / Non-Goals

**Goals :** une ligne de moins au-dessus d'une liste ; les mêmes gestes et les mêmes noms dans les deux dispositions ; un seul endroit qui décide des boutons actifs.

**Non-Goals :** changer ce que font les boutons ; une disposition choisie par l'utilisateur de l'application.

## Decisions

1. **La clé `buttons` est sur la liste** (`ContentTable`, `ContentTree`), et non sur `ContentWithForm` : une liste sans fiche a les mêmes boutons. Dans le modèle `ortelia:app`, l'attribut est sur leur super-classe `ContentViewer`.
2. **Une énumération, `above` et `left`**, plutôt qu'un booléen : elle se lit seule dans `app.json`, comme `side`, et accepte une autre place plus tard.
3. **`above` par défaut.** Un bouton qui a un texte se comprend sans l'essayer : c'est mieux pour une application que l'on ouvre de temps en temps. La colonne est pour les écrans denses, comme la fenêtre de design.
4. **La présentation dit seule s'il y a une colonne** (`FormRef::has_button_column`, `ortelia-presentation`) : la place est déclarée, et la liste a des boutons. Le dessin et le calcul des largeurs posent la même question, si bien qu'une table en lecture seule ne réserve rien. Les intentions et l'état des boutons restent ceux de `TableButtons` et `TreeButtons` : les deux dispositions ne peuvent pas diverger.
5. **Une seule fonction dessine une commande** (`ortelia-ui-egui`) : elle prend le nom, l'icône et l'intention, et rend un bouton à texte ou à icône selon la place. Le nom d'un bouton à icône est aussi son nom accessible et son infobulle, même désactivé.
6. **Les boutons au texte déclaré restent au-dessus** (`fill`, `prefill`, entrées de `toolbar`) : leur texte est dans `app.json`, sans icône, et dit ce qu'une icône ne dirait pas.
7. **La colonne appartient à la liste** : `form/split.rs` la dessine à gauche des lignes, dans la place de la liste. La fiche placée au-dessous garde toute la largeur. Placée à droite, elle suit la liste, dont la largeur minimale compte la colonne.
8. **Une liste est au moins aussi haute que sa colonne**, sinon des boutons seraient coupés ou déborderaient sur la fiche. C'est la raison de garder `above` pour les listes courtes, prises entre d'autres champs, comme les langues.
9. **Six icônes SVG** dessinées pour Ortelia (`crates/ortelia-ui-egui/icons`), au trait et au bleu de celles du bandeau d'un arbre ; vert pour ajouter, rouge pour supprimer. egui atténue lui-même l'image d'un bouton désactivé.

**Alternatives écartées**

- Des icônes dans la ligne au-dessus : la largeur est gagnée, mais pas la hauteur.
- Un menu contextuel sur les lignes : invisible, et rien à cliquer dans une liste vide.
- Les six boutons d'un arbre sur deux colonnes : deux fois plus large, pour les seules listes très basses.

Bibliothèques : egui 0.37.0, dont les boutons à image servent déjà au bandeau d'un arbre. Aucune nouvelle.

## Risks / Trade-offs

- [Une icône se comprend moins vite qu'un texte] → une infobulle, un ordre fixe, et les textes par défaut.
- [Une liste d'une ligne prend plus de hauteur] → `above` pour les listes courtes de la fenêtre de design.
- [Les libellés ont deux boutons d'ajout, un par classe] → un menu à la place : un clic de plus, mais une ligne plus courte.
