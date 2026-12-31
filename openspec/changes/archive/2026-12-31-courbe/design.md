# Conception

## Context

Une vue courbe ressemble à une table : mêmes données (`data`, `from`), même objet reçu, mêmes unités. Elle s'en distingue par ce qu'elle dessine. La liste est hétérogène : `Capteur.mesures` contient des `Releve`, qui ont une valeur, et des `Lacune`, qui ont une fin ; `instant` est déclaré par leur super-classe `Mesure`.

`egui_plot` 0.38.0 est la version faite pour egui 0.37 (vérifié dans Context7 et dans ses sources). Elle donne les axes, la grille et des lignes réduites à une bande par pixel ; elle ne connaît ni les dates, ni les trous d'une ligne, et parcourt tous les points pour trouver le plus proche du pointeur.

## Goals / Non-Goals

**Goals** : lire les mesures d'un capteur, trous compris ; rester fluide à 100 000 points ; se construire sans saisir un nom.

**Non-Goals** : un moteur de graphiques général ; la sélection, les seuils et la légende, qui ont leur changement.

## Decisions

**1. Les réglages sont dans le widget, avec la classe de chaque série et de chaque lacune.**

```json
{ "_type_": "Chart", "from": "Capteur", "data": "/mesures", "receive": ["selection"],
  "series": [{ "class": "Releve", "x": "instant", "y": "valeur" }],
  "gaps": [{ "class": "Lacune", "start": "instant", "end": "fin" }] }
```

Nommer les attributs seuls (`"x": "instant"`, `"y": "valeur"`) serait plus court, mais `valeur` n'est pas un attribut de `Mesure`, la classe de la liste : la boîte de choix du mode design ne pourrait pas le proposer, et il ne suivrait pas son renommage. Avec la classe, les sélecteurs existants suffisent, comme pour une colonne qui déclare `of`. *Écarté aussi* : mettre les réglages dans la présentation des classes, où une seule courbe par classe serait possible.

**2. Une série est une liste, limitée à un élément pour l'instant** (`ortelia-config`). Le format ne changera pas quand plusieurs courbes auront leur légende ; d'ici là, une seconde série est une erreur qui le dit, plutôt qu'une courbe sans nom.

**3. Le chemin d'une liste devient un module de `ortelia-presentation`, `list_path`.** `ListPath` tient `from`, `data`, l'objet de départ et l'origine ; il sort de `TableView`, qui le partage avec la courbe. Comme une classe C++ membre des deux vues, plutôt qu'une classe de base.

**4. La présentation calcule tout** (module `chart`) : points triés par instant et convertis, suites sans trou, lacunes, bornes, graduations avec leurs textes, mesure la plus proche. L'interface ne fait que tracer.
- Les instants sont des `f64`, en secondes depuis 1970 : ce que demande `egui_plot`, à moins d'une microseconde près.
- `x` et `y` sont lus par `AttrId`, donc sans recherche par nom ; 100 000 points font 1,6 Mo.
- Une ligne par suite, et non une seule ligne avec des `NaN` : `egui_plot` ne coupe pas une ligne.
- La mesure la plus proche se cherche par dichotomie. Le survol n'est pas un état : l'interface donne l'instant du pointeur et reçoit une lecture.

**5. Unité de l'axe : une seule par courbe.** Le chemin ne traverse pas de liste, et une unité lue dans les données l'est sur un conteneur : toutes les mesures d'une courbe ont donc la même. Mêler des unités ne se posera qu'avec plusieurs capteurs sur une même courbe.

**6. Le zoom est un intervalle de temps, tenu par la présentation** ; `None` montre tout. Intentions : `Zoom { around, factor }`, `Move { by }`, `ShowAll`. La navigation d'`egui_plot` est désactivée : elle déplace par défaut à la molette et agit sur les deux axes. L'intervalle n'est pas dans l'état de session, et revient à tout quand l'objet reçu change.

**7. Graduations du temps** : la présentation choisit un pas parmi une suite fixe (secondes, minutes, heures, jours, semaines, mois, années) pour garder un écart minimal entre deux textes, en UTC, comme toutes les dates d'Ortelia. À minuit, le texte donne le jour ; en janvier, l'année. `egui_plot` reçoit ces graduations par `x_grid_spacer` et `x_axis_formatter`.

**8. Mode design.** La configuration d'une vue ne propose pour une courbe que les listes dont une classe a un attribut de temps et un nombre ; celles qui ont un instant et un nombre décimal viennent d'abord. Elle écrit la série et la lacune trouvées, que la fiche permet de changer. La recherche est dans `ortelia-config` (`ChartProposal`), près de `ViewData`.

**9. Couleurs** (`ortelia-ui-egui`) : une teinte bleue pour la courbe, choisie pour chaque thème et lisible par un daltonien ; la grille, les textes et les bandes prennent les couleurs du thème.

## Risks / Trade-offs

- [Le format diffère de l'exemple montré pendant l'exploration, qui n'avait pas de classe] → signalé au porteur du projet à la remise.
- [`egui_plot` ne donne pas de nœud d'accessibilité à son tracé] → la vue se nomme elle-même : la valeur, la période et le nombre de mesures.
- [La molette dans un tracé pourrait gêner un défilement voisin] → une vue ne défile pas : il n'y a rien autour à faire défiler.
- [Une image coûte plus cher avec beaucoup de points] → mesuré en `--release` pour 100 000 points tous montrés : 2 ms pour les lire après une modification, 1,3 ms pour dessiner chaque image ; 0,1 ms quand la période est cinquante fois plus courte. Avec 10 000 lacunes, toutes montrées : 3 ms par image.
- [Un changement du modèle ou de la configuration pendant un zoom] → la période est gardée si l'objet de départ, la liste et l'attribut du temps ont les mêmes noms qu'avant ; un renommage de l'un d'eux remontre toutes les mesures.
