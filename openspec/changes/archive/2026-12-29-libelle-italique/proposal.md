# La super-classe d'une classe, en italique, dans l'arbre de design

## Why

Dans l'arbre de design, `Classe : Releve` ne dit pas que `Releve` hérite de `Mesure` : il faut ouvrir chaque classe pour le savoir. Écrire `{superClass}` dans le gabarit du libellé ne suffit pas : une classe sans super-classe montrerait une flèche dans le vide, et la super-classe se confondrait avec le nom de la classe.

## What Changes

- Le gabarit d'un libellé peut avoir des parties en italique, entre `<i>` et `</i>`. Une telle partie disparaît quand aucun des attributs qu'elle cite n'a de valeur.
- Les arbres la montrent en italique : celui d'une vue, d'une boîte de choix, d'un formulaire. Ailleurs, le libellé s'écrit sans les balises.
- La fenêtre de design nomme une classe `Classe : Releve <- Mesure`, `<- Mesure` en italique.
- **BREAKING** : le format d'`app.json` passe à 0.52. Un gabarit qui contient `<i>` ou `</i>` change de sens.

Fini quand : l'arbre de design de l'exemple `reseau-meteo` montre `Classe : Releve <- Mesure` et `Classe : Station`.

Rattaché à l'étape en cours de la feuille de route, le réseau de stations météo, dont le modèle a plusieurs héritages.

Hors périmètre : le gras, la couleur ; l'italique dans une cellule de table (les styles nommés de la feuille de route) ; l'italique dans les listes déroulantes, les bandeaux et les messages.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `object-labels` : partie en italique d'un gabarit.
- `app-config` : version du format ; balises d'un gabarit vérifiées.
- `configuration-editor` : un renommage garde les balises d'un gabarit.
- `model-editor` : libellé d'une classe avec sa super-classe.

## Impact

`ortelia-config` (lecture des gabarits), `ortelia-presentation` (libellé d'un objet), `ortelia-ui-egui` (nœud d'un arbre), application de design, guide. Aucune bibliothèque nouvelle, aucune police de plus.
