# Conception : éléments d'un formulaire en arbre dans un onglet « Formulaire »

## Context

Trois briques existent, chacune avec une partie de ce qu'il faut :
- **l'arbre d'une vue** (`tree`) : enfants par classe, icônes, libellés, dessin d'un nœud (`draw_node`), mais il lit le document ;
- **le contenu en table** (`form::table`) : ligne sélectionnée, boutons, état gardé par Appliquer, dans la copie de travail, mais à un seul niveau ;
- **le formulaire d'un contenu** (`ContentForm`, D345) : la grille complète d'une classe, pour un objet désigné par `Owner::Row { field, object }`, à toute profondeur du brouillon.

Une section formulaire est une référence simple de `Presentation`. Son brouillon, unique, a pour racine cette référence : ses éléments, à tous les niveaux, sont dans le même `Store`, donc se déplacent sans changer de brouillon.

## Goals / Non-Goals

**Goals:**
- Une brique générique : aucune mention des formulaires ni des présentations dans le code.
- Un formulaire entier fait en une seule fois, sans appliquer entre-temps.

**Non-Goals:** voir « Hors périmètre » de la proposition.

## Decisions

### D350. Un widget `ContentTree`, dont les enfants viennent des présentations

```json
{ "_type_": "Field", "path": "elements",
  "widget": { "_type_": "ContentTree", "fill": { … } } }
```

Le widget ne dit pas ce qui est sous un nœud : c'est la section `tree` de chaque classe, dans le jeu de présentations de la vue, comme pour un arbre de la fenêtre. `Group`, `Tabs` et `Tab` ont déjà la leur, avec leur icône et leur gabarit de libellé. La vérification reprend celle des arbres de la fenêtre (un maillon de contenance).

*Alternatives écartées :* citer les références dans le widget (elles seraient dites deux fois) ; un arbre à part, relié au formulaire par un canal : il lirait le document, et chaque élément s'appliquerait seul, comme aujourd'hui.

### D351. Des lignes lues dans la copie de travail

`FormView` calcule les lignes visibles d'un arbre quand la révision, la copie ou les nœuds pliés changent, comme celles d'une table : objet (`ContentId`), clé (`RowLine::key`), profondeur, dépliable, déplié. Module `form::tree` de `ortelia-presentation`. L'icône vient de `RowIcons` et le libellé d'`ObjectLabels`, tous deux par ligne dessinée. Un brouillon garde les cibles de ses références par leur nom : un gabarit comme `Groupe : {label}` montre donc le nom de la cible, le même texte que dans le document.

Le résultat est un `NodeView`, que dessine `tree::draw_node`, partagé avec l'arbre d'une vue et la boîte de choix.

### D352. Un état par arbre, rangé par chemin

À côté de `TableState`, `TreeState { path, collapsed, selected }`. Les nœuds **repliés** sont gardés, et non les dépliés : un objet ajouté est déplié sans rien écrire, et un formulaire s'ouvre entier. Les nœuds sont nommés par leur clé, qui survit à la copie du contenu ; Appliquer remplace les objets, donc l'état passe par des places, comme `TablePlaces`, une place étant ici la suite des rangs depuis la racine (`[0, 2]`). Un autre objet montré vide l'état.

### D353. Le formulaire du nœud sélectionné

Sous l'arbre, la grille de la classe du nœud, par `object_grids` (D345) : les classes que l'arbre peut atteindre s'ajoutent à celles qu'il construit déjà. Les champs dont la référence est montrée par l'arbre sont retirés de la grille, même d'une grille déduite.

`ContentPath` désigne les contenus de ce formulaire par des références depuis l'objet montré (`[form, elements, elements, columns]`). Deux groupes frères y ont le même chemin. C'est sans ambiguïté parce qu'un seul est montré, à condition que choisir un autre nœud oublie l'état des tables rangées sous le chemin de l'arbre (D344 l'annonçait).

Les réglages sont sous l'arbre, et non à côté : dans une vue de 600 points, une condition n'aurait plus la place de ses lignes. C'est aussi la place du détail d'une table.

### D354. Une seule règle de place

`place_for(classe)` donne la première liste qui accepte la classe : dans le nœud sélectionné, sinon après lui, sinon après chaque ancêtre. Le menu « Ajouter » montre les classes qui ont une place ; il n'y a donc ni choix « dedans ou après », ni entrée sans effet. Ajouter un champ après un groupe se fait en l'ajoutant dedans, puis « Sortir ».

### D355. Déplacer d'une liste à l'autre

