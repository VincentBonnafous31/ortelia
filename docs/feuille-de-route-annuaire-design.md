# Feuille de route — Application 3 « Annuaire des personnes » en mode design

*2026-12-11 : réflexion de départ du porteur du projet, puis découpage en incréments 15 à 22, discuté et validé le même jour ; pendant l'exploration de l'incrément 15, un incrément 16 « Plusieurs modèles » est inséré (imports, noms qualifiés), et la suite décalée d'un rang (incréments 17 à 23). 2026-12-17 : la nouvelle application passe de l'incrément 17 à l'incrément 19, et part d'une fenêtre vide. Les points « à trancher » le seront par l'exploration de chaque incrément. Vue d'ensemble et principes : [`feuille-de-route.md`](feuille-de-route.md).*

Le but est de refaire l'application 1 (annuaire des personnes) en mode design : produire `annuaire.model.json` et `app.json` par une interface conviviale, sans éditer de JSON. C'est le cœur du produit.

| Inc. | Contenu | Essai technique en début d'incrément |
|---|---|---|
| 15 | Le modèle compris pendant l'édition | — (mesure du coût de la recompilation) |
| 16 | Plusieurs modèles : imports et noms qualifiés | — |
| 17 | Mode design et fenêtre de design | fenêtres multiples |
| 18 | Le format de `app.json` décrit par un modèle | — |
| 19 | Éditeur de la configuration et aperçu | — |
| 20 | Libellés | — |
| Icônes | Icônes : sélecteur, bibliothèque, tables | — |
| 21 | Présentations par classe | — |
| 22 | Disposition à la souris | — |
| 23 | Actions, menus et jalon | — |

---

## Réflexion de départ

Pour éditer le modèle `annuaire.model.json`, on a déjà un éditeur (application 2) qu'il va falloir inclure dans Ortelia. En mode design, on peut ouvrir une nouvelle fenêtre qui édite le modèle en cours.

Pistes pour les éléments de `app.json` :
- **libellés** : une table, une ligne par clé et une colonne par langue ; composant spécifique ou refonte du format ;
- **icônes** : une table aussi, avec une action d'import qui choisit une icône (boîte de fichier) et la copie dans le dossier `icons` ;
- **modèle** : import d'un modèle existant ou création d'un nouveau, puis éditeur de modèles ;
- **source** : créée quand on ajoute une vue (créer une source ou en reprendre une) ;
- **canal** : créé à la définition d'une vue ;
- **actions** : une table ?
- **présentations** : pour chaque classe du modèle, ses éléments (icône, arbre, table, formulaire) et leurs widgets ;
- **fenêtre** : créée directement en construisant l'application.

Le tout peut se présenter sous forme d'arbre. Le départ est de décrire `app.json` par un modèle et de l'inclure dans Ortelia, comme on l'a fait pour le métamodèle.

Il y a beaucoup de travail, mais il faut viser une construction incrémentale de l'application, la plus intuitive et conviviale possible :
- le point de départ est une fenêtre vide de l'application, avec un moyen d'ouvrir l'éditeur de `app.json` (un arbre) ;
- l'arbre de `app.json` reste synchronisé avec les gestes faits sur l'application (ajout d'une vue, d'un menu…) ;
- on commence par créer un modèle ;
- on travaille sa présentation (libellés et présentations générés à partir du modèle, puis retouchés) ;
- puis on ajoute les vues directement dans l'application (séparateurs, puis vues), par des menus contextuels.

---

## Principes

Tranché le 2026-12-11 :
- **Une seule fenêtre de design.** Les modèles et la configuration sont dans le même arbre, car la configuration désigne le modèle (classe d'une présentation, chemin d'une colonne). La fenêtre de l'application en construction sert d'aperçu.
- **Une application peut avoir plusieurs modèles** : depuis l'incrément 16, son modèle racine (`model.file`) et les modèles qu'il importe ; l'espace de travail de design en tient la liste, compilés ensemble.
- **Le document de configuration est la seule vérité.** Un geste fait sur la fenêtre de l'application (scinder, ajouter une vue) devient une transaction sur les objets de la configuration ; l'arbre de la fenêtre de design et l'aperçu en découlent. La synchronisation est garantie par construction.
- **Libellés par clé** : `{ "key": …, "texts": [{ "lang": …, "text": … }] }`. La clé devient un identifiant, et les clés citées ailleurs (titre, actions, messages des contraintes) des références : un libellé manquant est signalé par la validation et se choisit dans une liste.
- **Aperçu reconstruit à chaque modification validée** (Appliquer, création, suppression), jamais pendant la frappe, comme la copie de travail d'un formulaire.

