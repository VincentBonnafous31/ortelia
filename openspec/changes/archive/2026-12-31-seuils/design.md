# Conception

## Context

La courbe calcule ses points une fois par révision du document, dans l'unité de l'axe (`Curve`), et donne à l'interface, à chaque image, ce qu'il faut dessiner pour sa place (`Plot`). L'unité des mesures est celle du modèle, ou lue dans les données : `Releve.valeur` prend celle de son capteur. Les styles nommés et leurs règles servent déjà aux lignes et aux colonnes d'une table.

## Goals / Non-Goals

**Goals** : voir d'un coup d'œil si une valeur dépasse une limite et si une mesure est fiable, sans écraser la courbe ni ralentir 100 000 points.

**Non-Goals** : un langage de seuils (formules, périodes) ; un style complet pour une courbe (épaisseur, tirets).

## Decisions

**1. Deux sortes de seuils, polymorphes par `_type_`** (`ortelia-config`, module `app::chart`) :

```json
"thresholds": [
  { "_type_": "FixedThreshold", "label": "seuil-gel", "value": 0, "unit": "degC", "style": "gel" },
  { "_type_": "AttributeThreshold", "of": "Thermometre", "path": "plage_max" }
]
```

Le libellé d'un seuil lu dans un attribut est celui de l'attribut : un texte de plus le répéterait. *Écarté* : une seule classe à clés facultatives, dont la moitié des combinaisons seraient des erreurs.

**2. `of` et `path`, comme une colonne lue sur un conteneur.** La classe est celle d'un objet qui contient les mesures : le capteur, une de ses sous-classes, ou la station. C'est la règle connue des colonnes et de `unitFrom`, et la même recherche du plus proche conteneur. Un thermomètre a une plage, un anémomètre non : `of` vaut `Thermometre`, et le seuil est absent des autres courbes. *Écarté* : le seul objet de départ, plus étroit sans être plus simple.

**3. Les unités se comparent dans les données, pas seulement dans le modèle.** Quand l'unité des mesures est lue dans les données, on ne sait qu'à l'affichage si un seuil est de la même grandeur : le seuil est alors tracé ou non. Un seuil fixe doit donc y dire son unité ; sans elle, « 0 » s'afficherait sur toutes les courbes. Quand l'unité est celle du modèle, une autre grandeur est une erreur de configuration. Un attribut sans unité prend celle des mesures. La conversion passe de l'unité du seuil à celle des mesures, puis à celle de l'axe : `KnownUnits` et `Conversion::between` le font déjà pour trier des valeurs d'unités différentes.

**4. L'axe s'étend si la courbe garde la moitié de la hauteur.** L'axe de la courbe seule, avec sa marge, est la référence : celui qui contient aussi les seuils n'est jamais plus de deux fois plus grand. Les seuils sont essayés du plus proche au plus lointain, pour qu'un seuil lointain n'en chasse pas un proche. La référence comprend la marge, pour qu'une courbe plate, de hauteur nulle, puisse aussi montrer un seuil voisin. *Accepté par le porteur du projet* : un seuil peut disparaître en agrandissant une période calme.

**5. La couleur des points est une section `style` de la série.** Le mécanisme est celui d'une colonne, vérification comprise. Seule une couleur a un sens pour un point : celle du texte, sinon celle du fond ; un style sans couleur laisse le point ordinaire. *Écarté* : reprendre le style de la ligne dans la table, qui dépendrait d'une présentation que la courbe ne montre pas.

**6. Conditions évaluées avec les points**, une fois par révision et pour tous, par un seul `Evaluator`, qui compte les voisins une fois (`Unique`). `Curve` garde, pour chaque couleur, les rangs de ses points ; les points ordinaires ne coûtent rien de plus. À chaque image, chaque couleur est réduite à un point par place de l'écran, comme les anneaux.

**7. La première règle l'emporte à l'écran aussi.** `Plot` donne les couleurs de la dernière règle à la première : dessinée en dernier, la première est au-dessus. L'ordre des règles, qui choisit déjà le style d'un objet, dit donc ce qui compte le plus. *Écarté* : fusionner les couleurs par place de l'écran, plus de code pour la même image.

**8. Un point coloré est un peu plus gros** (`ortelia-ui-egui`) : il recouvre le point ordinaire de la même mesure, qu'il est inutile de retirer, et se voit sans distinguer les couleurs. Le repère du pointeur prend la couleur du point.

**9. Dessin d'un seuil** (`ortelia-ui-egui`) : `HLine` d'`egui_plot` 0.38.0, tireté, avant la courbe, donc dessous ; vérifié dans les sources de la bibliothèque. Le texte est peint après, au bout droit de la ligne, au-dessus d'elle ; s'il en rencontre un autre, il passe dessous, puis au bout gauche. Il est dans la couleur du texte : seule la ligne prend celle du style.

**10. Styles transmis à la vérification de la fenêtre** (`ortelia-config`). `StyleTable` note les styles cités, pour avertir des autres. Elle est maintenant passée en référence modifiable jusqu'à `check_chart`, et l'avertissement vient après la fenêtre. Une erreur de style disait « présentation de `C` » : elle dit désormais son porteur, une présentation ou une vue.

## Risks / Trade-offs

- [Un seuil non tracé peut étonner] → le guide donne la règle ; réduire la période ou changer la limite le fait revenir.
- [Un style fait pour une table, texte blanc sur fond rouge, donne un point blanc] → le guide conseille un style dont la couleur est celle du point.
- [Les règles coûtent une évaluation par mesure à chaque modification] → mesuré à 100 000 points ; une courbe cachée n'évalue rien.
