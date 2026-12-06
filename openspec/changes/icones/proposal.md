# Proposition : icônes

## Why

Depuis le changement `libelles-et-descripteurs`, le libellé d'un nœud de l'éditeur de modèles dit le genre de son objet (« Classe : Personne »), mais il faut le lire : on ne distingue pas d'un coup d'œil un package d'une classe, une classe abstraite d'une classe concrète, ni un attribut simple d'un attribut multiple. Le formulaire, lui, ne dit pas quel objet il montre.

Ce changement est le second de l'**incrément 9** de `docs/feuille-de-route-editeur-modeles.md` (« Lisibilité de l'arbre et du formulaire »), après `libelles-et-descripteurs`. Il achève le critère « Fini quand » de l'incrément : *dans l'arbre de l'éditeur, on distingue d'un coup d'œil un package, une classe, un énuméré, un attribut simple et un attribut multiple ; le formulaire montre l'objet dans son bandeau ; la version du format n'est pas modifiable ; une borne illimitée s'affiche `*`* (les deux derniers points sont déjà remplis).

## What Changes

- **Essai technique, au début du changement** : les icônes en SVG, lues par la feature `svg` d'egui_extras 0.37 (resvg 0.45). Il vérifie :
  - la lecture à l'ouverture : un fichier absent ou un SVG illisible est une erreur de configuration, signalée dans la boîte d'erreur d'ouverture ;
  - le rendu par egui, net à toute échelle, dès la première image (le chargeur SVG d'egui_extras est synchrone quand les octets sont en mémoire) ;
  - le rendu identique dans les captures d'images (lavapipe) ;
  - la lisibilité en thème sombre et en thème clair.
  Le compte rendu va dans `docs/essais/icones.md`.
- **`app.json` au format 0.13** (**BREAKING** : le format 0.12 est refusé, sans migration, comme à chaque version).
- **Icônes de l'application** : une liste `icons`, chaque icône avec un identifiant (`id`) et un fichier SVG (`file`, relatif au dossier de `app.json`). Identifiants uniques ; une icône citée nulle part est signalée par un avertissement.
- **Icône d'un objet** : une section `icon` de la présentation d'une classe, héritée comme les autres sections (prise à la classe la plus proche qui la déclare). Elle déclare :
  - une icône par défaut (`default`) ;
  - des règles (`rules`), chacune une condition et une icône : la première règle vraie remplace l'icône par défaut (une classe abstraite) ;
  - des décorations (`decorations`), chacune une condition, une icône et un coin : une petite icône dessinée dans ce coin pour chaque condition vraie (une borne supérieure illimitée ou supérieure à 1 montre une `*`).
- **Conditions structurées**, premier sous-ensemble, polymorphes par `_type_` (et non des expressions en texte, pour que le mode design puisse les éditer avec des formulaires) :
  - `Compare` : un attribut (`path`), un opérateur (`op` : `EQ`, `NE`, `LT`, `LE`, `GT`, `GE`) et une valeur (`value`) écrite comme dans les fichiers de données ;
  - `IsSet` : l'attribut a une valeur ;
  - `And`, `Or` (`conditions`, une liste non vide) et `Not` (`condition`).
  Vérifiées à l'ouverture contre la classe de la présentation. Elles serviront ensuite aux champs visibles ou modifiables, aux filtres et aux styles.
- **Icône dans l'arbre** : devant le libellé de chaque nœud dont la classe a une icône, calculée avec les valeurs courantes du document, comme le libellé.
- **Bandeau du formulaire** : en haut d'une vue formulaire, l'icône et le libellé de l'objet montré, calculés comme dans l'arbre avec les valeurs du document (pas celles de la copie de travail). Montré par défaut ; la clé `banner: false` du widget `Form` le retire.
- **Icônes dessinées pour Ortelia**, dans l'esprit de celles d'EMF sans les reprendre (celles d'EMF sont sous licence EPL), en SVG 16 × 16 :
  - éditeur de modèles (`examples/model-editor/icons/`) : modèle, package, classe, classe abstraite, énuméré, type de donnée, attribut, référence, contrainte, littéral, et la décoration `*` ;
  - annuaire (`examples/annuaire/icons/`) : annuaire et personne.
- **Générateur de l'annuaire** : `gen-data --model annuaire` recopie aussi les icônes.
- **Schémas** : `schemas/app.schema.json` régénéré.
- **Captures** : celles de l'annuaire et de l'éditeur sont mises à jour (icônes dans l'arbre, bandeau du formulaire) ; une capture de l'éditeur en thème clair.
- **Documents** : `CLAUDE.md`, `docs/architecture-couches.md` (icônes et conditions), `docs/feuille-de-route-editeur-modeles.md`, `docs/essais/icones.md`.

### Hors périmètre

- **L'icône de la fenêtre** (barre des tâches), déclarée dans `window` : plus tard ; il faudrait tramer le SVG en image pour la fenêtre native.
- **Les icônes dans une table** (colonne d'icône) et dans les menus ou le bandeau d'actions : plus tard. Les listes de choix d'une référence montreront les icônes à l'incrément 10.
- **D'autres formats d'image** (PNG…) et les icônes incluses dans l'exécutable (ressources du mode design).
- **Des conditions plus riches** : chemins à travers les références, test de la classe d'un objet, nombre d'éléments d'une liste, expressions en texte (incrément 12, essai S2).
- **Les autres usages des conditions** (champ visible ou modifiable selon une condition, filtres, styles) : ils viendront avec leurs incréments.
- **Une icône d'objet différente selon le thème** : les icônes sont dessinées pour rester lisibles dans les deux thèmes.

## Capabilities

### New Capabilities
- `icons` : les icônes d'une application et d'un objet. Elle couvre :
  - la déclaration des icônes et la lecture de leurs fichiers à l'ouverture (fichier absent ou SVG illisible : erreur) ;
  - l'icône d'un objet : icône par défaut, règles, décorations et leurs coins, calculée avec les valeurs courantes du document ;
  - le dessin d'une icône et de ses décorations, net à toute échelle.
- `conditions` : les conditions structurées (`Compare`, `IsSet`, `And`, `Or`, `Not`), leur vérification contre une classe et leur évaluation sur un objet.

### Modified Capabilities
- `app-config` : format 0.13 ; liste `icons` ; section `icon` d'une présentation ; clé `banner` du widget `Form` ; vérification des icônes citées et des conditions ; icône inutilisée signalée.
- `config-schemas` : le schéma de `app.json` décrit les icônes, la section `icon`, les conditions polymorphes et la clé `banner`.
- `class-presentations` : la section `icon` est héritée comme les autres.
- `tree-view` : icône devant le libellé de chaque nœud.
- `form-view` : bandeau du formulaire.
- `model-editor` : icônes de l'arbre de l'éditeur, bandeau du formulaire.
- `storage-benchmark` : le générateur de l'annuaire recopie les icônes.
- `ui-snapshots` : captures mises à jour ; capture de l'éditeur en thème clair.

## Impact

- `ortelia-config` :
  - `AppFile::icons`, `IconDef`, `PresentationDef::icon` (`IconSectionDef`, règles, décorations, coins), `ConditionDef` et ses cinq genres, `FormWidget::banner` ;
  - vérification : icônes uniques et citées, conditions vérifiées contre la classe (attribut connu, valeur lisible selon son type, opérateur d'ordre réservé aux nombres et aux dates, liste non vide) ; nouvelles erreurs et un avertissement, avec leurs messages en français et en anglais ;
  - `APP_FORMAT_VERSION` passe à `0.13`.
- `ortelia-service` : lecture des fichiers d'icônes à l'ouverture et analyse du SVG par usvg 0.45, la version qu'utilise resvg dans egui_extras (sans les polices), erreurs rassemblées ; `AppContext::icons`.
- `ortelia-presentation` :
  - module `condition` (évaluation sur un objet du Store) ;
  - module `object_icon` (icône d'un objet préparée par classe, à côté de `object_label`) ;
  - arbre : icône de chaque ligne ; formulaire : bandeau (icône et libellé de l'objet montré) ;
  - octets des icônes transmis à l'interface.
- `ortelia-ui-egui` : feature `svg` d'egui_extras, chargeurs d'images installés et icônes enregistrées à la création de l'application ; icône et décorations dans l'arbre et le bandeau.
- `xtask` : `gen-data --model annuaire` recopie le dossier `icons/`.
- Tests :
  - configuration : un test par erreur nouvelle et pour l'avertissement ;
  - service : fichier absent, SVG illisible ;
  - présentation : conditions (chaque genre, valeur absente, types), icône par défaut, règles, décorations, héritage, arbre et bandeau ;
  - egui_kittest : place de l'icône dans l'arbre, bandeau du formulaire ;
  - captures mises à jour et capture en thème clair ; textes `app.json` des tests au format 0.13.
- Fichiers : `examples/annuaire/app.json` et `icons/`, `examples/model-editor/app.json` et `icons/`, `schemas/app.schema.json`, captures de `crates/ortelia-ui-egui/tests/snapshots/`, `Cargo.toml` (usvg), `Cargo.lock`.
- Documents : `CLAUDE.md`, `docs/architecture-couches.md`, `docs/feuille-de-route-editeur-modeles.md`, `docs/essais/icones.md`.
