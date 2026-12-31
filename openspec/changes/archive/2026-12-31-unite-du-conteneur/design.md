# Conception

## Context

L'unité d'un attribut est aujourd'hui une donnée du modèle : `LabelLookup::unit` en tire un symbole, ajouté une fois au libellé, et une conversion, rangée dans `ValueFormat` avec les libellés de la langue. Rien ne dépend de l'objet montré. Avec `unitFrom`, le symbole et la conversion dépendent de la ligne.

## Goals / Non-Goals

**Goals :** lire l'unité là où les données la portent ; garder une seule règle de conversion ; ne rien coûter aux attributs dont l'unité est fixe.

**Non-Goals :** convertir des données ; une unité lue par un chemin de plusieurs maillons.

## Decisions

1. **`unitFrom` a la forme d'une colonne lue sur un conteneur** : `of`, une classe, et `path`, un attribut de cette classe. Le conteneur est le plus proche au-dessus de l'objet, comme pour une colonne. `of` est obligatoire.
2. **Vérifié à la compilation** (`ortelia-model`), dans une passe qui suit la disposition des classes : la classe existe, l'attribut est à elle et de type `String`, et `unit` n'est pas aussi déclarée sur le même attribut. L'unité d'un type de donnée cède devant `unitFrom`.
3. **`UnitSource`** (`ortelia-presentation`, module `units`) : pour un attribut à `unitFrom`, l'attribut à lire et, par nom d'unité, le symbole, la grandeur et les conversions. La table des unités est une donnée possédée, commune à tous ces attributs, partagée par `Arc` (un `shared_ptr` constant) et refaite par `relabel` quand l'utilisateur change d'unité. Une ligne ne coûte alors que la remontée vers son conteneur et une recherche par nom.
4. **La cellule d'une table montre l'unité, l'en-tête non.** C'est vrai même si toutes les lignes ont la même : l'en-tête ne doit pas changer quand on filtre.
5. **La table d'un formulaire garde l'unité dans l'en-tête** : ses lignes sont les objets d'un même conteneur, donc la même unité vaut pour toutes. Ses champs de saisie ne montrent que des nombres.
6. **Tri par grandeur, puis par valeur dans l'unité de référence.** Les grandeurs suivent l'ordre du catalogue ; viennent ensuite les unités inconnues, par leur nom, puis les valeurs sans unité. Comparer des degrés et des mètres par leur seul nombre n'aurait pas de sens.
7. **Bornes d'un filtre** : proposées si les valeurs que les autres filtres gardent ont toutes la même grandeur, sinon un texte invite à filtrer d'abord. Le filtre garde ses bornes telles qu'elles sont saisies, avec le nom de l'unité alors affichée. Une valeur d'une autre unité s'y compare avec les chiffres que montre sa cellule : une borne saisie comme une cellule la montre garde sa ligne. Une ligne d'une autre grandeur n'est pas gardée. Une fois posées, les bornes restent proposées, même si les autres filtres sont retirés.
8. **Le filtre de texte lit la cellule, unité comprise** : taper `°C` garde les températures.
9. **Menu des unités** : le modèle ne dit pas quelles unités les données portent. Dès qu'un attribut a `unitFrom`, le menu montre toutes les grandeurs du catalogue. Le calculer d'après les données ferait bouger le menu à chaque saisie.
10. **Le libellé d'un champ à `unitFrom` est calculé à la lecture**, dans la copie de travail : choisir une autre unité dans la fiche d'un capteur change aussitôt celle de ses relevés, avant « Appliquer ». `FormCell::UnitLabel` garde le libellé nu ; `FormRef::label_text` lui ajoute l'unité.
11. **`UnitField` est une `ComboBox`** dont les entrées sont celles du catalogue, avec un titre par grandeur. La valeur est le nom de l'unité, l'entrée montre son symbole. Le mécanisme des listes typées par une condition (`Typed::Names`), qui fait déjà correspondre un texte à une entrée, sert tel quel. Une valeur hors du catalogue s'affiche telle qu'elle est écrite, et reste tant que l'on ne choisit rien.
12. **`UnitField` n'est jamais déduit** : un attribut `String` garde son champ de texte, sauf si la présentation déclare le widget.

## Risks / Trade-offs

- [Trier 100 000 relevés remonte 100 000 fois à un conteneur] → la clé d'une ligne est calculée une fois ; à mesurer sur la grande application d'essai.
- [Un menu plus long que nécessaire] → six sous-menus au plus sans extension ; accepté.
- [Une unité absente ou mal écrite] → la valeur s'affiche sans conversion, avec l'unité telle qu'elle est écrite ; `UnitField` évite la faute de frappe.
