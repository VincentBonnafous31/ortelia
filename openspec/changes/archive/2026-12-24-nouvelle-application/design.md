# Conception : partir d'un dossier vide, réparer une application qui ne s'ouvre pas

## Context

`AppState` tient soit une application ouverte (`app`), soit l'erreur de son ouverture. Le mode design et l'aperçu (`preview`) partent d'une application ouverte : `refresh_preview` la reconstruit avec le modèle de l'analyse et la configuration vérifiée. `AppContext::open_design` exige que les fichiers donnés existent. Une source dont le fichier manque est en échec, et n'est jamais écrite.

L'aperçu sait déjà partir d'une application sans modèle ni racine (`Model::empty`, `Document::without_root`) et lire toutes les sources quand la classe racine change.

## Goals / Non-Goals

**Goals:**

- Un seul point de départ pour les deux cas : une application vide en mémoire, que l'aperçu remplace.
- Aucune écriture avant Enregistrer, et rien d'écrasé.

**Non-Goals:**

- Éditer un fichier qu'Ortelia ne sait pas lire.
- Créer ou éditer un modèle importé.

## Decisions

### D264. Application vide en mémoire

`AppContext::empty(app_file, langue, nouvelle)` (`ortelia-service`) : le contexte d'une configuration sans modèle, sans lire de fichier. Il sert à l'application nouvelle, avec la configuration de départ privée de sa section `model`, et à la réparation. La configuration de départ est un `AppFile` construit par `ortelia-service` depuis le nom du dossier et la langue.

L'exécutable choisit : un dossier existant sans `app.json` donne `AppState::new_application(dossier, langues)`, tout le reste `open_with_session`. Le nom du dossier vient de son chemin canonique, puisque `.` n'en a pas ; à la racine d'un disque, c'est `application`.

*Alternative écartée* : écrire un `app.json` minimal puis l'ouvrir. Lancer Ortelia dans le mauvais dossier y laisserait un fichier.

### D265. Fichiers à créer de l'application de design

`AppContext::open_design_files` prend deux `DesignFile` : `Existing(chemin)` ou `ToCreate { chemin, contenu }`, le contenu étant du JSON lu en mémoire par le même lecteur (vide : la branche commence vide). C'est un `enum` avec données, l'équivalent d'une petite hiérarchie scellée en Java. Un fichier `Existing` absent reste une erreur : un fichier disparu ne devient pas un modèle vide.

`SourceState` gagne `to_create: bool` : la source a un emplacement, mais son fichier n'a jamais existé. Il tombe à la première écriture. Une source à créer n'est pas modifiée ; Enregistrer l'écrit quand même, sauf un modèle que la configuration ne cite pas et qui n'a pas changé. Recharger est grisé.

### D266. Ne pas écraser

La première écriture d'une source à créer réserve d'abord le nom par `File::create_new` (l'équivalent de `O_CREAT | O_EXCL`), qui échoue si le fichier existe, puis passe par `write_atomically`, qui remplace cette réservation. Si l'écriture échoue, le fichier réservé est supprimé : un `app.json` vide ne reste pas. Seule la bibliothèque standard est utilisée.

### D267. Nom du modèle à créer

Tant que le modèle est à créer, son emplacement suit `model.file` à chaque configuration vérifiée, si le fichier cité n'existe pas. La vérification (`is_model_edited`) compare ensuite comme aujourd'hui. Si le fichier cité existe, l'erreur « autre modèle » reste : le lire remplacerait ce qui est édité.

### D268. Application réparable

Décidé une fois, à l'échec de l'ouverture, en essayant : l'emplacement du modèle est lu dans `app.json` comme simple valeur JSON, sans vérifier le reste, puis l'application de design est ouverte sur les deux fichiers. Elle est réparable si ses deux sources sont chargées et si les deux `formatVersion` sont les versions lues. Le contexte ouvert par cet essai est jeté ; les fichiers sont petits, et rien n'est essayé quand l'ouverture réussit.

*Alternative écartée* : déduire la réponse du genre d'`OpenError`. Une même erreur de lecture de `app.json` couvre une clé absente, réparable, et une clé inconnue, qui ne l'est pas.

### D269. Déroulement de la réparation

L'intention `Repair` remplace l'état d'échec par l'application vide de D264, garde l'état de session lu (`Repair`, dans `AppState::repair`) et entre en mode design. L'aperçu fait le reste : configuration refusée, donc « Aperçu non à jour » ; puis reconstruction, avec les emplacements des sources de la session, comme `open_with`. L'état de session est restauré à cette première reconstruction, et le fichier d'état n'est attaché qu'à ce moment.

L'application vide de départ n'est pas un état à garder : tant que rien n'a été suivi, sortir du mode design rouvre l'application par son chemin, ou redonne l'application nouvelle s'il n'y a toujours pas d'`app.json`. Une fois l'application montrée, les règles actuelles de la sortie valent.

Le code de sortie reste celui du lancement, calculé avant la fenêtre : 1 après une ouverture en échec, même réparée.

### D270. Sources de données à créer

`AppContext::rebuild` reçoit les sources dont le fichier peut manquer. La présentation les calcule : celles qu'aucune source de l'`app.json` enregistré ne déclare à l'identique (même fichier, même branche). La configuration enregistrée est donc gardée telle que lue, même refusée, et n'est remplacée par une nouvelle qu'une fois les fichiers de celle-ci créés : un fichier créé puis déplacé redevient une erreur. Si elle ne se lit pas entièrement, aucune source n'est à créer, et un fichier absent est une erreur.

Après l'écriture de `app.json` par la fenêtre de design, l'application écrit ses sources à créer, par `AppContext::save`. Leur contenu est celui du moment : le fichier n'ayant jamais existé, rien n'est perdu. Si l'aperçu est figé, l'application n'a pas les sources de cette configuration : rien n'est créé, et la boîte « Configuration en erreur » a déjà prévenu.

*Alternative écartée* : traiter toute source absente comme vide, même à l'ouverture. Un fichier déplacé donnerait une table vide, puis serait remplacé.

## Risks / Trade-offs

- [Lancer `ortelia` sans argument dans un dossier quelconque n'est plus une erreur] → une fenêtre vide au titre du dossier, et rien d'écrit.
- [Une source à créer que l'on n'enregistre que côté configuration] → son fichier est créé au même moment (D270).
- [L'essai de D268 double le temps d'un échec d'ouverture] → deux petits fichiers, déjà en mémoire du système.
- [La configuration de départ s'écarte du format au fil des versions] → un test l'ouvre et vérifie l'absence de problème.

## Migration Plan

Aucun changement de format. Le comportement change pour un dossier sans `app.json`, qui n'est plus une erreur.

## Open Questions

Aucune.
