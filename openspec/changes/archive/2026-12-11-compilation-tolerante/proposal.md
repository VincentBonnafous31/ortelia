# Proposition : le modèle édité compris par Ortelia, compilation tolérante

## Why

L'éditeur de modèles édite un fichier de modèle comme des données, mais Ortelia ne compile pas le modèle qu'il édite : une propriété en double dans une classe, un attribut multivalué ou le chemin d'une condition qui ne désigne aucun attribut ne se découvrent qu'à l'ouverture de l'application qui utilise ce modèle, et une seule erreur à la fois, car la compilation s'arrête à la première. C'est le premier changement de l'incrément 15 de l'application 3 (`docs/feuille-de-route-annuaire-design.md`, « Le modèle compris pendant l'édition ») : il donne à Ortelia le code de son propre métamodèle, dont se serviront les comparaisons typées (changement suivant, `comparaisons-typees`), la vue des problèmes (`vue-problemes`), puis le mode design, qui recompilera les modèles d'une application pour son aperçu.

## What Changes

- **Métamodèle intégré à Ortelia** : le métamodèle (`examples/model-editor/metamodel.model.json`) est inclus dans l'exécutable par `ortelia-model` ; le fichier reste à sa place, et sera déplacé avec le reste de l'éditeur à l'incrément 17. Une application le cite dans `model.files` par le nom réservé `ortelia:metamodel`. Le package `ortelia` est réservé : un fichier de modèle d'une application qui le déclare est refusé.
- **Modèle reconnu par l'identité de sa classe**, comme EMF reconnaît un `EPackage` par son type : tout objet du document dont la classe est la classe `Model` du métamodèle intégré, ou une de ses sous-classes, est un modèle d'Ortelia. Aucune déclaration n'est ajoutée à `app.json`.
- **Compilation tolérante** : la compilation d'un modèle continue après une erreur, rend toutes les erreurs, chacune avec son fichier, et un modèle partiel dont les éléments fautifs sont écartés (attribut au type inconnu omis, super-classe inconnue ignorée, cycle d'héritage coupé, contrainte fautive omise…). Le modèle partiel ne sert qu'à l'analyse, jamais à exécuter une application : une application dont le modèle a une erreur ne s'ouvre toujours pas.
- **Boîte d'ouverture** : une application dont le modèle a plusieurs erreurs les cite toutes, et non plus la première seulement.
- **Modèle édité recompilé à chaque révision** : les modèles reconnus dans le document sont compilés ensemble, à l'ouverture puis à chaque nouvelle révision (jamais pendant la frappe, ni sur la copie de travail d'un formulaire : les erreurs apparaissent après Appliquer).
- **Erreurs de compilation situées** : chaque erreur est rattachée à l'objet fautif du document et, si elle en a une, à sa propriété (le chemin d'une condition sur la condition elle-même), et montrée comme un problème de validation, de sévérité erreur : cadre du champ, marque dans l'arbre, bandeau, barre d'état, boîte des problèmes.
- **La validation l'emporte** : une erreur de compilation n'est pas montrée quand la validation signale déjà un problème sur le même objet et la même propriété (référence non résolue, identifiant en double, valeur obligatoire, contraintes `cycleHeritage` et `bornes` du métamodèle). Un champ n'est jamais encadré deux fois pour la même faute.
- **Rien ne bloque** : comme la validation, une erreur de compilation n'empêche ni Appliquer, ni la création, ni la suppression, ni l'enregistrement.

## Capabilities

### New Capabilities

- `model-analysis` : les modèles d'Ortelia contenus dans le document d'une application, reconnus par leur classe, recompilés à chaque révision ; erreurs de compilation situées sur les objets et les propriétés, montrées comme des problèmes, masquées par un problème de validation de même objet et même propriété ; modèle partiel disponible pour l'analyse.

### Modified Capabilities

- `metamodel` : compilation tolérante (toutes les erreurs, modèle partiel) ; métamodèle intégré à Ortelia, de nom réservé `ortelia:metamodel`, et package `ortelia` réservé.
- `app-config` : `model.files` accepte le nom réservé `ortelia:metamodel`.
- `app-launch` : la boîte d'ouverture cite toutes les erreurs du modèle.
- `model-editor` : l'éditeur cite le métamodèle intégré ; erreurs de compilation du modèle édité signalées dans l'éditeur.

## Impact

- `ortelia-model` : compilation (`metamodel/compile.rs` : passes qui continuent après une erreur, erreurs rassemblées et situées par leur position dans les fichiers, modèle partiel ; classes venues du métamodèle intégré reconnues ; package `ortelia` réservé), chargement (`Model::load` : toutes les erreurs, modèle intégré), métamodèle inclus (`include_str!`), nouveau module d'analyse (modèles du document reconnus par leur classe, convertis directement en fichiers de modèle en écartant les éléments incomplets, compilés, erreurs rattachées aux objets), genre de problème pour une erreur de compilation ajouté par la validation (`validation`), nouvelles erreurs et leurs messages (`model.ftl`, français et anglais, exemples de `message::samples()`).
- `ortelia-service` : nom réservé dans `model.files` à l'ouverture ; erreurs d'ouverture du modèle au pluriel.
- `ortelia-presentation` : analyse à chaque révision avec la validation, modèle partiel de la révision gardé ; les problèmes de compilation suivent les chemins des problèmes de validation (bandeau, champ, arbre, barre d'état, boîte).
- `examples/model-editor/app.json` cite `ortelia:metamodel` à la place de `metamodel.model.json`.
- Documentation : `CLAUDE.md` (métamodèle intégré, éditeur), `docs/feuille-de-route-annuaire-design.md` (incrément 15).
- Aucun changement de format : `app.json` reste au format 0.21, les fichiers de modèle au format 0.6 ; aucune interface nouvelle.

Hors périmètre : les comparaisons typées (`comparaisons-typees`) ; la vue des problèmes en table (`vue-problemes`, document dérivé) ; les imports entre fichiers de modèle, les noms qualifiés et les identifiants qualifiés par le contenant (incrément 16) ; l'aperçu d'une application recompilée et la règle « erreur critique : l'aperçu garde son dernier état valide » (posée ici, appliquée à partir de l'incrément 17) ; la compilation de la copie de travail d'un formulaire ; l'inclusion du reste de l'éditeur dans l'exécutable (`app.json`, types de base, icônes : incrément 17).

Critère « Fini quand » de l'incrément 15 servi par ce changement : dans l'éditeur, après Appliquer, une erreur de compilation du modèle édité encadre le champ fautif (par exemple une propriété déclarée deux fois dans une classe, ou le chemin d'une condition qui ne désigne pas un attribut ; un cycle d'héritage reste signalé par la contrainte `cycleHeritage`, la validation l'emportant). L'autre critère, la valeur comparée choisie selon le type, revient à `comparaisons-typees`.
