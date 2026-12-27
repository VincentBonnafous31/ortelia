# Feuille de route

*2026-11-24, complété le 2026-11-25 (lecture des données, scénario de charge de la carte) ; réordonné le 2026-11-30 : le métamodèle décrit avec lui-même (incrément 7), puis l'ajout et la suppression de personnes dans l'annuaire (incrément 8), avant l'éditeur de modèles ; éditeur de modèles redécoupé le 2026-12-02 (incréments 9 à 12), puis réordonné le 2026-12-07 (validation et contraintes avant les fichiers ; contraintes par conditions structurées, essai S2 reporté) ; incrément 12 redécoupé le 2026-12-08 (sources, menus et fichiers) ; mode design planifié le 2026-12-11 (application 3, incréments 15 à 23). Proposé, à valider.*

Le développement avance par **applications jalons** : chacune est construite avec Ortelia et réutilise ce que la précédente a apporté. Chaque application a sa propre feuille de route, découpée en incréments courts. Un incrément donne un ou plusieurs changements OpenSpec (proposition → spécifications → conception → tâches → code → tests → archivage), avec des commits git ; un essai technique qui décide de la conception du reste forme son propre changement. Les incréments sont numérotés à la suite d'une application à l'autre.

| Étape | Incréments | Feuille de route | État |
|---|---|---|---|
| Socle | 0 | ci-dessous | terminé |
| Application 1 « Annuaire des personnes » | 1 à 6 | [`feuille-de-route-annuaire.md`](feuille-de-route-annuaire.md) | terminée : incrément 6 (arbre) terminé |
| Métamodèle décrit avec lui-même | 7 | ci-dessous | terminé |
| Application 1, suite : ajouter et supprimer | 8 | [`feuille-de-route-annuaire.md`](feuille-de-route-annuaire.md) | terminé |
| Application 2 « Éditeur de modèles » | 9 à 14 | [`feuille-de-route-editeur-modeles.md`](feuille-de-route-editeur-modeles.md) | terminée : incréments 9 (lisibilité de l'arbre et du formulaire), 10 (références non contenantes), 11 (validation et contraintes), 12 (sources, menus et fichiers), 13 (cardinalités, champs selon le type de base et édition des contraintes) et 14 (boîte de choix dans le modèle) |
| Application 3 « Annuaire des personnes » en mode design | 15 à 23 | [`feuille-de-route-annuaire-design.md`](feuille-de-route-annuaire-design.md) | en cours : incréments 15 (le modèle compris pendant l'édition), 16 (plusieurs modèles), 17 (mode design et fenêtre de design), 18 (format de `app.json` décrit par un modèle), 19 (éditeur de la configuration et aperçu), 20 (libellés), 21 (présentations par classe) et 22 (disposition à la souris) terminés, ainsi que l'incrément des icônes ; incrément 23 (actions, menus et jalon) en cours |

L'application 3 refait l'annuaire en mode design. Les autres pistes connues sont en fin de document.

---

## Principe directeur : Ortelia se décrit avec ses propres modèles

- **Le métamodèle est lui-même un modèle Ortelia** (`crates/ortelia-model/builtin/metamodel.model.json`, dans `examples/model-editor/` jusqu'à l'incrément 17). Un fichier de modèle est donc une donnée comme une autre, et l'application 2 l'édite avec les widgets génériques (arbre, formulaires).
- **Le format de `app.json` sera lui aussi décrit par un modèle Ortelia.** Le mode design réutilisera alors l'arbre et les formulaires de l'application 2 pour éditer la configuration.

**Conséquence dès l'incrément 1** : les fichiers de configuration n'utilisent que ce que le métamodèle sait décrire.
- Contenance et références par identifiant (noms), comme dans le reste du modèle.
- Polymorphisme par le champ `_type_` : les containers sont des `View`, `Stack` ou `Split`.
- Pas de dictionnaires libres : les libellés sont des listes `{ key, text }` par langue (un objet par clé à partir de l'incrément 18).

`examples/annuaire/app.json` (format 0.3) et `examples/annuaire/annuaire.model.json` appliquent déjà ces règles.

---

## Incrément 0 — Socle (terminé)

- Dépôt GitHub, `openspec init` avec `config.yaml` en français, CLAUDE.md (conventions egui 0.37, procédure WSL2).
- Workspace Cargo en couches (voir `architecture-couches.md`) : `ortelia-model`, `ortelia-expr`, `ortelia-config`, `ortelia-service`, `ortelia-presentation`, `ortelia-ui-egui`, exécutable `ortelia`. La règle de dépendance est vérifiée par la CI.
- CI GitHub Actions Linux + Windows : format, lint, tests, binaires.
- Journalisation dans un fichier.
- Test manuel de la version Windows dans le bac à sable Windows (`tools/sandbox/`).

**Fini quand** : CI verte sur les deux OS ; l'exécutable Windows de la CI s'ouvre dans le bac à sable.

Terminé le 2026-11-24 (changement OpenSpec `socle-workspace`, archivé). Les essais techniques ont lieu au début des incréments qui en ont besoin : S1 à l'incrément 1, S3 au 3. S2 (langage d'expressions) est reporté : les contraintes de l'incrément 11 s'écrivent avec les conditions structurées ; il ne se fera que si le calcul de valeurs l'impose (pistes).

---

## Incrément 7 — Métamodèle décrit avec lui-même (terminé)

L'éditeur de modèles (application 2) édite les fichiers de modèle comme des données dont le modèle est le métamodèle (`examples/model-editor/metamodel.model.json`). Au début de l'incrément, ce fichier se lisait mais ne se compilait pas : `Enum.literals` y était un attribut multivalué (une liste d'identifiants), et le compilateur de modèles refuse tout attribut multivalué (`MultiValuedAttribute`).

Deux voies étaient possibles :
- **Attributs multivalués** dans le métamodèle, le Store, le lecteur et l'écriture JSON, puis dans la table et le formulaire (le widget `valueList` de l'application 2) ;
- **Littéraux en objets contenus** (`EnumLiteral`, avec son nom), à la manière d'Ecore : rien de nouveau dans le Store, mais `literals` change de forme dans les `*.model.json` (`["A", "B"]` devient `[{ "name": "A" }, { "name": "B" }]`), à moins d'une correspondance entre la forme du fichier et celle du modèle.

Les autres écarts entre le métamodèle et le format des fichiers de modèle se sont corrigés dans le même incrément.

**Fini quand** : le métamodèle se compile ; `annuaire.model.json`, `reseau.model.json` et `metamodel.model.json` se lisent comme des données du métamodèle, s'enregistrent, et se relisent sans perte, le modèle relu se compilant comme l'original.

**Fait** (changement `metamodele`, 2026-11-30) : la seconde voie, littéraux en objets contenus (`EnumLiteral`), sans correspondance entre fichier et modèle. Les fichiers de modèle passent au format 0.2 (littéraux en objets, plus de `baseType` sur un énuméré, sévérité d'une contrainte limitée à `ERROR`, `WARNING` et `INFO`), `app.json` au format 0.10 ; la clé `$schema` est refusée dans les deux, et l'éditeur de texte du dépôt associe les schémas par le nom des fichiers. Un test garde le métamodèle conforme au schéma des fichiers de modèle (`docs/architecture-couches.md`, § 15, D43 et D44). Les attributs multivalués restent à faire, quand une application en aura besoin.

---

## Application 3 — L'annuaire en mode design

Objectif : **reconstruire entièrement l'application 1 sans éditer de JSON**. C'est le cœur du produit. Découpage, principes et points à trancher : [`feuille-de-route-annuaire-design.md`](feuille-de-route-annuaire-design.md).

- Une seule fenêtre de design, à côté de la fenêtre de l'application, qui sert d'aperçu : les modèles de l'application (un ou plusieurs) et sa configuration dans le même arbre.
- Le document de configuration est la seule vérité : les gestes faits sur la fenêtre de l'application sont des transactions sur la configuration, et l'arbre et l'aperçu en découlent. L'aperçu se reconstruit à chaque modification validée.
- Incréments : 15, le modèle compris pendant l'édition (premier client : l'éditeur de modèles) ; 16, plusieurs modèles : imports et noms qualifiés (premier client : l'éditeur) ; 17, mode design et fenêtre de design (éditeur de modèles inclus dans l'exécutable) ; 18, le format de `app.json` décrit par un modèle (`app.model.json`) ; 19, éditeur de la configuration et aperçu, à partir d'une fenêtre vide ; 20, libellés, puis les icônes dans un incrément à part (sélecteur d'images, bibliothèque d'icônes, icônes dans les tables, table des icônes) ; 21, présentations par classe ; 22, disposition à la souris ; 23, actions, menus et jalon.

**Fini quand** : partant d'un dossier vide, on obtient en mode design un `app.json` et un `annuaire.model.json` équivalents à ceux de l'application 1.

---

## Pistes

L'ordre et le contenu se décideront à la fin de l'application 3.

### Globe 3D et carte : une bibliothèque séparée

Le globe 3D et la carte 2D (un seul moteur pour les deux) seront développés comme une **bibliothèque indépendante, dans son propre dépôt**, à la manière de NASA World Wind Java : utilisable par toute application Rust, et par Ortelia comme une dépendance ordinaire. Ortelia n'y ajoute que son intégration : le view-model de la carte (couches, objets issus du modèle, sélection synchronisée avec les autres vues) et sa configuration dans `app.json`.

- **Une réimplémentation, pas un portage** : on reprend les concepts de World Wind (couches, tuiles, niveaux de détail), pas son code. Sa conception Java / OpenGL ne se transpose pas en Rust / wgpu, et un portage serait une œuvre dérivée, soumise à sa licence.
- **Des couches, comme dans Ortelia** : un cœur sans interface ni GPU (géodésie, caméra, tuiles et caches, sélection, préparation de la scène), un moteur de rendu wgpu, et une intégration egui mince. La présentation d'Ortelia ne dépend que du cœur ; seule `ortelia-ui-egui` utilise le rendu et le widget.
- **Des versions liées** : pour dessiner dans la fenêtre egui, le moteur doit utiliser la même version de wgpu qu'eframe, et l'intégration egui suit l'API d'egui, qui change à chaque version mineure. Les montées de version se font en même temps dans les deux dépôts.
- **Essai S5 en premier** : un globe minimal (imagerie, relief, objets et polygones drapés au sol, sélection ; images par seconde et mémoire), après examen de l'existant en Rust, par exemple `walkers` (carte en tuiles pour egui) ou `galileo` (moteur cartographique).
- **Scénario de charge de S5** :
  - des milliers de zones (polygones ou cercles) et des dizaines de milliers de mailles de 4 sommets, soit de l'ordre d'un million de sommets ;
  - drapées sur le relief, avec survol et sélection, à 60 images par seconde.

  Pour le Store, ce volume est modeste : l'extraction des sommets se compte en millisecondes, et elle n'a lieu qu'au chargement et après une modification. Le risque est dans le rendu :
  - des tampons GPU persistants, et non le `Painter` d'egui, qui retriangule ses formes à chaque image ;
  - un index spatial pour le survol ;
  - des niveaux de détail pour la vue globale.

### Lecture des données : correspondance, autres formats, fusion

L'architecture de lecture (`architecture-couches.md`, § 9) est posée dès l'incrément 1. Ce qui viendra ensuite :

- **Correspondance déclarative dans `app.json`**, entre la forme du fichier et celle du modèle :
  - renommage d'attributs ;
  - conversions de valeurs simples (tables de valeurs, unités, formats de date) ;
  - conditions qui calculent des valeurs : nœuds de calcul ajoutés aux conditions structurées, ou langage d'expressions en texte si l'arbre devient trop lourd à écrire (essai S2, Rhai ou CEL, à faire à ce moment-là).

  Exemple : des positions GeoJSON `[lon, lat]` lues comme des objets `Point` du modèle.
- **Lecteurs XML** (avec import de XSD) et **plugins de lecture**. Un plugin de lecture connaît le modèle et crée les objets directement par le constructeur.
- **Fusion d'une source avec des objets déjà présents**, pour la source REST :
  - rapprochement par identifiant métier ;
  - créations, modifications et suppressions enregistrées dans la liste des changements ;
  - à décider alors : objets absents de la réponse supprimés ou gardés ; objet en cours d'édition.

### Autres pistes

- Plugins natifs, SDK et modèle de projet de plugin ; sources `Rest` et `Plugin`, dans la forme des sources posée par l'incrément 12 (essai S4 avant la source REST).
- **Vue des sources** : un bouton de la barre d'état (libellés des sources modifiées) ouvre une boîte de toutes les sources (libellé, emplacement, état, erreurs de lecture), ou un widget `Sources` déclaré dans `app.json`. Une application sans arbre verrait ainsi ce qui est modifié, et la boîte rassemblerait les erreurs d'une source en échec.
- **Sources dynamiques** : plusieurs fichiers ouverts pour une même définition de source (plusieurs modèles à la fois dans l'éditeur). Les modèles importés par le modèle édité, chargés en lecture seule dans l'éditeur par une source `ModelImports`, en sont un premier cas (incrément 16, fait) ; reste une source générique de fichiers tirés des données, quand un second cas se présentera.
- **Noms du Store selon les imports** : la résolution des références du Store, l'ambiguïté d'un nom et sa forme écrite portent aujourd'hui sur tout le document, modèles importés de proche en proche compris, alors que la compilation ne laisse voir à un fichier de modèle que ses imports directs (incrément 16). Si le modèle édité déclare `rh.Personne` et qu'un import d'un de ses imports déclare `commun.Personne`, sa référence `Personne`, valable pour la compilation, est signalée ambiguë dans l'éditeur, et Enregistrer écrit `rh.Personne`. Traitement de fond : résoudre les références d'une branche dans le périmètre de son modèle, donné par la correspondance des imports (`ImportLinks`), ce qui touche les `Designations` du Store ; les listes et les boîtes de choix demanderaient alors au Store ce qui se résout depuis l'objet, au lieu de filtrer par `Analysis::visible`.
- Menus des autres widgets et des vues (bandeau d'un arbre ou d'un formulaire, menu porté par la vue), dans la forme des entrées de menu de l'incrément 12 ; entrées dynamiques, comme les fichiers récents d'une source.
- Valeur par défaut au sens d'EMF : un attribut absent vaut sa valeur par défaut, et n'est pas écrit quand il lui est égal.
- TreeTable : un arbre avec des colonnes, construit sur l'arbre de l'incrément 6 (dessiné comme une table d'une colonne). À décider alors : colonnes par attribut cherché dans chaque classe, ou déclarées par classe ; tri parmi les frères ; filtre qui garde les ancêtres des lignes trouvées ; largeurs et ordre des colonnes dans l'état de session.
- Widget graphique : courbes, axe temporel, seuils, marqueurs, sélection synchronisée.
- Gantt.
- Vues ouvertes à la volée : un onglet par objet. Pourrait remonter dans l'application 2.
- Imports XML/XSD, CSV, JSON Schema → modèle ; export d'un modèle en JSON Schema ; déduction d'un modèle à partir de données.
- Rafraîchissement périodique d'une source.
- Plusieurs fenêtres du système d'exploitation pour l'application elle-même (la fenêtre de design en ouvre une seconde dès l'incrément 17).
- **Vue des problèmes** : faite à l'incrément 15 (changement `vue-problemes`), par un document dérivé de modèle intégré, montré par une table générique ; le lien d'un problème vers son objet fautif est tenu à côté du document, et la table envoie les objets fautifs. Restent : des colonnes configurables dans `app.json`, une liste `documents` déclarée (vue des sources, incrément 18), des références d'un document vers un autre, et la sélection de l'objet fautif depuis la barre des avertissements de la configuration.
