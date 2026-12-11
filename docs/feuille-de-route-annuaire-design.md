# Feuille de route — Application 3 « Annuaire des personnes » en mode design

*2026-12-11 : réflexion de départ du porteur du projet, puis découpage en incréments 15 à 22, discuté et validé le même jour. Les points « à trancher » le seront par l'exploration de chaque incrément. Vue d'ensemble et principes : [`feuille-de-route.md`](feuille-de-route.md).*

Le but est de refaire l'application 1 (annuaire des personnes) en mode design : produire `annuaire.model.json` et `app.json` par une interface conviviale, sans éditer de JSON. C'est le cœur du produit.

| Inc. | Contenu | Essai technique en début d'incrément |
|---|---|---|
| 15 | Le modèle compris pendant l'édition | — (mesure du coût de la recompilation) |
| 16 | Mode design et fenêtre de design | fenêtres multiples |
| 17 | Le format de `app.json` décrit par un modèle | — |
| 18 | Éditeur de la configuration et aperçu | — |
| 19 | Libellés et icônes | — |
| 20 | Présentations par classe | — |
| 21 | Disposition à la souris | — |
| 22 | Actions, menus et jalon | — |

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
- **Une application peut avoir plusieurs modèles** (`model.files` : l'éditeur de modèles en a deux). L'espace de travail de design en tient la liste, un modèle par fichier, compilés ensemble.
- **Le document de configuration est la seule vérité.** Un geste fait sur la fenêtre de l'application (scinder, ajouter une vue) devient une transaction sur les objets de la configuration ; l'arbre de la fenêtre de design et l'aperçu en découlent. La synchronisation est garantie par construction.
- **Libellés par clé** : `{ "key": …, "texts": [{ "lang": …, "text": … }] }`. La clé devient un identifiant, et les clés citées ailleurs (titre, actions, messages des contraintes) des références : un libellé manquant est signalé par la validation et se choisit dans une liste.
- **Aperçu reconstruit à chaque modification validée** (Appliquer, création, suppression), jamais pendant la frappe, comme la copie de travail d'un formulaire.

Proposé, à confirmer par l'exploration :
- **Le mode design manipule des notions plus parlantes que le format.** On ne crée pas un canal : on dit qu'une vue suit la sélection d'une autre, et le canal, ses `send` et ses `receive` sont créés pour l'utilisateur. On ne déclare pas une source à part : elle est proposée quand on ajoute une vue sur une branche qui n'en a pas.
- **L'outil de design est une application Ortelia** (son `app.json`, ses modèles et ses icônes inclus dans l'exécutable), comme l'éditeur de modèles. Le code Rust se limite à des briques génériques et à quelques commandes intégrées (générer, importer une icône).
- **Compiler par un aller-retour JSON en mémoire.** Les objets édités sont écrits en JSON par l'écriture existante, relus en `ModelFile` ou en `AppFile`, puis compilés ou vérifiés par le code existant : pas de second compilateur. Le même aller-retour convertit les données de l'aperçu quand le modèle change (écrites avec l'ancien modèle, relues avec le nouveau) : les modifications non enregistrées sont gardées, et ce qui ne passe plus donne des diagnostics.

---

## Incrément 15 — Le modèle compris pendant l'édition

Premier client : l'éditeur de modèles (application 2). Le mode design s'en servira ensuite pour recompiler les modèles de l'application, et pour résoudre et typer les chemins de la configuration.

- **Modèles édités recompilés à chaque révision**, tous les fichiers de modèle ensemble, par l'aller-retour JSON en mémoire ; coût mesuré.
- **Erreurs de compilation situées** : chaque erreur est rattachée à l'objet et à la propriété fautifs, et montrée comme un problème de validation (cadre du champ, marque dans l'arbre, boîte des problèmes).
- **Identifiants valables dans leur classe ou leur énuméré** : deux classes peuvent avoir chacune une propriété `nom`, ce que l'identifiant global posé à l'incrément 14 (`Feature.name`) signale aujourd'hui comme un doublon.
- **Chemin résolu jusqu'à l'attribut désigné et son type**, à partir d'une classe donnée par le contexte, et non câblé sur la classe d'une contrainte : le mode design s'en servira pour les colonnes, les conditions `visible` et les règles d'icône.
- **Comparaisons typées** (retours du test manuel de l'incrément 14) :
  - énuméré : une liste du ou des littéraux, sans opérateur ;
  - chaîne : égal, contient, commence par ;
  - date : la valeur saisie avec le calendrier ;
  - booléen : une liste ;
  - comparaison de deux attributs (`CompareAttributes`) : même type pour les deux chemins, opérateurs selon ce type.

  Nouveaux opérateurs et appartenance d'un énuméré à une liste de littéraux : nouvelles versions des fichiers de modèle et de `app.json`, suites dans le métamodèle et l'évaluation.
- À trancher : les chaînes gardent-elles `≠`, les dates `<` et `>` (avant, après) ? un booléen n'a-t-il que l'égalité ? deux chemins de types différents : erreur ou avertissement ? les erreurs de compilation déjà doublées par des contraintes du métamodèle (`bornes`, `cycleHeritage`) ; le seuil du coût de la recompilation.

**Fini quand** : dans l'éditeur, après Appliquer, une erreur de compilation du modèle édité (super-classe en cycle, chemin d'une condition qui ne désigne pas un attribut) encadre le champ fautif ; deux classes ont chacune une propriété de même nom sans problème ; la valeur comparée d'un énuméré se choisit dans la liste de ses littéraux, celle d'une date avec le calendrier.

