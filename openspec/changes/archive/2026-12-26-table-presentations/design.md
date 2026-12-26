# Conception : un seul nœud pour les présentations, avec la table des classes

## Context

Les libellés (D271) et les icônes (D334) ont déjà un nœud unique, dont le formulaire montre un contenu en table. Une présentation a depuis `onglets` et `elements-formulaire` un formulaire complet, à onglets.

Ce qui existe et sert tel quel :
- le contenu en table, son filtre, son tri et sa ligne sélectionnée ;
- le contenu en arbre, qui montre sous ses nœuds le formulaire de celui qui est sélectionné (`Inner::Object`, `FormRef::object_in`, D353) ;
- la case d'un contenu montré en formulaire (D346) ;
- le brouillon d'un contenu (`Draft`), qui garde pour chaque copie l'objet d'origine.

Il manque une ligne pour une classe sans présentation, le formulaire complet sous une table, une case dans une cellule, et de quoi remplir une section.

## Goals / Non-Goals

**Goals:** une table des classes sans rien de propre aux présentations dans le dessin ; une section cochée utilisable aussitôt.

**Non-Goals:** voir « Hors périmètre » de la proposition.

## Decisions

### D366. `presentations` devient un objet obligatoire

```json
"presentations": { "items": [ { "class": "Personne", "label": { "path": "nom" } } ] }
```

`PresentationsDef { items }` dans `ortelia-config`, classe `Presentations` dans `app.model.json`, comme `icons` (D334). La liste, et celle d'un jeu, sont sans ordre (`ordered: false`). Un jeu garde sa liste `presentations` : il est déjà l'objet qui la tient.

### D367. Une ligne par objet désigné : `rowPer`

`"rowPer": "class"` sur un `ContentTable` nomme une référence non contenante simple de la classe des lignes. La table a une ligne par objet que cette référence peut désigner, dans l'ordre du document ; les lignes sans cible résolue viennent après. Elle n'a pas de bouton d'ajout, « Supprimer » vide la ligne, et la colonne de cette référence se lit sans se modifier. La liste doit accepter une seule classe concrète, et n'avoir ni ordre ni borne supérieure (des cibles n'auraient pas de ligne).

L'option vaut dans le formulaire de l'objet montré. Plus bas, dans le formulaire d'un objet contenu ou d'un nœud, la table est une table ordinaire : une seule copie préparée par référence de l'objet montré suffit.

### D368. Copie préparée

Les lignes sans objet sont de vrais objets, dans un brouillon préparé d'avance : `FormView` copie le contenu dès qu'il est montré et y ajoute un objet vide par cible manquante. Tant que rien n'y change, ce brouillon est dit *préparé* (`prepared: Vec<RefId>`) : il ne rend pas le formulaire modifié, n'est pas écrit, et est abandonné sans message quand une transaction change son contenu. Il est gardé quand elle change autre chose : une boîte ouverte depuis une ligne déclare une icône ou un texte dans le document, puis répond à cette ligne. La première modification (`edit_content`) le fait passer brouillon ordinaire, sans changer un seul identifiant : la saisie garde son focus.

- Les objets vides ne sont pas validés : ils ne seront pas écrits. Ils restent d'une révision à l'autre tant que leur cible se désigne, avec la saisie en cours et la boîte ouverte.
- Un objet du document qui n'a que sa cible peut être supprimé, même si elle ne désigne plus rien.
- Les objets vides sont complétés à chaque calcul : une présentation retirée redevient une ligne vide.
- Avant Appliquer, un objet qui n'a que sa cible est retiré du brouillon. C'est aussi le cas d'une présentation dont on a tout décoché.
- Les problèmes d'un brouillon préparé sont ceux du document, par l'objet d'origine : les erreurs de configuration, que la validation d'un brouillon ne connaît pas, restent visibles.
- La ligne sélectionnée est gardée par sa cible, non par son objet, qu'Appliquer remplace.

*Alternatives écartées :*
- un troisième genre d'identifiant pour les lignes sans objet : chaque lecture, chaque intention et chaque problème devrait le connaître ;
- créer les présentations vides dans le document : l'ouverture de la fenêtre de design modifierait `app.json`.

### D369. Formulaire de la ligne sélectionnée

Sous une table à `rowPer` vient le formulaire de l'objet de sa ligne, comme sous un arbre : même placement (`Inner::Object`), même chemin de contenu, donc mêmes onglets gardés d'une ligne à l'autre, et un objet reçu y retrouve son onglet et son élément. La référence de `rowPer` en est absente, la table la montre déjà. `GridKey` distingue trois formulaires d'une classe (`GridFor` : contenu, nœud, ligne).

### D370. Une case dans une cellule

Dans une telle table, un contenu au widget `ContentForm` est une colonne de cases : `FormRef::content_form` en donne l'intention, celle de la case du formulaire. La colonne se trie comme un booléen. Les autres contenus n'ont pas de colonne : ils sont dans le formulaire.

### D371. Section préremplie : `prefill`

`"prefill": "ortelia:presentation"` sur un `ContentForm` nomme, comme `ortelia:icons`, un comportement fourni par Ortelia et déclaré dans `app.json`. La vérification le refuse hors des cinq sections d'une présentation de `ortelia:app`. Le module `prefill` de `ortelia-presentation` écrit la section dans le brouillon :

1. la section qui s'applique, cherchée comme à l'exécution (D132) : dans le jeu puis dans ses parents, et dans chacun de la classe à ses ancêtres ; elle est copiée (`Draft::graft`, de `ortelia-model`) ;
2. sinon, celle que le modèle donne : une colonne par attribut ; un champ par attribut et par référence non contenante ; un enfant par référence de contenance ; pour le libellé, l'identifiant de la classe, sinon son premier attribut texte.

Une icône ne se déduit pas : sans icône héritée, la section est créée vide. Le libellé d'une classe sans attribut texte aussi.

La classe compilée vient de l'analyse (`Analysis::class_of_object`), gardée à chaque calcul du formulaire. La copie en cours du jeu montré est lue avant le document : une section héritée d'une classe mère cochée à l'instant est la bonne.

### D372. Dessin

`form::table` dessine une case par `ui.checkbox` sans texte, nommée par sa colonne, et la cellule de la classe en icône et texte. Le formulaire de la ligne est dessiné par la fonction qui dessine celui d'un nœud ; la hauteur suit la règle du contenu en arbre (`Filling`). La place libre va d'abord au contenu montré sous la table (les éléments d'un formulaire, les colonnes d'une table), et la moitié de ce contenu se compte depuis le haut du formulaire de la ligne : comptée depuis celui de la vue, il ne lui resterait que trois lignes. egui reste en 0.37, sans API nouvelle.

### D373. Application de design

`Presentations` a l'icône `presentation`, un arbre sans enfant et la table ; `PresentationSet` son nom, son parent et la même table. Les actions `nouvelle-presentation` et `nouvelle-presentation-du-jeu` disparaissent ; `nouvelles-presentations` recrée l'objet s'il manque, comme `nouvelles-icones`.

## Risks / Trade-offs

- [Le contenu est copié dès qu'il est montré] → quelques dizaines de présentations, une copie par changement du document ; aucun coût pour une table sans `rowPer`.
- [Une présentation écrite vide dans `app.json` disparaît quand on applique une autre modification de la liste] → elle n'avait aucun effet.
- [Une section copiée ne suit plus la classe mère] → c'est le sens de la case ; la décocher rend la section héritée.
