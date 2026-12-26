# Conception : onglets d'un formulaire, et sections d'une présentation en onglets

## Context

Un formulaire (`FormGrid`, `ortelia-presentation`) est une grille de cellules, dont un groupe est une cellule qui a sa propre grille. Il montre un objet ; ce que cet objet contient se montre en lignes ou en table (`form-contents`), avec ces règles :
- la copie de travail d'un contenu est un brouillon (`Draft`), un par référence de contenance de l'objet montré, fait au premier changement et appliqué avec les autres ;
- l'objet d'une ligne est désigné par `Owner::Row { field, object }`, `field` étant la référence qui a le brouillon ; `FormRef::row` donne le formulaire de cet objet, avec ses champs, ses boîtes de choix et ses problèmes ;
- une ligne n'a que les champs de sa classe, mis à la suite (`RowForm`), et une table n'existe que dans le formulaire de l'objet montré : son filtre, son tri et sa ligne sélectionnée sont rangés sous cette seule référence.

Les sections d'une présentation sont des références simples de `Presentation`. Montrées en lignes, elles perdraient ce qui fait leur formulaire : la table des colonnes, son détail, les groupes.

## Goals / Non-Goals

**Goals:**
- Deux briques génériques, utilisables par toute application : rien de propre aux présentations dans le code.
- Des chemins et des conditions qui se choisissent dès que la classe est choisie, sans appliquer entre-temps.

**Non-Goals:**
- Un formulaire complet pour la ligne sélectionnée d'une table : le changement `table-presentations` le fera avec les mêmes briques (D344 le prépare).
- Voir aussi « Hors périmètre » de la proposition.

## Decisions

### D341. Les onglets sont un élément de formulaire

```json
{ "_type_": "Tabs", "tabs": [
    { "label": "onglet-table", "elements": [ … ] },
    { "label": "onglet-comportement", "elements": [ … ] } ] }
```

`Element::Tabs(TabsDef { tabs, cell, visible })` et `TabDef { label, columns, elements }` dans `ortelia-config`. `tabs` a au moins un onglet et `label` est obligatoire : un onglet sans titre ne se choisit pas. Un onglet a une grille et des éléments, comme un groupe, et se vérifie par le même code. L'élément se place comme un groupe (toute la ligne par défaut) et peut être dans un groupe ou dans un autre onglet. Les champs hors des onglets restent toujours visibles : la classe d'une présentation est au-dessus des siens.

*Alternatives écartées :*
- des onglets au niveau du formulaire seulement (`form.tabs`) : rien ne pourrait rester au-dessus d'eux ;
- un groupe à la clé `tabs: true` dont les enfants seraient les onglets : un groupe sans titre ou un champ y serait un onglet sans nom.

Le nom `Tabs` est pris par cet élément : une pile d'onglets de la fenêtre, si elle vient, aura un autre genre (`Stack`), car un genre ne désigne qu'un objet dans le schéma.

### D342. L'onglet courant est un état de la vue, gardé par classe

`FormView` garde le rang de l'onglet courant de chaque élément `Tabs`, sous les noms des références qui mènent au contenu qui le montre, le nom de la classe du formulaire et le rang de l'élément dans ce formulaire. Des noms, et non des indices du modèle : ils valent encore quand l'aperçu a reconstruit le modèle ; une classe renommée en mode design revient à son premier onglet. Passer d'une présentation à l'autre garde donc l'onglet « Table ». Changer d'onglet ne change ni le document, ni la copie de travail ; c'est possible en lecture seule et sans objet. Le champ quitté est lu d'abord (`leave_field`), comme pour un tri. À une reconstruction de l'aperçu (`FormView::carry`), le rang est repris s'il existe encore.

