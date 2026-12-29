# Conception

## Context

Un gabarit est lu une fois par `ortelia-config` : une liste de textes et d'attributs par langue. `ortelia-presentation` en fait une règle par classe, puis une chaîne par nœud visible. L'interface dessine cette chaîne. Les mêmes libellés servent aux listes, aux bandeaux, aux messages et au filtre d'un arbre.

## Goals / Non-Goals

**Goals :** une brique de tout gabarit, utilisable par toute application ; rien à payer pour un libellé sans italique.

**Non-Goals :** un langage de mise en forme ; un style des cellules, qui viendra des styles nommés.

## Decisions

1. **Deux balises exactes, `<i>` et `</i>`.** Tout autre `<` est un caractère ordinaire : `<-` s'écrit tel quel, et les textes existants ne changent pas. Une balise ouverte et non fermée, fermée sans être ouverte, ou ouverte dans une autre est refusée à l'ouverture, comme une accolade seule. Un gabarit ne peut donc pas montrer le texte `<i>` lui-même : aucun besoin connu ne justifie un échappement.
2. **Une partie en italique est facultative.** Elle disparaît avec ses textes quand elle cite au moins un attribut et qu'aucun n'a de valeur. C'est la règle du gabarit entier (repli sur le libellé de la classe), appliquée à une partie. Une condition écrite à part serait plus générale, mais demanderait une syntaxe de plus pour le même cas.
3. **`ortelia-config`** : un gabarit est une liste de parties (`CheckedPart`), chacune en italique ou non, qui contient ses textes et ses attributs. Le type dit ce qui disparaît ensemble, et qu'il n'y a qu'un niveau : aucun lecteur n'a de marques à apparier ni de structure imbriquée à parcourir. Le texte est d'abord coupé aux balises ; la lecture des accolades de chaque partie ne change pas.
4. **`ortelia-presentation`** : `ObjectLabel` porte le texte sans balise et les intervalles d'octets en italique (`Vec<Range<usize>>`, vide et sans allocation d'ordinaire). Comme un `StyledString` de JFace : on lui ajoute un autre libellé (`append`), ce qui sert à `* ` et au nom du fichier d'un modèle importé. `NodeView` le donne aux trois arbres ; les autres usages prennent son texte. La couche ne connaît toujours aucune bibliothèque d'interface.
5. **`ortelia-ui-egui`** : un nœud sans italique reste une chaîne simple ; sinon, un `LayoutJob` d'egui 0.37, une section par morceau (`RichText::append_to`, `RichText::italics`). egui penche les glyphes de la police : aucune police à inclure. La couleur suit celle de la ligne, sélection comprise.
6. **Le filtre cherche dans le texte entier**, super-classe comprise : filtrer sur `Mesure` trouve aussi ses sous-classes directes.

## Risks / Trade-offs

- [Les listes et les messages montrent aussi `Classe : Releve <- Mesure`, sans italique] → le libellé d'un objet est le même partout ; il aide aussi à choisir une classe.
- [Une application écrite en 0.51 est refusée] → il n'y a pas de migration : changer `formatVersion` suffit.
