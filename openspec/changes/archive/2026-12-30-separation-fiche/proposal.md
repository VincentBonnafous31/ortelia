# Une séparation entre une liste et sa fiche

## Why

Dans un formulaire, la hauteur d'une table ou d'un arbre qui a une fiche dessous dépend de cette fiche : la liste grandit quand la fiche est courte, et rétrécit quand elle est longue. À chaque sélection, tout bouge. Le défaut se voit surtout en mode design, dont les formulaires sont les plus chargés. C'est le premier sujet du thème « Ergonomie » de la feuille de route.

## What Changes

- La taille d'une liste avec fiche ne dépend plus ni de la fiche, ni de la ligne sélectionnée, ni du nombre de lignes.
- **Séparation** : quand la liste et sa fiche terminent le formulaire d'une vue, elles se partagent toute la place qui reste. Chacune défile seule, et une séparation se glisse entre elles.
- **Poignée** : ailleurs (dans une autre fiche, un groupe ou un onglet, ou avant d'autres champs), le formulaire défile comme aujourd'hui, et le bord de la liste se glisse.
- Fiche à droite : la même chose, en largeur.
- Un double-clic rend à la liste sa taille de départ.
- La taille choisie est gardée pour chaque liste, quel que soit l'objet montré, et enregistrée dans l'état de session, y compris pour la fenêtre de design.

Le format de `app.json` ne change pas.

Fini quand : en mode design, on choisit une classe après l'autre dans la table des présentations sans que la table change de hauteur ; on agrandit la table en glissant la séparation, on ferme l'application, on la rouvre, et la table a la hauteur choisie.

Hors périmètre :

- le clic qui ouvre une liste de choix et les cellules en textes : changement suivant ;
- une séparation, au lieu d'une poignée, pour une liste dans un onglet ou un groupe ;
- des tailles communes à toutes les applications, qui demandent un dossier de réglages propre à l'utilisateur ;
- les tables et les arbres sans fiche.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `form-contents` : taille d'une liste avec fiche, séparation, poignée, taille choisie par l'utilisateur.
- `content-tree` : hauteur d'un arbre avec fiche.
- `session-state` : tailles des listes, dans les vues et dans la fenêtre de design.

## Impact

`ortelia-presentation` (taille choisie, intention, état de session), `ortelia-ui-egui` (séparation, poignée, dessin d'une liste avec sa fiche). Captures d'image des formulaires à mettre à jour. Guide, architecture, conventions egui, historique et feuille de route. Aucune bibliothèque de plus.