## Incrément 16 — Mode design et fenêtre de design

- **Essai des fenêtres multiples** en début d'incrément : egui ouvre une seconde fenêtre native (`show_viewport_immediate` ou `show_viewport_deferred`). À vérifier : WSLg et Windows, tests egui_kittest et captures d'images, accessibilité, fermeture de la seconde fenêtre, sa taille dans l'état de session.
- **Application de design incluse dans l'exécutable** : l'éditeur de modèles (son `app.json`, le métamodèle, `editor.model.json`, les types de base et les icônes) devient une ressource. Son espace de travail tient la liste des modèles de l'application ouverte, un par fichier de `model.files` : plusieurs fichiers pour une même définition de source, la liste venant de l'application éditée (piste « sources dynamiques » de `feuille-de-route.md`).
- **Bascule design / run** sans redémarrage. En mode design, la fenêtre de design s'ouvre à côté de la fenêtre de l'application ; les actions de design n'apparaissent qu'en mode design.
- **Deux applications dans un processus** : celle qu'on construit et celle de design, chacune avec son document.
- **Aperçu du modèle** : à chaque modification validée dans la fenêtre de design, les modèles sont recompilés (incrément 15) ; s'ils se compilent, l'application se reconstruit avec eux, ses données converties en mémoire ; sinon elle garde le dernier modèle valide, et les erreurs sont montrées dans la fenêtre de design. Enregistrer écrit les fichiers de modèle.
- **Nouvelle application** : dans un dossier vide, un `app.json` minimal (une langue, un modèle d'une classe racine, une fenêtre par défaut : l'arbre depuis la racine et le formulaire déduit), ouvert en mode design. Ce `app.json` est généré une fois ; le modifier vient à l'incrément 18.
- À trancher : où vit le code du mode design (module de `ortelia-presentation` ou nouvelle crate, et sa couche) ; menu ou raccourci de la bascule ; en mode design, édition des données de l'application permise ou non.

**Fini quand** : depuis un dossier vide, une nouvelle application s'ouvre en mode design ; une classe et ses attributs créés dans la fenêtre de design se voient aussitôt dans la fenêtre de l'application (arbre et formulaire déduit), sans redémarrage ; l'annuaire ouvert en mode design montre `annuaire.model.json` dans la fenêtre de design, et des personnes modifiées et non enregistrées survivent à l'ajout d'un attribut.

## Incrément 17 — Le format de `app.json` décrit par un modèle

Comme le métamodèle à l'incrément 7.
- **`app.model.json`** décrit exactement le format de `app.json` ; un test le compare à `schemas/app.schema.json`, comme `tests/metamodel_schema.rs` pour les fichiers de modèle.
- **Refontes du format** pour qu'il se décrive et se prête à l'édition :
  - libellés par clé (principes) ;
  - noms cités devenus des références non contenantes : clés de libellé, canaux, actions, icônes, sources, jeux de présentations, sélecteurs ;
  - ce qui ne se décrit pas encore (attribut multivalué, dictionnaire) repéré et refondu.
- **`app.json` lu comme des données** de ce modèle, écrit et relu sans perte.
- À trancher : ce qui désigne le modèle de l'application (classe d'une présentation, racine, chemins) reste-t-il du texte jusqu'à l'incrément 18, ou devient-il dès maintenant une référence vers les classes du métamodèle ? un premier `app.json` d'un éditeur de configuration, sans code, pour essayer le modèle, comme le premier essai de l'éditeur de modèles.

**Fini quand** : `app.model.json` se compile ; les deux `app.json` des exemples se lisent comme ses données, s'écrivent et se relisent sans perte, et la configuration relue s'ouvre comme l'originale ; le test de conformité au schéma passe.

## Incrément 18 — Éditeur de la configuration et aperçu

- **Espace de travail de design** : l'application (`app.json`), sa liste de modèles et les types de base, dans un seul arbre (modèles, langues, libellés, icônes, sources, canaux, actions, présentations, fenêtre). `app.json` devient une source de l'application de design, écrite par Enregistrer : c'est le premier fichier de configuration qu'Ortelia écrit.
- **La configuration désigne les objets du modèle** : la classe d'une présentation et la racine sont des références vers des classes ; les chemins (colonnes, `data`, conditions `visible` et d'icône) se choisissent dans les boîtes de l'incrément 14, résolus et typés par l'incrément 15.
- **Ajout et retrait d'un modèle** (nouveau fichier ou fichier existant), `model.files` tenu à jour.
- **Présentations, icônes et formulaires** de l'application de design pour les classes de `app.model.json`. Les erreurs de la configuration (vérification contre le modèle) sont situées sur les objets et les champs.
- **Aperçu** : à chaque modification validée, la configuration est recompilée par l'aller-retour JSON et vérifiée ; l'application se reconstruit, ses données gardées. Une configuration en erreur garde le dernier aperçu valide.
- À trancher : ce que la reconstruction garde de l'aperçu (sélection, tri, parts des splits) ; l'état de session de l'application construite pendant le design.

