# Conception : des icônes dans les colonnes d'une table

## Context

L'icône d'un objet existe déjà (D48, D312) : la section `icon` d'une présentation, vérifiée par `ortelia-config` (`CheckedIconSection`), évaluée par `ObjectIcons` de `ortelia-presentation`, dessinée par `icon::draw` de `ortelia-ui-egui` dans l'arbre et le bandeau. La table n'en montre pas.

Deux points du code actuel comptent pour la suite :
- Dans la fenêtre de design, les colonnes d'une table se règlent dans un contenu en table (`ContentTable`). La vérification y refuse un objet qui a lui-même un contenu (`ContentRefusal::RowContent`) : une cellule n'a pas de place pour lui. Une icône à règles est un tel contenu.
- `condition::holds` relit tous les voisins d'un objet pour un `Unique`. Le bandeau et l'arbre s'en accommodent pour quelques dizaines de lignes, mais la table le ferait à chaque image, pour chaque ligne montrée.

API d'egui 0.37 vérifiées dans ses sources : `Image::alt_text` (nom d'accessibilité), `Response::on_hover_text` (infobulle, aussi description AccessKit), `TableRow::col` (rend la `Response` de toute la cellule).

## Goals / Non-Goals

**Goals:**
- Une seule définition d'une icône à règles, pour un objet et pour une colonne.
- Un coût qui dépend des lignes montrées, non de la taille de la table.
- Un réglage sans JSON, avec ce que la fenêtre de design a déjà : lignes de contenu, boîte d'images, conditions typées.

**Non-Goals:**
- Voir « Hors périmètre » de la proposition.

## Decisions

### D324. L'icône d'une colonne est une contenance polymorphe

`ColumnDef` (`ortelia-config`) reçoit deux clés facultatives :

```json
{ "path": "nom", "icon": { "_type_": "ObjectIcon" } }
{ "path": "situation", "icon": { "_type_": "ConditionalIcon",
    "rules": [ { "when": { "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIE" }, "icon": "mariage" } ] } }
{ "path": "contact_autorise", "hideValue": true, "icon": { "_type_": "ConditionalIcon", "default": "interdit", "rules": [ … ] } }
```

`ColumnIconDef` est un enum étiqueté par `_type_`, comme `FieldWidget` : `ObjectIcon(NoOptions)` et `ConditionalIcon(IconSectionDef)`. Un enum Rust porte les données de chaque variante, comme une classe abstraite scellée et ses sous-classes en Java. La seconde variante contient la structure qui lit la section `icon` : mêmes clés, même schéma, même lecture.

Dans `app.model.json`, `ColumnIcon` est abstraite, avec les sous-classes `ObjectIcon` et `ConditionalIcon`. Celle-ci redéclare les quatre propriétés d'`IconSection` : le métamodèle n'a que l'héritage simple, et une section `icon` n'est pas une icône de colonne.

*Alternatives écartées :* une clé `"icon": "object"` ou un objet sans `_type_` (la liste des genres dans le formulaire vient du polymorphisme) ; montrer l'icône de l'objet dans la première colonne d'office (rien n'est implicite hors d'`app.json`).

### D325. La vérification est celle d'une section `icon`

`IconTable::check_section` sert aux deux : elle reçoit de l'appelant la position et l'erreur à donner pour une définition vide. Les icônes citées par une colonne sont donc marquées comme utilisées, et les conditions vérifiées contre la classe de la présentation, avec des erreurs situées sous `columns[i].icon`. Deux erreurs nouvelles : `EmptyColumnIcon` (classe et colonne) et `HiddenColumn` (`hideValue` sans `icon` : la colonne serait vide).

`ObjectIcon` pour une classe sans section `icon` est accepté sans avertissement : une sous-classe peut en déclarer une, et la fenêtre de design permet de poser les deux dans n'importe quel ordre.

### D326. Un évaluateur commun, dans `object_icon`

La présentation garde pour chaque colonne un `CellIcons` : `ObjectIcons` pour l'icône de l'objet, préparé avec le jeu de la vue, ou la section de la colonne. Le calcul d'une section pour un objet (image, première règle vraie, défaut, décorations) sort de `ObjectIcons::icon` en une fonction commune.

