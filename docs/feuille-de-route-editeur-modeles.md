# Feuille de route — Application 2 « Éditeur de modèles »

*2026-11-24, renumérotée le 2026-11-29 : le widget arbre passe à l'incrément 6 de l'annuaire, les contraintes à la fin (incrément 9). Proposé, à valider. Vue d'ensemble et principes : [`feuille-de-route.md`](feuille-de-route.md).*

Ses données sont des fichiers de modèle ; son modèle est le métamodèle (`examples/model-editor/metamodel.model.json`). Son `app.json` reste écrit à la main (ou généré par Claude).

Découpage à affiner avant de commencer, comme pour l'application 1.

| Inc. | Contenu | Essai technique en début d'incrément |
|---|---|---|
| 7 | Actions | — |
| 8 | Références et validation | — |
| 9 | Contraintes | S2 : langage d'expressions |

---

## Incrément 7 — Actions

- Actions de menu contextuel dans l'arbre (incrément 6) : créer un package, une classe, un énuméré, un type de donnée, un attribut, une référence ; supprimer. Les actions possibles se déduisent du modèle (contenances de l'objet sélectionné).
- Panneau de propriétés : le formulaire généré suit la **classe réelle** de l'objet sélectionné. C'est déjà le cas d'une vue `Form` sans classe (changement `broker-selection`).
- Nouveau / Ouvrir / Enregistrer / Enregistrer sous : le fichier de données est choisi par l'utilisateur, et non plus fixé dans `app.json`.

**Fini quand** : on crée de zéro le modèle de l'annuaire, et on l'enregistre.

---

## Incrément 8 — Références et validation

- Widgets de référence par identifiant : `refCombo` (type d'un attribut, super-classe), `refPicker`.
- `valueList` (littéraux d'un énuméré), `optional`.
- Contraintes du métamodèle : identifiants valides, bornes cohérentes, unicité des noms, références introuvables après une suppression.

**Fini quand** : un modèle édité dans l'application 2 est directement utilisé par l'application 1 (boucle complète).

---

## Incrément 9 — Contraintes

Essai technique, en début d'incrément :
- S2 : langage d'expressions, Rhai ou CEL.

Contenu :
- Langage d'expressions (`ortelia-expr`). C'est le même langage qui servira plus tard aux conditions de la correspondance déclarative (`feuille-de-route.md`, pistes).
- Contraintes simples déclarées dans le modèle, avec leurs sévérités (`ERROR`, `WARNING`, `INFO`).
- Affichage des contraintes non respectées dans le panneau de propriétés.

**Fini quand** : choix de S2 tranché ; une contrainte non respectée s'affiche avec sa sévérité.
