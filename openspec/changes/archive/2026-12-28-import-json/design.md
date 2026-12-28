# Conception : créer un modèle depuis un fichier JSON

## Context

Voir `proposal.md` pour la motivation. Trois mécanismes existants servent de base :

- `ortelia-service::json` lit un fichier en flux avec les `Visitor` de serde, sans arbre intermédiaire, vers un `Builder` d'`ortelia-model` ;
- la fenêtre de design tient le modèle et la configuration dans un même `Document` : une transaction peut changer les deux ;
- `SyncLabels` est une action de la fenêtre qui ouvre une boîte, puis agit en une transaction.

Un essai jetable, sur `reseau-exemple.json` puis sur un fichier généré de 5 Mo, retrouve 19 des 22 classes du modèle écrit à la main, sous leur nom, et le bon type pour 53 attributs sur 57 dans le gros fichier. Il manque `Capteur`, classe intermédiaire que rien ne montre ; `Point` et `ZoneAlerte` sont trouvées sous le nom de leur clé.

## Goals / Non-Goals

**Goals:**

- Un résultat commun à tous les formats de fichier : JSON Schema ne devra écrire que sa propre lecture.
- Une déduction testée sans interface ni application, sur de courts textes JSON.
- Une seule transaction, donc une seule révision, pour le modèle, les libellés et la configuration.

**Non-Goals:**

- Une déduction paramétrable, ou une interface pour corriger le modèle avant de le créer : l'arbre et les formulaires de la fenêtre de design le font déjà.
- Une lecture en arrière-plan : aucune source n'est lue ainsi aujourd'hui.

## Decisions

### Un modèle déduit est un `PackageDef`

`ortelia-service::model_import` (module neuf) rend un `ImportedModel` : le `PackageDef` d'`ortelia-model` (la forme d'un package dans un fichier de modèle), la classe racine, la cible de la source, le contenu écarté et les clés à vérifier. Le `PackageDef` se compile directement : les tests vérifient qu'il relit son fichier, avec le lecteur existant.

Le nom de la classe racine et celui du package sont donnés après la déduction, puisque l'utilisateur les change dans la boîte.

*Alternative écartée* : créer les objets dans le `Document` pendant la lecture. La boîte ne pourrait rien montrer avant, et la déduction ne se testerait qu'avec la fenêtre de design.

### Observer d'abord, conclure ensuite

La lecture ne décide de rien. Elle remplit une table des classes, rangée par nom, où chaque clé garde ce qu'on a vu : genres de valeurs, valeurs d'énuméré possibles (au plus vingt et une, puis abandon), liste ou objet, classe contenue. Les conclusions viennent à la fin, dans cet ordre :

1. réunir les super-classes qui partagent une sous-classe ;
2. réunir les classes de même forme ;
3. choisir le type des attributs et former les énumérés ;
4. remonter vers la super-classe ce que toutes les sous-classes ont en commun.

L'ordre compte : l'essai a montré que remonter les attributs avant d'avoir réuni les classes donne une classe `Mesure` avec les attributs d'une seule de ses sous-classes.

`_type_` peut suivre d'autres clés. Les clés d'un objet sont donc gardées dans une petite liste jusqu'à la fin de l'objet, puis versées dans sa classe. Les objets contenus n'attendent pas : leur classe vient de la clé qui les porte, non de la classe du parent. La mémoire dépend ainsi du nombre de clés et de la profondeur, pas de la taille du fichier.

### Les mêmes conversions que le lecteur

Un texte est une date si la fonction qui convertit les textes du lecteur de données l'accepte (`ortelia-model`, conversion des valeurs), et non d'après un motif écrit une seconde fois. Un type déduit ne peut donc pas être refusé à la lecture. De même, un nombre est un `Int` s'il tient dans un `i64`.

### Les noms sont ceux du métamodèle

Le métamodèle n'accepte comme nom qu'un identifiant : des lettres sans accent, des chiffres et `_`. Une clé comme `wind-speed` ou `é` est donc écartée et citée, puisque la clé du fichier et le nom de la propriété sont encore la même chose. La correspondance entre les deux, prévue pour la lecture, lèvera cette limite.

### Ce qui est incertain reste visible

Rien n'est obligatoire ni identifiant : un seul fichier ne le prouve pas, et une borne fausse signalerait des problèmes partout. Les énumérés sont déduits malgré le risque qu'un littéral manque, car la boîte les montre tous. Un nombre toujours entier devient un `Int`, même s'il peut prendre des décimales ailleurs : c'est le cas le plus fréquent d'une correction à la main.

### Du `PackageDef` au document

`model_import` écrit le package dans un fragment par le `Builder`, avec les classes du métamodèle, et la présentation l'ajoute par `Edit::append` à la liste `packages` du modèle. Les types y sont écrits par leur nom complet (`meteo.Station`) : une classe de même nom dans un autre package ne les rend pas ambigus. Les références se résolvent à la fin de la transaction, comme pour toute création.

*Alternative écartée* : écrire un texte JSON et le relire par le lecteur. Cela demanderait de sérialiser `PackageDef`, qui ne se lit que dans un sens aujourd'hui.

### Boîte et action

- `ortelia-config` : `ActionDef::ImportModel(WindowActionDef)`, format 0.44.
- `ortelia-presentation`, module `model_import` : état de la boîte (`ModelImportState`), noms vérifiés à chaque frappe, transaction, et `Pending::ImportModel` pour la demande de fichier. Il reprend `label_sync` pour les libellés, et `written_path` et `NewSource` de `view_config` pour la source.
- `ortelia-ui-egui`, module `model_import` : dessin de la boîte, sur le modèle de celle de la synchronisation.
- L'application de design déclare l'action et la cite dans son menu Fichier, avant Recharger.

La boîte ne montre pas de case « relier l'application » : la configuration ne reçoit la racine et la source que si elle n'a ni l'une ni l'autre, un cas où l'utilisateur les ajouterait de toute façon. Une phrase le dit avant de créer.

### Bibliothèques

Aucune nouvelle. La lecture suit celle de `json.rs`, avec serde et `serde_json` 1.0.154 ; la boîte du système reste celle de `file-chooser`.

## Risks / Trade-offs

- [Un fichier de 500 Mo bloque la fenêtre quelques secondes] → comme l'ouverture d'une source de cette taille aujourd'hui ; mesuré sur un fichier généré, avec pour borne deux fois le temps de lecture de ce fichier.
- [Un fichier d'essai trop petit donne des énumérés incomplets ou des entiers à tort] → la boîte liste les littéraux, et l'erreur de lecture d'un autre fichier cite la clé et la valeur attendue.
- [Un objet utilisé comme dictionnaire, dont les clés sont des identifiants, donne une classe par clé] → visible dans la liste des classes ; Annuler ne laisse aucune trace. Le modèle n'a pas de dictionnaire, par principe.
- [Le singulier est approximatif : `reseaux` donne `Reseaux`] → renommer la classe suffit, les références suivent.

## Migration Plan

`app.json` passe au format 0.44, sans migration : la version est changée dans l'application de design, `examples/`, `test-data/` et les tests. Une application d'un utilisateur se met à jour en changeant sa `formatVersion`.