*Alternatives écartées :* l'état dans l'interface (egui le ferait seul, mais un problème cliqué doit montrer son onglet, et cette règle se teste sans interface) ; un état par objet (on perdrait l'onglet à chaque sélection).

### D343. Tous les onglets sont placés, un seul est montré

`FormLayout` tient la disposition de chaque onglet, conditions `visible` évaluées, et le rang du courant. L'interface ne dessine que le courant, et les lignes des contenus ne sont calculées que pour lui : une table de mille libellés dans un onglet caché ne coûte rien. Les dispositions des autres servent à deux questions :
- quels problèmes marquent un titre : ceux des champs et des contenus montrés dans cet onglet ;
- quel onglet montre un objet reçu.

La hauteur est celle de l'onglet courant : le formulaire ne garde pas la place du plus haut.

### D344. Un contenu est désigné par son chemin depuis l'objet montré

Avec le formulaire d'un contenu, une table peut être dans l'objet contenu : `columns` de la section `table`. La seule référence `columns` ne la désigne plus. `ContentPath`, une liste de références depuis l'objet montré (`[table, columns]`), remplace `field: RefId` pour ranger les lignes, les colonnes, le filtre, le tri, la ligne sélectionnée et la ligne à montrer. La première référence du chemin reste celle du brouillon.

Le chemin ne change ni quand le contenu est copié dans un brouillon, ni quand Appliquer remplace ses objets par leurs copies : l'état des tables n'a rien à traduire. Il suffit parce que chaque étape avant la dernière est une référence simple. Pour le formulaire de la ligne sélectionnée d'une table (changement suivant), il suffira aussi, une seule ligne étant sélectionnée.

`FormRef` le calcule depuis l'objet de son propriétaire, en remontant ses conteneurs (deux ou trois pas) : les fonctions que l'interface appelle avec une cellule (`content_lines`, `table_rows`, `sort_intent`…) gardent leur signature.

*Alternative écartée :* désigner un contenu par l'objet qui le porte et la référence. L'identifiant change deux fois, à la copie et à Appliquer.

### D345. Le widget `ContentForm`

Un champ d'une référence de contenance simple au widget `{ "_type_": "ContentForm" }` montre la grille de la classe de l'objet contenu : celle de sa présentation, ou celle déduite du modèle, contenus compris comme pour une ligne, car rien d'autre ne les montrerait. Les champs de cette grille ont pour propriétaire `Owner::Row { field, object }` : saisie, listes, boutons `…` et `+`, calendrier, validation et brouillon ne changent pas.

Un brouillon garde les cibles de ses références par leur nom. Une condition `visible` qui passe par une telle référence continue donc dans le document, à l'objet que ce nom désigne (`Evaluator::in_draft`) : un champ ne disparaît pas à la première frappe.

Les grilles sont construites une fois par classe atteinte, avec les formulaires de la vue. Une classe qui se contient elle-même ne fait donc pas boucler la construction, et la disposition s'arrête où il n'y a plus d'objet.

Dans la ligne d'un contenu et dans le détail d'une table, un tel champ se montre en lignes, comme `ContentTable` aujourd'hui : une ligne n'a pas la place d'un formulaire.

*Alternatives écartées :*
- des champs aux chemins pointés (`table.columns`) dans le formulaire de `Presentation` : ils recopieraient les formulaires des sections, et la création de l'objet intermédiaire resterait à inventer ;
- montrer ainsi, sans rien déclarer, toute référence simple : les conditions des contraintes changeraient d'aspect.

### D346. Une case crée et retire l'objet

Quand la référence n'accepte qu'une classe concrète, le titre du cadre est une case à cocher au libellé du champ, cochée si l'objet existe. Cocher crée l'objet dans la copie de travail (`ContentClass` sur une place vide), décocher le retire avec son contenu ; Annuler ramène l'état d'avant, donc aucune boîte ne demande de confirmation. Quand la référence accepte plusieurs classes, la liste des classes d'une ligne remplace la case.

Les problèmes de la référence obligatoire vide, de l'objet entier, ou d'un de ses contenus qui n'a pas lui-même de case (une table sans colonne) vont sur la case, comme ils vont sur la liste des classes d'une ligne.

### D347. Un objet reçu montre son onglet

`shown_for` remplace déjà un objet reçu par l'ancêtre qui le montre en ligne. Il y ajoute les objets montrés par `ContentForm`, et cherche dans tous les onglets. La vue rend alors courant, à chaque niveau, l'onglet qui mène à l'objet, puis désigne sa ligne. Un clic sur le problème d'une colonne montre donc la présentation, l'onglet « Table », la ligne et son détail.

Un problème de l'objet montré lui-même ne change pas d'onglet : l'événement ne porte que l'objet, pas la propriété. La marque sur le titre y conduit.

### D348. Le formulaire d'une présentation

```
Classe         [ Personne       v ] [...]
[Libellé / Icône / Arbre] [Table] [Comportement des champs]
+-- [x] Libellé -------------------------------+
|   Chemin [ nom       ] [...]   Texte [  v ]  |
+-- [x] Icône ---------------------------------+
|   ...                                        |
+-- [ ] Arbre ---------------------------------+
```

- « Libellé / Icône / Arbre » : `label`, `icon` et `tree` en `ContentForm` ; « Table » : `table` ; « Comportement des champs » : `features` en `ContentTable`, les valeurs décrites dans le détail de la ligne.
- Les formulaires des sections restent ceux de leurs classes, inchangés.
- `form` n'est pas dans un onglet : ses éléments sont des nœuds de l'arbre, et Appliquer un brouillon remplace ses objets. Un onglet qui les tiendrait replierait ces nœuds à chaque Appliquer. Le changement `elements-formulaire` les fera sortir de l'arbre et ajoutera l'onglet.
- La classe se choisit dans sa liste ou dans la boîte des classes (sélecteur `classe`, comme une super-classe).
- Les classes des quatre sections ne sont plus des nœuds : leurs présentations perdent leur icône et leurs enfants d'arbre, et l'application de design ses icônes `table` et `arbre`, que rien ne cite plus.
- `Presentation.tree` n'a plus que `form`. Les actions `nouvelle-section-libelle`, `-table`, `-arbre` et `-icone` disparaissent avec leurs libellés.
- `Tabs` et `Tab` sont des nœuds, comme `Group` : une présentation chacun, une icône chacun, les actions qui créent un élément `Tabs` dans un formulaire, un groupe ou un onglet, un onglet dans `Tabs`, et un champ, un groupe, un séparateur ou un texte dans un onglet.

### D349. Dessin

Les titres sont ceux de la boîte d'images (`selectable_label`, nœud d'accessibilité de rôle `Tab`), sur une ligne qui passe à la suivante quand la vue est étroite, puis un trait et la grille de l'onglet. Un titre marqué est suivi de la marque de sévérité de l'arbre (la même image), les messages en infobulle. Le cadre d'un `ContentForm` est celui d'un groupe, dont le titre est la case. Une table y prend la hauteur que lui donne déjà la partie visible du formulaire (`Page`). egui 0.37 : aucune API qui ne serve déjà dans `ortelia-ui-egui`.

## Risks / Trade-offs

- [D344 touche tout le module des contenus] → fait d'abord, seul, sans changement visible : les tests existants le gardent.
- [Une section cochée est vide, donc en erreur jusqu'à ce qu'on la remplisse, sauf celle de l'arbre, qui ne montre alors aucun enfant] → comme une section créée par le menu aujourd'hui ; `table-presentations` la remplira.
- [Décocher une section retire beaucoup d'un clic] → rien n'est perdu avant Appliquer, et Annuler la rend.
- [Entre deux changements, les réglages d'une présentation sont à deux endroits : onglets et nœud « Formulaire »] → provisoire, dit dans la proposition.
- [Des tests de l'éditeur sélectionnaient les nœuds des sections] → repris par une fonction commune qui sélectionne la présentation et montre l'onglet.

## Migration Plan

Pas de migration : `app.json` au format 0.37 est refusé. L'annuaire et l'application de design passent au format 0.38.
