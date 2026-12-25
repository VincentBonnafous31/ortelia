# Tâches

## 1. Format 0.32 (`ortelia-config`, `ortelia-model`, `ortelia-service`)

- [x] 1.1 `creators` et clé `creator` d'un descripteur, version 0.32 ; `app.model.json` (classe `Creator`, `Application.creators`, `PropertyDescriptor.creator`) ; annuaire, application de design, configuration de départ et tests convertis ; `cargo xtask gen-schemas`. Tous les tests au vert, dont la conformité du modèle au schéma (D285).
- [x] 1.2 Vérification des créateurs et des descripteurs qui les citent, erreurs situées, messages dans les deux langues, libellé manquant ; tests des scénarios d'`app-config`, `class-presentations` et `labels`.

## 2. Ajout d'un objet (`ortelia-model`)

- [x] 2.1 Brouillon vide d'une liste et `Edit::append_draft` ; tests : liens résolus, objets existants gardés, journal, liste pleine (D287, D288).
- [x] 2.2 Nom déjà pris dans le document pour un objet à venir ; tests, dont une classe aux noms qualifiés (D289).

## 3. Boîte de création (`ortelia-presentation`)

- [x] 3.1 Bouton d'un champ : actif ou non, dans l'objet montré, une ligne et une cellule ; tests des scénarios de `form-view`.
- [x] 3.2 État de la boîte, champs, saisie, « Créer » grisé, problèmes après la première saisie, changement de langue ; texte « Créer » ; tests des scénarios d'`object-creator` et d'`ui-texts` (D287, D289).
- [x] 3.3 Création et réponse dans le champ : référence, attribut texte, ligne de contenu, saisie en cours gardée, formulaire annulé ; une seule boîte à la fois ; tests (D288, D290).

## 4. Interface (`ortelia-ui-egui`)

- [x] 4.1 Boutons `…` et `+` après un widget, largeurs, Tab dans une cellule ; tests egui_kittest (D291).
- [x] 4.2 Boîte : focus du premier champ, Échap, clic hors de la boîte ; tests egui_kittest.

## 5. Application de design

- [x] 5.1 Créateur `nouveau-texte`, jeu `creation`, descripteurs de tous les champs d'un texte et du message d'une contrainte ; test qui nomme un champ oublié (D286, D292).
- [x] 5.2 Créateurs dans l'arbre, formulaire, création, libellés dans les deux langues ; tests des scénarios de `configuration-editor`.
- [x] 5.3 Test de bout en bout : action créée avec son texte, enregistrée, rouverte ; message d'une contrainte créé.
- [x] 5.4 Capture `design_new_text`, et captures existantes qui changent, regardées avant d'être versionnées.

## 6. Documentation

- [x] 6.1 `CLAUDE.md`, `docs/architecture-couches.md` (D285 à D292), feuille de route.

## 7. Vérification

- [x] 7.1 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh`) au vert.
- [x] 7.2 Test manuel par le porteur du projet : dans une copie de l'annuaire en mode design, créer une action et son texte, un menu et son texte, le message d'une contrainte, puis enregistrer et rouvrir.
