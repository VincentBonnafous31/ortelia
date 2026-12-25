# Proposition : créer un texte depuis le champ qui le choisit

## Why

Une action, un menu ou un titre demande un texte. Pour en donner un nouveau, il faut aujourd'hui quitter l'objet en cours, ouvrir « Libellés », ajouter une ligne, appliquer, revenir et choisir le texte dans la liste. Ce changement est le deuxième des trois de l'incrément 20 (`docs/feuille-de-route-annuaire-design.md`) : le texte se crée depuis le champ qui en a besoin.

## What Changes

- **Bouton `+`** au bout de chaque champ qui choisit un texte dans la fenêtre de design : libellé d'une action, d'une source, d'un menu, d'un champ, d'un groupe, titre de la fenêtre, texte fixe, gabarit d'un libellé, valeur décrite. Le message d'une contrainte, un champ de saisie, l'a aussi.
- **Boîte « Nouveau texte »** : la clé, puis un texte par langue. « Créer » ajoute le texte aux libellés et le choisit dans le champ ; « Annuler » ne crée rien. Une clé vide, déjà prise ou refusée grise « Créer ».
- **BREAKING** `app.json` au format 0.32, sans migration : une liste facultative `creators` de créateurs (objet à créer, liste qui le reçoit), cités par les descripteurs de propriété (`creator`), comme les sélecteurs. Le mécanisme est générique : rien n'est propre aux textes dans le code.
- **Fenêtre de design** : elle montre et modifie les créateurs d'une application, comme ses sélecteurs.

## Capabilities

### New Capabilities

- `object-creator` : boîte qui crée un objet depuis le champ qui le désigne.

### Modified Capabilities

- `app-config` : format 0.32, créateurs déclarés et vérifiés, clé `creator` d'un descripteur.
- `class-presentations` : descripteur d'une propriété qui cite un créateur.
- `config-schemas` : créateurs dans le schéma.
- `configuration-model` : version, créateur cité en référence.
- `configuration-editor` : créateurs dans l'arbre, chemin de leur liste choisi.
- `form-view` : bouton de création d'un champ.
- `form-contents` : contenu en colonnes montré en champs dans la boîte de création.
- `label-editor` : texte créé depuis un champ de la fenêtre de design.
- `labels` : version du format, titre d'un créateur.
- `ui-texts` : bouton « Créer ».
- `ui-snapshots` : capture de la boîte « Nouveau texte ».

## Impact

- `ortelia-config` : types de `app.json`, vérification des créateurs, messages d'erreur dans les deux langues.
- `ortelia-model` : `app.model.json` (classe `Creator`), ajout d'un objet d'un brouillon à une liste du document.
- `ortelia-service` : configuration de départ, application de design (un créateur, les descripteurs qui le citent).
- `ortelia-presentation` : boîte de création, bouton d'un champ, intentions.
- `ortelia-ui-egui` : dessin du bouton et de la boîte.
- `examples/annuaire/app.json`, `schemas/app.schema.json` et les configurations des tests passent au format 0.32.
- Aucune dépendance nouvelle.

## Fini quand

- Dans l'annuaire en mode design, on crée une action et son texte dans les deux langues sans quitter son formulaire ni toucher au JSON ; la fenêtre principale montre l'action avec ce texte, et tout se rouvre.
- Le message d'une contrainte se crée de la même façon.

## Hors périmètre

- **Synchronisation avec le modèle**, textes à traduire ou en trop : changement `synchro-libelles`.
- **Modifier un texte existant** depuis le champ qui le cite : il se modifie dans « Libellés ».
- **Choisir le message d'une contrainte dans une liste** : il reste un champ de saisie, avec le bouton `+`.
- **Clé proposée** d'après l'objet en cours : la clé se saisit.
- **Boîte ouverte depuis une autre** : un champ de la boîte de création n'a ni bouton `…` ni bouton `+`.
