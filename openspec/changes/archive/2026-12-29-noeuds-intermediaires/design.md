# Conception : nœuds intermédiaires d'un arbre

## Context

- `TreeView` garde des objets partout : lignes, nœuds dépliés, sélection. Les enfants d'un nœud sont les objets de ses références.
- `RowSelection` est partagée avec les tables et ne connaît que des objets.
- Les événements entre vues portent des objets.

## Goals / Non-Goals

**Goals :** séparer les listes d'un objet dans l'arbre, sans changer le modèle de données.

**Non-Goals :** des regroupements calculés.

## Decisions

### Un nœud est un objet, ou un objet et une référence

`Node { obj, group: Option<RefId> }` remplace `ObjectId` dans les lignes et les nœuds dépliés. C'est une valeur sans état, comme une clé composée en Java : elle survit aux transactions, et la branche se replie seule si l'objet disparaît.

*Alternative écartée :* un objet synthétique dans le document. Il serait enregistré, validé et sélectionné comme une donnée.

### La sélection reste faite d'objets

L'arbre garde à part le nœud intermédiaire courant. Il est surligné quand aucun objet n'est sélectionné. `RowSelection` ne change presque pas, et les autres vues reçoivent une sélection vide, qu'elles savent déjà traiter.

*Alternative écartée :* que le nœud vaille l'objet qui le porte. « Supprimer » sur « Stations » supprimerait le réseau.

### Les actions voient la liste

`Selected` a une variante `List` : aucun objet, mais un parent et une référence. Une création s'y applique si sa référence est celle-là ; une suppression, jamais.

### La marque est calculée avec celles des objets

La validation marque déjà les conteneurs d'un objet en erreur. Elle marque en passant la référence qui le contient : lire la marque d'un nœud reste immédiat, même pour 100 000 objets.

### L'aperçu retrouve le nœud par le nom de la référence

Quand le modèle change, les `RefId` changent. `carry` cherche la référence de même nom dans la classe du nouvel objet.

### Un booléen et une icône

`group` se coche. Un objet contenu (`"group": { "icon": … }`) demanderait un choix de classe dans le formulaire. Sans `group`, `icon` est sans effet, et la fenêtre de design ne la montre pas.

## Risks / Trade-offs

- **Un niveau de plus** : `expandLevels` compte le nœud intermédiaire. L'exemple et le guide en tiennent compte.
- **Nœud vide montré** : il occupe une ligne, mais il montre où ajouter.
