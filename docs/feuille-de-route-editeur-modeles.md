# Feuille de route — Application 2 « Éditeur de modèles »

*2026-11-24, renumérotée le 2026-11-29 : le widget arbre passe à l'incrément 6 de l'annuaire, les contraintes à la fin ; renumérotée le 2026-11-30 (incréments 9 à 11) : le métamodèle décrit avec lui-même (incrément 7) et l'ajout et la suppression de personnes dans l'annuaire (incrément 8) passent avant ; redécoupée le 2026-12-02 (incréments 9 à 12) après l'essai d'un premier `app.json` de l'éditeur ; réordonnée le 2026-12-07 : la validation et les contraintes (incrément 11) passent avant les fichiers (incrément 12), et les contraintes s'écrivent avec les conditions structurées, sans langage d'expressions (l'essai S2 passe aux pistes) ; incrément 12 redécoupé le 2026-12-08 : il ne traitait qu'une source fichier, il pose maintenant la forme générique d'une source, les actions qui la pilotent et les menus qui les placent ; incrément 13 ajouté le 2026-12-08, après l'essai de l'éditeur terminé : indicateurs de cardinalité, champs d'un type de donnée selon son type de base, édition d'une contrainte ; incrément 14 réécrit le 2026-12-10 après son exploration (jeux de présentations, sélecteurs, boîte de choix). Proposé, à valider. Vue d'ensemble et principes : [`feuille-de-route.md`](feuille-de-route.md).*

Ses données sont des fichiers de modèle ; son modèle est le métamodèle (`examples/model-editor/metamodel.model.json`, aujourd'hui `crates/ortelia-model/builtin/metamodel.model.json`). Son `app.json` est écrit à la main (ou généré par Claude).

**L'éditeur sera inclus dans Ortelia.** Le mode design (application 3, [`feuille-de-route-annuaire-design.md`](feuille-de-route-annuaire-design.md), incrément 17) s'en servira pour éditer le modèle d'une application : son `app.json`, le métamodèle, la source des types de base et ses icônes deviendront alors des ressources de l'exécutable. En attendant, ce sont des fichiers de `examples/model-editor/`. *C'est fait depuis le changement `fenetre-design` (incrément 17) : ils sont dans `crates/ortelia-service/builtin/design/` et `crates/ortelia-model/builtin/`, et `examples/model-editor/` n'existe plus.*

| Inc. | Contenu | Essai technique en début d'incrément |
|---|---|---|
| 9 | Lisibilité de l'arbre et du formulaire (terminé) | icônes, au début du second changement (`docs/essais/icones.md`) |
| 10 | Références non contenantes (terminé) | — |
| 11 | Validation et contraintes (terminé) | — |
| 12 | Sources, menus et fichiers (terminé) | boîte de choix de fichier, avant le changement `sources` (`docs/essais/boite-fichier.md`) |
| 13 | Cardinalités, champs selon le type de base et édition des contraintes (terminé) | — |
| 14 | Boîte de choix dans le modèle (terminé) | — |

Le métamodèle se compile et lit les fichiers de modèle comme des données depuis l'incrément 7 (`feuille-de-route.md`).

---

## Premier essai de l'éditeur

Le 2026-11-30, un premier `app.json`, sans une ligne de code, ouvre `annuaire.model.json` et `reseau.model.json` :
- l'arbre montre les packages, les classes, les énumérés, les types de donnée, puis les attributs, les références, les contraintes et les littéraux ;
- le formulaire suit la classe réelle de l'objet sélectionné ;
- le menu contextuel de l'arbre crée chaque genre d'objet et supprime, avec les actions de l'incrément 8 ;
- l'enregistrement fonctionne.

Le contenu prévu pour l'ancien incrément 9 (actions dans l'arbre, formulaire de la classe réelle) est donc déjà couvert. L'essai a montré ce qui manque :
- on ne distingue pas le genre d'un objet dans l'arbre ;
- la super-classe, le type d'un attribut ou d'une référence sont du texte libre : pas de liste de choix, un renommage casse les références, une suppression ne vérifie rien ;
- la version du format reste modifiable, et une borne supérieure illimitée s'affiche -1 ;
- un objet créé est vide, et le fichier édité est fixé dans `app.json`.

---

## Incrément 9 — Lisibilité de l'arbre et du formulaire (terminé)

Deux changements OpenSpec : `libelles-et-descripteurs`, puis `icones`.

**Changement `libelles-et-descripteurs`** :
- **Héritage des présentations section par section** : le libellé, la table, le formulaire et l'arbre d'une classe sont chacun pris à la classe la plus proche qui les déclare, et non plus en bloc à la classe la plus proche qui a une présentation.
- **Gabarit de libellé** : une clé de `labels`, traduite comme les autres textes, dont les attributs sont mis en forme comme dans une cellule : « Package : {name} » en français, « Package: {name} » en anglais. Il s'ajoute au libellé fait d'un seul attribut.
- **Descripteurs de propriété**, une section `features` de la présentation d'une classe, héritée attribut par attribut, à la manière des descripteurs de propriété d'EMF.Edit :
  - **champ jamais modifiable**, dans tout formulaire de la classe, déclaré ou déduit, par exemple pour la version du format d'un modèle. La modifiabilité relève de l'écran, et non du modèle ;
  - **valeur montrée par un texte** : la borne supérieure -1 reste -1 dans le fichier, mais s'affiche et se saisit `*`, dans le formulaire, l'arbre et la table.
- **`app.json` de l'éditeur** dans `examples/model-editor/`.

