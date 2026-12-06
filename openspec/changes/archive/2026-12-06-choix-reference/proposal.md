# Proposition : choix d'une référence

## Why

Depuis `references-non-contenantes`, la super-classe d'une classe, le type d'un attribut ou d'une référence et le type de base d'un type de donnée sont des liens vers des objets, mais leur champ dans le formulaire est un texte désactivé : on ne peut changer ni le type d'un attribut, ni la super-classe d'une classe, ce qui rend l'éditeur de modèles inutilisable pour autre chose qu'un renommage.

Ce changement est le deuxième des trois de l'**incrément 10** de `docs/feuille-de-route-editeur-modeles.md` (« Références non contenantes »). Il remplit le deuxième point du critère « Fini quand » de l'incrément : *la super-classe et le type d'un attribut se choisissent dans une liste*. Le premier point (renommer la classe `Personne` met à jour le type de la référence `personnes` dans le fichier enregistré) est rempli par `references-non-contenantes` ; le troisième (supprimer une classe utilisée nomme les objets qui la désignent et laisse le choix) viendra avec `suppression-designee`.

## What Changes

- **Liste des cibles d'une référence simple** : le champ d'une référence non contenante simple devient une liste déroulante (`ComboBox`). Elle propose, avec leur icône et leur libellé (ceux de l'arbre) :
  - les objets vivants de la classe cible et de ses sous-classes, toutes sources confondues, types de base en lecture seule compris ;
  - dans l'ordre du document, c'est-à-dire un parcours en profondeur des contenances depuis la racine ;
  - précédés d'une entrée vide pour une référence facultative (borne inférieure 0) seulement.

  Aucun candidat n'est écarté : une classe peut être choisie comme sa propre super-classe, et les cycles seront signalés par la validation de l'incrément 11.
- **Valeur montrée** : la liste fermée montre l'icône et le libellé de la cible de la copie de travail. Une référence non résolue est montrée par son identifiant, suivi de « (introuvable) ». Elle reste en tête de la liste ouverte, tant qu'aucun autre choix ne la remplace.
- **Copie de travail** : choisir une cible ou l'entrée vide change la copie, comme le choix d'un littéral, et Appliquer écrit le lien dans la même transaction que les valeurs. Annuler, la boîte « Modifications non appliquées » et le bouton Appliquer actif en tiennent compte.
- **Changement de lien dans le Document** : une transaction peut donner à une référence non contenante simple une cible (objet vivant de la classe cible ou d'une sous-classe) ou la vider. Le journal enregistre l'objet, la référence, l'ancien lien et le nouveau (objet, identifiant gardé d'une référence non résolue, ou rien). Une cible d'une autre classe, ou supprimée, est refusée sans rien enregistrer.
- **Source modifiée** : changer un lien rend modifiée la source qui contient l'objet, et elle seule. Aucun identifiant ne change.
- **Lecture seule** : la liste d'un objet d'une source en lecture seule est désactivée, et une intention de choix reçue pour lui ne change rien.
- **`app.json`** : le widget `ComboBox` est accepté sur une référence non contenante simple, et c'est son widget par défaut. `TextField` y reste accepté, pour montrer la référence en texte non modifiable. Une référence multiple n'accepte que `TextField`. Le format reste 0.14 : seule la vérification change, et un fichier valide le reste.
- **Éditeur de modèles** : la super-classe d'une classe, le type d'un attribut, le type d'une référence et le type de base d'un type de donnée se choisissent dans une liste, sans changer son `app.json`.
- **Captures** : `model_editor` et `model_editor_light` mises à jour (le champ `Type` devient une liste) ; nouvelle capture `model_editor_reference_list`, la liste du type d'un attribut ouverte.
- **Documents** : `CLAUDE.md`, `docs/architecture-couches.md` (changement de lien dans le journal, candidats calculés par la présentation), `docs/feuille-de-route-editeur-modeles.md`.

### Hors périmètre

- **Références multiples** (`uses`, liste de cibles) : leur champ reste un texte non modifiable ; une liste à cocher viendra plus tard.
- **Filtrage des candidats** (par une condition, ou pour éviter un cycle d'héritage) : pas de filtrage ; la validation de l'incrément 11 signalera les cycles et les références obligatoires vides.
- **Recherche dans une longue liste** (champ de filtre dans la liste ouverte) : plus tard, si le nombre de candidats l'exige.
- **Boîte de suppression d'un objet désigné** : changement `suppression-designee`.
- **Nouvelle résolution en cours de session** : une référence non résolue ne retrouve pas seule une cible créée ou renommée après l'ouverture. L'utilisateur la choisit dans la liste.
- **Changer un lien depuis une table ou un arbre** (glisser-déposer, cellule modifiable) : plus tard.

## Capabilities

### New Capabilities

Aucune : le choix d'une cible complète les capacités du formulaire et des références non contenantes.

### Modified Capabilities

- `object-references` : le champ d'une référence simple n'est plus un texte désactivé ; source modifiée par le changement d'un lien.
- `change-tracking` : changement de lien enregistré dans le journal, cible refusée.
- `form-view` : widget par défaut d'une référence simple (`ComboBox`) ; référence simple montrée en liste (icône et libellé de la cible, référence non résolue marquée).
- `form-editing` : choix d'une cible dans la liste (candidats, ordre, entrée vide), copie de travail et Appliquer.
- `app-config` : widgets acceptés sur une référence non contenante (`ComboBox` ou `TextField` pour une simple, `TextField` pour une multiple).
- `read-only-sources` : liste désactivée pour un objet d'une source en lecture seule.
- `model-editor` : références de l'éditeur choisies dans une liste.
- `ui-snapshots` : capture de la liste des cibles ouverte.