**Fini quand** : dans l'annuaire ouvert en mode design, changer dans l'arbre le libellé ou l'ordre d'une colonne, ou le gabarit du libellé d'une personne, se voit dans sa fenêtre dès Appliquer ; Enregistrer écrit `app.json`, qui se rouvre à l'identique.

## Incrément 19 — Libellés et icônes

- **Table des libellés** : une ligne par clé, une colonne par langue de l'application. Deux voies, à trancher : des colonnes répétées sur une liste (mécanisme générique de la table : une colonne par objet d'une liste, sa cellule lue par un chemin relatif à cet objet, utile ailleurs, par exemple une colonne par mois) ; ou, en attendant, la table des clés et un formulaire des traductions en lignes (champ de contenu de l'incrément 13).
- **Génération des libellés manquants** à partir des modèles (classes, propriétés, littéraux) et des clés citées par la configuration ; texte initial : le nom, à traduire ensuite. Une clé sans texte dans une langue est signalée par la validation.
- **Table des icônes** : import d'un fichier SVG par la boîte de fichier (copie dans `icons/` de l'application, contrôle du SVG comme à l'ouverture, création de l'objet). L'icône est montrée dans sa ligne : l'icône d'un objet peut être lue dans un de ses attributs, et non plus seulement déclarée.
- **Commandes intégrées** (générer, importer) : une forme d'action pour les opérations codées, à trancher ; soit une action par opération, soit une action `Command` qui nomme une commande enregistrée par Ortelia, forme que les plugins reprendront.

**Fini quand** : les libellés et les icônes de l'annuaire se refont sans JSON, en partant de libellés générés.

## Incrément 20 — Présentations par classe

- **Pour chaque classe des modèles**, ses sections (libellé, icône, arbre, table, formulaire), déclarées ou héritées, montrées dans la fenêtre de design. Déclarer une section héritée pour une classe la copie, pour la retoucher.
- **Génération d'une présentation par défaut** (commande intégrée) : gabarit du libellé sur l'identifiant, colonnes de tous les attributs, formulaire matérialisé à partir du formulaire déduit, enfants d'arbre à partir des références de contenance.
- **Règles d'icône et conditions `visible`** construites par les champs de contenu et les boîtes de choix, typées par l'incrément 15.

**Fini quand** : les trois présentations de l'annuaire (`Racine`, `Annuaire`, `Personne`) se refont sans JSON, en partant de présentations générées.

## Incrément 21 — Disposition à la souris

- **Menu contextuel de design** sur chaque conteneur et chaque vue de la fenêtre de l'application, en mode design : scinder horizontalement ou verticalement, ajouter une vue, ajouter une pile d'onglets, supprimer, configurer. Chaque geste est une transaction sur la configuration (principes).
- **Ajouter une vue** : son widget (arbre, table, formulaire), ses données choisies dans l'arbre des classes depuis la racine (`data`), et sa source, proposée si la branche n'en a pas (nouveau fichier ou fichier existant) ou reprise.
- **« Suit la sélection de… »** : le canal, ses `send` et ses `receive` sont créés pour l'utilisateur.
- À trancher : les parts des splits et la taille de la fenêtre réglées à la souris en mode design vont-elles dans `app.json` plutôt que dans l'état de session ? le titre de la fenêtre.

**Fini quand** : en partant de la fenêtre par défaut, la fenêtre de l'annuaire (arbre à gauche, table et formulaire à droite, sélection partagée entre les trois) se refait à la souris.

## Incrément 22 — Actions, menus et jalon

- **Actions** : une table ; actions proposées pour une classe (créer dans un conteneur, supprimer), avec libellé et raccourci.
- **Placement** dans le bandeau et les menus contextuels d'une vue, depuis le menu de design de la vue ou par l'arbre de la configuration ; barre de menus de la fenêtre.

**Fini quand** : le jalon de l'application 3 est atteint.

## Jalon de l'application 3

En partant d'un dossier vide, sans éditer de JSON, on obtient un `app.json` et un `annuaire.model.json` équivalents à ceux de `examples/annuaire` : mêmes classes, mêmes vues, même comportement, à l'ordre des clés et aux identifiants choisis près. Vérification : un déroulé de test manuel écrit pas à pas, et un test qui compare les deux configurations compilées.

Hors de l'application 3 : une interface dédiée aux jeux de présentations, aux sélecteurs et aux descripteurs de propriété (l'arbre et les formulaires génériques de la fenêtre de design suffisent) ; les plugins ; plusieurs fenêtres pour l'application construite.
