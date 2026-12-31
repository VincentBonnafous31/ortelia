# Conception

## Context

Une table (`TableView`, `ortelia-presentation`) garde l'objet qui tient sa liste (`holder`) et une copie de la liste (`base`), relue à chaque révision du document. L'appartenance d'un objet à la liste se vérifie par son conteneur, sans parcourir la liste. Une colonne est désignée partout par la propriété qu'elle montre (`Shown`, un attribut ou une référence) : tri, filtres, état de session, partage entre classes.

## Goals / Non-Goals

**Goals :** une seule règle pour une liste et pour des listes rassemblées ; aucun coût de plus pour une table de 100 000 lignes d'une seule liste ; une colonne de conteneur triée, filtrée et gardée comme une autre.

**Non-Goals :** traverser une référence d'une sous-classe ; modifier le conteneur depuis la table.

## Decisions

1. **Le chemin suffit** (`ortelia-config`) : `/stations/interventions` ne demande aucune clé nouvelle. La vérification d'un chemin sait déjà distinguer une liste traversée ; elle l'accepte pour les données d'une table, et la refuse toujours pour une cible de source et pour un arbre, qui partent d'un seul objet.
2. **Les lignes sont lues niveau par niveau** depuis l'objet de départ (`ortelia-presentation`). L'appartenance se vérifie en remontant le chemin jusqu'à cet objet : quelques pas, quel que soit le nombre de lignes.
3. **`of` nomme la classe du conteneur**, comme l'origine d'un sélecteur, et non un nombre de niveaux ou un chemin `../nom` : la colonne reste juste si la liste change de profondeur, et une classe se choisit dans une liste en mode design. Le plus proche l'emporte.
4. **Sans `path`, le libellé** : c'est ce que l'arbre montre pour cet objet, et le cas le plus courant.
5. **L'identité d'une colonne** devient `ColumnShown` (`ortelia-config`) : une propriété de la ligne, ou une classe de conteneur et sa propriété. Un seul type pour le tri, les filtres et la session : `Station.nom` et le `nom` de la ligne ne se confondent nulle part.
6. **Une classe qui ne peut pas contenir la ligne est une erreur** : la colonne serait toujours vide.
7. **Une création vise la liste des lignes sélectionnées.** L'autre possibilité, demander la station dans une boîte, est un formulaire de création à part entière.
8. **Dans un formulaire, une colonne de conteneur est laissée de côté** : toutes les lignes ont le même conteneur, celui que le formulaire montre. Une section qui n'a que de telles colonnes y vaut une section sans colonne. La même section peut ainsi servir à la vue et au formulaire ; un jeu nommé permet de les séparer, ce que fait l'exemple.
9. **Les réglages d'une vue proposent chaque liste rassemblée une fois**, par son chemin le plus court : un modèle récursif en aurait des centaines. Les autres se choisissent dans la fenêtre de design.

## Risks / Trade-offs

- [Le libellé d'un conteneur est composé pour chaque ligne au premier tri] → comme tout texte trié, il est gardé jusqu'à la révision suivante.
- [Créer dans une table vide de listes rassemblées est impossible] → l'arbre et le formulaire de la station le permettent.
