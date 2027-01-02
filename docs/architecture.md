# Architecture d'Ortelia

Ce document décrit l'architecture actuelle : les couches, ce que chacune fait, et les raisons des choix qui structurent le code. Il est rangé par thème et ne raconte pas l'histoire du projet ([`historique.md`](historique.md)). Le comportement attendu, exigence par exigence, est dans [`openspec/specs/`](../openspec/specs/) ; le détail des décisions, avec les solutions écartées, dans le `design.md` des changements archivés (`openspec/changes/archive/`).

Sommaire :

1. [Couches](#1-couches)
2. [Le modèle](#2-le-modèle)
3. [Les données](#3-les-données)
4. [Conditions, validation et contraintes](#4-conditions-validation-et-contraintes)
5. [Sources et fichiers](#5-sources-et-fichiers)
6. [La configuration](#6-la-configuration)
7. [La présentation](#7-la-présentation)
8. [Les formulaires](#8-les-formulaires)
9. [Les boîtes qui aident à remplir un champ](#9-les-boîtes-qui-aident-à-remplir-un-champ)
10. [Le mode design](#10-le-mode-design)
11. [L'interface](#11-linterface)
12. [Limites connues](#12-limites-connues)

---

## 1. Couches

```
5  ortelia                exécutable : ligne de commande, journal, langues du système
4  ortelia-ui-egui        dessin : montre les view-models, traduit clics et touches en intentions
3  ortelia-presentation   ce qu'il faut montrer : tables, arbres, courbes, formulaires, menus, sélection,
                          textes, état de session, mode design
2  ortelia-service        ouverture d'une application, sources, lecture et écriture des fichiers, images
1  ortelia-config         format de app.json et sa vérification
0  ortelia-model          métamodèle, stockage, document, conditions, validation
```

**Règle : une crate ne dépend que des couches situées en dessous d'elle**, et aucune crate des couches 0 à 3 n'atteint une bibliothèque d'interface, même indirectement. `cargo xtask check-layers` le vérifie, en local et dans la CI. La table des couches est dans `xtask/src/layers.rs` : une nouvelle crate s'y ajoute en même temps qu'au workspace.

### Le contrat entre la présentation et l'interface

C'est un modèle MVVM strict. La présentation calcule *quoi* montrer, l'interface décide *comment* le dessiner.

- **Lire.** L'interface lit les view-models (`TableRef`, `TreeRef`, `FormRef`…), qui sont des vues empruntées sur `AppState`. Elle ne demande que ce qui est visible : une table de 100 000 lignes n'est jamais recopiée.
- **Écrire.** Tout geste devient une intention (`Intent`), que l'interface émet et que `AppState` applique avant l'image suivante. L'interface ne calcule pas la valeur suivante d'une case ni la cible d'une action : elle demande l'intention au view-model (`FormRef::type_intent`, `ContentTree::drop_place`…).
- **État.** L'état durable (tri, largeurs, onglet courant, nœuds dépliés, saisie en cours) est dans la présentation. L'état éphémère (défilement, survol, focus) reste dans egui.
- **Demander au système.** Quand il faut une boîte de fichier ou un autre programme, la présentation donne une demande numérotée (`FileRequest`, `OpenRequest`) ; l'interface l'exécute une fois et répond par une intention. Les tests répondent sans rien ouvrir.

Conséquence recherchée : toute la logique d'affichage se teste sans fenêtre. Seconde conséquence : une autre interface (GPUI) reste possible, mais elle n'est pas prévue.

Les mesures de texte sont la seule information qui remonte autrement : seule l'interface connaît les polices. Elle mesure la largeur minimale de chaque cellule d'un formulaire et la donne à la grille (module `grid` de la présentation), qui rend les positions.

---

## 2. Le modèle

Crate `ortelia-model`, module `metamodel`.

### Ce qu'un modèle décrit

Le métamodèle est proche d'Ecore : packages, classes (abstraites ou non, héritage simple), attributs, références contenantes ou non, énumérés, types de donnée, contraintes. Il n'est connu qu'à l'exécution : un `Model` est compilé à l'ouverture depuis des fichiers `*.model.json`, et le code désigne ensuite ses éléments par des identifiants (`ClassId`, `AttrId`, `RefId`), non par des noms.

- **Types de base** : `String`, `Int`, `Float`, `Boolean`, `Date`, `DateTime`. Un type de donnée en enveloppe un et lui ajoute des facettes (motif, longueurs, bornes), gardées par attribut à la compilation.
- **Attribut à plusieurs valeurs** : sa borne supérieure n'est pas 1, comme un `EAttribute` multiple d'Ecore ; il n'y a pas de type liste, donc pas de liste de listes. Le type, les facettes et l'unité sont ceux de chaque valeur. Trop de valeurs, ou une valeur répétée quand `unique` l'interdit, est un problème de validation, non une erreur de lecture : le fichier s'ouvre pour être corrigé.
- **Valeurs par défaut** : ce sont des valeurs *initiales*, posées à la création d'un objet par une action (`Edit::set_defaults`), puis enregistrées comme toute valeur. Elles ne valent pas pour un attribut absent d'un fichier, au contraire d'EMF. La compilation vérifie qu'elles se lisent et respectent les facettes.
- **`ordered`** d'une référence : faux si l'ordre de la liste ne compte pas. Seule la présentation le lit (boutons Monter et Descendre, tri par les en-têtes).
- **`qualified`** d'une classe : le nom écrit de ses objets garde celui de leur contenant (`Personne.nom`, et non `nom`).

### Un métamodèle décrit avec lui-même

Un fichier de modèle est une donnée comme une autre, et l'éditeur de modèles n'a pas d'écran propre. Trois modèles sont inclus dans l'exécutable (`crates/ortelia-model/builtin/`, module `metamodel::builtin`) :

| Nom réservé | Décrit |
|---|---|
| `ortelia:metamodel` | les fichiers de modèle |
| `ortelia:app` | `app.json` |
| `ortelia:problems` | le document des problèmes de validation |

Conséquence sur les formats : un fichier de configuration n'utilise que ce que le métamodèle sait décrire. Contenances, références par nom, polymorphisme par `_type_`, pas de dictionnaire. Les modèles importés, les langues et les valeurs d'un `In` y sont des objets d'un seul attribut, et non des listes de valeurs : les remplacer changerait les formats sans rien apporter. Le nom d'un `_type_` est unique dans tout `app.json`, puisqu'il est celui d'une classe.

Deux tests gardent ces descriptions exactes : ils comparent `metamodel.model.json` et `app.model.json` aux JSON Schema générés depuis les types serde.

### Compilation

`Model::load_from` part du fichier racine et suit les imports en profondeur, chaque fichier étant lu une fois ; la lecture elle-même est faite par le service, à travers une fonction qu'il passe. La compilation (module `metamodel::compile`) procède par passes : index des noms, héritage, attributs et références, valeurs par défaut, contraintes.

Elle est **tolérante** : elle rend un modèle partiel et *toutes* les erreurs, chacune située par sa position dans les fichiers. L'ouverture d'une application refuse un modèle en erreur, mais l'éditeur, lui, continue de travailler avec ce qui se comprend.

### Noms qualifiés

Une seule règle, dans le module `naming`, vaut pour les modèles, les données et la configuration :

- le nom complet d'un objet est fait des identifiants de ses contenants, joints par `.` (`rh.Personne`) ;
- un nom se résout par le nom complet exact, sinon par un suffixe s'il est unique ;
- un nom ambigu n'est jamais résolu au hasard : il est signalé avec ses candidats ;
- la forme écrite est le plus court suffixe qui désigne l'objet.

Un identifiant qu'une référence peut désigner ne contient donc pas de point.

### Imports

Un fichier de modèle voit ses déclarations et celles de ses imports *directs* ; désigner autre chose est l'erreur « non importé ». `app.json` et les données voient tous les modèles chargés.

---

## 3. Les données

### Store, Document, fragment

- **`Store`** : les objets d'une application. Chaque objet est un bloc de valeurs typées, dans l'ordre des propriétés de sa classe (comme un `DynamicEObjectImpl`). Les chaînes sont rangées dans une arène commune. Un `ObjectId` n'est jamais réutilisé. Un attribut à plusieurs valeurs n'a dans ce bloc que le numéro de sa liste, rangée à part à raison de 8 octets par valeur : un attribut à une valeur ne coûte rien de plus. Cette disposition a été préférée, mesures à l'appui, à un tas d'objets plus compact : l'accès et la navigation passent avant la mémoire (environ 1,5 fois la taille du fichier).
- **`Document`** : il possède le Store et est seul à le modifier. Chaque modification est une transaction (`Document::edit`) qui fait avancer la révision et écrit un journal (`Change`) avec les anciennes valeurs. Une liste de valeurs est remplacée en entier, en un seul changement. Personne ne s'abonne au document : les vues comparent la révision et lisent le journal.
- **`Fragment`** : des objets lus à part, sans document. Un lecteur remplit toujours un fragment par le `Builder`, seule voie de création, qui contrôle les types et rassemble les erreurs ; le document le greffe ensuite sur une branche en une transaction, sans copie. Une lecture qui échoue ne change donc rien.

`Store::get` rend une `Value` : absente, simple, ou une liste (`Values`, une vue empruntée). Une liste vide est lue comme absente. `Value::each` parcourt les valeurs sans distinguer les deux cas.

Il n'y a pas de table par classe : les données sont un arbre d'objets que l'on parcourt.

### Références non contenantes

Le Store garde un lien vers l'objet désigné, ou une référence *non résolue* qui conserve le nom lu.

- Les références sont résolues une fois toutes les sources lues, puis de nouveau à la fin de chaque transaction s'il en reste. Cette résolution n'entre pas dans le journal : elle ne modifie pas les données.
- L'écriture donne le nom *actuel* de la cible. Renommer un objet rend donc modifiées les sources qui le désignent.
- Supprimer un objet désigné laisse des références non résolues avec son identifiant, ou les vide : l'utilisateur choisit dans la boîte de confirmation (`Store::referrers`, `Change::Unlinked`).
- Les noms qui désignent chaque objet (`Designations`) sont gardés par le Store jusqu'à l'écriture suivante qui peut en changer un.

### Brouillons

Un `Draft` est la copie modifiable d'un contenu, avec son propre Store. Les formulaires s'en servent pour éditer des objets contenus sans toucher au document avant Appliquer (§ 8). Une référence d'un brouillon vers le document n'y est qu'un nom, relié à Appliquer. Un brouillon dont le contenu a changé ailleurs entre-temps est abandonné, et l'utilisateur prévenu.

### Conversion

`convert` recrée un document dans un autre modèle, d'objet à objet, sans passer par du JSON. Le mode design s'en sert quand le modèle change (§ 10). Les éléments des deux modèles sont associés par l'objet de l'éditeur qui les déclare, puis par le nom (module `elements`) : un attribut renommé garde ses valeurs. Une valeur devient la seule d'une liste ; d'une liste, un attribut à une valeur garde la première.

---

## 4. Conditions, validation et contraintes

### Conditions

Une condition est un objet structuré, et non un texte à analyser : elle se décrit dans le métamodèle, s'édite dans un formulaire, et se vérifie à l'ouverture. Module `condition` de `ortelia-model`, partagé par les contraintes d'un modèle, les icônes, la visibilité d'un champ et les enfants d'un arbre de choix.

| Genre | Vrai quand |
|---|---|
| `Compare` | un attribut comparé à une valeur (`EQ`, `NE`, `LT`…, `CONTAINS`, `STARTS_WITH`) ; sur une liste, `CONTAINS` seul : une de ses valeurs est égale |
| `CompareAttributes` | deux attributs comparés |
| `In` | la valeur, ou l'une de celles d'une liste, est parmi celles que donne la condition |
| `IsSet` | l'attribut a une valeur, ou la référence désigne quelque chose |
| `InstanceOf` | l'objet désigné est d'une classe |
| `Unique` | aucun voisin n'a la même valeur |
| `Cycle` | une chaîne de références revient à l'objet |
| `And`, `Or`, `Not` | combinaisons |

- Un chemin est pointé et suit des références simples (`superClass.abstract`) ; un maillon vide ou non résolu rend un chemin sans valeur, jamais une erreur.
- Les opérateurs permis pour chaque type sont une table de `ortelia-model`, que consultent la vérification et l'éditeur.
- L'évaluation (`condition::Evaluator`) lit l'objet de départ à travers la copie de travail d'un formulaire, et tout autre objet dans le document. Elle compte les voisins d'un `Unique` une fois par liste ; un formulaire garde les réponses d'une image à l'autre (`UniqueAnswers`), jusqu'à la prochaine modification.

### Validation

Module `validation`. Un seul parcours en profondeur donne les problèmes dans l'ordre du document : valeur obligatoire, borne inférieure, facettes, identifiant en double, référence non résolue ou ambiguë, contraintes. Un `Problem` porte son objet, ses propriétés, sa sévérité (`ERROR`, `WARNING`, `INFO`) et un message sans valeur de donnée.

La lecture d'un fichier ne donne pas de diagnostic sur les valeurs manquantes : c'est l'affaire de la validation, qui dit la même chose à l'ouverture et pendant l'édition. Des données en erreur s'ouvrent et s'enregistrent.

Les règles propres à un objet s'évaluent aussi sur la copie de travail d'un formulaire ; les règles globales (`Unique`, doublons) restent calculées sur le document.

### Contraintes

Une contrainte appartient à une classe du modèle : une condition, une sévérité et la clé d'un libellé de l'application pour son message. Elle est compilée avec le modèle et héritée. Ses propriétés fautives sont déduites des chemins de sa condition.

---

## 5. Sources et fichiers

Crate `ortelia-service`.

### Ouvrir une application

`AppContext::open` lit `app.json`, le modèle et ses imports, vérifie la configuration contre le modèle, puis lit chaque source dans sa branche. Toutes les erreurs d'une étape sont rendues ensemble. L'arbre des données a une seule racine, dont la classe est nommée par `app.json` ; chaque source remplit une branche, et deux branches ne se recouvrent jamais.

Tout fichier passe par le module `builtin`, qui rend un contenu inclus dans l'exécutable pour un nom `ortelia:…` et lit le disque sinon. Rien n'est jamais écrit sous un nom réservé.

### Lire et écrire

- **Lecture** (`json`) : en flux, sans arbre intermédiaire, sauf pour un objet dont `_type_` n'est pas en tête. L'architecture prévoit trois étages : lecteur de format, correspondance, constructeur. La correspondance est aujourd'hui l'identité (une clé est le nom d'une propriété).
- **Écriture** (`json::write`) : symétrique, en flux, dans une forme stable : indentée, une clé par ligne, dans l'ordre du modèle, `_type_` en premier. Toute écriture passe par un fichier temporaire renommé (`fs::write_atomically`) ; la première écriture d'un fichier neuf n'en écrase jamais un autre (`fs::create_with`).

- **Export** (`export`) : des lignes, reçues une à une, écrites en CSV, en JSON ou en XML. Ce module ne connaît ni table ni colonne : la présentation lui donne les noms et les valeurs. L'écriture passe aussi par un fichier temporaire, et refuse un fichier de l'application, dont les données seraient perdues.

### L'état d'une source

Le service garde pour chaque source son emplacement courant, son fichier d'origine, si elle a pu être lue, et la révision de sa dernière lecture ou écriture. Une source est *modifiée* si le journal montre un changement dans sa branche depuis cette révision, ou si un lien de sa branche écrirait un autre nom. Enregistrer n'écrit que les sources modifiées, et jamais une source en échec.

Genres de source :

- **`File`** : un fichier JSON, éventuellement en lecture seule (`readOnly`) : ses objets se désignent, mais ne se modifient pas.
- **`ModelImports`** : un objet `Model` par fichier atteint par les imports du modèle d'une autre source, de proche en proche. C'est le premier cas d'une source dont le nombre de fichiers vient des données. Elle est recalculée quand la signature des imports change, et toujours en lecture seule.

### Images

Les icônes sont des fichiers SVG, lus et vérifiés par `usvg`. Un SVG qui cite un autre fichier est refusé partout, car le suivre pourrait lire le disque ou le réseau. La bibliothèque incluse (`ortelia:icons`, module `library`) tient en un fichier : un tracé par pictogramme, dont on fait un SVG ordinaire dans la couleur choisie.

---

## 6. La configuration

Crate `ortelia-config`. `app.json` est lu par serde (`AppFile`), puis vérifié contre le modèle (`AppFile::check`), ce qui donne une `CheckedApp` où tout nom est résolu. Le reste du code ne travaille que sur la forme vérifiée.

- Une erreur empêche l'ouverture ; un avertissement s'affiche dans la barre d'état. Chacun porte sa position dans le fichier (`Location`), que le mode design suit jusqu'à l'objet et au champ fautifs.
- Il n'y a pas de migration : une version de format inconnue est refusée.
- `app.json` ne désigne pas son schéma (`$schema` est refusé) : la vérification se fait à l'ouverture, et un éditeur de texte associe les schémas par le nom des fichiers.

### Ce que déclare `app.json`

| Clé | Contenu |
|---|---|
| `model` | fichier racine du modèle, et classe racine |
| `sources` | les fichiers de données et leur branche |
| `labels` | les langues, et les textes de chacune |
| `icons` | les icônes, par identifiant |
| `styles` | les aspects d'une cellule de table, par nom |
| `units` | facultative : des grandeurs et des unités de plus, et les unités affichées à l'ouverture |
| `channels` | les canaux de sélection |
| `actions` | les actions citées par les menus |
| `presentations`, `presentationSets` | comment chaque classe se montre |
| `choosers`, `creators` | les boîtes citées par les champs |
| `window` | la fenêtre principale : titre, taille, menus et disposition des vues |
| `windows` | facultative : les autres fenêtres, avec leur titre, leur taille et leurs vues |

Un objet déclaré est cité par son identifiant ; une même déclaration peut servir à plusieurs endroits. Rien d'essentiel n'est implicite : une action ou un bouton qui n'est pas déclaré n'existe pas. Seule exception, la barre de menus par défaut, quand `window.menu` est absent.

### Libellés

Deux genres : `ElementLabel` nomme un élément du modèle (classe, propriété, littéral), `TextLabel` une clé libre que citent les titres, menus et actions. L'élément est résolu une fois, à la vérification. Un libellé manquant s'affiche `#clé#`, avec un avertissement.

### Présentation d'une classe

Une présentation a six sections : libellé, icône, style, enfants d'arbre, table, formulaire, plus les descripteurs de ses propriétés (`features` : modifiable ou non, valeurs montrées par un texte, boîte de choix, créateur ; pour une liste, `removable` : ses objets se suppriment ou non un à un).

- Chaque section est prise à la classe la plus proche qui la déclare, la classe elle-même d'abord. Une section vide est une déclaration, qui arrête la recherche. Les descripteurs sont hérités attribut par attribut.
- Un jeu nommé (`presentationSets`) remplace le jeu par défaut pour une vue ou une boîte ; une section se cherche dans le jeu, puis dans ses parents.
- Sans section, la présentation déduit la table et le formulaire du modèle.
- Une présentation peut n'avoir aucune section : elle ne change rien. En mode design, le jeu par défaut en a une par classe ; un jeu nommé n'a que celles qu'il change.

### Fenêtre

`window.content` est un arbre de `Split`, de `TabStack` et de `View`. Une vue n'est que le conteneur de son widget (`Table`, `Tree`, `Chart`, `Form`, `Empty`) : c'est le widget qui porte ses données, ses canaux et ses menus. Le poids et le titre appartiennent à l'enfant, non à son conteneur : déplacer une vue ne demande ni objet intermédiaire, ni liste parallèle.

`windows` déclare les autres fenêtres de l'application, chacune avec un contenu de la même forme. La principale est à part, car elle porte la barre de menus et ferme l'application. Une fenêtre s'ouvre au démarrage (`openAtStart`) ou par une action `OpenWindow`.

### Une application incomplète

`model`, sa racine et le contenu de la fenêtre sont facultatifs. Sans eux, le modèle est vide, le document n'a pas d'objet, et la fenêtre n'a que sa barre de menus : c'est l'état de départ d'une application nouvelle. Une déclaration qui demande un modèle ou une racine donne alors une erreur qui la nomme.

---

## 7. La présentation

Crate `ortelia-presentation`. `AppState` tient l'application ouverte, ses vues et ses boîtes ; il applique les intentions une par une.

### Sélection et canaux

Les widgets ne se connaissent pas. Un widget envoie sa sélection sur les canaux de `send` et reçoit ceux de `receive` ; le broker (module `broker`) livre l'événement tout de suite à chaque receveur, sauf à l'émetteur. Il n'a pas d'état, et un widget qui reçoit ne renvoie jamais : il n'y a donc pas de boucle. L'événement porte toute la sélection.

Un formulaire n'a pas de sélection à envoyer : sur son canal `send` part l'objet d'une ligne que l'on ouvre, d'un double-clic, dans une table de contenu qui déclare `openRows` (module `form::opening`). C'est le seul cas où l'émetteur reçoit aussi son événement, s'il reçoit ce canal : il montre l'objet ouvert, et l'arbre le sélectionne.

Une vue cachée sous un onglet reçoit comme les autres. Une pile d'onglets qui déclare `followSelection` regarde, après la livraison, quelle vue montre l'objet, et fait passer son onglet devant ; elle garde l'onglet courant s'il montre l'objet ou s'il a envoyé l'événement. Une vue cachée à qui l'événement donne une ligne courante défile jusqu'à elle quand son onglet est montré. Une table cachée suit sa liste et sa sélection (`TableView::follow`), mais ne trie ni ne filtre ses lignes (`arrange`) avant d'être montrée : elle n'en a donc aucune entre-temps.

### Table et arbre

Les deux partagent la sélection (`selection` : clic, Ctrl, Maj, flèches), et l'arbre se dessine comme une table d'une colonne.

- **Table** : une ligne par objet d'une liste, avec tri, filtre, largeurs et ordre des colonnes. Ses colonnes sont celles de chaque classe concrète de la liste (`table/columns.rs`) : la section table de sa présentation, à défaut ses attributs. Ses options (`TableOptions` : filtre, filtre par colonne, nombre d'éléments, icône de l'objet, en-tête, gestes permis, réglages gardés, hauteur et fond alterné des lignes) viennent d'une seule section, celle de la classe de la liste, sinon de la première classe concrète qui en a une (`CheckedApp::list_table`) ; les tables des formulaires les lisent au même endroit. Une colonne masquée reste dans la liste, à sa place : les rangs que l'interface échange avec la présentation sont ceux des colonnes montrées. Quand les colonnes sont au choix, les autres propriétés des classes suivent celles de la section, masquées. Deux classes partagent la colonne d'une propriété de même nom, qui garde une source par classe. Une colonne (`ColumnShown`) lit une propriété de l'objet de la ligne, ou, avec `of`, du plus proche de ses conteneurs d'une classe donnée, à défaut son libellé. La liste part de la racine, ou, avec `from`, de l'objet de cette classe que donne l'événement reçu : cet objet, ou celui qui contient la ligne reçue. Un chemin qui traverse des listes rassemble leurs contenus, niveau par niveau ; une création vise alors la liste des lignes sélectionnées. Elle est vide si l'événement n'en donne pas un et un seul ; une table juste ajoutée ou reconfigurée prend la sélection en cours d'un widget de son canal. Avec `followSelection`, la table défile jusqu'à ce qu'elle reçoit. Tri et filtre comparent des textes repliés, sans casse ni accents (`fold`). Le filtre d'une colonne (`table/filters.rs`) appartient à sa colonne : des valeurs gardées ou écartées, dans leur forme des fichiers de données, ou deux bornes si le type est ordonné. Une liste de valeurs compte valeur par valeur : une seule suffit à garder la ligne. La présentation garde aussi le filtre ouvert et ce qu'il propose, calculé quand un autre filtre ou les données changent. Les filtres préparés (`table/prepared.rs`) viennent de la même section que les options, et portent une condition du modèle : celle du filtre choisi est évaluée une fois par objet et par révision, et ses réponses servent à tous les autres filtres. Une cellule (`CellView`) a une valeur, une icône, ou une icône seule qui remplace la valeur. Les conditions d'une icône s'évaluent pour les seules lignes visibles, sauf `Unique`, compté une fois par révision.
- **Arbre** : il garde les nœuds dépliés et la liste de ses lignes visibles, recalculée quand la révision ou un pliage change. Avec `followSelection`, il déplie et montre ce qu'il reçoit, ou son plus proche ancêtre montré. Son bandeau ne porte que les boutons et le filtre déclarés ; « Tout replier » refait le dépliage de l'ouverture. Le filtre (`tree/filter.rs`) garde les objets trouvés, leurs ancêtres et leur contenu, avec son propre dépliage : celui d'avant revient quand il s'efface. Les objets d'un enfant `inline` n'ont pas de ligne : leurs enfants prennent leur place, et le parent d'un nœud est le premier nœud montré au-dessus de lui.
- **Libellé et icône d'un objet** (`object_label`, `object_icon`) : préparés en une règle par classe, à l'ouverture et au changement de langue, et utilisés partout : arbre, listes, bandeaux, boîtes. Un libellé est un texte et ses intervalles en italique, que seuls les arbres dessinent.
- **Style d'une cellule** (`cell_style`) : celui de sa ligne, donné par la section `style` de la classe, complété par celui de sa colonne. La présentation rend un aspect résolu (`CellStyle`) : sans couleur sur une ligne sélectionnée, et avec un texte lisible sur le fond. Une section qui choisit par des conditions, icône ou style, suit le même mécanisme (`sections`) : elle n'est évaluée que pour les lignes dessinées, sauf si elle compare un objet à ses voisins ; elle l'est alors pour toutes, une fois par révision. Dans un formulaire, les conditions lisent la copie de travail (`form/looks.rs`).
- **Couleur d'une cellule** : une valeur texte est une couleur si le formulaire de sa classe la montre par un `ColorField`. La cellule porte alors la couleur et le texte ; le tri et le filtre lisent le texte. La palette (`palette`) se calcule depuis les couleurs de la bibliothèque d'icônes.

### Courbe

Une vue `Chart` montre dans le temps les valeurs des objets d'une liste. Son widget dit tout ce qu'elle lit : la classe et les attributs de sa série (`series`), la classe des objets qui déclarent une lacune (`gaps`), et ses seuils (`thresholds`). La présentation des classes ne lui donne que ses textes : libellé de la valeur, format des dates, unité.

- **Points** (module `chart`) : lus dans la liste une fois par révision, et seulement si la courbe est montrée. Ils sont rangés par instant, en suites que des lignes relient ; un objet sans valeur ou une lacune déclarée ouvre une suite nouvelle. Une mesure absente que rien ne déclare n'interrompt pas la ligne : Ortelia ne devine pas la fréquence d'un capteur.
- **Dessin** : `ChartRef::plot` donne, pour la place de la vue, les bornes des axes, les graduations, les lignes de la période montrée et les bandes des lacunes. L'interface les trace telles quelles. L'axe des valeurs s'ajuste à ce qui est visible ; seule la période se choisit.
- **Seuils** (module `chart/thresholds`) : leur niveau dans l'unité de l'axe et leur texte sont calculés avec les points. L'unité des mesures peut venir des données : on ne sait qu'alors si un seuil est de la même grandeur, et il n'est pas tracé sinon. L'axe s'étend vers eux, du plus proche au plus lointain, sans dépasser deux fois celui de la courbe seule.
- **Couleur des points** (module `chart/colors`) : une section `style` dans la série, comme celle d'une colonne de table. Elle est évaluée pour tous les points, une fois par révision : l'interface ne reçoit qu'un point par couleur et par place de l'écran, ceux de la première règle en dernier, au-dessus des autres.
- **Sélection** (module `selection`) : celle d'une table et d'un arbre, dont les lignes seraient ici les mesures et les lacunes, dans l'ordre du temps. Un clic donne un instant ; la présentation y cherche ce qu'elle montrait sous le pointeur. Les marques sont cherchées une fois par changement, et réduites à une par place de l'écran. Suivre la sélection déplace la période, que la présentation tient seule.
- **Liste de l'objet reçu** (module `list_path`) : le chemin d'une liste, et l'objet reçu dont il part, sont les mêmes pour une table et pour une courbe.

### Exporter une table

Les actions `ExportCsv`, `ExportJson` et `ExportXml` écrivent ce que montre la table qui les propose : ses colonnes visibles, dans leur ordre, et ses lignes filtrées et triées, même non sélectionnées. Elles demandent un fichier (`FileRequest`), puis la table (`table/export.rs`) donne ses lignes au service pendant qu'il les écrit.

- **CSV**, pour un tableur : les en-têtes et les textes montrés. Les dates sont écrites `2026-12-31`, que tout tableur reconnaît. Le séparateur des cellules et celui des décimales sont des options de l'action, à défaut ceux de la langue courante.
- **JSON et XML**, pour un autre programme : les noms et les valeurs du modèle, comme dans un fichier de données. Un objet ne contient que les colonnes, et une référence le nom de sa cible : ce fichier n'est pas une source.

### Plusieurs fenêtres

Un seul `WindowLayout` tient l'arbre de la fenêtre principale et ceux des autres (module `windows`), et ses méthodes les parcourent tous : une vue ne sait pas dans quelle fenêtre elle est, et un canal les relie toutes.

- **Une fenêtre fermée est un onglet caché** : ses vues vivent, suivent la sélection et gardent leurs saisies ; leurs lignes se calculent à l'ouverture.
- **Une boîte s'ouvre dans la fenêtre du dernier geste.** L'interface envoie chaque intention avec sa fenêtre (`dispatch_from`), et la présentation dit où dessiner la boîte (`dialog_window`) et quelles fenêtres attendent la réponse (`waits`). La réponse tardive du système, comme le fichier choisi, reste à la fenêtre qui l'a demandée.
- **Mode design** : toutes se disposent de la même façon. À chaque aperçu, elles gardent leur ouverture, leur place et l'état de leurs vues ; une fenêtre que la configuration éditée vient de recevoir s'ouvre, car aucune entrée de menu ne l'ouvre encore, et une fenêtre renommée est reconnue à son rang dans la liste.

### Actions et menus

Une action est déclarée une fois et citée par les menus. Son applicabilité et sa cible sont déduites de sa définition et de la sélection, par une seule fonction qui sert à dessiner l'entrée et à l'exécuter : ce qui est proposé est ce qui sera fait.

Un seul modèle de menu (`MenuNode`) sert la barre, le bandeau et les menus contextuels. Une entrée inapplicable est grisée dans les deux premiers, retirée du troisième. Les raccourcis des actions de la fenêtre (enregistrer, quitter…) sont lus d'abord et partout ; ceux d'une vue, seulement quand elle a le focus.

### Validation

`ValidationState` valide le document quand sa révision a changé, et garde les problèmes avec leur sévérité par branche. L'arbre, le bandeau et les champs les montrent ; la barre d'état les compte.

Les problèmes sont aussi rangés dans un document à part, du modèle `ortelia:problems`, qu'une table ordinaire montre (`"document": "ortelia:problems"`). Le lien vers l'objet fautif est gardé hors de ce document ; sélectionner un problème envoie ses objets fautifs. Il n'est construit que si une vue le demande.

### Langue et textes

- Une seule langue courante, pour les libellés, les textes d'Ortelia et les formats : choix enregistré de l'utilisateur, sinon langue du système, sinon première langue de `app.json`. Seul l'exécutable lit les langues du système, pour que les tests n'en dépendent pas.
- Les textes d'Ortelia sont des messages Fluent (`locales/`), en français et en anglais.
- Les couches basses ne connaissent pas la langue : leurs erreurs donnent un identifiant et des paramètres (`ToUserMessage`), que la présentation rend. Leur `Display` anglais va au journal et ne cite jamais une valeur des données.

### Unités

Un attribut, ou son type de donnée, dit l'unité de ses valeurs. Si elle est dans le catalogue (`UnitCatalog` d'`ortelia-config` : les grandeurs d'Ortelia, lues dans `builtin/units.json`, et celles de l'application), ses valeurs peuvent se montrer dans une autre unité de la même grandeur.

- **Une unité affichée par grandeur** (module `units`) : le choix de l'utilisateur, sinon l'unité que déclare `app.json`, sinon celle du modèle, propre à chaque attribut. Un champ ou une colonne peut imposer la sienne (`NumberLook`), qui passe avant. En changer refait les libellés et les formats, comme un changement de langue.
- **La conversion est dans `ValueFormat`** : une cellule, un champ, une borne de filtre et un export CSV passent par lui. Tout le reste (tri, conditions, contraintes, fichiers, exports JSON et XML) lit les valeurs du document, qui ne changent pas. Un facteur est toujours positif : l'ordre des valeurs est le même dans toutes les unités.
- **Une unité lue dans les données** (`unitFrom` : un attribut du plus proche conteneur d'une classe) ne peut pas être dans un format, commun à toute une colonne. `UnitSource` la lit pour chaque objet : la cellule la montre après le nombre, le tri compare d'abord les grandeurs, puis les valeurs converties, et une borne de filtre garde l'unité dans laquelle elle est saisie. Dans un formulaire, elle se lit dans la copie de travail, et le libellé la porte.
- **Une unité choisie dans un champ** (`unitPlace` à `list`) est un état de la vue, par attribut, comme la taille de ses listes : elle ne change ni les données, ni les autres champs, et ne refait pas le formulaire, qui en tient compte à la lecture.
- **Les coordonnées géographiques** (`coordinate` d'un type de donnée) ont leur grandeur, qui reprend les degrés et les radians des angles et ajoute les degrés, minutes et secondes : une écriture, et non un facteur (`format::dms`), que porte la conversion. Leurs unités ne se cherchent donc pas par leur nom seul, mais pour un attribut (`UnitCatalog::of_attribute`). Choisie dans un champ, leur unité est celle de toute la vue formulaire, dont les textes sont refaits à la fin de l'intention.
- **Arrondis** : à l'affichage, le nombre de décimales déclaré, sinon six chiffres significatifs pour une valeur convertie. La saisie garde tout : un champ qui a le focus montre le nombre complet, et un champ que l'on quitte sans l'avoir changé n'est pas relu. Une borne de filtre saisie comme les cellules se montrent garde les lignes affichées comme elle.
- Les libellés d'objets ne sont pas convertis : un gabarit peut contenir l'unité en toutes lettres.

### État de session

Les réglages de l'utilisateur (taille de la fenêtre principale ; ouverture, taille et position des autres ; colonnes, tri, parts des splits, onglets, tailles des listes d'un formulaire, langue, unités, emplacements des sources) sont dans `app.session.json`, à côté de `app.json`, qui n'est jamais écrit en utilisation normale. Une vue y est retrouvée par son identifiant, et un réglage qui ne correspond plus à rien, ou que l'application ne laisse plus changer, est ignoré. Une table peut ne pas garder les siens (`keepSettings`) : ils durent alors tant que l'application est ouverte.

### Quitter, ouvrir, perdre des modifications

Trois niveaux de modifications en attente ont chacun leur boîte : la saisie d'un formulaire non appliquée, une source que l'on va remplacer, les données non enregistrées à la fermeture. Une boîte ouverte suspend les actions et les raccourcis.

---

## 8. Les formulaires

Module `form` de la présentation et ses sous-modules.

### Copie de travail

Un formulaire montre un objet et édite une copie de travail : les valeurs changées, la saisie en cours gardée en texte, et un brouillon par contenu modifié. **Appliquer** écrit tout en une transaction ; **Annuler** l'abandonne. Si la sélection change avec une copie modifiée, le formulaire garde son objet et demande quoi faire.

Le texte tapé n'est lu qu'au départ du champ : une saisie incomplète n'est jamais une erreur pendant la frappe.

### Disposition

Le formulaire vient de la présentation de la classe de l'objet, ou se déduit du modèle. Ses éléments (`Field`, `Group`, `Tabs`, `Separator`, `Text`) se placent dans une grille en flux.

La grille garde toutes ses cellules ; `FormLayout` place celles qui sont montrées, d'après leur condition `visible`, évaluée sur la copie de travail. Un champ masqué garde sa valeur, l'écrit et reste validé. Tous les onglets sont placés, pour savoir quel titre marquer d'une erreur, mais seul l'onglet courant est dessiné.

### Contenus

Un champ peut désigner une référence de contenance. Le contenu se montre de cinq façons, sur le même brouillon et les mêmes intentions :

| Widget | Montre |
|---|---|
| aucun | des lignes compactes, en retrait de leur profondeur, avec la classe et les champs de chaque objet |
| `ContentTable` | une table, triable, avec les options de la présentation de sa classe |
| `ContentTree` | un arbre à réordonner |
| `ContentWithForm` | l'une des deux, et la fiche de l'objet sélectionné, dessous ou à droite ; la table est en textes, sauf si `editInTable` la rend modifiable |
| `ContentForm` | le formulaire complet d'un objet unique, sous une case qui le crée ou le retire |

- Le contenu est copié dans un brouillon au premier changement. Un champ a un propriétaire (`Owner`), l'objet montré ou une ligne : les widgets, les listes et la validation sont les mêmes partout.
- Changer la classe d'un objet garde les valeurs et les enfants compatibles, ou l'enveloppe (une condition devient l'opérande d'un `Not`).
- `Edit::apply_drafts` applique ensemble les brouillons d'un formulaire et refait les liens vers la copie de chaque objet : renommer une langue garde les textes qui la citent.
- Un contenu est désigné par son chemin depuis l'objet montré (`ContentPath`), qui ne change ni à la copie, ni à Appliquer. L'interface nomme ses widgets par l'objet, non par la place : un tri ne mêle pas les saisies.
- Les colonnes d'une table viennent, pour chaque classe de ses lignes, de la section table de sa présentation, la même que lit une vue table ; à défaut, des champs de son formulaire. Les deux tables ont les mêmes options et le même tri de départ, et comparent leurs lignes par la même clé (`sort_key`).
- Une cellule désigne toujours un champ de la copie de travail. Une table sans fiche, ou qui déclare `editInTable`, en montre le widget. Les autres sont en textes : `FormRef::row_texts` rend pour chaque cellule une `CellView`, comme une vue table, et l'interface les dessine par le même code.
- Les boutons d'une liste (`TableButtons`, `TreeButtons`) sont les mêmes aux deux places que permet la clé `buttons` : sur la ligne au-dessus, avec leur texte, ou en colonne à gauche, en icônes. La présentation donne leurs intentions et leur place (`FormRef::has_button_column`) ; l'interface seule choisit le dessin.
- La fiche (`FormRef::row_detail`, `tree_detail`) est le formulaire de la classe : complet à côté d'une table en textes, sans ce que la liste montre déjà à côté d'une table modifiable ou d'un arbre. Elle peut montrer elle-même une table et sa fiche : l'état de chaque table est rangé par son chemin.
- La taille d'une liste avec fiche ne dépend que de l'utilisateur, qui déplace la séparation. Le module `form::sizes` la garde par référence, et non par chemin : la même pour tous les objets, et retrouvée à l'ouverture suivante, aussi dans la fenêtre de design. La présentation dit si la liste termine la vue (`FormRef::fills_view`) : la liste et la fiche se partagent alors la place et défilent chacune seule.
- Deux options font les écrans du mode design : `rowPer` (une ligne par objet qu'une référence peut désigner, qu'il existe déjà ou non) et `ContentColumns` (une colonne par objet désigné, comme une par langue).

### Champs d'une condition

Dans le métamodèle, la valeur d'une comparaison est un texte. Le module `form::typing` retrouve l'attribut que désigne le chemin et donne au champ le widget de son type : nombre, date, liste des littéraux. Changer de chemin remet à zéro un opérateur ou une valeur qui ne conviennent plus.

### Objet reçu

Quand un formulaire reçoit un objet qu'il ne montre pas lui-même mais que l'un de ses ancêtres montre en ligne, il montre cet ancêtre, l'onglet et la ligne. C'est ce qui permet de cliquer sur un problème et d'arriver au champ. Une table dont les lignes s'ouvrent (`openRows`) fait exception, si la vue a un formulaire pour ces objets.

---

## 9. Les boîtes qui aident à remplir un champ

Quatre boîtes sont déclarées dans `app.json` et citées par les descripteurs de propriété. Toutes répondent par les intentions du champ qui les a ouvertes : elles n'ont pas de voie d'écriture à elles, et la saisie en cours du formulaire est gardée. Une réponse est ignorée si le formulaire montre entre-temps un autre objet.

- **Choix dans un arbre** (`TreeChooser`, module `chooser`) : un arbre depuis une origine relative à l'objet du champ. La réponse est un chemin pointé, un chemin de données, un identifiant ou un objet. Ses lignes sont identifiées par le chemin parcouru, car un même objet peut y paraître deux fois. Il ne propose que des cibles visibles par les imports du modèle.
- **Choix d'une image** (`ImageChooser`, module `image_chooser`) : les images d'un dossier, et la bibliothèque d'icônes. Choisir un fichier que rien ne désigne déclare l'icône. Importer copie tout de suite un fichier dans le dossier : c'est une exception voulue à « rien n'est écrit avant Enregistrer », car la boîte montre un dossier.
- **Choix d'un fichier** (`FileChooser`) : la boîte du système, demandée par une `FileRequest`. Le champ, un attribut de texte, reçoit le chemin du fichier, relatif au dossier de la source qui tient l'objet si le fichier y est. Le fichier n'est ni lu ni copié.
- **Création** (`creators`, module `creator`) : le formulaire d'un objet neuf, ajouté à une liste dans sa propre transaction puis choisi dans le champ. Annuler ensuite le formulaire laisse l'objet créé.

---

## 10. Le mode design

### Une application Ortelia de plus

La fenêtre de design est elle-même une application Ortelia, écrite sans code : `crates/ortelia-service/builtin/design/`. Son document tient le modèle édité, `app.json` lu comme données du modèle `ortelia:app`, et les modèles importés en lecture seule. Elle est tenue par `AppState` (`DesignSession`, module `design`), dessinée dans une seconde fenêtre par le même code que la première, et reçoit ses intentions enveloppées dans `Intent::Design`.

Ajouter une possibilité au mode design, c'est donc d'abord l'ajouter à Ortelia (un widget, une option déclarée), puis l'utiliser dans la configuration de l'application de design. Le code propre au mode design se limite à ce qui suit.

### Comprendre le modèle édité

Le module `analysis` de `ortelia-model` reconnaît les objets `Model` du document, les convertit en fichiers de modèle et les compile à chaque révision. Il donne les erreurs de compilation, posées sur l'objet fautif comme des problèmes de validation, et le modèle partiel, dont se servent les champs typés et les boîtes de choix.

De même, le module `configuration` écrit la configuration éditée, la relit et la vérifie par le code de l'ouverture. Ce que dit la fenêtre de design ne peut donc pas différer de ce que ferait l'ouverture.

### Aperçu

L'application suit le modèle et la configuration de la fenêtre de design, ensemble, à chaque modification appliquée (module `preview`).

- Si seule la disposition change, le document est gardé (`AppContext::reconfigure`). Sinon l'application est reconstruite : données converties, sources changées relues (`AppContext::rebuild`).
- Chaque conversion part d'un état de référence, jamais d'un document déjà converti : un type changé puis remis rend ses valeurs.
- Les vues reprennent leur état. Une valeur dont la *déclaration* change prend la nouvelle ; tout autre réglage de l'utilisateur est gardé (`session::merge`).
- En erreur, l'application garde son dernier état, et la barre d'état dit pourquoi.
- Le modèle est toujours écrit avant les données qui le suivent.

### Agir sur la fenêtre de l'application

En mode design, chaque fenêtre de l'application se modifie là où on la voit. Chaque geste est une intention, exécutée comme une transaction sur le document de configuration ; la fenêtre suit par l'aperçu, comme pour toute autre modification. L'identifiant d'un contenu dit dans quelle fenêtre il est.

- **Clic droit** (`layout_editor`) : ajouter, supprimer, mettre en onglets, échanger, déplacer vers une autre fenêtre, ajouter ou ouvrir une fenêtre.
- **Glisser** (`view_moves`), dans une fenêtre ou de l'une à l'autre : la présentation donne l'aire à teinter et l'intention d'après la place du pointeur dans la fenêtre visée, que l'interface trouve.
- **Retourner une vue** (`view_config`) : son bandeau montre à sa place ses réglages essentiels, appliqués ensemble : genre, données, fichier, sélection partagée, actions.

### Suivre le modèle

- Les noms cités sont des références : ils suivent d'eux-mêmes.
- Les chemins sont des textes. À Appliquer, un renommage est écrit dans les chemins qui passaient par l'objet, dans la même transaction (`renames`).
- Les libellés naissent avec le premier nom d'un élément, suivent ses renommages tant qu'ils sont encore ce nom, et disparaissent avec lui (`label_sync`). Le nom cité dans un gabarit suit aussi.
- Les présentations du jeu par défaut naissent avec le premier nom d'une classe, et disparaissent avec elle (`presentation_sync`).
- Pour ce qui existe déjà, les actions `SyncLabels` et `SyncPresentations` montrent les écarts avec le modèle dans une même boîte (`sync`), et les corrigent en une transaction. Ouvrir une application ne corrige rien.
- Une action supprimée emporte ses entrées de menu (`menu_entries`).

### Modèle créé depuis un fichier

L'action `ImportModel`, proposée sur le modèle dans l'arbre de design, part d'un fichier. Le service (`ortelia-service::model_import`) en tire un `ImportedModel`, qui ne dépend pas du format lu : la boîte et la création du modèle sont les mêmes pour tous.

- **Fichier de données** : il est lu en flux ; ce que contient chaque clé est noté par classe, puis donne les classes, l'héritage, les types et les énumérés. Le modèle déduit relit toujours son fichier.
- **JSON Schema** (module `schema`) : le schéma tient en mémoire, dans un arbre qui garde l'ordre des clés. `resolve` suit les références internes et réunit les `allOf` ; `classes` donne les classes, les types et les alternatives ; `settle` met les sous-classes d'accord avec leur super-classe ; `package` nomme et écrit. Le modèle n'est jamais plus strict que le schéma : une règle est reprise exactement, ou citée. Un test tire au hasard des schémas et des fichiers conformes, et vérifie que chaque modèle lit les siens.

Ce qu'un modèle ne peut pas exprimer est écarté et cité. La présentation (`model_import`) montre ce résultat dans une boîte, puis ajoute en une transaction le package, les libellés, les présentations et, pour une application sans données, la classe racine, et la source si le fichier contient des données.

### Application nouvelle ou en panne

Un dossier sans `app.json` et une application dont la configuration est en erreur se traitent de la même façon : la fenêtre principale tient une application vide, la fenêtre de design les fichiers à créer ou à corriger, et l'aperçu fait apparaître l'application dès qu'elle est valide. Rien n'est écrit avant Enregistrer.

---

## 11. L'interface

Crate `ortelia-ui-egui`. Elle dessine les view-models et ne décide de rien. Les conventions d'egui 0.37 et les pièges rencontrés sont dans [`conventions-egui.md`](conventions-egui.md).

- **Disposition** : `egui_tiles` ne sert qu'à placer les tuiles et à déplacer les séparations. Son glisser-déposer et ses simplifications sont désactivés, car l'arbre de référence est celui de la configuration. Il est reconstruit quand `AppState::generation` change.
- **Autres fenêtres** (module `child_window`) : des fenêtres natives, par `show_viewport_immediate`, dont le dessin emprunte l'état sans verrou. En échange, redessiner une fenêtre les redessine toutes. Celles de l'application (module `windows`) lisent le même état que la principale ; leurs intentions sont appliquées une fois toutes les fenêtres dessinées. Toutes ont le même corps (module `body`) : les tuiles, ou le bouton d'une fenêtre vide.
- **Contenu glissé** (module `content_drag`) : la fenêtre où le bouton est enfoncé continue de recevoir la souris hors de ses bords. Une fois toutes les fenêtres dessinées, un seul endroit trouve celle qui est sous la souris, en pixels de l'écran, et demande la place à la présentation ; la marque paraît à l'image suivante. Des fenêtres qui se recouvrent, la dernière qui a eu le focus est tenue pour celle de devant.
- **Fenêtre de design** (module `design`) : la même chose, pour une seconde application. Les deux partagent la mémoire d'egui : les identifiants globaux et les adresses des images sont distingués par application (module `scope`).
- **Système** : la boîte de fichier (`rfd`) et l'ouverture d'un autre programme sont derrière des traits (`FileChooser`, `FileOpener`), sur un fil à part. Dans les tests, des versions scriptées répondent.
- **Accessibilité** : chaque widget a un nœud nommé (AccessKit). C'est ce qui rend l'interface testable dans le processus de test, sans écran.

---

## 12. Limites connues

- La correspondance entre la forme d'un fichier et celle du modèle est l'identité. Seul le JSON est lu.
- L'héritage multiple n'existe pas dans le métamodèle, ni les listes de listes, ni les objets à clés libres.
- Une liste de valeurs se montre dans un formulaire, mais ne s'y modifie pas.
- L'annulation (Ctrl+Z) n'existe que dans un champ de texte. Le journal garde les anciennes valeurs, mais non le contenu d'un objet supprimé.
- Le Store résout un nom dans tout le document, quand la compilation ne voit que les imports directs : un nom valable dans un modèle peut être signalé ambigu dans la fenêtre de design.
- Une condition qui traverse une référence n'a pas de valeur sur une ligne modifiée d'un contenu avant Appliquer.
- Un brouillon compte comme une modification même si l'on défait à la main ce que l'on a changé.
- Les plugins et le langage d'expressions sont prévus, non réalisés.
- Les fichiers se lisent et s'écrivent sur le fil de l'interface : l'ouverture d'un gros fichier fige la fenêtre.
- Une panique arrête tout le programme, même sur un fil secondaire (boîte de fichier, ouverture d'une image) : l'exécutable est compilé avec `panic = "abort"`. Elle est dans le journal, mais les modifications non enregistrées sont perdues, et `catch_unwind` n'a d'effet que dans les tests.

Les évolutions prévues sont dans [`feuille-de-route.md`](feuille-de-route.md).
