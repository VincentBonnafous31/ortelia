# Proposition : arbre

## Why

L'annuaire montre ses personnes dans une table, mais rien ne montre la structure des données : la racine, l'annuaire qu'elle contient, et les personnes de l'annuaire. Un **arbre** la montre, en suivant la contenance depuis la racine. C'est le premier widget qui parcourt le modèle au lieu d'une seule liste ; l'éditeur de modèles (application 2) s'en servira pour montrer un modèle, et un arbre à colonnes (TreeTable) viendra s'y ajouter plus tard.

Un nœud de l'arbre a besoin d'un texte qui désigne son objet. Ce **libellé d'un objet** est déclaré dans la présentation de sa classe, à côté de sa table et de son formulaire. Il servira aussi ailleurs plus tard (listes de références de l'application 2, titres).

C'est le seul changement de l'**incrément 6** de `docs/feuille-de-route-annuaire.md` (« Arbre »). Il en remplit les critères « Fini quand » :
- l'arbre de l'annuaire montre la racine, l'annuaire et ses personnes, chacune avec son libellé ;
- un clic sur une personne de l'arbre la montre dans le formulaire et la sélectionne dans la table ;
- l'annuaire de 100 000 personnes se déplie et défile de façon fluide.

## What Changes

- **`app.json` au format 0.9** (**BREAKING** : le format 0.8 est refusé, sans migration, comme à chaque version) :
  - **libellé d'un objet** : la présentation d'une classe peut déclarer `label`, avec l'attribut dont la valeur désigne l'objet (`"label": { "path": "nom" }`). L'attribut est un attribut de la classe, hérité compris, et MUST NOT être un booléen ;
  - **enfants dans un arbre** : la présentation d'une classe peut déclarer `tree`, avec les références de contenance montrées comme enfants, dans l'ordre (`"tree": { "children": [ { "reference": "personnes" } ] }`). Une liste vide fait des objets de la classe des feuilles ;
  - **widget `Tree`** : son objet de départ (`data`, obligatoire : `/` ou un chemin de contenances simples), le nombre de niveaux dépliés à l'ouverture (`expandLevels`, de 0 à 10, 1 par défaut), et ses canaux (`send`, `receive`) ;
  - erreurs de vérification : attribut de libellé inconnu ou booléen, référence d'enfant inconnue ou citée deux fois, chemin de départ qui traverse une liste, `expandLevels` hors bornes.
- **Libellé d'un objet** (`ortelia-presentation`) :
  - la valeur de l'attribut déclaré par la présentation de la classe de l'objet, ou de sa classe mère la plus proche qui a une présentation, mise en forme comme dans une cellule de la table ;
  - sans libellé déclaré, ou si l'attribut n'a pas de valeur : le libellé de la classe de l'objet (clé `Racine`, `Annuaire`…) ;
  - recalculé au changement de langue.
- **Arbre** (`ortelia-presentation` et `ortelia-ui-egui`) :
  - le nœud de départ, puis, sous chaque nœud déplié, ses enfants : les objets des références déclarées par la présentation de sa classe, dans l'ordre déclaré, et dans l'ordre de leur liste. Sans déclaration, toutes les références de contenance de la classe, dans l'ordre du modèle ;
  - **déplier et replier** : un clic sur le triangle d'un nœud, un double-clic sur sa ligne, ou les flèches gauche et droite. Les nœuds dépliés sont gardés par objet ;
  - **à l'ouverture**, les nœuds des `expandLevels` premiers niveaux sont dépliés ;
  - **sélection comme la table**, par une logique commune aux deux widgets : clic, Ctrl+clic, Maj+clic sur les lignes visibles, flèches haut et bas. Replier un nœud garde la sélection de ses descendants cachés, sans envoyer d'événement ;
  - **envoi et réception** : à chaque changement, l'arbre envoie sa sélection sur son canal ; une sélection reçue sélectionne les objets que l'arbre peut montrer, sans rien déplier ni défiler ;
  - **volume** : la présentation tient la liste des lignes visibles (objet, profondeur, nœud dépliable ou non) et calcule les libellés à la demande ; l'interface ne dessine que les lignes à l'écran. Le dépliage de l'annuaire de 100 000 personnes prend moins de 200 ms ;
  - **dessin** par une table egui d'une seule colonne (retrait, triangle, libellé), pour que le TreeTable n'ait plus qu'à ajouter des colonnes.
- **Table** : sa logique de sélection est extraite dans un module commun avec l'arbre, sans changer son comportement.
- **Annuaire** (`examples/annuaire/app.json`, format 0.9) :
  - libellés `Racine` et `Annuaire` dans les deux langues (`Racine`, `Annuaire` ; `Root`, `Directory`) ;
  - présentations de `Racine` et `Annuaire` avec leurs enfants, libellé de `Personne` par son `nom` ;
  - la fenêtre devient le split horizontal `general`, de poids `[20, 80]` : la vue arbre `arbre` (départ `/`, deux niveaux dépliés), puis le split `principal`, inchangé (table et formulaire) ;
  - l'arbre et la table envoient et reçoivent le canal `personne`, que reçoit aussi le formulaire.
