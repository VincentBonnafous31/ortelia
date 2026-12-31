# Conception

## Context

Une unité appartient à une grandeur et se convertit par `valeur × factor + offset`. `Conversion` circule partout où un nombre se montre ou se lit : cellule, champ, borne, CSV, message. Un changement d'unité par le menu refait les libellés et les formats (`relabel`).

## Goals / Non-Goals

**Goals :** traiter les coordonnées avec les mécanismes des unités, sans chemin parallèle ; garder le modèle et les données en degrés ou en radians.

**Non-Goals :** géodésie ; une valeur composée des deux coordonnées.

## Decisions

1. **La coordonnée est une propriété du type de donnée**, à côté de ses bornes. C'est elle qui dit l'hémisphère (N/S ou E/W) et ce qui change ensemble. Sans elle, une latitude reste un angle ordinaire.
2. **Une grandeur `coordinate` du catalogue**, avec `deg`, `rad` et `dms`. Un nom d'unité ne désigne toujours qu'une grandeur pour les attributs ordinaires : `deg` et `rad` y restent des angles, et `dms` n'est l'unité d'aucun attribut. Pour une coordonnée, le nom se cherche dans sa grandeur. Menus, listes et choix gardés fonctionnent alors sans cas particulier.
3. **L'écriture voyage avec la conversion.** Une unité du catalogue dit si elle s'écrit en DMS, et `Conversion::is_dms` le répète pour l'unité d'arrivée : l'écrire dans les deux échelles alourdirait chaque champ d'un formulaire. `ValueFormat` ne reçoit que la coordonnée, pour l'hémisphère. Toute la mise en forme et la lecture sont dans `format::dms`, des fonctions sans état.
4. **DMS ne montre pas d'unité.** L'écriture porte ses symboles : le libellé, l'infobulle et les messages n'ajoutent rien. Les listes et le menu l'appellent `DMS`.
5. **`W` dans les deux langues** : `O` se confond avec un zéro. La saisie accepte les deux.
6. **Une seule écriture par vue formulaire.** Choisir une unité dans la liste d'une coordonnée range un choix pour la vue, et refait ses textes comme le menu : libellés, en-têtes des tables, bornes et messages suivent sans autre code. Ce choix passe avant l'unité imposée à un champ. Les autres vues ne changent pas.
7. **Le formulaire est refait à la fin de l'intention**, par l'état de l'application, qui seul a les libellés : la vue signale que ses textes sont à refaire. Le nombre en cours de saisie est d'abord lu dans l'ancienne écriture.
8. **La précision déclarée est celle des degrés.** Une décimale de moins que nécessaire déplacerait un point : pour `d` décimales, les secondes en ont `d - 3`, jamais moins de zéro. 0,0001° vaut 0,36", donc une décimale. Sans déclaration, deux décimales, sans zéros inutiles ; la valeur au complet en a quatre, soit 3 mm.
9. **Une borne saisie en DMS** avec ses secondes, et sans plus de décimales que les cellules, est élargie d'un demi-pas : elle garde toutes les valeurs affichées comme elle. Un autre texte est exact.
10. **La lecture ne juge pas l'étendue.** Des minutes ou des secondes de 60 et plus sont illisibles ; une latitude de 95° se lit, et la validation la refuse par les bornes du type, comme en degrés.
11. **`units.coordinates` est une clé à part**, et non une entrée de `shown` : `deg` et `rad` y désigneraient les angles.
12. **Vérifié à la compilation du modèle** : type de base `Float` ; unité `deg` ou `rad`, sur le type ou sur l'attribut. Une coordonnée sans unité est une erreur, et non une supposition.
13. **Une colonne de coordonnées est plus large par défaut** (120 points) : l'écriture en degrés, minutes et secondes y tient, sans largeur à régler.

## Risks / Trade-offs

- [Arrondi à soixante] → l'arrondi se fait sur le total des secondes, avant de le découper : jamais `59'60"`.
- [Un choix de vue qui dépasse l'unité imposée à un champ] → c'est l'utilisateur qui le demande ; « Unité par défaut » y revient.
- [Coût d'une cellule en DMS] → une mise en forme de texte ; à mesurer sur la grande application d'essai.