**Changement `icones`** :
- Essai technique, au début du changement : les icônes.
  - Format (SVG de préférence), lecture à l'ouverture comme les autres fichiers de l'application (un fichier absent ou illisible est une erreur de configuration), rendu par egui et dans les captures d'images, lisibilité en thème clair et en thème sombre.
  - Les icônes sont dessinées pour Ortelia, dans l'esprit de celles d'EMF, sans les reprendre : celles d'EMF sont sous licence EPL.
- **Icônes de l'application**, déclarées dans `app.json` : un identifiant et un fichier.
- **Icône d'un objet**, une section `icon` de la présentation de sa classe : une icône par défaut, des règles dont la première vraie remplace l'icône (une classe abstraite), et des décorations, une petite icône dans un coin pour chaque condition vraie (la cardinalité d'une propriété : une borne supérieure illimitée montre une `*`).
- **Conditions structurées**, premier sous-ensemble : comparaison d'un attribut à une valeur, valeur présente ou absente, ET, OU, NON. Ce sont des objets polymorphes par `_type_`, et non des expressions en texte, pour que le mode design puisse les éditer avec des formulaires. Elles serviront ensuite aux champs visibles ou modifiables, aux filtres et aux styles.
- **Bandeau du formulaire** : l'icône et le libellé de l'objet montré, calculés comme dans l'arbre, avec les valeurs du document ; montré par défaut.

**Fini quand** : dans l'arbre de l'éditeur, on distingue d'un coup d'œil un package, une classe, un énuméré, un attribut simple et un attribut multiple ; le formulaire montre l'objet dans son bandeau ; la version du format n'est pas modifiable ; une borne illimitée s'affiche `*`.

**Rempli** (tests sans écran) : dans l'arbre de l'éditeur, le modèle, un package, une classe, un énuméré, un type de donnée, un attribut, une référence et un littéral ont chacun leur icône, une classe abstraite la sienne, et un attribut ou une référence multiple porte la décoration `*` ; le bandeau du formulaire montre l'icône et le libellé de l'objet sélectionné, dans la langue courante ; la version du format n'est pas modifiable ; une borne illimitée s'affiche `*` (`libelles-et-descripteurs`). `app.json` passe au format 0.13 (icônes, sections `icon`, conditions structurées, clé `banner`). L'essai technique des icônes est dans `docs/essais/icones.md`. L'incrément 9 est terminé.

---

## Incrément 10 — Références non contenantes (terminé)

Contenu :
- **Références non contenantes**, au sens d'Ecore : une référence déclarée `containment: false` désigne un objet sans le contenir. Dans le métamodèle, les attributs `refersTo` (super-classe, type d'un attribut ou d'une référence, classe désignée par un attribut, type de base d'un type de donnée) deviennent des références non contenantes. Les fichiers de modèle passent au format 0.3.
- **Données inchangées dans les fichiers** :
  - une référence non contenante s'écrit par l'identifiant de sa cible (`"superClass": "Feature"`) ;
  - le Store garde un lien vers l'objet, résolu après la lecture de toutes les sources ; un identifiant introuvable donne un diagnostic ;
  - l'enregistrement écrit l'identifiant actuel de la cible : un renommage est suivi par toutes les références.
- **Types de base en objets**, comme `EString` dans le package Ecore :
  - `String`, `Int`, `Float`, `Boolean`, `Date` et `DateTime` sont des types de donnée d'une source en lecture seule, fournie avec l'éditeur ;
  - le type d'un attribut et le type de base d'un type de donnée désignent ainsi un objet `Type` : un type de base, un type de donnée ou un énuméré du modèle ;
  - un type de donnée peut toujours dériver d'un autre.
- **Choix d'une référence** : la liste des cibles possibles (objets de la classe cible et de ses sous-classes), par leur libellé et leur icône, avec une entrée vide pour une référence facultative.
- **Suppression d'un objet désigné** : une boîte nomme les objets qui le désignent et laisse l'utilisateur choisir : annuler, ou supprimer en vidant ces références, comme le `DeleteCommand` d'EMF. Une référence obligatoire vidée est signalée par la validation (incrément 11).

**Fini quand** : renommer la classe `Personne` met à jour le type de la référence `personnes` d'`Annuaire` dans le fichier enregistré ; la super-classe et le type d'un attribut se choisissent dans une liste ; supprimer une classe utilisée nomme les objets qui la désignent et laisse le choix.

Avancement, en trois changements OpenSpec :
- `references-non-contenantes` (fait) : format 0.3 des fichiers de modèle (`containment`, plus de `refersTo`) et 0.14 de `app.json` (source `readOnly`), liens et références non résolues dans le Store, résolution à l'ouverture, suppression d'une cible, écriture par l'identifiant actuel, références montrées en lecture seule ; l'éditeur a pour racine `Workspace` (`editor.model.json`) et lit les types de base en objets depuis la source en lecture seule `types-de-base` (`base-types.json`). Premier point du « Fini quand » rempli : renommer la classe `Personne` met à jour le type de la référence `personnes` dans le fichier enregistré ;
- `choix-reference` (fait) : le champ d'une référence simple est une liste des cibles (objets de la classe cible et de ses sous-classes, dans l'ordre du document, avec leur icône et leur libellé ; entrée vide pour une référence facultative ; référence non résolue marquée « (introuvable) »), modifiée et appliquée comme une valeur, changement de lien dans le journal, source de l'objet seule modifiée ; format de `app.json` inchangé. Deuxième point du « Fini quand » rempli : la super-classe et le type d'un attribut se choisissent dans une liste ;
- `suppression-designee` (fait) : la boîte de confirmation d'une suppression nomme les références qui désignent les objets supprimés (libellé de l'objet et de la propriété, dix au plus) et propose de les vider (dans la transaction de la suppression, sources des objets qui désignaient modifiées), de les garder non résolues avec leur identifiant, ou d'annuler ; une référence d'une source en lecture seule n'est jamais vidée. Troisième point du « Fini quand » rempli.