Tranché le 2026-12-17 :
- **Partant de rien, on n'a qu'une fenêtre vide** avec la barre de menus par défaut, donc « Mode design », et rien d'autre : ni modèle, ni classe racine, ni vue générés. Tout le reste se construit avec le mode design.
- **Aucun nouveau comportement implicite** : une action ou un menu qui n'est pas dans `app.json` n'est pas déduit du modèle, même en mode design. Le mode design écrit les déclarations ; il ne les remplace pas. Les déductions déjà spécifiées (formulaire, enfants de l'arbre, barre de menus par défaut) restent.

Proposé, à confirmer par l'exploration :
- **Le mode design manipule des notions plus parlantes que le format.** On ne crée pas un canal : on dit qu'une vue suit la sélection d'une autre, et le canal, ses `send` et ses `receive` sont créés pour l'utilisateur. On ne déclare pas une source à part : elle est proposée quand on ajoute une vue sur une branche qui n'en a pas.
- **L'outil de design est une application Ortelia** (son `app.json`, ses modèles et ses icônes inclus dans l'exécutable), comme l'éditeur de modèles. Le code Rust se limite à des briques génériques et à quelques commandes intégrées (générer, importer une icône).
- **Compiler par un aller-retour JSON en mémoire.** Les objets édités sont écrits en JSON par l'écriture existante, relus en `ModelFile` ou en `AppFile`, puis compilés ou vérifiés par le code existant : pas de second compilateur. Les données de l'aperçu, elles, sont converties de document à document quand le modèle change (incrément 17, `apercu-modele`) : les modifications non enregistrées sont gardées, et ce qui ne passe plus est compté.

---

## Incrément 15 — Le modèle compris pendant l'édition

Premier client : l'éditeur de modèles (application 2). Le mode design s'en servira ensuite pour recompiler les modèles de l'application, et pour résoudre et typer les chemins de la configuration.

- **Modèles édités recompilés à chaque révision**, tous les fichiers de modèle ensemble, par l'aller-retour JSON en mémoire ; coût mesuré.
- **Erreurs de compilation situées** : chaque erreur est rattachée à l'objet et à la propriété fautifs, et montrée comme un problème de validation (cadre du champ, marque dans l'arbre, boîte des problèmes).
- **Chemin résolu jusqu'à l'attribut désigné et son type**, à partir d'une classe donnée par le contexte, et non câblé sur la classe d'une contrainte : le mode design s'en servira pour les colonnes, les conditions `visible` et les règles d'icône.
- **Comparaisons typées** (retours du test manuel de l'incrément 14) :
  - énuméré : une liste du ou des littéraux, sans opérateur ;
  - chaîne : égal, contient, commence par ;
  - date : la valeur saisie avec le calendrier ;
  - booléen : une liste ;
  - comparaison de deux attributs (`CompareAttributes`) : même type pour les deux chemins, opérateurs selon ce type.

  Nouveaux opérateurs et appartenance d'un énuméré à une liste de littéraux : nouvelles versions des fichiers de modèle et de `app.json`, suites dans le métamodèle et l'évaluation.
- À trancher : les chaînes gardent-elles `≠`, les dates `<` et `>` (avant, après) ? un booléen n'a-t-il que l'égalité ? deux chemins de types différents : erreur ou avertissement ? les erreurs de compilation déjà doublées par des contraintes du métamodèle (`bornes`, `cycleHeritage`) ; le seuil du coût de la recompilation.

**Fini quand** : dans l'éditeur, après Appliquer, une erreur de compilation du modèle édité (super-classe en cycle, chemin d'une condition qui ne désigne pas un attribut) encadre le champ fautif ; la valeur comparée d'un énuméré se choisit dans la liste de ses littéraux, celle d'une date avec le calendrier.

**Réalisation**, en trois changements OpenSpec :
- `compilation-tolerante` (terminé et archivé) : métamodèle intégré à Ortelia et cité par le nom réservé `ortelia:metamodel` ; compilation qui rend un modèle partiel et toutes ses erreurs, situées par leur position dans les fichiers ; analyse des modèles d'Ortelia du document à chaque révision, par conversion directe des objets en fichier de modèle (et non par l'aller-retour JSON, qui refuse tout le fichier à la première clé absente et perd le lien avec les objets) ; erreurs de compilation montrées comme des problèmes, la validation l'emportant sur une même propriété (le cycle d'héritage et les bornes restent signalés par les contraintes du métamodèle). Décisions D143–D150 de `architecture-couches.md`.
- `comparaisons-typees` (terminé et archivé) : condition `In` et opérateurs `CONTAINS` et `STARTS_WITH` (fichiers de modèle 0.7, `app.json` 0.22) ; opérateurs permis par type, dans `ortelia-model`, pour la vérification comme pour l'éditeur (tranché : un texte garde `≠`, une date ses comparaisons d'ordre, un booléen n'a que l'égalité, deux chemins de types différents sont une erreur) ; chemin résolu jusqu'à l'attribut et son type depuis une classe (`resolve_attribute`) ; dans l'éditeur, valeur d'une comparaison typée par son chemin (nombre, date avec le calendrier, liste d'un énuméré ou d'un booléen), liste des opérateurs filtrée et remise à `=` quand le chemin change, valeurs d'un énuméré en cases des littéraux, second chemin d'une comparaison d'attributs choisi parmi les attributs du même type. Décisions D151–D158 de `architecture-couches.md`.
- `vue-problemes` (terminé et archivé) : vue des problèmes, comme la vue Problèmes d'Eclipse. Les problèmes de la révision sont rangés dans un document dérivé, en lecture seule, de modèle intégré (`ortelia:problems`), reconstruit à chaque révision validée et à chaque changement de langue, et montré par une table générique qui le désigne (`"document": "ortelia:problems"`, `app.json` 0.23) ; sélection gardée par la clé des problèmes, objets fautifs envoyés sur le canal de la table ; arbre qui suit la sélection (`followSelection`, bouton de suivi gardé dans l'état de session) en dépliant jusqu'à l'objet ou à son plus proche ancêtre montré ; formulaire qui montre l'ancêtre qui montre en ligne l'objet reçu. Dans l'éditeur de modèles, la table des problèmes occupe le bas de la fenêtre. Reconstruction de 100 000 problèmes mesurée : environ 60 ms. Décisions D159–D170 de `architecture-couches.md`. L'incrément 15 est terminé.