- **Textes d'Ortelia** : noms des triangles pour l'accessibilité, `Déplier` / `Replier` et `Expand` / `Collapse`.
- **Mesure** : `table-bench` mesure aussi le dépliage de l'annuaire.
- **Schémas** : `schemas/app.schema.json` régénéré.
- **Captures** : `main_window`, `form` et `main_window_en` renouvelées, avec l'arbre à gauche.
- **Feuille de route** : l'incrément 6 est terminé ; deux points sont notés pour plus tard (déplier et défiler vers une sélection reçue, dans la table et l'arbre ; nœuds dépliés dans l'état de session).

### Hors périmètre

- **Le TreeTable** (arbre à colonnes) : colonnes, en-têtes, tri parmi les frères, filtre qui garde les ancêtres. Le dessin et la présentation de l'arbre lui laissent la place.
- **Déplier et défiler vers une sélection reçue** : une option, plus tard, commune à la table et à l'arbre. Une sélection reçue sous un nœud replié n'est visible qu'en dépliant ce nœud.
- **Les nœuds dépliés dans l'état de session** : un objet n'a pas d'identifiant stable d'une ouverture à l'autre. L'arbre ne laisse rien dans `app.session.json`.
- **Un libellé fait de plusieurs attributs** (gabarit `{prenom} {nom}`, expression), **les icônes**, **le format d'une date dans un libellé** (le motif par défaut de la langue s'applique).
- **La racine cachée**, **un départ sur une liste** (plusieurs nœuds de premier niveau), **le tri des enfants** (ils gardent l'ordre de leur liste).
- **Le menu contextuel et les actions** (créer, supprimer) : incrément 7, dans l'éditeur de modèles.
- **D'autres gestes** : Ctrl+A, Maj+flèches, Page précédente et suivante, Début et Fin, `*` pour tout déplier, recherche par la frappe.
- **Les contraintes** : incrément 9.

## Capabilities

### New Capabilities
- `object-labels` : le libellé d'un objet. Il couvre :
  - l'attribut déclaré par la présentation de sa classe, ou de sa classe mère la plus proche ;
  - la mise en forme de sa valeur ;
  - le repli sur le libellé de la classe ;
  - le recalcul au changement de langue.
- `tree-view` : l'arbre des objets d'une vue. Il couvre :
  - le nœud de départ et les enfants de chaque nœud, déclarés ou déduits du modèle ;
  - déplier et replier, et les niveaux dépliés à l'ouverture ;
  - la sélection, au clic et au clavier, son envoi et sa réception ;
  - le dessin, les intentions de l'interface, les performances, et l'arbre de l'annuaire.

### Modified Capabilities
- `app-config` : format 0.9 ; `label` et `tree` dans une présentation ; widget `Tree`, ses données, `expandLevels` et ses canaux ; contenu de l'annuaire.
- `config-schemas` : le schéma de `app.json` décrit `label`, `tree` et le widget `Tree`.
- `labels` : les libellés manquants d'un arbre affiché sont signalés au lancement.
- `window-layout` : disposition de l'annuaire, avec l'arbre à gauche.
- `session-state` : l'arbre n'est pas enregistré ; largeur de la table retrouvée dans la nouvelle disposition.
- `ui-snapshots` : les captures de la fenêtre principale, du formulaire et de l'annuaire en anglais montrent l'arbre.
- `ui-texts` : noms des triangles de l'arbre.

## Impact

- `ortelia-config` :
  - `PresentationDef::label` (`LabelDef`) et `PresentationDef::tree` (`TreeDef`, `TreeChildDef`) ;
  - widget `Tree` (`TreeWidget`) : `data`, `expandLevels`, `send`, `receive` ;
  - vérification contre le modèle, nouvelles erreurs ;
  - `APP_FORMAT_VERSION` passe à `0.9`.
- `ortelia-presentation` :
  - nouveau module `selection` : la sélection par lignes, partagée par la table et l'arbre ;
  - nouveau module `tree` : `TreeView`, `TreeRef`, `TreeIntent` ;
  - libellés des objets, par classe, recalculés au changement de langue ;
  - nouvelle vue dans la disposition, routage des intentions et des événements ;
  - libellés manquants des arbres ;
  - nouveaux messages Fluent `tree-expand` et `tree-collapse`.
- `ortelia-ui-egui` :
  - nouveau module `tree` ;
  - ce que la table et l'arbre ont en commun (clic et modificateurs, focus, flèches retenues, défilement) sorti du module `table`.

  Aucune nouvelle dépendance.
- Tests :
  - présentation : libellés, enfants, déplier, sélection, réception, performances ;
  - configuration : un test par erreur ;
  - egui_kittest : affichage, intentions des clics et des touches, maître-détail de l'annuaire par l'arbre ;
  - captures renouvelées ;
  - textes `app.json` des tests au format 0.9 ;
  - tests qui dépendent de la largeur de la table de l'annuaire, recalculés.
- Fichiers : `examples/annuaire/app.json` et `annuaire.model.json` (l'ébauche de `Annuaire.nom` est retirée), `schemas/app.schema.json`, captures `main_window.png`, `form.png`, `main_window_en.png`.
- Documents :
  - `CLAUDE.md` : état du projet, format 0.9, conventions egui de l'arbre ;
  - `docs/feuille-de-route-annuaire.md` : incrément 6 terminé, points notés pour plus tard ;
  - `docs/architecture-couches.md` : libellé d'un objet, arbre dessiné comme une table d'une colonne.
