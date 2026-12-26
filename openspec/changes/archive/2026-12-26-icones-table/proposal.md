# Proposition : des icônes dans les colonnes d'une table

## Why

L'arbre montre le genre et l'état d'un objet par une icône ; une table n'a que des textes et des cases à cocher. Ce changement est le dernier des trois de l'incrément des icônes (`docs/feuille-de-route-annuaire-design.md`) : une colonne peut montrer l'icône de l'objet de la ligne, ou des icônes choisies selon des conditions, avec sa valeur ou à sa place.

## What Changes

- **Icône d'une colonne**, déclarée, de deux genres :
  - l'icône de l'objet, la même que dans un arbre, sans rien redéclarer ;
  - des icônes propres à la colonne : une icône par défaut, des règles et des décorations, dont les conditions portent sur toutes les propriétés de l'objet de la ligne.
- **Avec la valeur ou à sa place** : l'icône est au bord gauche de la cellule, et la valeur garde son alignement. Une option masque la valeur, qui passe en infobulle. Le tri et le filtre portent toujours sur la valeur.
- **Détail d'une ligne** : dans un formulaire, une table de contenu accepte désormais des objets qui ont eux-mêmes un contenu. Ce contenu se montre sous la table, pour la ligne sélectionnée. Jusqu'ici, la configuration le refusait.
- **Boutons d'ajout nommés** : quand un objet montré en ligne a plusieurs listes, chaque bouton `+` porte le nom de la sienne (`+ Règles`, `+ Décorations`), au lieu de deux boutons identiques.
- **Fenêtre de design** : l'icône d'une colonne se règle ainsi sous la table des colonnes, avec les mêmes champs, les mêmes boîtes et les mêmes conditions que l'icône d'un objet. Les colonnes n'ont toujours pas de nœud dans l'arbre.
- **BREAKING** `app.json` au format 0.36, sans migration : une colonne a deux clés facultatives, `icon` et `hideValue`.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `table-view` : icône d'une cellule, valeur masquée, évaluation limitée aux lignes montrées, largeur par défaut.
- `app-config` : format 0.36, clés `icon` et `hideValue` d'une colonne, contenu en lignes accepté dans une table de contenu.
- `config-schemas` : ces clés dans le schéma.
- `icons` : une icône peut être citée par une colonne.
- `form-contents` : détail de la ligne sélectionnée d'un contenu en table, boutons d'ajout nommés par leur liste.
- `configuration-editor` : réglage de l'icône d'une colonne.
- `ui-texts` : texte du détail sans ligne sélectionnée, texte d'un bouton d'ajout nommé.
- `ui-snapshots` : capture d'une table à icônes, capture du formulaire d'une table avec son détail.

## Impact

- `ortelia-config`, `ortelia-model` : clés d'une colonne, leur vérification et leurs messages, `app.model.json`, schéma ; un refus en moins pour `ContentTable`.
- `ortelia-presentation` : icônes des cellules dans la table ; détail de la ligne sélectionnée dans le formulaire.
- `ortelia-ui-egui` : dessin de l'icône dans une cellule, et du détail sous une table de contenu.
- `ortelia-service` : application de design (présentations et libellés des deux genres d'icône).
- Aucune dépendance nouvelle.

## Fini quand

Critère de la feuille de route : les icônes de l'annuaire se refont sans JSON. Ce changement y ajoute celles de ses colonnes : dans une copie de l'annuaire en mode design, sans JSON, la colonne `Nom` montre l'icône de la personne, la colonne `Situation` une icône selon la situation, et la colonne du contact une icône à la place de sa case à cocher.

## Hors périmètre

- Une colonne qui ne montre aucune propriété, par exemple un état calculé : il lui faudrait un nom, un en-tête, un tri et une place dans l'état de session. Une icône d'état se met en attendant sur une colonne existante.
- Trier ou filtrer sur l'icône.
- Une icône devant la valeur d'un champ de formulaire, ou dans une cellule d'un contenu en table.
- Les marques de validation (erreur, avertissement) dans la table.
- La table des problèmes, dont les colonnes sont celles d'Ortelia.
- Ajouter des icônes aux colonnes de l'annuaire d'exemple.
