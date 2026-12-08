# Proposition : valeurs par défaut

## Why

Un objet créé par une action `Create` naît sans aucune valeur, même quand son modèle déclare une valeur par défaut (`defaultValue`) : dans l'éditeur de modèles, une classe créée n'a pas `abstract` à `false`, un attribut créé n'a pas ses bornes 0 et 1, une contrainte créée n'a pas sa sévérité `ERROR`. La clé `defaultValue` est lue dans les fichiers de modèle depuis le début, mais n'est ni vérifiée ni utilisée : une valeur fausse passe inaperçue. Le changement `sources`, qui suit dans l'incrément 12 (`docs/feuille-de-route-editeur-modeles.md`, « Sources, menus et fichiers »), créera l'objet de tête d'une source nouvelle (« Nouveau modèle ») : il lui faudra des valeurs initiales, à commencer par la version du format d'un modèle neuf.

C'est le deuxième des quatre changements de l'incrément 12, après `menus`. Il prépare son critère « Fini quand » : dans l'éditeur, le modèle de l'annuaire construit de zéro sans problème de validation, puis enregistré et utilisé tel quel par l'application 1.

## What Changes

- **Valeur initiale, pas valeur implicite.** La valeur par défaut d'un attribut est la valeur posée à la création d'un objet par l'utilisateur (action `Create`), dans la transaction de la création, puis enregistrée comme toute valeur. Ce n'est pas le sens d'EMF : la lecture d'un fichier, la validation et l'écriture ne changent pas ; un attribut absent du fichier reste sans valeur, et un objet lu ne reçoit aucune valeur par défaut.
- **Valeur vérifiée à la compilation du modèle.** `defaultValue` est lue dans la forme des fichiers de données, selon le type de l'attribut (texte, nombre écrit avec un point, `true` ou `false`, date ISO 8601, instant RFC 3339, nom d'un littéral). Une valeur illisible pour le type, ou qui ne respecte pas les facettes de son type de donnée (motif, bornes, longueurs), est une erreur du modèle, qui cite la classe, l'attribut, la valeur et le type. Le format des fichiers de modèle ne change pas (0.4) : la clé existe déjà.
- **Posée à la création.** Une action `Create` crée l'objet puis lui donne, dans la même transaction, la valeur par défaut de chaque attribut de sa classe qui en déclare une, attributs hérités compris. Les autres attributs restent sans valeur. Le formulaire, la table, l'arbre et la validation montrent l'objet créé avec ces valeurs ; l'enregistrement les écrit.
- **Version du format d'un modèle neuf.** L'attribut `formatVersion` de la classe `Model` du métamodèle a pour valeur par défaut la version courante du format des fichiers de modèle (`0.4`). Un test vérifie qu'elle reste égale à la version qu'Ortelia lit, et échoue au prochain changement de format tant qu'elle n'a pas suivi.
- **Éditeur de modèles.** Les valeurs par défaut déjà déclarées par le métamodèle prennent effet : une classe créée a `abstract` à `false`, un attribut ou une référence créé ses bornes `0` et `1`, un attribut créé `identifier` à `false`, une référence créée `containment` à `true`, une contrainte créée la sévérité `ERROR`. Elles sont écrites dans le fichier du modèle à l'enregistrement.

## Capabilities

### New Capabilities
- `default-values` : valeur par défaut d'un attribut, lue et vérifiée à la compilation du modèle, posée sur un objet créé par l'utilisateur dans la transaction de la création ; version du format d'un modèle neuf dans le métamodèle.

### Modified Capabilities
- `actions` : « Objet créé » : l'objet créé par une action `Create` reçoit les valeurs par défaut de sa classe, dans la même transaction, au lieu de naître sans aucune valeur.
- `model-editor` : nouvelle exigence « Valeurs par défaut de l'éditeur de modèles » : les objets créés dans l'éditeur (classe, attribut, référence, contrainte) reçoivent les valeurs par défaut du métamodèle, écrites à l'enregistrement.

## Impact

- `ortelia-model` : compilation des valeurs par défaut (`Attribute::default_value`), nouvelle erreur du modèle (message dans `model.ftl`, français et anglais, et exemple dans `message::samples()`), contrôle des facettes partagé avec la validation, méthode du document qui pose les valeurs par défaut d'un objet dans une transaction.
- `ortelia-presentation` : exécution de l'action `Create` ; tests des actions et de l'éditeur de modèles.
- `examples/model-editor/metamodel.model.json` : valeur par défaut de `Model.formatVersion` ; test de `ortelia-model` qui la garde égale à la version du format.
- Aucun changement de format : `app.json` reste en 0.17, les fichiers de modèle en 0.4, et les JSON Schema ne changent pas.
- Documents : `docs/architecture-couches.md` (décisions), `CLAUDE.md`, `docs/feuille-de-route-editeur-modeles.md`.

**Hors périmètre** :
- la valeur par défaut au sens d'EMF (attribut absent qui vaut sa valeur par défaut, non écrit quand il lui est égal ; piste de `docs/feuille-de-route.md`) ;
- l'objet de tête d'une source nouvelle (« Nouveau modèle ») et ses valeurs, qui viendront avec le changement `sources` par la même méthode du document ;
- la valeur par défaut d'une référence, et les valeurs initiales calculées (date du jour, numéro suivant) ;
- la vérification, dans l'éditeur de modèles, qu'une `defaultValue` saisie est lisible pour le type de son attribut (contrainte du métamodèle).