**Rempli** (tests sans écran) : renommer la classe `Personne` met à jour le type de la référence `personnes` dans le fichier enregistré (`references-non-contenantes`) ; la super-classe et le type d'un attribut se choisissent dans une liste (`choix-reference`) ; supprimer la classe `Personne` nomme la référence `personnes` qui la désigne et laisse le choix entre vider, garder et annuler (`suppression-designee`). Les fichiers de modèle passent au format 0.3, `app.json` au format 0.14. L'incrément 10 est terminé.

---

## Incrément 11 — Validation et contraintes

La validation intégrée et les contraintes déclarées dans le modèle forment un seul mécanisme : des diagnostics par objet, avec une sévérité, recalculés quand le document change et montrés au même endroit. Les règles qui valent pour tout modèle sont écrites dans Ortelia ; celles qui ne valent que pour un modèle sont des contraintes de ce modèle, écrites avec les conditions structurées de l'incrément 9, étendues. Le métamodèle déclare ainsi les siennes (bornes cohérentes, par exemple), comme toute autre application.

Pas de langage d'expressions en texte : une contrainte est un objet du modèle, descriptible par le métamodèle, éditable par des formulaires dans le mode design, vérifiée à l'ouverture contre le modèle (attribut inconnu, type incompatible) et évaluée sans analyse de texte. L'essai S2 (Rhai ou CEL) ne se fera que si un besoin de calcul de valeurs l'impose (`feuille-de-route.md`, pistes).

Deux étapes, chacune son changement OpenSpec :

**Validation intégrée**. Les règles déduites du modèle, valables pour toute application :
- valeur obligatoire absente (borne inférieure), référence obligatoire vide comprise ;
- valeur hors des limites de son type de donnée : motif (`Identifier`), `min`, `max`, `minLength`, `maxLength`. Ces facettes, lues mais aujourd'hui perdues à la compilation du modèle, sont gardées par attribut ; un motif invalide est une erreur du modèle ;
- identifiant (`identifier: true`) porté par plusieurs objets ;
- référence non contenante non résolue.

Décisions de l'exploration du 2026-12-07 :
- **Une seule source des problèmes** : les diagnostics de la lecture (valeur obligatoire absente, référence introuvable ou ambiguë) deviennent des règles de la validation. Aujourd'hui figés à l'ouverture, ils restent dans la barre des avertissements après leur correction ; la barre montre désormais les problèmes de validation, à jour à chaque révision (libellé de l'objet et de la propriété, les premiers et le nombre des autres), à côté des avertissements de la configuration. Une référence ambiguë n'est plus signalée en tant que telle : l'identifiant porté par plusieurs objets l'est sur ces objets.
- **Copie de travail validée** : les règles locales à un objet (valeur obligatoire, facettes) passent aussi sur la copie de travail du formulaire, telle qu'Appliquer l'écrirait ; les règles globales (unicité, références) restent calculées sur le document. Le cadre d'un champ dit ainsi ce que l'utilisateur vient de saisir.
- **Nouvelle résolution automatique** : à la fin de chaque transaction, s'il reste des références non résolues, le Document les résout de nouveau, hors du journal, comme à l'ouverture (le fichier écrit ne change pas). Une cible créée, recréée après une suppression qui a gardé les identifiants, ou renommée pour lever une ambiguïté, est ainsi désignée sans rouvrir l'application. Rien n'est fait quand il n'en reste aucune.
- **Affichage** :
  - une ligne du bandeau du formulaire donne le nombre de problèmes de l'objet montré, et leur liste dans une infobulle ;
  - un champ en erreur est encadré de la couleur de sa sévérité (rouge pour une erreur), son problème en infobulle ;
  - dans l'arbre, une décoration intégrée (icônes d'erreur et d'avertissement propres à Ortelia, coin bas gauche, peinte par-dessus une décoration de l'application au même coin) marque l'objet fautif et remonte à ses ancêtres, avec la sévérité la plus grave, nœuds repliés compris : l'arbre guide jusqu'à l'objet ; la même décoration, sans remontée, sur l'icône du bandeau. Format de `app.json` inchangé.
- **Forme d'un problème**, choisie pour la vue des problèmes à venir (`feuille-de-route.md`, pistes) : identité stable (objet, genre de règle, propriété facultative, position dans une liste), message par identifiant et paramètres rendu dans la langue courante, sévérité de l'énuméré `Severity` du métamodèle, ordre du document.
- La validation est mesurée sur l'annuaire de 100 000 personnes : elle ne doit pas ralentir l'édition.

Hors de ce changement : la sélection de l'objet fautif depuis la barre (avec la vue des problèmes, plus tard).

