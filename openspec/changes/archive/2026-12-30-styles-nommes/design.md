# Conception

## Context

La section `icon` d'une présentation a déjà la forme voulue : un défaut, des règles, des conditions compilées contre la classe (`ortelia-config`, `icon.rs`), évaluées pour les lignes montrées (`ortelia-presentation`, `object_icon.rs`). egui 0.37 sait colorer, pencher, souligner et barrer un texte (`TextFormat`), et contient une police à chasse fixe, mais aucune police grasse. `egui_extras` 0.37 peint le fond d'une ligne alternée ou sélectionnée avant de dessiner la cellule.

## Goals / Non-Goals

**Goals :** un style se déclare une fois et se cite partout ; rien de nouveau à apprendre après les icônes ; aucun coût pour les lignes que l'on ne voit pas ; un texte toujours lisible.

**Non-Goals :** CSS, ses sélecteurs et ses fichiers ; les arbres et les formulaires ; un éditeur de couleurs.

## Decisions

1. **Des styles nommés, cités par les présentations** (`ortelia-config`, `style.rs`), et non des couleurs écrites dans chaque règle : « hors service » se change en un endroit. L'objet `styles` est obligatoire et sa liste `items` facultative, comme `icons` et `actions` : l'arbre de design a ainsi toujours son nœud.
2. **Le vocabulaire de CSS pour les couleurs seulement** (`color`, `backgroundColor`, `#rrggbb`). Le reste est fait de booléens : `font-weight: 700` ou `text-decoration: line-through` demanderaient des listes de valeurs pour ne dire que oui ou non, et une case à cocher suffit en mode design.
3. **Une seule forme de section, `StyleSection`** (`default`, `rules`), pour la présentation et pour une colonne. Un style pour toute une colonne est un défaut sans règle.
4. **La première règle vraie gagne, seule.** Deux règles qui se complètent rendraient le résultat difficile à prévoir. Un style sans aucune clé est permis : placé en premier, il sert d'exception.
5. **La colonne complète la ligne, propriété par propriété**, et l'emporte. Un booléen à faux ne dit rien : une colonne ne peut pas enlever le gras de la ligne. Le contraire demanderait un troisième état, que rien ne réclame.
6. **Le texte noir ou blanc sur un fond coloré se calcule** par le contraste de WCAG 2. Une seule couleur par style vaut donc pour les deux thèmes. Le type `Color` et ce calcul descendent de `ortelia-service` (bibliothèque d'icônes) dans `ortelia-config`, qui vérifie les codes.
7. **Sur une ligne sélectionnée, la présentation ne donne pas de couleur** : la sélection doit se voir la première. Le gras, l'italique et les traits restent.
8. **Le mécanisme des icônes est partagé** (`ortelia-presentation`) : une section par classe, évaluée pour les lignes montrées, sauf quand une condition compare un objet à ses voisins. Un trait `Section`, comparable à une interface Java, a deux réalisations : l'icône et le style.
9. **Dans la table d'un formulaire, les valeurs sont celles de la copie de travail**, comme pour ses icônes. Le style change donc pendant la frappe, avant Appliquer. Une liste, un champ ou une date prennent la couleur, la police et les traits ; une case à cocher, le fond seulement.
10. **Police Ubuntu Bold** (332 Ko, licence UFL, livrée avec son texte), déclarée à egui comme une famille de plus (`Context::set_fonts`), avec les polices de secours de la famille ordinaire : un symbole absent d'Ubuntu Bold se dessine quand même. C'est la graisse suivante de la famille d'egui, Ubuntu Light : mêmes hauteurs, donc même hauteur de ligne. Un gras simulé par un double tracé serait flou. Il n'y a pas de gras à chasse fixe : `monospace` l'emporte sur `bold`, pour ne pas ajouter une seconde police.
11. **Le fond se peint au bord de la cellule voisine**, comme celui de la sélection : une ligne colorée est une bande continue.

## Risks / Trade-offs

- [Une couleur de texte illisible sur le fond d'un des deux thèmes] → le guide conseille un fond avec sa couleur de texte calculée, ou les couleurs de la bibliothèque d'icônes, lisibles sur les deux.
- [La couleur ne se voit pas par tout le monde] → elle s'ajoute à la valeur, qui reste écrite ; le guide conseille de garder une icône ou un texte.
- [Un code de couleur à taper en mode design] → le changement suivant ajoute un champ avec une palette.
- [Une clé obligatoire de plus dans `app.json`] → l'erreur de lecture la cite ; les exemples et les données de test sont changés ici.
