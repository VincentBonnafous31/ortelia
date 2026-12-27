# Tâches : configurer une vue à sa place

## 1. Règles de la configuration

- [x] 1.1 Chemins de données possibles d'un modèle (D391) dans `ortelia-config`. Tests des scénarios de « Données proposées », et chaque chemin donné accepté par la vérification, pour les modèles des exemples et un modèle récursif.
- [x] 1.2 Source qui remplit un chemin (D392), et actions qui conviennent à une table pour un chemin donné (D396). Tests : contenue, en partie, chemin abstrait, modèles importés, aucune ; création et suppression qui ne conviennent plus.

## 2. Présentation

- [x] 2.1 Module `view_config` : état par vue, bandeau, retournement, Annuler, « Tout configurer… », vue ajoutée retournée (D389, D390). Tests de « Bandeau d'une vue », « Réglages gardés d'un côté à l'autre », « Vue configurée inactive », « Vue ajoutée à configurer », « Abandon des réglages » et « Tout configurer ».
- [x] 2.2 Genre, données et identifiant, écrits en une transaction (D395), et raisons de refus. Tests de « Genre d'une vue », « Données choisies au départ », « Identifiant d'une vue », « Appliquer les réglages » et « Appliquer impossible ».
- [x] 2.3 Sélection partagée (D394). Tests de « Sélection partagée », « Sélection choisie au départ » et « Canal d'une sélection partagée ».
- [x] 2.4 Fichier nouveau, existant ou aucun, et sa demande (D393). Tests de « Fichier des données », « Fichier nouveau », « Fichier existant » et « Demande d'un fichier de données existant ».
- [x] 2.5 Contenu perdu annoncé et entrées retirées (D396) ; réglages qui suivent la configuration. Tests de « Contenu remplacé annoncé » et « Configuration changée ailleurs ».

## 3. Interface

- [x] 3.1 Bandeau d'une vue et son bouton (D397) ; nom retiré du centre d'une vue vide. Tests sans écran, et captures du mode design regardées puis mises à jour.
- [x] 3.2 Dessin de la configuration. Tests sans écran : une intention par interaction, Appliquer grisé, raisons et avertissement montrés, défilement, menu de la disposition, textes en anglais.
- [x] 3.3 Capture `view_configuration`, regardée avant d'être versionnée.

## 4. Vérification

- [x] 4.1 Test du critère « Fini quand » : fenêtre de l'annuaire refaite par les intentions depuis une application sans contenu, avec un fichier nouveau puis avec `personnes.json`, enregistrée et rouverte, sans problème de validation nouveau.
- [x] 4.2 Documents : `CLAUDE.md`, `docs/architecture-couches.md` (D387 à D397), `docs/feuille-de-route-annuaire-design.md`.
- [x] 4.3 `/code-review`, `/simplify`, `/verifier`, `table-bench` sur 100 000 personnes (seuils inchangés), puis compilation de la version Windows.
- [x] 4.4 Test manuel par l'utilisateur : critères « Fini quand » de la proposition.
