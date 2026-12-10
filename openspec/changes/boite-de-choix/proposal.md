# Proposition : boîte de choix dans le modèle (`boite-de-choix`)

## Pourquoi

L'incrément 14 de l'éditeur de modèles (`docs/feuille-de-route-editeur-modeles.md`, « Choix d'un chemin ») part d'un constat de l'essai du formulaire d'une contrainte : le chemin d'une condition (`path`, `other`) se tape en texte libre, contrôlé seulement par la validation. Il faut connaître par cœur les noms des propriétés, celles des super-classes et celles des classes atteintes par une référence. De même, la classe d'un `InstanceOf`, le type d'une référence ou une super-classe se choisissent dans une longue liste à plat de toutes les classes du modèle.

Décisions prises à l'exploration :
- **Mécanisme général, pas propre à l'éditeur.** Un champ peut ouvrir une boîte de choix qui montre, dans un arbre, des objets du document à partir d'un objet source. Les classes qu'on peut y choisir sont données en paramètre, et la réponse revient au champ.
- **Structure de l'arbre de la boîte.** Elle vient de `app.json`, par des jeux de présentations nommés. Un jeu dérive d'un autre et ne redéclare que ce qui change, ici les enfants de l'arbre.

« Fini quand », défini par ce changement pour l'incrément 14 :
- dans l'éditeur, le chemin d'une condition se choisit dans un arbre qui part de la classe de la contrainte, avec ses propriétés héritées, et où une référence simple se déplie vers les propriétés de sa classe cible ; le choix donne le chemin pointé (`superClass.abstract`) ;
- la classe d'un `InstanceOf` se choisit dans l'arbre des packages du modèle ;
- la saisie libre reste possible.

## Ce qui change

- **Jeux de présentations nommés.** `app.json` peut déclarer, à côté des `presentations` (le jeu par défaut), des jeux nommés (`presentationSets`). Chacun a :
  - un nom ;
  - un parent facultatif (`extends`), le jeu par défaut sinon ;
  - ses présentations par classe.

  Une section (libellé, table, formulaire, arbre, icône, descripteurs) se cherche d'abord dans le jeu, de la classe à ses classes mères, puis dans le jeu parent, et ainsi de suite jusqu'au jeu par défaut. Un arbre, une table ou un formulaire peut désigner son jeu (`presentations`).
- **Enfants d'un arbre par chemin.** Un enfant d'arbre désigne ses objets par un chemin (`path`) au lieu d'une référence (`reference`). Dans l'arbre d'une boîte de choix, ce chemin peut traverser des références simples non contenantes, puis finir sur une liste. Il peut aussi :
  - remplacer l'objet atteint par ses propres enfants (`inline`), pour dérouler l'héritage ou les propriétés de la cible d'une référence ;
  - n'être suivi que si une condition est vraie (`when`).

  Un arbre de la fenêtre garde les seuls enfants de contenance d'un maillon.
- **Sélecteurs.** `app.json` déclare des sélecteurs (`choosers`), que les descripteurs de propriété citent (`chooser`). Un sélecteur a :
  - un identifiant ;
  - le jeu de présentations de son arbre ;
  - une source : un chemin absolu, ou relatif à l'objet montré par le formulaire, `..` désignant le conteneur ;
  - les classes qu'on peut choisir, chacune avec une condition facultative ;
  - la forme de sa réponse : `Path`, les identifiants des lignes traversées joints par des points, pour un attribut texte ; `Objects`, les objets choisis, pour une référence non contenante.
- **Boîte de choix.** Le champ d'une propriété dont le descripteur cite un sélecteur a un bouton `…`.
  - **L'arbre** : il part de la source, ses lignes sont identifiées par leur chemin (un même objet peut y paraître plusieurs fois), et il se déplie à la demande.
  - **À l'ouverture** : la valeur actuelle du champ y est dépliée et sélectionnée.
  - **La réponse** : OK ou un double-clic sur une ligne qu'on peut choisir écrit la réponse dans la copie de travail, ou dans le brouillon d'un contenu, comme une saisie. Annuler ne change rien.
  - **Sélection** : simple seulement. La conception laisse la place à la sélection multiple.
- **`app.json` au format 0.21** (**BREAKING** : un fichier 0.20 est refusé, et la clé `reference` d'un enfant d'arbre devient `path`). Les deux exemples sont réécrits.
- **Éditeur de modèles.**
  - Un jeu `choix-propriete` déroule les propriétés d'une classe : les siennes, celles de ses super-classes, et celles de la cible d'une référence simple.
  - Un jeu `choix-propriete-directe` en dérive : il ne déplie pas les références, pour les chemins d'un seul maillon.
  - Un jeu `choix-classe` montre les packages et leurs classes.
  - Les chemins des conditions (`Compare`, `IsSet`, `CompareAttributes`, `InstanceOf`, `Unique`, `Cycle`) se choisissent dans la boîte, selon ce que chaque champ accepte.
  - La classe d'un `InstanceOf`, le type d'une référence et la super-classe d'une classe se choisissent dans l'arbre des packages, à côté de la liste actuelle.
- **Feuille de route.** L'incrément 14 est réécrit selon ces décisions, avec son « Fini quand ».

Hors périmètre :
- la sélection multiple et l'édition d'une référence non contenante multiple, qui demande une copie de travail des listes de liens : changement suivant, quand une application en aura besoin ;
- un champ de recherche dans la boîte ;
- les enfants par chemin, `inline` et `when`, dans un arbre de la fenêtre : il faudrait identifier ses lignes par chemin, avec ses conséquences sur la sélection partagée, la réception d'un canal, la création et la suppression ;
- un parent de jeu relatif à la vue qui ouvre la boîte : le parent est fixé par son nom ;
- le choix du `reference` d'un `Among`, qui nomme une référence du conteneur, dont la classe n'est pas connue par la contrainte : il reste du texte ;
- le type d'un attribut, qui se choisit parmi les énumérés, les types de donnée et les types de base : la liste actuelle reste ;
- éditer `app.json` (mode design).

## Capacités

### Nouvelles capacités

- `object-chooser` : choix d'objets ou d'un chemin dans une boîte de choix :
  - sélecteurs déclarés et cités par les descripteurs de propriété ;
  - source, classes qu'on peut choisir, forme de la réponse ;
  - arbre de choix (enfants par chemin, `inline`, `when`, lignes identifiées par chemin, dépliage à la demande) ;
  - bouton d'un champ, ouverture avec la valeur actuelle, OK, double-clic et Annuler ;
  - réponse écrite dans la copie de travail ou le brouillon d'un contenu ;
  - affichage et intentions de la boîte.

### Capacités modifiées

- `class-presentations` : jeux de présentations nommés et leur parent ; recherche d'une section dans le jeu, puis dans son parent ; jeu d'une vue ; descripteur d'une référence pour citer un sélecteur.
- `app-config` :
  - `app.json` au format 0.21 ;
  - jeux de présentations, sélecteurs et clé `chooser` d'un descripteur, vérifiés ;
  - clé `presentations` d'un arbre, d'une table et d'un formulaire ;
  - enfants d'arbre par `path`, et genres d'enfants refusés dans un arbre de la fenêtre.
- `tree-view` : enfants désignés par `path` ; sections prises dans le jeu de la vue.
- `form-view` : bouton `…` d'un champ dont la propriété cite un sélecteur, désactivé avec le champ.
- `config-schemas` : jeux de présentations, sélecteurs, `chooser` d'un descripteur, `presentations` d'un widget et `path` d'un enfant d'arbre dans le schéma de `app.json`.
- `model-editor` : jeux de choix de l'éditeur ; chemins des conditions et classes choisis dans la boîte ; format 0.21.
- `ui-texts` : textes de la boîte de choix (boutons, nom du bouton `…` pour l'accessibilité).
- `ui-snapshots` : capture de la boîte de choix d'un chemin dans l'éditeur.

## Impact

- `ortelia-config` :
  - format 0.21 ;
  - définitions des jeux de présentations et des sélecteurs, vérification (noms, parents et cycles, sections de chaque jeu, enfants par chemin, sources, classes et conditions) ;
  - résolution des sections par jeu (`nearest_section`), et ses appelants avec un jeu.
- `ortelia-presentation` :
  - jeu de présentations de chaque vue (libellés, icônes, formulaires, arbre) ;
  - arbre de choix et état de la boîte dans `AppState`, avec ses intentions ;
  - conversion de la réponse et écriture dans la copie de travail ou le brouillon ;
  - textes de `ui.ftl`.
- `ortelia-ui-egui` : bouton `…` d'un champ et d'une ligne de contenu, boîte modale dessinant l'arbre de choix (dessin de l'arbre partagé), tests egui_kittest et capture.
- `ortelia-model` : rien, sauf peut-être une aide pour suivre un chemin de références simples depuis un objet.
- `schemas/app.schema.json` régénéré.
- `examples/annuaire/app.json` et `examples/model-editor/app.json` au format 0.21, avec les jeux et sélecteurs de l'éditeur.
- `docs/architecture-couches.md` (décisions), `docs/feuille-de-route-editeur-modeles.md` (incrément 14) et `CLAUDE.md`.
