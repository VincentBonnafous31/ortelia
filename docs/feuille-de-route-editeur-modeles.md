# Feuille de route — Application 2 « Éditeur de modèles »

*2026-11-24, renumérotée le 2026-11-29 : le widget arbre passe à l'incrément 6 de l'annuaire, les contraintes à la fin ; renumérotée le 2026-11-30 (incréments 9 à 11) : le métamodèle décrit avec lui-même (incrément 7) et l'ajout et la suppression de personnes dans l'annuaire (incrément 8) passent avant ; redécoupée le 2026-12-02 (incréments 9 à 12) après l'essai d'un premier `app.json` de l'éditeur. Proposé, à valider. Vue d'ensemble et principes : [`feuille-de-route.md`](feuille-de-route.md).*

Ses données sont des fichiers de modèle ; son modèle est le métamodèle (`examples/model-editor/metamodel.model.json`). Son `app.json` est écrit à la main (ou généré par Claude).

**L'éditeur sera inclus dans Ortelia.** Le mode design (`feuille-de-route.md`, pistes) s'en servira pour éditer le modèle d'une application : son `app.json`, le métamodèle, la source des types de base et ses icônes deviendront alors des ressources de l'exécutable. En attendant, ce sont des fichiers de `examples/model-editor/`.

| Inc. | Contenu | Essai technique en début d'incrément |
|---|---|---|
| 9 | Lisibilité de l'arbre et du formulaire (terminé) | icônes, au début du second changement (`docs/essais/icones.md`) |
| 10 | Références non contenantes (terminé) | — |
| 11 | Fichiers et validation | — |
| 12 | Contraintes | S2 : langage d'expressions |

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

## Incrément 11 — Fichiers et validation

Contenu :
- Nouveau / Ouvrir / Enregistrer sous : le fichier de données est choisi par l'utilisateur, et non plus fixé dans `app.json`.
- Un objet créé reçoit ses valeurs par défaut (`defaultValue`) ; un nouveau modèle reçoit sa version de format.
- Validation intégrée, sans langage d'expressions : identifiants valides (motif du type `Identifier`), unicité des noms, bornes cohérentes, références obligatoires vides ou introuvables.
- Une ligne du bandeau du formulaire donne le nombre d'erreurs de validation de l'objet montré, et leur liste dans une infobulle.

**Fini quand** : un modèle créé de zéro dans l'éditeur est utilisé tel quel par l'application 1 (boucle complète).

---

## Incrément 12 — Contraintes

Essai technique, en début d'incrément :
- S2 : langage d'expressions, Rhai ou CEL. Le choix tient compte des conditions structurées de l'incrément 9 : ce qu'elles couvrent déjà, et la place d'une expression parmi elles.

Contenu :
- Langage d'expressions (`ortelia-expr`). C'est le même langage qui servira plus tard aux conditions de la correspondance déclarative (`feuille-de-route.md`, pistes).
- Contraintes simples déclarées dans le modèle, avec leurs sévérités (`ERROR`, `WARNING`, `INFO`).
- Affichage des contraintes non respectées dans le panneau de propriétés.

**Fini quand** : choix de S2 tranché ; une contrainte non respectée s'affiche avec sa sévérité.
