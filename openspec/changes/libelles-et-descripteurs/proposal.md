# Proposition : libellés et descripteurs

## Why

Un premier `app.json` de l'éditeur de modèles, écrit sans une ligne de code, ouvre les fichiers de modèle, montre leur arbre et le formulaire de l'objet sélectionné. L'essai a montré qu'il est difficile à lire et trop permissif :
- dans l'arbre, rien ne distingue un package d'une classe ou d'un attribut : chaque nœud ne montre que son nom ;
- une présentation déclarée pour une sous-classe fait perdre tout ce que déclare la classe mère : `Enum`, qui déclare ses enfants dans l'arbre, perdait le libellé déclaré pour `Type`, et il a fallu le répéter ;
- la version du format d'un modèle se modifie comme n'importe quel champ ;
- une borne supérieure illimitée s'affiche `-1` au lieu de `*`.

Ce changement est le premier des deux de l'**incrément 9** de `docs/feuille-de-route-editeur-modeles.md` (« Lisibilité de l'arbre et du formulaire ») ; le second, `icones`, apportera les icônes, les conditions et le bandeau du formulaire. Il remplit la part du critère « Fini quand » qui ne demande pas d'icône : la version du format n'est pas modifiable, une borne illimitée s'affiche `*`, et le libellé d'un nœud dit déjà son genre (« Package : annuaire »). Le reste du critère, distinguer d'un coup d'œil un attribut simple d'un attribut multiple et montrer l'objet dans le bandeau du formulaire, revient au changement `icones`.

## What Changes

- **`app.json` au format 0.12** (**BREAKING** : le format 0.11 est refusé, sans migration, comme à chaque version).
- **Héritage des présentations section par section** : le libellé (`label`), la table (`table`), le formulaire (`form`) et l'arbre (`tree`) d'une classe sont chacun pris à la classe la plus proche, elle-même puis ses classes mères, qui déclare cette section. Jusqu'ici, la présentation de la classe la plus proche qui en avait une s'appliquait en bloc, même si elle ne déclarait pas la section cherchée.
- **Gabarit de libellé** : le libellé d'une présentation déclare soit un attribut (`path`, comme aujourd'hui), soit un gabarit (`text`), une clé de `labels` dont le texte cite des attributs entre accolades : `Package : {name}` en français, `Package: {name}` en anglais.
  - chaque attribut cité est mis en forme comme dans une cellule de table, dans la langue courante ;
  - un attribut sans valeur donne un texte vide ; si aucun attribut cité n'a de valeur, le libellé est celui de la classe, comme pour `path` ;
  - `{{` et `}}` écrivent une accolade ;
  - le gabarit est vérifié à l'ouverture dans chaque langue où il a un texte : attribut inconnu, booléen, ou accolade seule sont des erreurs de configuration.
- **Descripteurs de propriété** : une section `features` de la présentation d'une classe, une entrée par attribut (`path`), à la manière des descripteurs de propriété d'EMF.Edit. Une classe prend, pour chaque attribut, l'entrée de la classe la plus proche qui le décrit. Une entrée déclare :
  - `editable: false` : le champ de cet attribut est grisé dans tout formulaire de la classe, déclaré ou déduit du modèle, même quand un objet est montré ;
  - `values` : des valeurs stockées montrées par un texte, chacune une valeur dans sa forme canonique (`-1`) et une clé de `labels` (`borne.illimitee`, de texte `*`) ; pour un entier, un décimal, une date ou une date-heure. Le texte remplace la valeur dans une cellule de table, dans un champ du formulaire et dans un libellé ; saisir ce texte dans un champ donne la valeur. Le tri et les comparaisons voient la valeur stockée.
- **Valeurs canoniques** (`ortelia-model`) : la lecture d'une valeur écrite en texte selon le type d'un attribut, faite aujourd'hui par le constructeur pour les fichiers de données, devient une fonction publique. Les descripteurs s'en servent, puis les conditions du changement `icones` et les valeurs par défaut de l'incrément 11.
- **Libellés** : la clé d'un gabarit et la clé du texte d'une valeur sont des clés libres, signalées si elles manquent dans la langue courante et jamais signalées comme ne désignant rien.
- **Éditeur de modèles** (`examples/model-editor/app.json`, nouveau, format 0.12) :
  - le modèle de l'application est le métamodèle (`metamodel.model.json`, déjà présent) ; la source est le modèle de l'annuaire, `../annuaire/annuaire.model.json`, que l'éditeur édite directement ;
  - un arbre à gauche, avec les gabarits `Package : {name}`, `Classe : {name}`, `Attribut {name} : {type}`, `Référence {name} : {type}`… et leurs textes anglais ; le formulaire de l'objet sélectionné à droite ;
  - un menu contextuel de l'arbre pour créer chaque genre d'objet et supprimer ;
  - la version du format non modifiable, et la borne supérieure `-1` montrée `*`.
