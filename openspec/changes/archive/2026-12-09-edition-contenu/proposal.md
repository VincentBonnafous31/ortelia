# Proposition : édition d'un contenu dans le formulaire (`edition-contenu`)

## Pourquoi

L'incrément 13 de l'éditeur de modèles (`docs/feuille-de-route-editeur-modeles.md`, point 3, « Édition d'une contrainte ») doit permettre de construire une contrainte entière, condition comprise. Aujourd'hui, l'éditeur montre et valide les conditions, chacune comme un nœud de l'arbre, mais n'en crée aucune : il faudrait une action `Create` par classe concrète de condition et par référence qui en contient, et un nœud d'arbre par condition rend une condition imbriquée difficile à lire et à écrire.

Le critère « Fini quand » de l'incrément reste : la contrainte `bornes` du métamodèle, ou une contrainte de même forme sur une classe de l'annuaire, se construit entièrement dans l'éditeur, condition comprise, sans problème de validation, et le fichier enregistré se compile.

Décision prise à l'exploration : l'arbre de l'éditeur s'arrête aux contraintes, et c'est le formulaire de la contrainte qui édite ses champs et toute sa condition. Le mécanisme est général : il édite le contenu de n'importe quelle référence de contenance, sans rien savoir des conditions.

## Ce qui change

- **Champ d'un contenu.** Un champ (`Field`) d'un formulaire déclaré peut nommer une référence de contenance, simple ou multiple. Il montre le contenu de la référence en lignes compactes, en retrait selon la profondeur :
  - au début d'une ligne, la liste des classes concrètes que la référence accepte, au libellé de chaque classe, dans l'ordre du modèle ;
  - puis les champs du formulaire de la classe de l'objet, à la suite sur la ligne, chacun avec son libellé ;
  - puis, dans une liste, les boutons monter et descendre si la liste est ordonnée, et un bouton qui retire la ligne ;
  - sous la ligne, en retrait, les contenus de l'objet ;
  - sous une liste, un bouton qui ajoute un objet de la classe choisie.
  
  Dans une ligne, le formulaire déduit d'une classe montre aussi ses références de contenance. Le formulaire déduit d'une vue reste sans contenance.
- **Changement de classe d'une ligne.** L'objet est remplacé par un objet de la nouvelle classe :
  - les attributs de même nom et de même type gardent leur valeur ;
  - une référence de même nom garde les objets qui conviennent à son type ;
  - sinon, si la nouvelle classe a une référence de contenance qui accepte l'ancien objet, celui-ci y est placé (une comparaison qui devient un `Not` y est enveloppée).
- **Ordre d'une liste dans le modèle.** Une référence déclare si sa liste est ordonnée (`ordered`, `true` par défaut, comme dans Ecore). Seule une liste ordonnée propose de déplacer ses objets. Les fichiers de modèle passent au format 0.6 (**BREAKING** : un fichier 0.5 est refusé ; il suffit de changer sa version), et le métamodèle déclare `Reference.ordered`.
- **Copie de travail d'un contenu.** Les modifications d'un contenu vont dans la copie de travail du formulaire, comme celles des autres champs : le document ne change qu'à Appliquer, en une seule transaction avec les autres valeurs ; Annuler les abandonne ; un changement de sélection ouvre la boîte « Modifications non appliquées ». Un objet ajouté reçoit les valeurs par défaut de sa classe. Les objets d'un contenu sont validés dans la copie, et leurs problèmes sont montrés sur les champs de leur ligne et comptés par le bandeau.
- **Propriétés d'une contrainte déduites de sa condition.** La clé `feature` d'une contrainte disparaît du format des fichiers de modèle (0.6) et du métamodèle. Les propriétés concernées par une contrainte sont les premiers maillons des chemins de sa condition, calculés par la compilation : un problème de contrainte encadre chacune d'elles dans le formulaire (`bornes` : la borne inférieure et la borne supérieure), et reste un seul problème pour les compteurs.
- **`app.json` au format 0.20** (**BREAKING** : un fichier 0.19 est refusé ; il suffit de changer sa version). Le chemin d'un champ peut désigner une référence de contenance ; un tel champ ne déclare pas de widget.
- **Éditeur de modèles.**
  - Dans l'arbre, une contrainte n'a plus d'enfant (`"tree": { "children": [] }`).
  - La présentation de `Constraint` déclare son formulaire : nom, sévérité, message, puis la condition en lignes.
  - Les libellés des nouveaux champs sont ajoutés, ainsi qu'une case « Ordonnée » pour une référence.
- **Feuille de route.** La section 3 de `docs/feuille-de-route-editeur-modeles.md` est réécrite selon ces décisions : création par sous-classe dans un sous-menu de l'arbre abandonnée, condition éditée dans le formulaire.

Hors périmètre :
- défaire un enveloppement (retirer un `Not` en gardant son contenu) ;
- copier, coller ou glisser une ligne ;
- une limite au nombre de lignes d'un contenu : le mécanisme vise de petits contenus et n'est proposé que par un formulaire déclaré ;
- un widget de choix d'un chemin d'une condition (`path`, `other`), qui reste du texte : incrément 14 de la feuille de route ;
- la vérification du modèle édité par sa compilation dans l'éditeur (une faute dans un chemin n'est vue qu'à la compilation) : piste d'un changement suivant ;
- éditer `app.json` (mode design).

## Capacités

### Nouvelles capacités

- `form-contents` : édition du contenu d'une référence de contenance dans un formulaire :
  - champ d'un contenu, lignes et formulaire d'une ligne ;
  - référence simple et liste, ajout et retrait ;
  - changement de classe ;
  - ordre d'une liste ordonnée ;
  - contenu dans la copie de travail, Appliquer et Annuler ;
  - problèmes des objets d'un contenu ;
  - affichage des lignes et intentions.

### Capacités modifiées

- `metamodel` : fichiers de modèle au format 0.6 ; clé `ordered` d'une référence, `true` par défaut, décrite par le métamodèle (`Reference.ordered`) ; `Constraint` sans `feature` ; problèmes des contraintes du métamodèle sur toutes leurs propriétés.
- `model-constraints` : plus de clé `feature` ; propriétés d'une contrainte déduites de sa condition ; un seul problème sur toutes ses propriétés.
- `form-view` : un problème de contrainte donné par le champ de chacune de ses propriétés ; libellés des propriétés dans le bandeau.
- `app-config` : `app.json` au format 0.20 ; chemin d'un champ vers une référence de contenance, sans widget.
- `config-schemas` : clé `ordered` d'une référence, et plus de clé `feature` d'une contrainte, dans le schéma des fichiers de modèle.
- `validation` : la copie de travail validée comprend les objets d'un contenu ; le problème d'une contrainte a ses propriétés.
- `default-values` : un objet ajouté dans un contenu reçoit les valeurs par défaut de sa classe ; version du format d'un modèle neuf `0.6`.
- `data-sources` : un modèle neuf a `formatVersion` `0.6`.
- `model-editor` :
  - contrainte sans enfant dans l'arbre, et formulaire déclaré d'une contrainte avec sa condition en lignes ;
  - contrainte construite dans l'éditeur (critère « Fini quand ») ;
  - valeur par défaut d'`ordered` pour une référence créée ;
  - format `0.6` d'un modèle construit de zéro.
- `labels` : une clé de libellé `Classe.référence` désigne aussi une référence de contenance (le libellé d'un champ de contenu, `Constraint.condition`).
- `ui-texts` : propriétés d'un problème dans une ligne de la boîte de validation ; noms, pour l'accessibilité, des boutons d'une ligne (ajouter, retirer, monter, descendre).
- `ui-snapshots` : capture du formulaire d'une contrainte dans l'éditeur.

## Impact

- `ortelia-model` :
  - lecture et compilation de `ordered` ;
  - format 0.6 ;
  - copie d'une branche du document dans un fragment ;
  - valeurs par défaut posées dans un fragment ;
  - plus de `feature` d'une contrainte : propriétés déduites des chemins de la condition, problème d'une contrainte sur ses propriétés.
- `ortelia-config` : chemin d'un champ vers une contenance (élément vérifié à part), clé de libellé d'une contenance, refus d'un widget sur ce champ, format 0.20.
- `ortelia-presentation` : problèmes d'une contrainte dans les champs de ses propriétés, le bandeau et la boîte de validation ;
- `ortelia-presentation` (module `form`) :
  - lignes d'un contenu ;
  - copie du contenu dans un fragment au premier changement ;
  - intentions des lignes, changement de classe et déplacement ;
  - validation du contenu ;
  - greffe du fragment à Appliquer.
- `ortelia-ui-egui` (module `form`) : dessin des lignes, boutons et listes, traduction des clics en intentions.
- Schémas `schemas/app.schema.json` et `schemas/model.schema.json` régénérés.
- Exemples :
  - `formatVersion` `0.6` des fichiers de modèle (`annuaire`, `reseau`, `metamodel`, `editor`) ;
  - `formatVersion` `0.20` de `app.json` dans l'annuaire et dans l'éditeur ;
  - formulaire et arbre de `Constraint` dans l'éditeur ;
  - `metamodel.model.json` : `Reference.ordered`, valeur par défaut `0.6` de `Model.formatVersion`, `Constraint.feature` retiré, et plus de `feature` dans ses neuf contraintes.
- Catalogues Fluent `ui.ftl` (français et anglais).
- Documents : `docs/architecture-couches.md`, `CLAUDE.md`, `docs/feuille-de-route-editeur-modeles.md`.
