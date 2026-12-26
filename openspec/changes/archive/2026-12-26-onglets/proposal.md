# Proposition : onglets d'un formulaire, et sections d'une présentation en onglets

## Why

Dans la fenêtre de design, les sections d'une présentation (libellé, icône, arbre, table, formulaire) sont autant de nœuds de l'arbre : régler l'affichage d'une classe demande de passer de nœud en nœud, et une section se crée par un menu contextuel. L'incrément 21 (« Présentations par classe », `docs/feuille-de-route-annuaire-design.md`) réunit ces réglages dans un seul formulaire à onglets. Il manque pour cela deux briques aux formulaires d'Ortelia : les onglets, et le formulaire complet d'un objet contenu, qui ne se montre aujourd'hui qu'en lignes compactes.

Ce changement est le premier des trois de l'incrément :
1. `onglets` : les deux briques, et les sections d'une présentation dans des onglets ;
2. `elements-formulaire` : les éléments d'un formulaire en arbre dans l'onglet « Formulaire » ;
3. `table-presentations` : un seul nœud « Présentations », la table des classes et des cases qui écrivent une section héritée ou déduite.

## What Changes

- **Onglets dans un formulaire** : un élément de formulaire de plus, `Tabs`, dont chaque onglet a un titre, une grille et des éléments. Un seul onglet est montré à la fois ; il reste le même quand on passe à un autre objet de la même classe. Le titre d'un onglet porte la marque du problème le plus grave de ses champs.
- **Formulaire d'un contenu** : un widget de champ de plus, `ContentForm`, pour une référence de contenance simple. Il montre dans un cadre le formulaire complet de l'objet contenu, contenus en table compris. Une case à cocher, à la place du titre, crée ou retire cet objet.
- **Présentation en onglets** : dans la fenêtre de design, le formulaire d'une présentation montre sa classe, puis les onglets « Libellé / Icône / Arbre », « Table » et « Comportement des champs ». Une case déclare ou retire chaque section. Les descripteurs de propriété passent en table.
- **Arbre de design allégé** : sous une présentation, il ne reste que le nœud « Formulaire » et ses éléments.
- Un formulaire à onglets se construit sans JSON dans la fenêtre de design, comme un groupe.
- **BREAKING** `app.json` au format 0.38, sans migration : élément `Tabs` et widget `ContentForm`.

## Capabilities

### New Capabilities

- `form-tabs` : les onglets d'un formulaire : onglet courant, valeurs et problèmes des onglets cachés, onglet montré pour un objet reçu.
- `presentation-editor` : le formulaire d'une présentation dans la fenêtre de design, ses onglets et les cases de ses sections.

### Modified Capabilities

- `app-config` : format 0.38, élément `Tabs`, widget `ContentForm`.
- `config-schemas` : ces genres dans le schéma et dans le modèle `ortelia:app`.
- `labels` : titre d'un onglet cité par sa clé.
- `form-contents` : formulaire complet d'un contenu ; contenu en table dans ce formulaire ; onglets aplatis dans une ligne.
- `form-view` : objet reçu montré par le formulaire d'un contenu ; exemple du bouton de choix.
- `image-chooser` : exemple de l'ouverture de la boîte.
- `configuration-editor` : arbre, formulaire d'une table, créations proposées, clic sur un problème.
- `configuration-preview` : onglet courant gardé.
- `ui-snapshots` : capture d'un formulaire à onglets, captures de la fenêtre de design.

## Impact

- `ortelia-config`, `ortelia-model` : `TabsDef`, `TabDef`, widget `ContentForm`, positions (`form.elements[1].tabs[0].elements[2]`), `app.model.json`, schéma.
- `ortelia-presentation` : module `form` ; un contenu y est désigné par un chemin de références et non plus par une seule référence.
- `ortelia-ui-egui` : dessin des onglets et du formulaire d'un contenu.
- `ortelia-service` : application de design (présentation de `Presentation`, présentations de `Tabs` et de `Tab`, actions, libellés, deux icônes).
- `examples/annuaire/app.json` : le numéro du format seulement.
- Aucune dépendance nouvelle.

## Fini quand

Dans une copie de l'annuaire en mode design :
- `Présentation : Personne` montre ses sections en onglets. On retire sa table par sa case, on applique, on la coche de nouveau, on lui ajoute deux colonnes et une icône de colonne, on applique, et la table de la fenêtre principale suit ;
- on ajoute au formulaire de `Personne` un élément « Onglets » de deux onglets, avec des champs dans chacun, on applique, et le formulaire de la fenêtre principale a ces onglets ;
- après Enregistrer, l'application se rouvre à l'identique.

## Hors périmètre

- L'onglet « Formulaire » d'une présentation, et le déplacement d'un champ d'un groupe ou d'un onglet à l'autre : changement `elements-formulaire`.
- Copier une section héritée ou déduite du modèle en cochant sa case : changement `table-presentations`. Ici, une section cochée est vide.
- Une condition de visibilité sur un onglet entier, une icône dans son titre, l'onglet courant dans l'état de session.
- Les piles d'onglets de la fenêtre (vues dans des onglets).
- Un formulaire pour une sélection multiple, et une liste d'attributs pour un requêteur : Ortelia n'a pas encore ces fonctions.