## Incrément 16 — Plusieurs modèles : imports et noms qualifiés

*Inséré le 2026-12-11, pendant l'exploration de l'incrément 15.* Premier client : l'éditeur de modèles, comme pour l'incrément 15. Le mode design s'en sert ensuite pour la liste des modèles d'une application (incrément 17), et `app.model.json` pour désigner les classes du métamodèle (incrément 18).

Aujourd'hui, un modèle utilise déjà les types d'un autre (`editor.model.json` utilise `Model` et `BaseType` du métamodèle), mais par la liste à plat `model.files` de `app.json`, compilée d'un bloc, et avec des noms globaux : le nom d'une classe, d'un énuméré ou d'un type de donnée doit être unique dans tous les packages. EMF répond par des références entre ressources et par l'identité d'un type (espace de noms de son package et nom).
- **Imports entre fichiers de modèle** : un modèle déclare les modèles dont il utilise les types (`imports`, des objets `{ "model": … }`, le métamodèle refusant les attributs multivalués) ; le chargement les suit, une fois chacun, depuis un fichier relatif à celui qui importe ou depuis un nom réservé pour un modèle intégré à Ortelia (le métamodèle). `app.json` ne cite plus que le modèle racine. Erreurs : import introuvable, cycle d'imports, version d'un fichier importé.
- **Noms qualifiés par le package**, comme en Java : un nom simple s'il est unique, le nom qualifié sinon (`rh.Personne`), dans la compilation (super-classe, types, conditions), le `_type_` des fichiers de données, les noms de classe de `app.json` et les clés de libellé. Un nom simple ambigu est une erreur. Les fichiers actuels, aux noms tous uniques, restent valables.
- **Identifiants qualifiés par le contenant**, dans le mécanisme commun des références non contenantes : un attribut identifiant peut n'être unique que dans son contenant, et l'objet est désigné par le chemin des identifiants de ses contenants (`annuaire.Personne`, `Personne.nom`, `SituationFamiliale.MARIE`), comme les fragments d'URI d'EMF. Touche la résolution et l'écriture des références, le doublon d'identifiant (par contenant), les listes de choix et la déclaration dans le métamodèle. Les identifiants valables dans leur classe ou leur énuméré en découlent : aujourd'hui, `Feature.name` et `EnumLiteral.name` ne sont la cible d'aucune référence, donc jamais signalés en double ; ils le deviendraient dès qu'une référence les désignerait (un littéral choisi pour une comparaison, par exemple).
- **Imports chargés dans l'espace de travail de l'éditeur, en lecture seule**, comme les types de base : sinon chaque usage d'un type importé serait une référence non résolue, et les listes et les boîtes de choix ne proposeraient pas les classes importées. Le nombre de ces sources vient des données (les imports du modèle édité) : premier cas des sources dynamiques (plusieurs fichiers pour une même définition de source, piste de `feuille-de-route.md`).
- À trancher : la déclaration d'un identifiant qualifié dans le format des modèles ; l'écriture d'une référence ou d'un `_type_` (qualifiés seulement en cas d'ambiguïté, ou toujours) ; un modèle importé modifiable ou non dans l'éditeur ; la forme du nom réservé d'un modèle intégré.

**Fini quand** : l'éditeur ouvre `editor.model.json`, qui importe le métamodèle ; les classes importées y sont visibles en lecture seule et proposées dans les listes, sans référence non résolue ; deux packages ont chacun une classe `Personne`, désignées sans ambiguïté, et le modèle se compile.

**Réalisation**, en trois changements OpenSpec :
- `noms-qualifies` (terminé et archivé) : une seule règle de nommage, dans `ortelia-model` (module `naming`), pour la compilation des modèles, les références des données, le `_type_` et `app.json` (tranché : rien n'est déclaré, le nom complet d'un objet est fait des identifiants de ses contenants identifiés ; un nom se résout par le nom complet exact, sinon par un suffixe unique ; un nom ambigu ne désigne rien et il est signalé avec ses candidats ; un doublon est un même nom complet ; une référence et un `_type_` s'écrivent qualifiés seulement en cas d'ambiguïté, par le plus court suffixe qui désigne la cible). Une transaction qui crée un homonyme rend modifiée la source dont un lien s'écrira autrement. Clés de libellé qualifiées (`rh.Personne.nom`), clé ambiguë signalée par un avertissement. Aucun changement de format. Dans l'éditeur, deux packages ont chacun une classe `Personne`, choisies, montrées (`annuaire.Personne`, `rh.Personne`) et enregistrées sans ambiguïté. Décisions D171–D180 de `architecture-couches.md`.
- `imports` (terminé et archivé) : fichiers de modèle au format 0.8 (`imports`, objets `{ "model": … }`, classe `Import` du métamodèle), `app.json` au format 0.24 (`model.file`, le modèle racine, fichier ou nom réservé, à la place de `model.files`) ; les imports suivis de proche en proche, chaque fichier chargé une fois, import relatif au fichier qui importe, nom réservé `ortelia:metamodel` (tranché : les modèles intégrés sont des noms réservés au préfixe `ortelia:`) ; erreurs d'import introuvable, illisible et de cycle, situées dans le fichier qui importe ; un fichier voit ses déclarations et celles de ses imports directs (tranché : imports non transitifs, comme en Java ; erreur « non importé »), `app.json` et les données voient tous les modèles chargés ; l'analyse d'un modèle édité compile avec lui les modèles intégrés qu'il importe, sans suivre un import de fichier ; dans l'éditeur, `editor.model.json` importe le métamodèle, et « Nouveau > Nouvel import » crée un import, montré avant les packages. Décisions D181–D188 de `architecture-couches.md`.
- `modeles-importes` (terminé et archivé) : source `ModelImports` de `app.json` (format 0.25), qui suit les imports du modèle d'une source `File`, de proche en proche, chaque fichier une fois, noms réservés compris, en lecture seule (premier cas des sources dynamiques) ; recalcul par signature des imports, à l'ouverture, aux opérations de source et après chaque intention (tranché : un modèle importé n'est pas modifiable dans l'éditeur) ; vrais périmètres dans l'analyse (un modèle voit ses imports directs, import en échec signalé sur l'import) ; listes et boîtes de choix limitées aux cibles visibles ; nom écrit du fichier après le libellé d'un modèle importé (`Modèle (ortelia:metamodel)`). Dans l'éditeur, un nœud « Modèles importés » après les types de base ; ouvert sur `editor.model.json`, plus aucune référence non résolue. Décisions D189–D196 de `architecture-couches.md`. L'incrément 16 est terminé.

