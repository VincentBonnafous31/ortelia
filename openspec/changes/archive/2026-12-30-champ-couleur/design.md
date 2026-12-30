# Conception

## Context

Un champ est décrit par la présentation (`FieldCell`, `FieldKind`, `FieldValue`) et dessiné par `form.rs` de `ortelia-ui-egui`. Une couleur est déjà un type de `ortelia-config` (`Color`), lu et écrit comme en CSS. La bibliothèque d'icônes (`ortelia-service`) propose onze couleurs, lisibles sur les deux thèmes, que sa boîte montre en pastilles. Les cellules d'une vue table et d'une table en textes ont le même contenu, `Cell`.

## Goals / Non-Goals

**Goals :** choisir une couleur sans connaître son code ; le même widget pour les styles et pour toute application ; une seule façon de dessiner une pastille.

**Non-Goals :** un type « couleur » ; une palette par application ; la transparence.

## Decisions

1. **Un widget, et non un type.** L'attribut reste un `String` : le modèle, les fichiers de données et les contraintes ne changent pas. Le widget se déclare dans `app.json`, comme `DateField`. Sans déclaration, un texte garde un `TextField` : rien n'est deviné.
2. **La valeur est écrite dès la saisie**, comme celle d'un texte, sans être relue : un code incomplet reste dans la copie, et c'est à une contrainte ou à la vérification de la configuration de le refuser. Une couleur choisie est écrite `#rrggbb`, en minuscules.
3. **Seul le code complet est une couleur** (`Color::from_css`). Autrement, la pastille est vide et barrée : c'est aussi ce que montre un champ sans valeur.
4. **La palette est calculée** dans `ortelia-presentation` (module `palette`) à partir des onze couleurs de `ortelia-service` : la teinte claire est mêlée à 70 % de blanc, la foncée à 40 % de noir (`Color::mixed`). Une seule liste à tenir à jour, et la même teinte partout.
5. **Les noms des couleurs passent dans les textes de l'interface.** Ils servent à la palette et à la boîte des icônes ; `icons.ftl` ne les a plus. Lire la bibliothèque d'icônes pour onze noms coûterait ses 354 icônes au mode exécution.
6. **L'ouverture de la palette est un état de l'interface**, comme celle d'une liste déroulante : elle ne contient rien que la présentation doive connaître, au contraire du calendrier, qui a un mois affiché. Un `Popup` d'egui la garde.
7. **Un sélecteur propre à Ortelia** (`ortelia-ui-egui`, module `color_field`). Celui d'egui affiche « Hue », « Selected color » et « Click to copy color values », écrits en anglais dans la bibliothèque. Deux dégradés superposés dessinent le carré, et six autres la barre de teinte. Glisser un curseur est traité comme une frappe : la vérification et les champs visibles suivent quand on le relâche. La position des curseurs est gardée tant que la couleur du champ est celle qu'ils ont donnée : du noir ou du gris, la teinte ne se retrouve pas.
8. **La pastille d'une cellule est une valeur de `Cell`**, `Cell::Color`, avec sa couleur et son texte : le filtre, le tri et la valeur masquée continuent de lire le texte. `ValueFormat` sait par un booléen que ses textes sont des couleurs.
9. **Une colonne suit le formulaire de la classe** : le widget déclaré pour le même attribut, groupes et onglets compris. Une clé de plus sur la colonne dirait la même chose deux fois. Dans la table d'un formulaire, c'est déjà la règle.

**Alternatives écartées**

- `egui::color_picker` : voir la décision 7.
- Un type de donnée `Color` dans le modèle : il faudrait l'ajouter à chaque endroit qui distingue les types, pour le seul bénéfice d'un widget par défaut.
- Une boîte de choix : deux clics de plus, et la couleur du champ cachée derrière elle.

Bibliothèques : egui 0.37.0 (`Popup`, `Shape::gradient_rect`, `ecolor::rgb_from_hsv`). Aucune nouvelle.

## Risks / Trade-offs

- [Glisser dans le sélecteur écrit la copie à chaque image] → la copie de travail seule, comme une saisie ; le document ne change qu'à Appliquer.
- [Le sélecteur libre ne s'emploie pas au clavier] → le code se tape dans le champ, et les couleurs de la palette se choisissent au clavier.
- [Une colonne change d'aspect parce que le formulaire change] → c'est le but, et le texte de la cellule reste le même.