`TableRef::cell` donne alors une `CellView` : l'icône, la valeur à montrer (`Cell`, comme aujourd'hui) et, si elle est masquée, son texte. L'interface n'a pas de choix à faire. `TableRef` reçoit les images des fichiers (`Images`), nécessaires à la clé `image`, par la même méthode que `FormRef` ; la table des problèmes, dont le document n'a pas de source, n'en reçoit pas et ses colonnes déduites n'ont pas d'icône.

### D327. Conditions évaluées à la demande, sauf `Unique`

Une icône est calculée quand l'interface demande la cellule : `TableBuilder::rows` ne demande que les lignes visibles, soit quelques dizaines de conditions par image.

Une colonne dont une condition compare un objet à ses voisins (`CheckedCondition::reads_neighbours`, déjà écrite) est traitée à part : `TableView::prepare`, appelée une fois par révision, calcule pour toutes ses lignes quelle règle et quelles décorations valent, avec un `condition::Evaluator`, qui compte les valeurs des voisins une fois par conteneur. L'évaluateur emprunte le Store et ne peut pas être gardé dans la vue : seul le résultat l'est, dans la colonne elle-même (`CellIcons`) : les quelques choix différents, et pour chaque ligne l'indice du sien.

*Alternatives écartées :* tout calculer à chaque révision (50 000 lignes évaluées pour 40 montrées) ; un cache par ligne vidé à chaque révision (un état modifié pendant le dessin, pour un gain nul hors `Unique`) ; refuser `Unique` dans une colonne (la règle « nom en double » est utile).

### D328. Valeur masquée : la même cellule, rendue autrement

`hideValue` ne change ni le tri, ni les textes du filtre, ni l'état de session, qui portent sur `Shown`. Seule `CellView` change : la valeur devient le texte de l'infobulle et le nom de l'icône. Un booléen y prend les textes `value-true` et `value-false` de `ui.ftl`, déjà employés par les listes ; `TableRef` reçoit donc ces deux textes, dans la langue courante.

Une cellule masquée dont aucune règle ne vaut est vide, et garde son infobulle.

### D329. Dessin : une place fixe au bord gauche

`draw_cell` (`ortelia-ui-egui`, module `table`) réserve `ICON_SIZE` et un espace si la colonne a une icône, y dessine l'icône par `icon::draw` quand il y en a une, puis dessine la valeur dans la place qui reste, avec l'alignement de la colonne. Les textes restent donc alignés sur une ligne sans icône, et un nombre reste à droite. Avec `hideValue`, l'icône est centrée, sauf alignement déclaré. La largeur par défaut d'une colonne à icône et à valeur est augmentée de cette place ; une largeur déclarée ou gardée par l'utilisateur ne change pas.

L'image ne sent pas les clics : la ligne les reçoit, comme pour un texte de cellule. L'infobulle est sur la réponse de la cellule entière, plus facile à viser que 16 points.

*Alternative écartée :* l'icône collée à la valeur (elle zigzague dans une colonne de nombres ou centrée).

### D330. Une table de contenu montre le détail de sa ligne sélectionnée

`ContentRefusal::RowContent` disparaît, avec son message. Le parcours des contenus (`form::content`, `walk`) donne déjà les lignes des contenus d'une ligne de table ; elles n'étaient que refusées. Dans une table, elles sont rangées dans leur ligne (`RowLine::detail`, contenu par contenu), à la profondeur 0, et non à sa suite : les lignes d'une table restent ses objets. `FormRef::table_detail(cell)` rend :
- rien, si aucune classe de la table n'a de tel contenu ;
- le texte d'invite et les noms des champs, sans ligne sélectionnée ;
- sinon, pour chaque champ de contenu de la ligne, son libellé et ses lignes.

Le libellé d'un contenu n'est cherché que s'il est montré (détail d'une table, liste parmi plusieurs) : sinon il serait signalé manquant sans que rien ne l'affiche.

