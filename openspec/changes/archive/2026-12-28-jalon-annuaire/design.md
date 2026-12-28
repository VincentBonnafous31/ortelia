# Design

## Context

Les tests des changements précédents vérifient chaque geste sur une copie de l'annuaire, et `from_nothing_to_a_table` part d'un dossier vide mais change le JSON des documents édités. Aucun n'enchaîne les gestes de bout en bout.

## Goals / Non-Goals

**Goals :** prouver le jalon par un test qui échoue si un geste nécessaire disparaît, et donner à l'utilisateur un déroulé qu'il peut suivre.

**Non-Goals :** rejouer les gestes dans la vraie fenêtre ; chaque widget a déjà ses tests egui_kittest, et le pas à pas couvre l'ensemble à la main.

## Decisions

- **D437. Le test émet les intentions de l'interface.** Il est dans `ortelia-presentation` (`preview/tests/milestone.rs`) et passe par les intentions que donnent les vues (`FormRef`, boîtes, menus, configuration d'une vue), jamais par le JSON des documents. *Écarté* : un test egui_kittest, plus lent, où la seconde fenêtre est intégrée et où chaque clic dépendrait de la place des widgets.
- **D438. Les fichiers sont comparés comme des données.** Les deux dossiers sont relus par la fenêtre de design, et leurs objets mis à plat, une ligne par valeur. Le métamodèle dit ce qui ne compte pas : une valeur par défaut (`Model::default_value`) et le rang dans une liste sans ordre (`Reference::is_ordered`). Aucune liste d'exceptions à tenir pour un format qui change. *Écartés* : comparer les textes JSON, que l'ordre et les valeurs par défaut séparent ; comparer les structures compilées de `ortelia-config`, qui n'ont pas d'égalité et cacheraient un écart sans effet aujourd'hui.
- **D439. Les écarts admis sont nommés.** Le test exige exactement les écarts attendus, dans les deux sens : un écart de plus échoue, un écart qui disparaît aussi.
- **D440. Ce qui se voit est comparé aussi.** Même configuration et même comportement ne se prouvent pas l'un l'autre : le test compare ce que montrent les deux applications, dans les deux langues, sur les mêmes personnes.

## Risks / Trade-offs

- [Le pas à pas et le test peuvent diverger] → chacun cite l'autre, et ils suivent le même ordre.
- [Le test dépend de nombreux libellés de l'application de design] → c'est voulu : ce sont ceux que cite le pas à pas.