- **Schémas** : `schemas/app.schema.json` régénéré.
- **Captures** : une nouvelle capture de l'éditeur de modèles.
- **Documents** : `CLAUDE.md`, `docs/architecture-couches.md` (héritage des présentations, gabarits, descripteurs), `docs/feuille-de-route-editeur-modeles.md`.

### Hors périmètre

- **Les icônes, les conditions et le bandeau du formulaire** : changement `icones`, le second de l'incrément 9.
- **Les références non contenantes** et les listes de choix de la super-classe ou du type d'un attribut : incrément 10. Le type d'un attribut reste un texte libre.
- **Les valeurs par défaut** d'un objet créé (`defaultValue`), **la validation**, et Nouveau / Ouvrir / Enregistrer sous : incrément 11. Une borne absente du fichier reste sans valeur : le gabarit de l'éditeur ne montre donc pas les bornes, que les décorations du changement `icones` feront voir.
- **Des descripteurs pour d'autres réglages** : le format d'une date et l'alignement restent des options de la colonne et du champ ; les cibles d'une référence viendront à l'incrément 10.
- **La modifiabilité selon une condition**, et un `editable` posé sur un seul champ d'un formulaire.
- **Un texte pour une valeur absente**, et des valeurs montrées par un texte pour un texte, un booléen ou un énuméré : un énuméré a déjà les libellés de ses littéraux.
- **La table et l'arbre enrichis** (filtres, styles, colonnes masquées) : hors de la feuille de route de l'éditeur.

## Capabilities

### New Capabilities
- `class-presentations` : la présentation d'une classe et son application aux objets. Elle couvre :
  - l'héritage section par section du libellé, de la table, du formulaire et de l'arbre ;
  - les descripteurs de propriété : entrée héritée attribut par attribut, champ non modifiable, valeurs montrées par un texte dans les cellules, les champs et les libellés, et relues à la saisie.
- `model-editor` : l'application de l'éditeur de modèles (`examples/model-editor`) : ouverture sur le modèle de l'annuaire, arbre et libellés, formulaire de la classe réelle, actions de création et de suppression, champs non modifiables et bornes, enregistrement relu.

### Modified Capabilities
- `app-config` : format 0.12 ; clés `label` (`path` ou `text`) et `features` d'une présentation ; vérification d'un gabarit dans chaque langue et des descripteurs ; vérification des actions d'un arbre avec la section `tree` héritée.
- `config-schemas` : le schéma de `app.json` décrit le libellé à `path` ou `text` et la section `features`.
- `object-labels` : libellé pris à la classe la plus proche qui déclare un `label` ; gabarit ; repli sur le libellé de la classe ; valeurs montrées par un texte.
- `labels` : clés libres d'un gabarit et du texte d'une valeur ; libellés manquants signalés ; libellés des littéraux des attributs d'un gabarit dans un arbre.
- `table-view` : colonnes prises à la classe la plus proche qui déclare une table.
- `tree-view` : enfants pris à la classe la plus proche qui déclare un arbre.
- `form-view` : formulaire pris à la classe la plus proche qui déclare un formulaire.
- `form-editing` : champ non modifiable.
- `ui-snapshots` : capture de l'éditeur de modèles.

## Impact

- `ortelia-model` : fonction publique de lecture d'une valeur canonique, partagée avec le constructeur.
- `ortelia-config` :
  - `LabelDef` (`path` ou `text`), `FeatureDef` et `PresentationDef::features` ;
  - vérification des gabarits dans chaque langue et des descripteurs, nouvelles erreurs ;
  - recherche d'une section par classe à la place de la présentation la plus proche (`presentation_of`) ;
  - `APP_FORMAT_VERSION` passe à `0.12`.
- `ortelia-presentation` :
  - module `object_label` : règle de gabarit, section héritée ;
  - format des valeurs : textes des valeurs décrites, à l'affichage et à la lecture ;
  - table, arbre et formulaire : sections héritées ; formulaire : champ non modifiable ;
  - libellés manquants et clés citées.
- `ortelia-ui-egui` : champ grisé quand son descripteur l'interdit ; aucune nouvelle dépendance.
- Tests :
  - configuration : un test par erreur nouvelle ;
  - présentation : héritage des sections, gabarits, descripteurs (cellule, champ, libellé, saisie), libellés manquants ;
  - egui_kittest : champ non modifiable, saisie de `*` ;
  - éditeur de modèles de bout en bout, sur une copie dans un dossier temporaire pour l'enregistrement ;
  - capture nouvelle ; textes `app.json` des tests au format 0.12.
- Fichiers : `examples/annuaire/app.json` (format 0.12), `examples/model-editor/app.json`, `schemas/app.schema.json`, captures de `crates/ortelia-ui-egui/tests/snapshots/`.
- Documents : `CLAUDE.md`, `docs/architecture-couches.md`, `docs/feuille-de-route-editeur-modeles.md`.
