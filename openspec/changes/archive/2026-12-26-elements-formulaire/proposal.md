# Proposition : éléments d'un formulaire en arbre dans un onglet « Formulaire »

## Why

Depuis le changement `onglets`, une présentation se règle dans un seul formulaire, sauf son formulaire à elle : ses éléments sont encore des nœuds de l'arbre de design, créés un par un par un menu contextuel. Il faut quitter la présentation pour les régler, chaque élément s'applique à part, et déclarer un formulaire de dix champs demande dix créations.

Ce changement est le deuxième des quatre de l'incrément 21 (« Présentations par classe », `docs/feuille-de-route-annuaire-design.md`) : `onglets` (terminé), `elements-formulaire`, `glisser-deposer`, `table-presentations`.

## What Changes

- **Contenu en arbre** : un widget de champ de plus, `ContentTree`, pour une liste de contenance. Il montre le contenu en arbre, chaque objet avec son icône et son libellé, et, sous l'arbre, le formulaire complet du nœud sélectionné. Ajouter, supprimer et déplacer changent la copie de travail, donc rien n'est définitif avant Appliquer.
- **Nœuds déplacés d'un niveau à l'autre** : monter et descendre dans une liste, faire entrer un nœud dans le précédent, l'en faire sortir.
- **Champs manquants** : un bouton, déclaré par le widget, ajoute d'un clic un objet par propriété qu'aucun ne montre encore.
- **Onglet « Formulaire »** dans le formulaire d'une présentation : la case qui déclare son formulaire, l'arbre de ses éléments, les réglages de l'élément sélectionné et les colonnes de la grille.
- **Arbre de design allégé** : une présentation n'a plus de nœud sous elle. Les créations d'un formulaire et de ses éléments quittent le menu « Nouveau ».
- **BREAKING** `app.json` au format 0.39, sans migration : widget `ContentTree`.

## Capabilities

### New Capabilities

- `content-tree` : un contenu montré en arbre dans un formulaire : nœuds, sélection, réglages du nœud sélectionné, ajout, suppression, déplacement, objets manquants.

### Modified Capabilities

- `app-config` : format 0.39, widget `ContentTree` et sa clé `fill`.
- `config-schemas` : ce widget dans le schéma et dans le modèle `ortelia:app`.
- `form-view` : objet reçu montré comme nœud d'un contenu en arbre.
- `form-contents` : une table qui a un détail s'étend sur la place que le reste du formulaire laisse libre.
- `presentation-editor` : onglet « Formulaire » ; titre anglais de l'onglet « Comportement des champs » corrigé.
- `configuration-editor` : plus de nœud sous une présentation, créations proposées.
- `ui-snapshots` : capture de l'onglet « Formulaire ».

## Impact

- `ortelia-model` : déplacement d'un objet d'une liste à l'autre dans un brouillon ; `app.model.json`.
- `ortelia-config` : widget `ContentTree`, vérification, messages.
- `ortelia-presentation` : arbre d'un contenu, formulaire du nœud sélectionné, objets manquants.
- `ortelia-ui-egui` : dessin de l'arbre et de ses boutons, avec le dessin d'un nœud qui existe déjà.
- `ortelia-service` : application de design ; schémas régénérés ; `examples/annuaire` au format 0.39.
- Aucune dépendance nouvelle.

## Hors périmètre

- Le nœud unique « Présentations », la table des classes, et la case « Formulaire » qui écrirait le formulaire hérité ou déduit : changement `table-presentations`.
- Glisser-déposer un nœud : changement suivant, `glisser-deposer`, qui réutilisera les déplacements de celui-ci.
- Changer la classe d'un nœud (un groupe en onglet) : on ajoute l'autre et on y déplace les éléments.
- Un filtre au-dessus de l'arbre, une sélection multiple, copier et coller.
- Les vues et les splits de la fenêtre restent des nœuds de l'arbre de design : incrément 22.
- Un aperçu dans l'onglet : l'aperçu reste la fenêtre principale, dès Appliquer.

## Fini quand

Sur une copie de l'annuaire, sans JSON : on décoche puis recoche le formulaire de `Personne`, un clic ajoute tous ses champs, on les range dans deux groupes et un onglet avec les boutons de déplacement, on applique une seule fois, et la fenêtre principale montre ce formulaire. Enregistré et rouvert, il est le même.
