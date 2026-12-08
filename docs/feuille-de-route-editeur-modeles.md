# Feuille de route — Application 2 « Éditeur de modèles »

*2026-11-24, renumérotée le 2026-11-29 : le widget arbre passe à l'incrément 6 de l'annuaire, les contraintes à la fin ; renumérotée le 2026-11-30 (incréments 9 à 11) : le métamodèle décrit avec lui-même (incrément 7) et l'ajout et la suppression de personnes dans l'annuaire (incrément 8) passent avant ; redécoupée le 2026-12-02 (incréments 9 à 12) après l'essai d'un premier `app.json` de l'éditeur ; réordonnée le 2026-12-07 : la validation et les contraintes (incrément 11) passent avant les fichiers (incrément 12), et les contraintes s'écrivent avec les conditions structurées, sans langage d'expressions (l'essai S2 passe aux pistes). Proposé, à valider. Vue d'ensemble et principes : [`feuille-de-route.md`](feuille-de-route.md).*

Ses données sont des fichiers de modèle ; son modèle est le métamodèle (`examples/model-editor/metamodel.model.json`). Son `app.json` est écrit à la main (ou généré par Claude).

**L'éditeur sera inclus dans Ortelia.** Le mode design (`feuille-de-route.md`, pistes) s'en servira pour éditer le modèle d'une application : son `app.json`, le métamodèle, la source des types de base et ses icônes deviendront alors des ressources de l'exécutable. En attendant, ce sont des fichiers de `examples/model-editor/`.

| Inc. | Contenu | Essai technique en début d'incrément |
|---|---|---|
| 9 | Lisibilité de l'arbre et du formulaire (terminé) | icônes, au début du second changement (`docs/essais/icones.md`) |
| 10 | Références non contenantes (terminé) | — |
| 11 | Validation et contraintes (terminé) | — |
| 12 | Fichiers | — |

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

## Incrément 12 — Fichiers

Contenu :
- Nouveau / Ouvrir / Enregistrer sous : le fichier de données est choisi par l'utilisateur, et non plus fixé dans `app.json`.
- Un objet créé reçoit ses valeurs par défaut (`defaultValue`) ; un nouveau modèle reçoit sa version de format.

**Fini quand** : un modèle créé de zéro dans l'éditeur, sans diagnostic de validation, est utilisé tel quel par l'application 1 (boucle complète).