`Draft::move_to(objet, parent, référence, rang)` dans `ortelia-model` : détache puis rattache l'objet, donc garde son contenu, ses valeurs et ses cibles. Il refuse, sans rien changer, une classe que la liste n'accepte pas, une liste pleine, ou un parent contenu dans l'objet. `move_by` devient un cas de `move_to`. « Entrer » et « Sortir » calculent leur destination dans la présentation, par la même fonction que l'état actif de leur bouton : un bouton actif réussit toujours.

*Alternative écartée :* le glisser-déposer seul. Il demande des zones de dépôt et ne se fait pas au clavier ; il viendra au changement suivant, `glisser-deposer`, sur `move_to`.

### D356. Les objets manquants sont déclarés

```json
"fill": { "label": "champs-manquants", "class": "Field",
          "attribute": "path", "chooser": "propriete-montree" }
```

Le bouton ajoute un objet par réponse du sélecteur que rien ne montre encore. Le sélecteur `propriete-montree` existe : les attributs et les références non contenantes de la classe de la présentation, celles des classes mères d'abord. C'est exactement ce que montre un formulaire déduit du modèle. Rien n'est implicite : ni la classe `Field`, ni le choix des propriétés ne sont dans le code.

Les réponses sont calculées par le parcours de la boîte de choix (`chooser::Walker`), limité au premier niveau (une réponse d'un seul nom), depuis l'origine cherchée à partir de l'objet qui porte la liste. La copie de travail compte : une classe choisie sans appliquer est suivie. Ce calcul est refait quand la copie ou la révision change, non à chaque image.

*Alternatives écartées :* une action de fenêtre comme `SyncLabels` : elle écrirait le document, et non la copie de travail ; `chooser` omis et pris à l'attribut : celui de `Field.path` accepte aussi les contenances, que l'arbre montre déjà.

### D357. La fenêtre de design

```
[x] Formulaire
Éléments  [+ Ajouter v] [Supprimer] [Monter] [Descendre] [Entrer] [Sortir] [Champs manquants]
  v Groupe : personne-identite
      Champ : nom
      Champ : prenom                         <- sélectionné
    Champ : nombre_enfants
Chemin [ prenom   ] [...]   Libellé [  v ] [+]
Widget [          v ]
Colonnes  ...
```

- `Presentation` : un onglet `onglet-formulaire`, deuxième, avec `form` en `ContentForm`. Le rang des onglets « Table » et suivants change : l'état d'un onglet n'est pas enregistré, donc rien n'est à reprendre.
- `FormSection` : `elements` en `ContentTree`, puis `columns`. Elle perd son icône et son arbre.
- `Presentation.tree` devient `{ "children": [] }`.
- Les dix-sept actions de création d'une section formulaire et de ses éléments sont retirées, avec leurs entrées de menu et leurs libellés.
- Les présentations de `Element`, `Field`, `Group`, `Tabs`, `Tab`, `Separator` et `Text` restent : elles donnent maintenant les nœuds et leurs réglages.

### D358. Dessin et clavier

L'arbre est dans un `Ui` enfant de rôle `Tree`, nommé par son libellé, à la hauteur que `Page` donne déjà à une table qui a un détail, ou davantage : la place que le reste du formulaire laisse libre. Ce reste est dessiné après l'arbre, donc sa hauteur est celle de l'image précédente, gardée dans la mémoire d'egui (`Filling`), et une image de plus est demandée quand elle change. Une table qui a un détail (D331) suit la même règle. Un seul contenu par formulaire, le premier, prend cette place, et il ne rétrécit pas tant qu'un bouton de la souris est enfoncé : le widget pressé reste sous le pointeur. Les flèches et le focus viennent du module `rows`, comme pour les autres listes. Les boutons sont ceux d'une table (`TableButtons`, étendu de « Entrer » et « Sortir »), leurs textes dans `ui.ftl`. egui 0.37 : aucune API qui ne serve déjà dans `ortelia-ui-egui`.

## Risks / Trade-offs

- [Appliquer remplace les objets du formulaire, donc l'état se traduit par places] → même mécanisme que les tables, avec un test par cas (repli, sélection, table du nœud sélectionné).
- [Deux nœuds partagent un `ContentPath`] → état oublié au changement de nœud ; scénario « Deux objets de même classe ».
- [Supprimer un groupe ne demande rien] → comme une ligne de table : Annuler le rend avant Appliquer.
- [La case « Formulaire » décochée retire tout le formulaire] → même garde ; `table-presentations` permettra de le réécrire depuis le modèle.
- [Des tests sélectionnent les nœuds du formulaire dans l'arbre de design] → repris par une fonction commune qui montre l'onglet et sélectionne le nœud.

## Migration Plan

Pas de migration : `app.json` au format 0.38 est refusé. L'annuaire, l'application de design, le générateur de données et les applications d'essai passent au format 0.39.