Une ligne du détail est une `ContentLine` ordinaire : le brouillon, les intentions (`ContentClass`, `ContentAdd`, `ContentRemove`, `ContentMove`, `Owned`), la validation et Appliquer ne changent pas. Un problème d'un objet du détail remonte à sa ligne de table par `RowProblems`, qui sait déjà nommer la ligne d'un objet montré en colonnes ; et la ligne d'un objet reçu est trouvée en remontant ses conteneurs.

La boîte de création (D285) garde son refus : elle n'a pas de table, donc pas de ligne sélectionnée.

*Alternatives écartées :* un nœud par colonne dans l'arbre (les colonnes se règlent en table, dans un seul formulaire) ; une boîte par colonne (on ne verrait plus les autres, et les boîtes d'images et de chemins s'ouvriraient par-dessus) ; une ligne dépliable dans la table (les lignes d'une table egui défilent avec une hauteur connue d'avance, et le détail d'une icône peut avoir vingt lignes).

### D331. La table laisse la moitié de la vue à son détail

Une table prend aujourd'hui ce qui reste du formulaire visible, et au moins dix lignes. Avec un détail, elle s'arrête à la moitié de la partie visible, et au moins à trois lignes : on voit le détail changer quand on sélectionne une autre ligne. Une table plus courte garde la hauteur de ses lignes. Le détail n'a pas de défilement à lui : il suit celui du formulaire.

### D332. Boutons d'ajout nommés quand il y a deux listes

La ligne « Selon des conditions » a deux listes, règles et décorations, donc deux boutons `+` identiques l'un sous l'autre. Une `AddLine` dit désormais si l'objet de la ligne montre plusieurs listes ; le bouton porte alors le libellé de sa référence (`+ Règles`, `+ Décorations`), comme les boutons d'une table portent le nom d'une classe. Le bandeau et le menu contextuel d'une table, dans le formulaire d'une vue, y gagnent aussi. Une condition, qui n'a qu'une liste, garde son `+`.

*Alternative écartée :* un titre au-dessus de chaque liste (une ligne de plus par liste, dans des contenus déjà longs).

### D333. L'application de design décrit les deux genres

Dans `builtin/design/app.json` :
- `Column` n'a toujours pas de formulaire déclaré : celui déduit a une case « Valeur masquée » de plus, donc une colonne de plus dans la table, et la référence `icon`, donc le détail ;
- les descripteurs de `ConditionalIcon` citent les sélecteurs `chemin-attribut` et `icone`, comme ceux d'`IconSection` ;
- libellés français et anglais : « Icône », « Valeur masquée », « Icône de l'objet », « Selon des conditions », et ceux des quatre propriétés.

La classe d'une condition vient de l'origine `Presentation:class` du sélecteur : elle vaut sans changement sous une colonne, pour le typage des valeurs (D260) comme pour le renommage d'un attribut (D262).

## Risks / Trade-offs

- [La table paraît plus lente avec des conditions longues] → conditions évaluées pour les seules lignes visibles ; un test compte les évaluations ; mesure sur 100 000 personnes d'une colonne à `Unique` (`table-bench`, version release dans WSL2) : 58 ms par révision, validation et tri compris, pour un seuil de 200 ms.
- [L'utilisateur ne voit pas que le réglage de l'icône est sous la table] → le texte d'invite nomme « Icône » tant qu'aucune colonne n'est sélectionnée.
- [Une valeur masquée se retrouve mal] → infobulle sur toute la cellule, filtre et tri inchangés.
- [Une application existante a une table de contenu dont une classe a un contenu] → elle était refusée : aucune table acceptée aujourd'hui ne change d'aspect.
- [Des captures de référence changent] → celle du formulaire d'une table, voulue ; celles où un objet en ligne a deux listes, pour les boutons nommés. Chaque nouvelle image est regardée avant d'être versionnée.
- [`ConditionalIcon` et `IconSection` répètent leurs propriétés dans `app.model.json`] → la conformité au schéma, déjà testée, garde les deux.

## Migration Plan

Pas de migration : `app.json` au format 0.35 est refusé. L'annuaire et l'application de design passent au format 0.36, sans autre changement pour l'annuaire.