Avancement : `validation` (terminé et archivé, 2026-12-07) : règles et problèmes dans `ortelia-model` (module `validation`), facettes compilées par attribut (crate `regex`), diagnostics de lecture retirés, nouvelle résolution à la fin de chaque transaction (suspendue pendant l'ouverture), problèmes de la révision courante gardés par la présentation, nombre d'erreurs dans la barre d'état et sa boîte, bandeau et champs du formulaire (copie de travail validée), marque d'erreur dans l'arbre ; validation de 100 000 personnes en 7 ms environ. Premier et deuxième points du « Fini quand » remplis : un nom invalide et une référence obligatoire vidée par une suppression s'affichent sur l'objet fautif.

**Contraintes** :
- **conditions étendues**, ce que demandent les contraintes du métamodèle :
  - comparaison d'un attribut à un autre attribut de l'objet, et non plus seulement à une valeur (borne inférieure au plus égale à la borne supérieure) ;
  - chemins à travers les références (une condition sur l'objet désigné) et test de la classe d'un objet ;
  - unicité d'un attribut parmi les objets d'une liste (un nom parmi les classes, énumérés et types de donnée d'un package) ;
  - référence suivie de proche en proche jusqu'à revenir à l'objet (un cycle d'héritage) ;
- les définitions des conditions passent de `ortelia-config` à `ortelia-model`, puisque les fichiers de modèle s'en servent ;
- **contraintes déclarées dans le modèle** : la classe `Constraint` du métamodèle porte une condition contenue à la place de son expression en texte (fichiers de modèle au format 0.4), avec sa sévérité (`ERROR`, `WARNING`, `INFO`) et son message, une clé de libellé traduite ; évaluées avec la validation intégrée et montrées comme elle ;
- **contraintes du métamodèle** : bornes cohérentes, cycle d'héritage, unicité d'un nom de package parmi ses voisins (le nom en double d'une classe ou d'un type est déjà l'identifiant en double de la validation intégrée).

L'étape « Contraintes » est coupée en deux changements OpenSpec :
- `conditions-etendues` (fait, 2026-12-07) : les conditions passent dans `ortelia-model` (module `condition` : définitions, vérification, évaluation, erreurs situées dans la condition), chemins pointés à travers les références simples (`superClass.abstract`), conditions `CompareAttributes`, `InstanceOf`, `Unique` et `Cycle`, évaluation avec la copie de travail d'un formulaire ; `app.json` au format 0.15 ; l'éditeur décore une référence dont le type est une classe abstraite. Les conditions qui exprimeront les deux derniers points du « Fini quand » existent ;
- `contraintes` (fait, 2026-12-08) : contraintes déclarées dans les fichiers de modèle (format 0.4 : condition contenue, sévérité, message par clé de libellé, propriété facultative), compilées avec le modèle et évaluées par la validation, `Unique` compté une fois par conteneur ; trois sévérités montrées (marques, cadres, nombres par sévérité) ; `among` en objets (`app.json` au format 0.16) ; le métamodèle décrit les conditions et déclare `bornes`, `cycleHeritage`, `packageUnique` et, en avertissement, `identifiantObligatoire`.

L'incrément 11 est terminé.

**Fini quand** : dans l'éditeur, un nom invalide, une référence obligatoire vidée par une suppression, une classe super-classe d'elle-même et une borne inférieure supérieure à la borne supérieure s'affichent sur l'objet fautif, avec leur sévérité.

---

## Incrément 12 — Sources, menus et fichiers

*Redécoupé le 2026-12-08. Prévu d'abord comme « Nouveau / Ouvrir / Enregistrer sous » pour l'unique fichier de l'éditeur, l'incrément ne traitait qu'une source fichier ; une exploration l'a élargi à la forme générique d'une source.*

Une application lit plusieurs sources, qui construisent chacune une branche de l'arbre du contexte (`architecture-couches.md`, § 9) : aujourd'hui des fichiers JSON, plus tard des fichiers XML, des fichiers d'un format propre lus par un plugin, des appels REST. Certaines sont en lecture seule, d'autres sont persistées : fichier réécrit, plus tard appel REST. L'incrément donne une forme générique à une source, et la forme d'actions aux opérations sur une source (créer, ouvrir, recharger, enregistrer), placées par `app.json` dans le menu principal, le bandeau d'une table ou le menu contextuel d'une table ou d'un arbre. Dans les termes d'EMF, une source joue le rôle d'une `Resource` et le contexte celui du `ResourceSet`, à ceci près que chaque source est greffée sur une branche d'un arbre unique.

Décisions de l'exploration du 2026-12-08 :
- **Sources décrites dans `app.json`, état montré par Ortelia.** L'état d'une source (emplacement courant ; nouvelle, chargée ou en échec ; modifiée) est gardé par l'exécution et montré par des moyens intégrés. Les sources comme objets du contexte, montrées par les vues ordinaires, viendront avec le mode design, où `app.json` deviendra lui-même des données.
- **Une source par genre d'accès**, polymorphe par `_type_` : `File` (un fichier, de `format` `json`) est seul réalisé ; `Rest` et `Plugin` entreront dans le format avec leurs incréments, et la conception vérifie qu'ils s'y logeront (une source REST enregistrera par changements, que le journal du Document donne déjà). Le genre d'accès détermine les opérations possibles. `file` devient facultatif : c'est le fichier ouvert au démarrage ; sans lui, la source démarre vide. Une clé de libellé `label` nomme la source dans les boîtes.
- **Opérations sur une source**, des actions polymorphes par `_type_` comme `Create` et `Delete` :

  | Action | Effet | Désactivée si |
  |---|---|---|
  | `NewSource` | vide la branche ; pour la racine ou une référence simple, crée l'objet de tête avec ses valeurs par défaut ; la source n'a plus d'emplacement, et n'est pas modifiée tant qu'on n'y touche pas | source en lecture seule |
  | `OpenSource` | boîte de choix filtrée par l'extension du format ; le fichier est lu dans un fragment, greffé seulement si la lecture réussit (sinon boîte d'erreur, branche intacte) ; l'emplacement devient le fichier choisi | — |
  | `ReloadSource` | relit l'emplacement courant | source sans emplacement |
  | `SaveSource` | écrit à l'emplacement ; sans emplacement, comme `SaveSourceAs` | source non modifiée, ou en lecture seule |
  | `SaveSourceAs` | boîte de choix, écriture, nouvel emplacement | source en lecture seule |
  | `SaveAll` | écrit les sources modifiées (l'actuel « Fichier > Enregistrer ») ; une source sans emplacement ouvre la boîte de choix | aucune source modifiée |
  | `Quit` | ferme la fenêtre, après la boîte des modifications non enregistrées | — |

  - la source visée est nommée par la clé `source` de l'action, ou déduite de la sélection du widget qui la cite (la source dont la branche contient l'objet sélectionné, ou que cet objet tient) ; `source` est obligatoire dans le menu principal ;
  - Nouveau, Ouvrir et Recharger sur une source modifiée demandent d'abord, pour cette source, s'il faut l'enregistrer (Enregistrer, Ne pas enregistrer, Annuler) ;
  - remplacer une branche rend non résolues les références vers ses anciens objets ; la nouvelle résolution à la fin de la transaction les raccroche si le nouveau contenu porte les mêmes identifiants ;
  - l'emplacement courant de chaque source est retenu dans l'état de session et rouvert à l'ouverture suivante ; le `file` de `app.json` n'en est que la valeur par défaut, reprise avec un avertissement si le fichier retenu a disparu.
- **Les actions sont des verbes, les menus de la structure.** Une entrée de menu est contenue et polymorphe par `_type_` : `Menu` (un libellé et des entrées, donc récursif), `Item` (cite une action par son identifiant ; le libellé et le raccourci sont ceux de l'action), `Separator`, `Languages` (se déplie en liste des langues ; d'autres entrées dynamiques suivront, comme les fichiers récents d'une source). La même forme sert à la barre de menus (`window.menu`, des `Menu` au premier niveau), au bandeau d'une table et aux menus contextuels ; un `Menu` dans un bandeau est un bouton déroulant. Les entrées intégrées du menu deviennent des actions (`SaveAll`, `Quit`) ou des entrées (`Languages`) ; sans `window.menu`, le menu est celui d'aujourd'hui. `Ctrl+S` n'est plus réservé : le raccourci d'une action de la fenêtre agit partout et n'est celui d'aucune autre action ; celui d'une action d'un widget reste unique dans le widget.
- **Source modifiée** : astérisque devant le titre de la fenêtre (existant) ; entrées de menu actives ou grisées par l'applicabilité ; `*` devant le libellé du nœud de l'arbre qui tient la branche de la source (l'objet de tête d'une référence simple, l'objet qui tient une liste, la racine).
- **Boîte de choix de fichier native** (crate `rfd` : Explorateur sous Windows, portail XDG sous Linux), précédée d'un essai. La présentation émet une demande, l'interface ouvre la boîte et rend le chemin choisi ; les tests répondent sans boîte. Repli sur une boîte dessinée en egui si l'essai échoue sous Linux.
- **Valeur par défaut** (`defaultValue`) : valeur initiale posée à la création d'un objet (`Create`, objet de tête d'un Nouveau), dans la transaction de création, et écrite dans le fichier comme toute valeur. La lecture et la validation ne changent pas : un attribut absent du fichier reste absent. Elle est lue à la compilation du modèle selon le type de l'attribut ; une valeur illisible ou hors des facettes de son type est une erreur du modèle. `Model.formatVersion` a pour valeur par défaut la version courante du format des fichiers de modèle, gardée à jour par un test.

Hors de cet incrément (`feuille-de-route.md`, pistes) : vue des sources (bouton de la barre d'état et boîte, ou widget `Sources`) ; sources `Rest` et `Plugin` ; sources dynamiques ; menus des autres widgets ou des vues ; valeur par défaut au sens d'EMF.

Quatre changements OpenSpec, dans cet ordre :
1. `menus` (`app.json` au format 0.17, fait le 2026-12-08) : entrées de menu `Menu`, `Item`, `Separator` et `Languages` pour la barre de menus, le bandeau d'une table et les menus contextuels ; actions `SaveAll` et `Quit` ; menu par défaut identique à celui d'aujourd'hui ; `Ctrl+S` libre, raccourcis des actions de la fenêtre uniques ; les deux exemples réécrits, l'éditeur avec sa barre déclarée et le sous-menu « Nouveau » de ses créations ;
2. `valeurs-par-defaut` (fait le 2026-12-08) : `defaultValue` lue et vérifiée à la compilation du modèle (type et facettes), posée par l'action `Create` dans la transaction de la création, version de format par défaut d'un nouveau modèle ; formats inchangés ;
3. essai de la boîte de choix de fichier (`docs/essais/boite-fichier.md`, fait le 2026-12-08) : `rfd` 0.18 retenu (portail XDG, repli `zenity`, aucun paquet système à la compilation), boîte de l'Explorateur sous Windows, `zenity` dans WSLg, appel asynchrone attaché à la fenêtre ; le repli egui n'est pas nécessaire ;
4. `sources` (`app.json` au format 0.18, fait le 2026-12-08) : source `File` polymorphe, état d'exécution, actions de source, demande d'enregistrement par source, emplacement dans l'état de session, `*` dans l'arbre ; menu « Fichier » de l'éditeur.

**Fini quand** : dans l'éditeur, « Fichier > Nouveau modèle », le modèle de l'annuaire construit de zéro sans problème de validation, puis « Enregistrer sous » : le fichier obtenu est utilisé tel quel par l'application 1 (boucle complète). Le `*` du nœud du modèle et l'état des entrées du menu suivent les modifications.

**Rempli** (tests sans écran) : dans l'éditeur, Nouveau modèle, un package et une classe créés et nommés, puis Enregistrer sous donnent un fichier qui se compile comme modèle ; le modèle de l'annuaire, ouvert par Ouvrir un modèle… et enregistré sous un autre nom, est lu tel quel par l'annuaire, avec ses dix personnes ; le `*` du modèle dans l'arbre et l'état des entrées du menu « Fichier » suivent les modifications (`sources`). `app.json` passe au format 0.18. L'incrément 12 est terminé.

---

## Incrément 13 — Cardinalités, champs selon le type de base et édition des contraintes (terminé)

*Ajouté le 2026-12-08, après l'essai de l'éditeur terminé (incrément 12). Proposé, à valider ; les points « à trancher » le seront par l'exploration de chaque changement. Points 1 à 3 tranchés et faits le 2026-12-09.*

L'essai de l'éditeur, une fois les fichiers en place, montre trois manques : on ne voit pas dans l'arbre qu'un attribut ou une référence est obligatoire ; le formulaire d'un type de donnée propose toutes les facettes, même celles qui n'ont pas de sens pour son type de base ; une contrainte se crée, mais sa condition ne peut pas être construite dans l'éditeur.

### 1. Cardinalité d'un attribut ou d'une référence (fait)

Jusqu'à l'incrément 12, un attribut ou une référence de borne supérieure -1 ou supérieure à 1 portait la décoration `multiple` (`*`, coin bas droit) ; rien ne signalait une borne inférieure de 1 ou plus.
- Tranché le 2026-12-09 : une décoration de cardinalité, une au plus, dans le coin bas droit : aucune pour `0..1` (le cas le plus fréquent, l'arbre reste calme), `un` (un trait) pour `1`, `multiple` (`*`) pour `0..*`, `un-ou-plus` (`+`) pour `1..*`, `intervalle` (deux points joints par un tiret) pour toute autre borne (`n..m`). Des pictogrammes sans chiffres, lisibles à 9 points ; les bornes exactes se lisent dans le formulaire. Les quatre conditions s'excluent (une borne absente rend toute comparaison fausse : inférieure 0, supérieure 1) ; une borne inférieure au-delà de la supérieure n'en vérifie aucune, et la contrainte `bornes` la signale.
- Les icônes d'un attribut (une barre plate) et d'une référence (une barre plus courte avec une flèche) sont redessinées dans le même esprit, et se distinguent de la boîte à en-tête d'une classe.
- Écartés : une décoration `obligatoire` dans un autre coin (les quatre coins d'une référence auraient pu être pris : cardinalité, classe abstraite, sévérité) ; la cardinalité dans le libellé à la façon d'UML (`[0..*]`), qui demande au gabarit des morceaux conditionnels, puisqu'une borne absente du fichier n'a pas de valeur.
- Réalisé sans changement OpenSpec : seulement `examples/model-editor/app.json`, ses icônes, un test de l'éditeur et l'exigence « Icônes de l'arbre de l'éditeur » de `model-editor`. Aucun changement de format.

### 2. Champs d'un type de donnée selon son type de base (fait)

Les facettes d'un type de donnée n'ont de sens que pour certains types de base : `pattern`, `minLength` et `maxLength` pour `String` ; `min` et `max` pour `Int` et `Float` ; aucune pour `Boolean`, `Date` et `DateTime` (la validation ne contrôle pas de bornes sur une date).
- **Type de base d'un type de donnée** (tranché le 2026-12-09, changement `types-de-donnee`) : il ne peut être qu'un type de base, comme dans Ecore, où un type de donnée enveloppe un type primitif. Un type de donnée dérivé d'un type de donnée (chaîne) ou d'un énuméré est refusé à la compilation ; la condition de visibilité lit alors le type de base en un saut (`baseType.name`), sans forme de chemin nouvelle. `BaseType` passe de `editor.model.json` au métamodèle et devient la cible de `DataType.baseType` : la liste de l'éditeur ne propose que les six types de base. Fichiers de modèle au format 0.5.
- **Visibilité d'un élément de formulaire** (fait le 2026-12-09, changement `visibilite-champs`) : un `Field`, un `Group`, un `Separator` ou un `Text` d'un formulaire reçoit une condition facultative `visible` (conditions structurées de l'incrément 11), vérifiée contre la classe de la présentation et évaluée sur l'objet montré avec sa copie de travail : changer le type de base dans le formulaire montre ou masque les champs aussitôt, avant Appliquer. Sans objet montré, un élément qui a une condition est masqué. Un élément masqué ne prend pas de place dans la grille. `app.json` passe au format 0.19.
- **Formulaire du type de donnée de l'éditeur** déclaré dans son `app.json` : nom, type de base, groupe « Chaîne » (`pattern`, `minLength`, `maxLength`) si le type de base est `String`, groupe « Nombre » (`min`, `max`) s'il est `Int` ou `Float`.
- Tranché le 2026-12-09 : la visibilité ne touche jamais aux données ; la valeur d'une facette masquée reste et s'écrit. Chaque groupe reste visible tant qu'une de ses facettes a une valeur (des `IsSet` dans sa condition) : une valeur sans objet ne disparaît pas de la vue. Cinq contraintes `WARNING` du métamodèle (`facetteMotif`, `facetteLongueurMin`, `facetteLongueurMax`, `facetteMin`, `facetteMax`) signalent une facette sans objet pour le type de base ; la compilation d'un modèle ne la refuse pas.

### 3. Édition d'une contrainte (fait)

Une contrainte (`Constraint`) contient une condition (`condition`, une `Condition` abstraite) ; `And` et `Or` en contiennent une liste, `Not` une seule, `Unique` des `Among`. Jusqu'ici, l'éditeur montrait et validait ces objets (incrément 11), mais n'en créait aucun.
- **Tranché le 2026-12-09, changement `edition-contenu`** : l'arbre s'arrête aux contraintes ; la condition se construit dans le formulaire de la contrainte. Une première piste, une action `Create` par référence d'un type abstrait qui proposerait ses sous-classes concrètes dans un sous-menu de l'arbre, est abandonnée : elle aurait mis chaque condition dans l'arbre et demandé une action par référence.
- **Champ de contenu** (mécanisme général, pas propre aux conditions) : un champ d'un formulaire peut désigner une référence de contenance ; son contenu s'y montre en lignes compactes, en retrait de leur profondeur. Chaque ligne a la liste des classes de son objet (type de la référence et sous-classes concrètes), les champs du formulaire de sa classe, et ses boutons (monter, descendre, retirer) ; une liste se termine par un bouton d'ajout. Le contenu est copié au premier changement et remplace la branche à Appliquer, dans la même transaction que les valeurs ; Annuler l'abandonne.
- **Remplacer une condition** par une autre d'un autre genre : changer la classe d'une ligne garde ce que la nouvelle classe sait porter (une `Compare` qui devient `IsSet` garde son chemin, un `Or` qui devient `And` garde ses conditions) ou enveloppe l'objet (une `Compare` qui devient `Not` passe sous lui).
- **Ordre d'une liste** : propriété `ordered` d'une référence du modèle, `true` par défaut comme dans Ecore ; les boutons monter et descendre ne sont proposés que pour une liste ordonnée. Fichiers de modèle au format 0.6, `app.json` au format 0.20.
- **Champs d'une condition** : `path` et `other` restent du texte libre, contrôlé par la validation du modèle ; `op` est une liste (énuméré `CompareOp`, libellés `=`, `≠`…) ; `value` reste du texte. Le `feature` d'une contrainte a disparu : les propriétés qui montrent son problème se déduisent des chemins de sa condition (`bornes` encadre la borne inférieure et la borne supérieure).
- **Message d'une contrainte** : une clé de libellé de l'application qui utilise le modèle ; l'éditeur ne connaît pas ses libellés et la montre comme du texte.

Hors de cet incrément : éditer `app.json` (mode design, application 3) ; un langage d'expressions pour les conditions (essai S2, pistes).

Découpage : le point 1 est fait sans changement OpenSpec (configuration de l'éditeur seulement) ; trois changements OpenSpec : `types-de-donnee` (fait : type de base d'un type de donnée limité aux types de base, `BaseType` dans le métamodèle, fichiers de modèle au format 0.5) ; `visibilite-champs` (fait : condition `visible` des éléments de formulaire, `app.json` 0.19, formulaire du type de donnée de l'éditeur, contraintes des facettes) ; puis `edition-contenu` (fait : champ de contenu en lignes dans un formulaire, `ordered` d'une référence, formulaire d'une contrainte dans l'éditeur, fichiers de modèle au format 0.6 et `app.json` au format 0.20).

**Fini quand** : dans l'éditeur, un attribut obligatoire et une référence multiple se reconnaissent dans l'arbre ; le formulaire d'un type de donnée de base `String` montre `pattern`, `minLength` et `maxLength` et masque `min` et `max`, et inversement pour un `Int`, dès que le type de base change ; la contrainte `bornes` du métamodèle (ou une contrainte de même forme sur une classe de l'annuaire) se construit entièrement dans l'éditeur, condition comprise, sans problème de validation, et le fichier enregistré se compile.

## Incrément 14 — Boîte de choix dans le modèle (fait)

*Ajouté le 2026-12-09, après l'essai du formulaire d'une contrainte (`edition-contenu`) ; exploré, puis réalisé le 2026-12-10 en un changement OpenSpec, `boite-de-choix`.*

Le chemin d'une condition (`path`, `other`) se tapait en texte libre, contrôlé seulement par la validation : il fallait connaître par cœur les noms des propriétés, celles des super-classes et celles des classes atteintes par une référence. La classe d'un `InstanceOf`, le type d'une référence ou une super-classe se choisissaient dans une longue liste à plat de toutes les classes du modèle.

Tranché à l'exploration :
- **Un mécanisme général, pas propre à l'éditeur.** Un champ peut ouvrir une boîte de choix qui montre, dans un arbre, des objets du document à partir d'un objet source ; les classes qu'on peut y choisir sont données en paramètre, et la réponse revient au champ comme une saisie.
- **La structure de l'arbre vient de `app.json`**, par des jeux de présentations nommés (`presentationSets`) : un jeu dérive d'un autre (`extends`, le jeu par défaut sinon) et ne redéclare que ce qui change, ici les enfants de l'arbre. Un enfant d'arbre désigne ses objets par un chemin (`path`), qui peut traverser des références simples, se dérouler à la place de l'objet atteint (`inline`) et n'être suivi que si une condition est vraie (`when`). L'arbre de la fenêtre garde ses seuls enfants de contenance.
- **Des sélecteurs** (`choosers`), cités par les descripteurs de propriété (`chooser`) : source (`.`, `..` ou un chemin absolu), jeu de l'arbre, classes choisissables, forme de la réponse (`Path`, le chemin pointé des identifiants des lignes ; `Objects`, l'objet choisi, pour une référence non contenante simple).
- **La boîte** s'ouvre par un bouton `…` après le widget du champ, dans le formulaire comme dans une ligne de contenu. La valeur actuelle y est dépliée et sélectionnée ; « Choisir » ou un double-clic écrit la réponse dans la copie de travail ou le brouillon ; Annuler ne change rien. La saisie libre reste possible.
- **Dans l'éditeur**, trois jeux : `choix-propriete` (les propriétés d'une classe, celles de ses super-classes déroulées en tête, et celles de la cible d'une référence simple), `choix-propriete-directe` (sans dépliage des références, pour `Unique` et `Cycle`), `choix-classe` (les packages et leurs classes). Un attribut ou une référence est choisi par son nom : le métamodèle déclare `Feature.name` identifiant.
- `app.json` passe au format 0.21 (la clé `reference` d'un enfant d'arbre devient `path`).

Hors de cet incrément : la sélection multiple et l'édition d'une référence non contenante multiple ; un champ de recherche dans la boîte ; les enfants par chemin dans un arbre de la fenêtre ; le choix du `reference` d'un `Among` (sa classe n'est pas connue par la contrainte) et celui du type d'un attribut (la liste reste).

**Fini quand** : dans l'éditeur, le chemin d'une condition se choisit dans un arbre qui part de la classe de la contrainte, avec ses propriétés héritées, et où une référence simple se déplie vers les propriétés de sa classe cible ; le choix donne le chemin pointé (`superClass.abstract`) ; la classe d'un `InstanceOf`, le type d'une référence et la super-classe d'une classe se choisissent dans l'arbre des packages du modèle ; la saisie libre reste possible.

**Rempli** (tests sans écran) : sur une copie de `examples` dont la source `modele` lit le métamodèle, le chemin `pattern` choisi dans la boîte pour la comparaison de `facetteMotif`, appliqué et enregistré, est écrit dans le fichier, qui se compile ; la super-classe `Annuaire` de `Personne` se choisit dans l'arbre des packages, où un package n'est pas choisissable. L'incrément 14 est terminé.

**Test manuel** (2026-12-10) : à sa demande, un chemin ne se saisit plus, il se choisit (descripteur `editable: false` qui garde le bouton actif). Ses autres retours, les comparaisons selon le type de l'attribut désigné (opérateurs, widget de la valeur, même type des deux chemins d'une comparaison d'attributs), vont à l'incrément 15 (application 3). Ils sont traités par le changement `comparaisons-typees` (2026-12-11).

## Piste — Cibles d'un brouillon gardées par objet

*Ajouté le 2026-12-09, après la revue du changement `edition-contenu`. Sans effet dans l'éditeur de modèles : à reprendre quand un contenu édité dans un formulaire désignera des objets du document dans une autre application.*

Le brouillon d'un champ de contenu a son propre `Store` : une référence non contenante d'une ligne vers un objet du document n'y est que l'identifiant de la cible, relié de nouveau à Appliquer. D'où trois limites :
- une condition qui traverse une telle référence (`class.abstract`, dans une condition `visible` ou une contrainte) n'a pas de valeur sur une ligne avant Appliquer : la visibilité des champs de la ligne et sa validation peuvent être fausses jusque-là ;
- une cible renommée avant Appliquer, ou dont l'identifiant devient porté par un second objet, n'est plus retrouvée : la référence reste non résolue après Appliquer ; une cible sans identifiant ne survit pas à la copie ;
- un objet du contenu renommé par une ligne n'est plus désigné par les références qui le visaient (d'ailleurs ou du brouillon même).

Correction envisagée : le brouillon garde, à côté de son `Store`, une table des liens vers les objets du document (objet du brouillon et référence vers l'`ObjectId` de la cible), posée à la copie et au choix d'une cible, et `Draft::into_fragment` la rend au `Fragment` pour qu'Appliquer relie ces liens par objet et non par identifiant. Le lien suit alors un renommage et n'est plus ambigu, et la table des identifiants que le formulaire tient pour retrouver les cibles d'un brouillon (`Store::designations`, une fois par révision) disparaît. Pour que les conditions traversent ces liens, l'évaluateur (`condition::Evaluator`) devrait lire dans deux `Store`, celui du brouillon et celui du document. Le suivi des renommages d'objets du contenu demanderait en plus une table des anciens objets vers les nouveaux. Un changement OpenSpec à part, avec un delta de `form-contents`.

## Piste — Brouillon revenu à l'état du document

*Ajouté le 2026-12-09, après la revue du changement `edition-contenu`.*

Un brouillon de contenu compte comme une modification dès qu'il existe : si l'utilisateur défait à la main ce qu'il a changé (retire la ligne qu'il venait d'ajouter, remet l'ancienne valeur), le formulaire reste modifié, Appliquer reste actif et la boîte « Modifications non appliquées » s'ouvre quand la sélection change. Appliquer écrit alors une branche identique, dans une transaction qui rend la source modifiée. La copie de travail des valeurs n'a pas ce défaut : une valeur remise à l'identique sort de la copie.

Correction envisagée : comparer le brouillon à la branche du document (mêmes classes, mêmes valeurs, mêmes cibles, même ordre, profondeur comprise) après chaque intention qui le change, et l'abandonner s'il est identique. La comparaison parcourt le contenu, petit dans les usages visés ; une empreinte gardée à la copie l'éviterait sur un gros contenu. À faire avec un delta de `form-contents`.
