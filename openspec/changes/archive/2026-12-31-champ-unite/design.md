# Conception

## Context

`LabelLookup::unit` donne à un attribut son symbole et sa conversion d'après le menu des unités. Ils sont rangés dans le `ValueFormat` de chaque champ et de chaque colonne, refaits par `relabel`. Un attribut à `unitFrom` lit son unité à chaque affichage, par `UnitSource`.

## Goals / Non-Goals

**Goals :** régler l'affichage là où il est, sans toucher aux données ni aux autres vues ; garder une seule règle de conversion et d'arrondi.

**Non-Goals :** changer l'unité du modèle ; des réglages par ligne ou par objet.

## Decisions

1. **Les options d'un champ sont celles de son widget** : `NumberField` reçoit `unit`, `decimals` et `unitPlace`, comme `DateField` a `format`. Une colonne reçoit `unit` et `decimals`, à côté de `format`. Les littéraux de `unitPlace` sont en minuscules, comme ceux de `side` et de `buttons`.
2. **`unit` impose, le menu ne la change pas.** `UnitsInForce` reçoit le nom de l'unité imposée ; elle passe avant le choix du menu.
3. **Vérifié à l'ouverture** (`ortelia-config`) : l'attribut est un nombre, son unité est dans le catalogue, et l'unité imposée est de la même grandeur ; `decimals` va de 0 à 10. Pour un attribut à `unitFrom`, `unit` est refusée : la grandeur change d'un objet à l'autre.
4. **Les décimales sont dans `ValueFormat`**, appliquées par `text` et par les cellules, et ignorées par `typed_text` et par le CSV. Elles valent aussi pour un entier : `1250,00`. Le tri, les conditions et les styles lisent la valeur réelle.
5. **La valeur au complet pendant la saisie** : l'interface sait seule si un champ a le focus. Elle demande alors `FormRef::entered_text` à la place de `FormRef::value`. Aucun état nouveau. Le texte au complet est aussi celui que relit le départ du champ : le quitter sans y toucher ne change rien.
6. **Une borne saisie comme la cellule la montre garde sa ligne.** Saisie avec les décimales de la colonne, elle est élargie d'un demi-pas ; plus courte ou plus longue, elle est exacte. Une valeur juste au milieu de deux affichages peut être gardée en trop, jamais écartée à tort.
7. **La liste d'un champ ne reconstruit pas le formulaire.** `KnownUnits`, qui sert déjà aux unités lues dans les données, connaît toutes les unités du catalogue. Le champ garde le nom de l'unité du modèle, et la conversion se déduit à la lecture de l'unité choisie. Le même chemin sert à un attribut fixe et à un attribut à `unitFrom`.
8. **Le choix est rangé par attribut dans la vue formulaire**, comme la taille des listes : il vaut pour tous les objets montrés, et pour toutes les classes qui héritent de l'attribut. Un attribut à `unitFrom` garde un choix par grandeur : une unité n'appartient qu'à une grandeur, la liste des noms choisis suffit.
9. **Les tables et les lignes d'un formulaire gardent l'unité dans l'en-tête ou le libellé**, et n'ont pas de liste. L'unité imposée et les décimales y valent ; les options d'une colonne de la section `table` passent avant celles du widget, comme son `format`.
10. **L'infobulle est calculée au survol**, pas à chaque dessin d'une cellule. Forme : `1,234 km (1234 m)` ; sans conversion, la seule valeur au complet.
11. **Les messages citent la borne avec son unité.** Sans elle, « 9000 » sous un champ en kilomètres serait faux pour qui le lit. L'unité citée reste celle du menu : un message est aussi lu dans la vue des problèmes, hors de tout champ.
12. **Un texte saisi garde le format de son champ.** L'intention `Type` le porte, et la lecture s'en sert : le même attribut peut avoir plusieurs champs, dans plusieurs unités, et la fiche d'un objet contenu n'est pas faite des champs de sa ligne.
13. **Une colonne partagée a une seule unité imposée et un seul nombre de décimales**, ceux de la première classe qui les déclare, comme sa largeur : son en-tête montre une unité, et son filtre lit une sorte de nombres.

## Risks / Trade-offs

- [Un message en mètres sous un champ en kilomètres] → l'unité est écrite ; accepté.
- [Dans une table d'un formulaire, des classes aux unités imposées différentes gardent chacune la leur] → l'en-tête n'a alors pas d'unité, comme pour des unités différentes dans le modèle ; l'infobulle les donne.
- [Des décimales inutiles sur un entier] → c'est ce que l'application déclare ; accepté.
- [Coût d'un arrondi par cellule] → une mise en forme de texte, comme aujourd'hui ; à mesurer sur la grande application d'essai.