## Incrément 17 — Mode design et fenêtre de design

- **Essai des fenêtres multiples** (changement `essai-fenetres`, terminé et archivé, `docs/essais/fenetres.md`) : la fenêtre de design est une seconde fenêtre native, dessinée par `show_viewport_immediate` (sa fermeture emprunte l'état de l'application, sans `Arc<Mutex>`), qui marche sous Windows et dans WSLg (ouverture, fermeture et réouverture, fermeture de la fenêtre principale interceptée, clavier par fenêtre, taille et position rendues à la réouverture, la position sauf sous Wayland) ; egui_kittest la dessine intégrée en `egui::Window` dans la fenêtre principale, où elle se teste et se capture.
- **Application de design incluse dans l'exécutable** : l'éditeur de modèles (son `app.json`, le métamodèle, `editor.model.json`, les types de base et les icônes) devient une ressource. Son espace de travail tient la liste des modèles de l'application ouverte : son modèle racine et ceux qu'il importe, chargés par les sources dynamiques de l'incrément 16.
- **Bascule design / run** sans redémarrage. En mode design, la fenêtre de design s'ouvre à côté de la fenêtre de l'application ; les actions de design n'apparaissent qu'en mode design.
- **Deux applications dans un processus** : celle qu'on construit et celle de design, chacune avec son document.
- **Aperçu du modèle** : à chaque modification validée dans la fenêtre de design, les modèles sont recompilés (incrément 15) ; s'ils se compilent, l'application se reconstruit avec eux, ses données converties en mémoire ; sinon elle garde le dernier modèle valide, et les erreurs sont montrées dans la fenêtre de design. Enregistrer écrit les fichiers de modèle.
- **Découpage** : l'essai, puis deux changements, `fenetre-design` et `apercu-modele`. Un troisième, `nouvelle-application`, prévu à l'exploration du 2026-12-14, est reporté à l'incrément 19 (2026-12-17) : tant que la fenêtre de design n'édite que les modèles, une application partie de rien ne montrerait rien.
- `fenetre-design` (terminé et archivé) : l'application de design incluse dans l'exécutable (`crates/ortelia-service/builtin/design/`, lue en mémoire sous `ortelia:design/…`, jamais écrite ; le métamodèle dans `crates/ortelia-model/builtin/` ; `examples/model-editor/` supprimé, un éditeur d'essai écrit par les tests garde les actions Nouveau, Ouvrir et Enregistrer sous), ouverte sur le modèle racine de l'application dans une seconde fenêtre native ; bascule par l'action de la fenêtre `ToggleDesign` (case « Mode design » de « Affichage », Ctrl+Maj+D ; `app.json` 0.26) et par `ortelia --design` ; code du mode design dans un module `design` de `ortelia-presentation`, l'application de design tenue par `AppState` ; données de l'application modifiables en mode design ; fermeture de la fenêtre de design, ou de la fenêtre principale, après la boîte des modèles modifiés ; taille et position de la fenêtre de design dans l'état de session. L'application n'est pas encore reconstruite : il faut la rouvrir pour voir un modèle enregistré.
- `apercu-modele` (terminé) : l'aperçu reconstruit à chaque modification validée. Les données sont converties en mémoire de document à document, par l'identité des éléments du modèle et non par un aller-retour JSON, qui suivrait les noms et perdrait les valeurs d'un élément renommé. Modèles en erreur ou `app.json` qui ne les suit plus : dernier état valide gardé, « Aperçu non à jour ». Modèle et données enregistrés d'accord.

**Fini quand** (terminé) : une modification des modèles appliquée dans la fenêtre de design se voit aussitôt dans la fenêtre de l'application, sans redémarrage ; l'annuaire ouvert en mode design montre `annuaire.model.json` dans la fenêtre de design, et des personnes modifiées et non enregistrées survivent à l'ajout d'un attribut.

## Incrément 18 — Le format de `app.json` décrit par un modèle

Comme le métamodèle à l'incrément 7. Deux changements OpenSpec (exploration du 2026-12-17) :
- `format-configuration` (terminé et archivé) : `app.json` au format 0.27, pour qu'il se décrive par un modèle. Langues en objets ; libellés `ElementLabel` (un élément du modèle) et `TextLabel` (une clé libre, sans point), chacun avec ses textes par langue ; `weight` sur chaque enfant d'un split ; `MenuSeparator` dans les menus ; `model`, `model.root` et `window.content` facultatifs : une application vide s'ouvre sur une fenêtre qui n'a que sa barre de menus. Tranché : rien n'est déduit hors de `app.json` (ni action, ni menu implicite, la barre par défaut exceptée) ; l'ancien format n'est plus lu. Décisions D218–D226 de `architecture-couches.md`.
- `modele-configuration` (terminé et archivé) : `app.model.json`, modèle intégré de nom réservé `ortelia:app`, et `app.json` lu comme ses données, écrit et relu sans perte. Fichiers de modèle au format 0.9 (`qualified` d'une classe, `ModelElement` dans le métamodèle), `app.json` au format 0.28 (une liste vide vaut une liste absente). Éditeur de configuration d'essai, sans code, écrit par `cargo xtask config-editor --out <dossier>`. Décisions D227–D234 de `architecture-couches.md`. L'incrément 18 est terminé.

Contenu de l'incrément :
- **`app.model.json`** décrit exactement le format de `app.json` ; un test le compare à `schemas/app.schema.json`, comme `tests/metamodel_schema.rs` pour les fichiers de modèle.
- **Refontes du format** pour qu'il se décrive et se prête à l'édition :
  - libellés par clé (principes) ;
  - noms cités devenus des références non contenantes : clés de libellé, canaux, actions, icônes, sources, jeux de présentations, sélecteurs ;
  - ce qui ne se décrit pas encore (attribut multivalué, dictionnaire) repéré et refondu ;
  - application vide permise : le modèle (`model`), la classe racine (`model.root`) et le contenu de la fenêtre (`window.content`), obligatoires aujourd'hui, deviennent facultatifs, pour le départ de rien de l'incrément 19.
- **`app.json` lu comme des données** de ce modèle, écrit et relu sans perte.
- `app.model.json` importe le métamodèle (incrément 16) : les classes de condition y sont partagées, et ses propres classes ne reprennent pas les noms du métamodèle, ou se distinguent par leur package.
- Tranché : ce qui nomme une classe ou un élément du modèle (racine, classe d'une présentation, `owner`, `element`) est dès maintenant une référence vers les classes du métamodèle ; les chemins restent des textes, que renommer un attribut ne mettait pas à jour avant `chemins-configuration` (incrément 19). L'éditeur de configuration d'essai n'est ni un exemple, ni une partie de l'exécutable.

**Fini quand** : `app.model.json` se compile ; les deux `app.json` des exemples se lisent comme ses données, s'écrivent et se relisent sans perte, et la configuration relue s'ouvre comme l'originale ; le test de conformité au schéma passe.

## Incrément 19 — Éditeur de la configuration et aperçu

En quatre changements (découpage du 2026-12-23) :

- `configuration-design` (terminé et archivé) : `app.json` édité dans la fenêtre de design, erreurs situées, enregistrement ; format 0.29 (contenu en table).
- `apercu-configuration` (terminé et archivé) : la fenêtre principale suit la configuration éditée.
- `chemins-configuration` (terminé et archivé) : les chemins se choisissent dans les boîtes, les conditions de la configuration sont typées, et renommer un attribut ou une référence met à jour les chemins qui passent par lui ; format 0.30.
- `nouvelle-application` (terminé et archivé) : départ de rien, fichiers de données créés à l'enregistrement, réparation d'une application qui ne s'ouvre pas. L'ajout d'un modèle par une boîte de fichier est reporté : « Nouvel import » ajoute un fichier existant par son nom, et la boîte viendra avec l'import des icônes (incrément 20) ; modifier un modèle importé demande un changement à part.


- **Départ de rien** (`nouvelle-application`, reporté de l'incrément 17) : `ortelia <dossier>` sur un dossier sans `app.json` ouvre une fenêtre vide, avec la barre de menus par défaut, sans erreur et sans rien écrire. « Mode design » y ouvre la fenêtre de design sur une application vide, sans modèle ; on y crée le modèle, la classe racine, les sources et les vues, chaque modification appliquée se voyant dans la fenêtre. Enregistrer écrit `app.json` et les modèles dans le dossier. Un dossier qui n'existe pas reste une erreur.
- **Application qui ne s'ouvre pas** : la fenêtre de design s'ouvre quand même, pour réparer la configuration ou le modèle. Un JSON mal formé, un ancien format ou un fichier de modèle introuvable ne se réparent pas ainsi.
- **Espace de travail de design** : l'application (`app.json`), sa liste de modèles et les types de base, dans un seul arbre (modèles, langues, libellés, icônes, sources, canaux, actions, présentations, fenêtre). `app.json` devient une source de l'application de design, écrite par Enregistrer : c'est le premier fichier de configuration qu'Ortelia écrit.
- **La configuration désigne les objets du modèle** : la classe d'une présentation et la racine sont des références vers des classes ; les chemins (colonnes, `data`, conditions `visible` et d'icône) se choisissent dans les boîtes de l'incrément 14, résolus et typés par l'incrément 15.
- **Ajout et retrait d'un modèle** (reporté, voir plus haut) : un import du modèle racine ajouté ou retiré.
- **Présentations, icônes et formulaires** de l'application de design pour les classes de `app.model.json`. Les erreurs de la configuration (vérification contre le modèle) sont situées sur les objets et les champs.
- **Aperçu** : à chaque modification validée, la configuration est recompilée par l'aller-retour JSON et vérifiée ; l'application se reconstruit, ses données gardées. Une configuration en erreur garde le dernier aperçu valide.
- Tranché : la reconstruction garde la sélection, le tri et les parts des splits d'une vue tant que son identifiant et son widget restent ; l'état de session est écrit à la fermeture, ce qui ne correspond plus à la configuration enregistrée étant ignoré. Tranché de nouveau le 2026-12-24 : un attribut renommé met à jour les chemins qui passent par lui (la première décision, signaler seulement l'erreur sur le champ, figeait l'aperçu) ; un nom écrit dans un gabarit de libellé suit depuis l'incrément 20.

**Fini quand** : depuis un dossier vide, on obtient en mode design, sans JSON, une application enregistrée qui montre et modifie des objets d'un modèle créé de zéro ; dans l'annuaire ouvert en mode design, changer dans l'arbre le libellé ou l'ordre d'une colonne, ou le gabarit du libellé d'une personne, se voit dans sa fenêtre dès Appliquer ; Enregistrer écrit `app.json`, qui se rouvre à l'identique.

## Incrément 20 — Libellés

*2026-12-24 : l'incrément est réduit aux libellés, à la demande du porteur du projet ; les icônes ont leur incrément à part. Trois changements OpenSpec.*

- `table-libelles` (terminé) : un seul nœud « Libellés », dont le formulaire montre les langues, puis tous les libellés dans une table filtrée, une ligne par libellé et une colonne par langue. Ajouter une langue ajoute une colonne ; la retirer retire ses textes ; renommer une langue ou une clé garde ce qui les cite. `app.json` au format 0.31 (`labels` : `languages` et `items` ; widget `ContentColumns`, générique : une colonne par objet désigné ; `ContentTable` de plusieurs classes, avec un filtre).
- `creation-texte` (terminé) : un bouton `+` au bout de chaque champ qui choisit un texte (libellé d'une action, d'une source, d'un menu, titre de la fenêtre…, et message d'une contrainte) ouvre une boîte qui demande la clé et un texte par langue, crée le texte et le choisit dans le champ. `app.json` au format 0.32 (`creators`, cités par les descripteurs : générique, une liste et une classe à identifiant).
- `synchro-libelles` (terminé) : libellés tenus à jour avec le modèle (créés, renommés et supprimés avec leur élément) ; bouton « Synchroniser » pour l'existant, qui liste les libellés manquants et en trop ; textes à traduire et message d'une contrainte sans texte signalés ; nom d'un attribut suivi dans les gabarits (`{prenom}`).

**Fini quand** : les libellés de l'annuaire se refont sans JSON, en partant de libellés générés.

## Incrément des icônes (entre les incréments 20 et 21, terminé)

*2026-12-25 : vision du porteur du projet, puis découpage en trois changements OpenSpec, auxquels s'ajoute un quatrième le 2026-12-26 : la table des icônes, prévue d'abord puis abandonnée au profit du sélecteur, revient à la demande du porteur du projet, avec un seul nœud dans l'arbre. Un éditeur de SVG intégré et la génération d'icônes par IA sont écartés pour l'instant ; une image s'ouvre dans un autre programme.*

- `selecteur-icones` (terminé et archivé) : le bouton `…` d'un champ qui choisit une icône ouvre une grille des images du dossier `icons/`, avec leur nom et un filtre ; choisir une image non déclarée la déclare. « Importer un fichier… » copie un SVG dans ce dossier, « Modifier… » l'ouvre dans un autre programme, et l'image changée est relue au retour. Dans l'arbre et les listes, une icône est montrée par sa propre image. `app.json` au format 0.34 (sélecteurs polymorphes `TreeChooser` et `ImageChooser`, clé `image` d'une section `icon` : génériques, un annuaire peut montrer une image par personne).
- `bibliotheque-icones` (terminé et archivé) : 354 icônes fournies avec Ortelia (Fluent, Material Design Icons, et des dessins faits pour Ortelia), en 15 thèmes, dont « Espace et observation de la Terre » et « Modélisation (UML) », utilisables hors ligne dans un onglet « Bibliothèque » de la boîte ; couleur et fond choisis. `app.json` au format 0.35 (clé `library` d'un `ImageChooser`).
- `icones-table` (terminé et archivé) : icône de l'objet ou icônes selon des conditions dans les colonnes d'une table, avec ou sans la valeur ; réglées en mode design dans le détail de la colonne sélectionnée, sous la table des colonnes. `app.json` au format 0.36 (clés `icon` et `hideValue` d'une colonne).
- `noeud-icones` (terminé et archivé) : un seul nœud « Icônes » dans l'arbre de la fenêtre de design, dont le formulaire montre toutes les icônes dans une table, avec leur image, leur identifiant et leur fichier ; choisir un fichier nomme une icône ajoutée. `app.json` au format 0.37 (`icons` en objet ; clé `objectIcon` d'un `ContentTable`, générique).

**Fini quand** : les icônes de l'annuaire se refont sans JSON.

## Incrément 21 — Présentations par classe

*2026-12-26 : vision du porteur du projet, puis découpage en trois changements OpenSpec, et un quatrième, `glisser-deposer`, ajouté le même jour à sa demande. Un seul nœud « Présentations », comme pour les libellés et les icônes : une table des classes du modèle, avec une case par section, et les sections de la classe sélectionnée en onglets. Cocher une section l'écrit telle qu'elle s'applique déjà, héritée ou déduite du modèle : c'est la génération d'une présentation par défaut. Le formulaire d'une sélection multiple et la liste d'attributs d'un requêteur attendent les fonctions qu'ils régleraient.*

- `onglets` (terminé et archivé) : les deux briques qui manquaient, des onglets dans un formulaire et un objet contenu montré par son formulaire complet, sous une case qui le crée ou le retire. `Présentation : Personne` montre ses sections dans les onglets « Libellé / Icône / Arbre », « Table » et « Comportement des champs » ; seul son formulaire garde un nœud. `app.json` au format 0.38 (élément `Tabs`, widget `ContentForm` : génériques, un formulaire d'application peut avoir des onglets).
- `elements-formulaire` (terminé et archivé) : les éléments du formulaire en arbre dans un onglet « Formulaire », avec les réglages de celui qui est sélectionné, des boutons pour les ranger, et un bouton qui ajoute les champs manquants. `app.json` au format 0.39 (widget `ContentTree`, générique).
- `glisser-deposer` (terminé et archivé) : les nœuds d'un contenu en arbre déplacés à la souris, avec leur contenu : avant ou après un autre, ou dans un groupe ou un onglet. Un trait ou un cadre montre la place pendant le geste, et une place qui n'accepte pas l'élément est refusée. Dans la copie de travail, comme les boutons de déplacement, qui restent pour le clavier. Le même geste dans l'arbre principal de la fenêtre de design (attributs d'une classe, classes d'un package), qui changerait le document sans Appliquer, en est écarté : un changement à part, si le besoin se confirme.
- `table-presentations` (terminé et archivé ; format 0.40) : le nœud unique « Présentations », la table des classes et leurs cases (une ligne par classe du modèle, une case par section, le formulaire de la classe sélectionnée dessous), section cochée écrite d'avance d'après la classe.

**Fini quand** : les trois présentations de l'annuaire (`Racine`, `Annuaire`, `Personne`) se refont sans JSON, en partant de présentations générées.

## Incrément 22 — Disposition à la souris

*2026-12-26 : exploration, puis découpage en quatre changements OpenSpec, le dernier (déplacer une vue à la souris) ajouté à la demande du porteur du projet. Tout se fait par un clic droit dans la fenêtre de l'application, en mode design : un sous-menu par niveau, de la vue jusqu'à la fenêtre. Chaque geste est une transaction sur la configuration (principes).*

- `menu-disposition` (terminé et archivé) : le menu (ajouter une vue à droite, à gauche, au-dessus ou au-dessous, en coupant sa place en deux ; supprimer une vue ; direction, ordre et tailles d'un split ; « Configurer… », qui montre l'objet dans la fenêtre de design), les séparations, et le bouton « Ajouter une vue » d'une fenêtre vide. Les vues ajoutées sont vides. Format inchangé.
- `nouvelle-vue` (terminé et archivé) : en mode design, le bandeau de chaque vue passe de la vue réelle à sa configuration, dessinée à sa place : son genre (table, arbre, formulaire, vide), ses données, le fichier qui les remplit si aucune source ne le fait (nouveau ou existant), sa sélection, à part ou partagée avec d'autres vues, et son identifiant, appliqués ensemble. Une vue ajoutée montre aussitôt sa configuration. La configuration reste valide, et l'aperçu ne se fige pas. Le critère « Fini quand » est alors atteint.
- `pile-onglets` (terminé) : des vues empilées en onglets, dans l'application comme en mode design : nouveau conteneur du format, un titre par onglet, onglet courant gardé dans l'état de session. En mode design, le menu de la disposition ajoute une vue dans un onglet, met un split en onglets et l'inverse, et déplace un onglet. `app.json` au format 0.41.
- `deplacer-vues` (terminé) : en mode design, prendre une vue par son bandeau, ou un onglet par son titre, à la souris, et la déposer à côté d'une autre, dans une pile d'onglets ou le long de la fenêtre. Format inchangé.

Décisions du 2026-12-26 :

- **Séparations** : en mode design, une séparation déplacée écrit les poids dans `app.json` ; hors du mode design, c'est un réglage de l'utilisateur, dans l'état de session.
- **Taille de la fenêtre** : écrite seulement à la demande (« Garder cette taille »), car on la change souvent pour voir les deux fenêtres côte à côte.
- **Titre de la fenêtre** : dans la fenêtre de design, où « Configurer… » mène.
- **Sélection partagée**, plutôt que « suit la sélection de… » : les vues d'un groupe se suivent toutes, par un seul canal. Un lien à sens unique se règle dans la fenêtre de design.

**Fini quand** : en partant de la fenêtre par défaut, la fenêtre de l'annuaire (arbre à gauche, table et formulaire à droite, sélection partagée entre les trois) se refait à la souris.

## Incrément 23 — Actions, menus et jalon

En quatre changements :

- `table-actions` (terminé) : un seul nœud « Actions » dans l'arbre de la fenêtre de design, avec leur table (icône du genre, identifiant, libellé, raccourci) et, sous elle, les réglages de l'action sélectionnée ; une action retirée emporte les entrées de menu qui la citent.
- `actions-vue` (terminé) : les actions se cochent dans la configuration d'une vue, à sa place, une ligne par action proposée d'après ses données (`Ajouter : Personne`, `Supprimer`), pour le bandeau et pour le menu. Cocher réutilise l'action si elle existe ; sinon, Appliquer la crée avec son texte et un raccourci encore libre. Rien n'est coché d'avance pour une vue ajoutée.
- `menus-arbre` (terminé) : bandeaux, menus contextuels et barre de la fenêtre édités en arbre, avec glisser-déposer, comme les éléments d'un formulaire ; la barre part d'une copie de la barre par défaut, écrite dans `app.json`.
- `jalon-annuaire` (terminé) : le test manuel écrit pas à pas ([`pas-a-pas-annuaire.md`](pas-a-pas-annuaire.md)) et le test qui refait l'annuaire depuis un dossier vide et le compare à `examples/annuaire` ; rien n'a bloqué en chemin.

**Fini quand** : le jalon de l'application 3 est atteint.

## Jalon de l'application 3

En partant d'un dossier vide, sans éditer de JSON, on obtient un `app.json` et un `annuaire.model.json` équivalents à ceux de `examples/annuaire` : mêmes classes, mêmes vues, même comportement, à l'ordre des clés et aux identifiants choisis près. Vérification : un déroulé de test manuel écrit pas à pas, et un test qui compare les deux configurations compilées.

Hors de l'application 3 : une interface dédiée aux jeux de présentations, aux sélecteurs et aux descripteurs de propriété (l'arbre et les formulaires génériques de la fenêtre de design suffisent) ; les plugins ; plusieurs fenêtres pour l'application construite.

## Après l'incrément 23 — Retours du test manuel

Un changement, `retours-annuaire` (terminé et archivé) : le pas à pas suivi à la main a donné sept remarques, corrigées ensemble. Créations à plat dans le menu contextuel de l'arbre, focus sur le premier champ d'un objet créé, classe d'un libellé sortie de la table, libellés créés dans toutes les langues, onglet montré quand on coche une section, widget des dates écrit d'avance, plus de classe à choisir pour la vue formulaire.

**Fini quand** : le pas à pas corrigé se suit sans aucun de ces sept gestes, et son test passe.
