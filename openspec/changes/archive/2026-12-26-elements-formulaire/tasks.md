# Tâches : éléments d'un formulaire en arbre dans un onglet « Formulaire »

## 1. Format 0.39 (`ortelia-config`, `ortelia-model`)

- [x] 1.1 Widget `ContentTree` et sa clé `fill` (D350, D356) : lecture, vérification située, enfants d'arbre des classes atteintes ; variantes de `ConfigError`, leurs messages dans les deux langues et leurs exemples. Tests des scénarios d'`app-config`. Jusqu'à la tâche 3, ce widget se montre en lignes.
- [x] 1.2 `app.model.json`, schémas régénérés, table du test de conformité, format 0.39 dans l'annuaire, l'application de design, le générateur de données et les applications d'essai.

## 2. Déplacement dans un brouillon (`ortelia-model`)

- [x] 2.1 `Draft::move_to` (D355), et `move_by` écrit par lui. Tests : contenu et références gardés, classe refusée, liste pleine, parent contenu dans l'objet.

## 3. Arbre d'un contenu (`ortelia-presentation`)

- [x] 3.1 Module `form::tree` : lignes, icônes, libellés, repli, sélection, départ du champ (D351, D352) ; état gardé par la copie, Appliquer et Annuler ; en lignes dans une ligne de contenu. Tests.
- [x] 3.2 Formulaire du nœud sélectionné (D353) : grilles des classes atteintes, contenus de l'arbre retirés, état des tables oublié au changement de nœud, invitation sans sélection. Tests.
- [x] 3.3 Ajouter, supprimer, monter, descendre, entrer, sortir (D354, D355), et leur état actif. Tests.
- [x] 3.4 Objets manquants (D356). Tests, dont la copie de travail, les attributs hérités et l'absence d'origine.
- [x] 3.5 Problèmes par nœud, bandeau et titre d'onglet ; objet reçu montré par son nœud. Tests.

## 4. Dessin (`ortelia-ui-egui`)

- [x] 4.1 Arbre, boutons, réglages dessous, hauteur, défilement jusqu'au nœud à montrer, clavier (D358) ; textes dans les deux catalogues. Tests sans écran.

## 5. Fenêtre de design (`ortelia-service`)

- [x] 5.1 Onglet « Formulaire », `FormSection` en arbre, bouton « Champs manquants » ; nœuds, actions, entrées de menu et libellés retirés (D357). Tests des scénarios de `presentation-editor` et de `configuration-editor` ; tests existants repris par une fonction commune.
- [x] 5.2 Test du critère « Fini quand » : formulaire de `Personne` refait, appliqué une fois, enregistré et rouvert.
- [x] 5.3 Capture `design_form_elements` ; captures de la fenêtre de design refaites et regardées une à une.

## 6. Fin du changement

- [x] 6.1 Documents : `CLAUDE.md`, `docs/architecture-couches.md` (D350 à D358), `docs/feuille-de-route-annuaire-design.md`.
- [x] 6.2 `/code-review`, `/simplify`, `/verifier`, puis compilation de la version Windows.
- [x] 6.3 Test manuel par l'utilisateur, sur une copie de l'annuaire : critères « Fini quand » de la proposition.
