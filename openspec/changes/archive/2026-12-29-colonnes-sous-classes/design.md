# Conception

## Context

`TableView` lit la section table de la classe de sa liste, et chaque colonne a un seul attribut. Lire un attribut sur un objet d'une autre classe est une erreur de programmation que le magasin d'objets refuse. Un contenu en table (`form/table.rs`) fait déjà la réunion des colonnes de ses classes, avec une clé de tri qui range à part les cellules vides et les types différents.

## Goals / Non-Goals

**Goals :** une seule règle pour une vue table et un contenu en table ; rien à déclarer pour voir les valeurs des sous-classes ; un tri et un filtre aussi rapides qu'avant sur 100 000 lignes, à quelques millisecondes près.

**Non-Goals :** réunir le code des deux tables, dont l'une se modifie et l'autre montre 100 000 lignes.

## Decisions

1. **Les colonnes viennent de chaque classe concrète**, et non d'un chemin vers une sous-classe écrit dans la section de la classe mère. Une présentation ne parle que de sa classe : sa vérification, sa boîte de choix et le suivi d'un renommage restent les mêmes, et le format ne change pas. Un chemin `Releve.valeur` aurait demandé une seconde grammaire, et aurait laissé deux règles différentes aux deux tables.
2. **Une section sur la classe mère limite les colonnes** : ses sous-classes en héritent, et chaque colonne n'y est qu'une fois. Les applications qui déclarent leurs tables ainsi ne changent pas.
3. **L'ordre est celui du modèle, classe par classe** : chacune ajoute à la fin les colonnes que les précédentes n'ont pas. L'utilisateur les déplace ensuite, et sa session les retient par leur nom, unique dans une table.
4. **Une colonne garde une source par classe** (`ortelia-presentation`, `table/columns.rs`) : sa propriété, son format, le masquage de sa valeur. La source d'une ligne se trouve par l'indice de sa classe, sans recherche. Les icônes restent dans la colonne, rangées par classe : les classes qui héritent d'une même section la partagent, et une condition `Unique` ne compte les voisins qu'une fois. La première propriété désigne la colonne dans le tri, comme aujourd'hui.
5. **L'unité ne se montre que si toutes les classes ont la même** : un en-tête `Valeur (mm)` mentirait sur une ligne en degrés.
6. **Le tri initial est celui de la classe affichée, sinon de la première classe qui en a un** : une classe abstraite sans section n'empêche pas de trier ses sous-classes.
7. **Une seule clé de tri** pour les deux tables : celle du contenu en table devient un module commun (`sort_key`). Elle porte le type de l'attribut, sans quoi deux énumérés différents se mélangeraient. Une vue table la calcule une fois par ligne avant de trier.

## Risks / Trade-offs

- [Une classe mère aux nombreuses sous-classes sans présentation donne beaucoup de colonnes] → voulu : on voit tout, puis on limite par une section table.
- [Une recherche de plus par cellule triée ou filtrée] → mesuré sur 100 000 lignes : un nouveau tri passe de 7,7 à 6,8 ms ; le premier tri d'une révision, qui prépare les textes, de 46 à 52 ms, et la préparation du filtre de 87 à 91 ms, pour des seuils de 200 ms et d'une seconde.
