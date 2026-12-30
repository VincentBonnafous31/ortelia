# tree-view Specification

## Purpose

Montrer dans une vue l'arbre des objets de l'application, depuis un objet de départ, en suivant la contenance : enfants déclarés par la présentation de chaque classe ou déduits du modèle, nœuds dépliés et repliés, sélection partagée avec les autres widgets, performances tenues jusqu'à 100 000 nœuds sous un même parent.

## Requirements

### Requirement: Arbre d'une vue
Une vue dont le widget est `Tree` SHALL montrer l'arbre qui part de l'objet désigné par son chemin `data` : le nœud de départ en première ligne, à la profondeur 0, puis, sous chaque nœud déplié, ses enfants, un niveau plus bas, dans leur ordre. Chaque ligne montre le libellé de son objet (voir `object-labels`). Si un objet du chemin manque dans le document, l'arbre SHALL être vide.

#### Scenario: Arbre de l'annuaire
- **WHEN** l'annuaire est ouvert en français, sans état de session
- **THEN** la vue `arbre` a douze lignes : `Racine` à la profondeur 0, `Annuaire` à la profondeur 1, puis `Dupont`, `Martin`, `Bernard`, `Petit`, `Robert`, `Richard`, `Durand`, `Moreau`, `Lefebvre` et `Garcia` à la profondeur 2, dans l'ordre du fichier `personnes.json`

#### Scenario: Départ sur l'annuaire
- **WHEN** le widget d'une vue arbre a pour données `/annuaire` et deux niveaux dépliés
- **THEN** sa première ligne est `Annuaire`, à la profondeur 0, suivie des dix personnes à la profondeur 1

#### Scenario: Objet de départ absent
- **WHEN** le widget d'une vue arbre a pour données `/annuaire`, et qu'aucune source n'a créé l'annuaire
- **THEN** l'arbre n'a aucune ligne

### Requirement: Enfants déclarés par la présentation
Les enfants d'un nœud SHALL être les objets des références que déclare le `tree` de la classe la plus proche, la classe de son objet elle-même puis ses classes mères, qui déclare un arbre dans le jeu de présentations de la vue ou dans ses parents (voir `class-presentations`) : les références nommées par les chemins (`path`) des enfants, dans l'ordre déclaré, et les objets de chaque référence dans l'ordre de sa liste. Une liste vide d'enfants fait du nœud une feuille.

#### Scenario: Personnes de l'annuaire
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [ { "path": "personnes" } ] }`
- **THEN** les enfants du nœud `Annuaire` sont les dix personnes, dans l'ordre de la liste

#### Scenario: Ordre déclaré
- **WHEN** dans une application du modèle du réseau, la présentation de `Reseau` déclare les enfants `zones` puis `stations`
- **THEN** sous le nœud du réseau, les zones viennent avant les stations

#### Scenario: Feuilles déclarées
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [] }`
- **THEN** le nœud `Annuaire` n'a pas d'enfant

#### Scenario: Arbre hérité malgré une présentation sans arbre
- **WHEN** dans un modèle où `Employe` hérite de `Personne` et a une référence de contenance `badges`, la présentation de `Personne` déclare `"tree": { "children": [] }`, et celle de `Employe` ne déclare qu'un libellé
- **THEN** le nœud d'un employé qui a des badges n'a pas d'enfant

#### Scenario: Arbre d'un jeu nommé
- **WHEN** le jeu `plat` déclare pour `Annuaire` `"tree": { "children": [] }`, et que le widget de la vue `arbre` de l'annuaire déclare `"presentations": "plat"`
- **THEN** le nœud `Annuaire` de cette vue n'a pas d'enfant

### Requirement: Enfants déduits du modèle
Si ni la classe d'un objet ni aucune de ses classes mères ne déclare de `tree`, les enfants de son nœud SHALL être les objets de toutes les références de contenance de sa classe, celles des classes mères d'abord, dans l'ordre du modèle.

#### Scenario: Annuaire sans présentations de Racine et Annuaire
- **WHEN** une copie de l'annuaire n'a pas de présentation pour `Racine` ni pour `Annuaire`, et que sa vue `arbre` a deux niveaux dépliés
- **THEN** l'arbre est le même que celui de l'annuaire : `Racine`, `Annuaire`, puis les dix personnes

#### Scenario: Références héritées d'abord
- **WHEN** dans une application du modèle du réseau sans présentation, une station a des équipements et des interventions
- **THEN** sous le nœud de la station, les équipements viennent avant les interventions, dans l'ordre du modèle

#### Scenario: Présentation sans arbre
- **WHEN** une copie de l'annuaire déclare pour `Annuaire` une présentation qui n'a qu'un libellé
- **THEN** les enfants du nœud `Annuaire` sont les dix personnes de sa référence `personnes`

### Requirement: Nœud dépliable
Un nœud SHALL être dépliable s'il a au moins un enfant, et SHALL être une feuille sinon. La présentation SHALL indiquer pour chaque ligne si son nœud est dépliable et s'il est déplié.

#### Scenario: Personne feuille
- **WHEN** l'annuaire est ouvert
- **THEN** le nœud `Dupont` n'est pas dépliable, et le nœud `Annuaire` est dépliable et déplié

#### Scenario: Annuaire sans personne
- **WHEN** l'annuaire est ouvert sur un fichier `personnes.json` qui contient une liste vide
- **THEN** le nœud `Annuaire` n'est pas dépliable

### Requirement: Déplier et replier un nœud
Une demande de déplier ou de replier un nœud dépliable SHALL le déplier s'il est replié, et le replier sinon. Les enfants d'un nœud replié, et tous leurs descendants, MUST NOT être montrés. Replier un nœud SHALL garder l'état de ses descendants : déplié de nouveau, il les montre comme avant. Une demande sur une feuille SHALL être sans effet.

#### Scenario: Annuaire replié
- **WHEN** l'annuaire est ouvert, et que la présentation reçoit la demande de replier le nœud `Annuaire`
- **THEN** l'arbre a deux lignes, `Racine` et `Annuaire`

#### Scenario: Racine repliée puis dépliée
- **WHEN** l'annuaire est ouvert, qu'on replie le nœud `Racine`, puis qu'on le déplie de nouveau
- **THEN** l'arbre a une ligne pendant que la racine est repliée, puis de nouveau douze lignes, l'annuaire toujours déplié

### Requirement: Nœuds dépliés gardés par objet
Les nœuds dépliés SHALL être un ensemble d'objets, et non de positions : ils SHALL rester dépliés après une transaction du document qui ne les retire pas. Un objet retiré du document SHALL sortir de cet ensemble.

#### Scenario: Nom modifié
- **WHEN** l'annuaire est ouvert, et qu'une transaction du document change le nom de `Dupont`
- **THEN** la racine et l'annuaire sont toujours dépliés, et l'arbre a toujours douze lignes

#### Scenario: Branche remplacée
- **WHEN** l'annuaire est ouvert, puis que la branche `/annuaire/personnes` est remplacée par une liste de trois personnes
- **THEN** l'annuaire est toujours déplié, et l'arbre a cinq lignes

### Requirement: Niveaux dépliés à l'ouverture
À l'ouverture de l'application, les nœuds dépliables dont la profondeur est inférieure à `expandLevels` SHALL être dépliés, et les autres repliés. Sans `expandLevels`, la valeur SHALL être 1 : seul le nœud de départ est déplié.

#### Scenario: Deux niveaux dans l'annuaire
- **WHEN** la vue `arbre` de l'annuaire déclare `"expandLevels": 2`
- **THEN** la racine et l'annuaire sont dépliés à l'ouverture, et l'arbre a douze lignes

#### Scenario: Valeur par défaut
- **WHEN** la vue `arbre` d'une copie de l'annuaire ne déclare pas `expandLevels`
- **THEN** à l'ouverture, la racine est dépliée et l'annuaire replié : l'arbre a deux lignes

#### Scenario: Aucun niveau
- **WHEN** la vue `arbre` d'une copie de l'annuaire déclare `"expandLevels": 0`
- **THEN** à l'ouverture, l'arbre a une ligne, `Racine`, repliée

### Requirement: Sélection à la souris
Un clic, un Ctrl+clic et un Maj+clic sur une ligne de l'arbre SHALL sélectionner comme dans la table (voir `table-view`), sur les lignes affichées de l'arbre : la ligne seule ; la ligne ajoutée ou retirée ; les lignes affichées de la ligne d'ancrage jusqu'à elle. Ligne d'ancrage et ligne courante suivent les mêmes règles que dans la table.

#### Scenario: Clic sur une personne
- **WHEN** l'annuaire est ouvert, qu'on clique sur la ligne de `Dupont`, puis sur celle de `Martin`
- **THEN** seul `Martin` est sélectionné

#### Scenario: Ctrl+clic
- **WHEN** on clique sur la ligne de `Dupont`, puis qu'on fait Ctrl+clic sur celle de `Annuaire`
- **THEN** `Annuaire` et `Dupont` sont sélectionnés

#### Scenario: Plage sur plusieurs profondeurs
- **WHEN** on clique sur la ligne de `Annuaire`, puis qu'on fait Maj+clic sur celle de `Martin`
- **THEN** `Annuaire`, `Dupont` et `Martin` sont sélectionnés, et eux seuls

### Requirement: Sélection par les flèches haut et bas
Quand l'arbre a le focus du clavier, la flèche bas SHALL sélectionner seule la ligne affichée qui suit la ligne courante, et la flèche haut celle qui la précède, avec les mêmes règles que la table : la ligne atteinte devient la ligne d'ancrage et la ligne courante ; sans ligne courante affichée, la première ligne ; au bout de l'arbre, rien ne change.

#### Scenario: Flèche bas depuis l'annuaire
- **WHEN** on clique sur la ligne de `Annuaire`, puis qu'on presse la flèche bas
- **THEN** seul `Dupont` est sélectionné

#### Scenario: Flèche haut sur la racine
- **WHEN** on clique sur la ligne de `Racine`, puis qu'on presse la flèche haut
- **THEN** seul `Racine` est sélectionné, et l'arbre n'envoie aucun événement pour la flèche

### Requirement: Flèches droite et gauche
Quand l'arbre a le focus, la flèche droite SHALL déplier la ligne courante si elle est repliée et dépliable, et sinon, si elle est dépliée, sélectionner seul son premier enfant. La flèche gauche SHALL replier la ligne courante si elle est dépliée, et sinon sélectionner seul son parent, sauf pour le nœud de départ. Un nœud sélectionné ainsi devient la ligne d'ancrage et la ligne courante. Sans ligne courante affichée, ces flèches SHALL être sans effet.

#### Scenario: Droite sur un nœud replié
- **WHEN** l'annuaire est replié, que la ligne courante est `Annuaire`, et qu'on presse la flèche droite
- **THEN** l'annuaire est déplié, et la sélection ne change pas

#### Scenario: Droite sur un nœud déplié
- **WHEN** l'annuaire est déplié, que la ligne courante est `Annuaire`, et qu'on presse la flèche droite
- **THEN** seul `Dupont` est sélectionné

#### Scenario: Gauche sur une feuille
- **WHEN** la ligne courante est `Martin`, et qu'on presse la flèche gauche
- **THEN** seul `Annuaire` est sélectionné, et il reste déplié

#### Scenario: Gauche sur un nœud déplié
- **WHEN** la ligne courante est `Annuaire`, déplié, et qu'on presse la flèche gauche
- **THEN** l'annuaire est replié, et la sélection ne change pas

#### Scenario: Gauche sur le nœud de départ replié
- **WHEN** la ligne courante est `Racine`, repliée, et qu'on presse la flèche gauche
- **THEN** rien ne change

### Requirement: Sélection cachée par un nœud replié
Un objet sélectionné caché sous un nœud replié SHALL rester sélectionné, sans ligne surlignée, et sa ligne SHALL être de nouveau surlignée quand le nœud est déplié. Replier ou déplier un nœud MUST NOT envoyer d'événement. Si la ligne courante est cachée par le nœud replié, ce nœud SHALL devenir la ligne courante.

#### Scenario: Personne cachée puis montrée
- **WHEN** `Martin` est sélectionné dans l'arbre de l'annuaire, qu'on replie l'annuaire, puis qu'on le déplie
- **THEN** pendant que l'annuaire est replié, `Martin` est toujours sélectionné, aucune ligne n'est surlignée, l'arbre n'a envoyé aucun événement, et la vue `proprietes` montre toujours `Martin` ; après, la ligne de `Martin` est surlignée

#### Scenario: Flèche haut après avoir replié
- **WHEN** on clique sur la ligne de `Martin`, qu'on replie l'annuaire, puis qu'on presse la flèche haut
- **THEN** seul `Racine` est sélectionné

### Requirement: Objet retiré de la sélection de l'arbre
Un objet retiré du document SHALL sortir de la sélection de l'arbre, dès la préparation qui suit la transaction qui l'a retiré, et l'arbre SHALL envoyer sa nouvelle sélection s'il a un canal d'envoi.

#### Scenario: Personne supprimée
- **WHEN** `Dupont` et `Martin` sont sélectionnés dans l'arbre, puis qu'une transaction du document supprime `Dupont`
- **THEN** à la préparation suivante, seul `Martin` est sélectionné, et l'arbre envoie un événement `Select` qui porte le seul objet `Martin`

### Requirement: Envoi de la sélection de l'arbre
Un arbre qui a un canal d'envoi SHALL y envoyer un événement `Select` à chaque changement de sa sélection, par l'utilisateur ou par le retrait d'objets du document. Les objets SHALL y être dans l'ordre de l'arbre, en profondeur d'abord, objets cachés sous un nœud replié compris. Il MUST NOT envoyer d'événement quand sa sélection ne change pas.

#### Scenario: Plage dans l'ordre de l'arbre
- **WHEN** on clique sur la ligne de `Martin`, puis qu'on fait Maj+clic sur celle de `Annuaire`
- **THEN** le dernier événement envoyé porte `Annuaire`, `Dupont` et `Martin`, dans cet ordre

#### Scenario: Clic sur la ligne déjà sélectionnée
- **WHEN** `Dupont` est seul sélectionné dans l'arbre, et qu'on clique de nouveau sur sa ligne
- **THEN** l'arbre n'envoie aucun événement

### Requirement: Réception d'une sélection par l'arbre
Un arbre sans bouton de suivi, ou dont le suivi est inactif, qui reçoit un événement `Select` SHALL remplacer sa sélection par les objets reçus qu'il peut montrer, c'est-à-dire le nœud de départ et les objets qu'on atteint depuis lui par des enfants, dépliés ou non, et ignorer les autres. Le premier d'entre eux SHALL devenir la ligne d'ancrage et la ligne courante. L'arbre MUST NOT déplier de nœud, MUST NOT défiler, sauf si sa pile d'onglets le montre pour cet événement (voir `tab-stacks`), et MUST NOT renvoyer d'événement.

#### Scenario: Personne choisie dans la table
- **WHEN** dans l'annuaire, on clique sur la ligne de `Martin` dans la table `personnes`
- **THEN** l'arbre a pour sélection `Martin`, et la ligne de `Martin` y est surlignée

#### Scenario: Personne cachée sous l'annuaire replié
- **WHEN** l'annuaire est replié dans l'arbre, et qu'on clique sur la ligne de `Martin` dans la table `personnes`
- **THEN** l'arbre a pour sélection `Martin`, l'annuaire reste replié, et aucune ligne de l'arbre n'est surlignée

#### Scenario: Objet que l'arbre ne montre pas
- **WHEN** une vue arbre qui part de `/annuaire`, et qui reçoit le canal `c`, reçoit un événement `Select` qui porte la racine et `Dupont`
- **THEN** l'arbre a pour seule sélection `Dupont`

#### Scenario: Suivi inactif
- **WHEN** dans l'éditeur, on rend inactif le bouton de suivi de l'arbre, la classe `Personne` repliée, puis l'arbre reçoit l'attribut `nom` de `Personne`
- **THEN** l'arbre a pour sélection l'attribut `nom`, la classe `Personne` reste repliée, et aucune ligne de l'arbre n'est surlignée

### Requirement: Surlignage des lignes sélectionnées de l'arbre
La présentation SHALL indiquer, pour chaque ligne affichée de l'arbre, si son objet est sélectionné, et l'interface SHALL surligner les lignes sélectionnées.

#### Scenario: Deux lignes sélectionnées
- **WHEN** `Annuaire` et `Martin` sont sélectionnés dans l'arbre de l'annuaire
- **THEN** la deuxième et la quatrième ligne sont sélectionnées, et les autres ne le sont pas

### Requirement: Affichage du view-model de l'arbre
L'interface SHALL afficher chaque ligne fournie par la présentation : en retrait selon sa profondeur, un triangle pour un nœud dépliable, qui indique s'il est déplié (`⏷`) ou replié (`⏵`), puis l'icône de la ligne et ses décorations s'il y en a, puis son libellé. Une ligne sans icône SHALL NOT réserver de place pour elle. Elle SHALL NOT calculer les enfants, les libellés ni les icônes.

#### Scenario: Arbre de l'annuaire affiché
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine une image
- **THEN** les lignes `Racine`, `Annuaire` et `Dupont` sont présentes dans l'arbre, `Dupont` plus en retrait que `Annuaire`, lui-même plus en retrait que `Racine`, et les triangles de `Racine` et `Annuaire` indiquent qu'ils sont dépliés

#### Scenario: Icônes affichées
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine une image
- **THEN** les lignes `Annuaire` et `Dupont` de l'arbre contiennent chacune une image, à gauche de leur libellé, et la ligne `Racine` n'en contient pas

### Requirement: Interactions de l'arbre traduites en intentions
L'interface SHALL traduire un clic sur une ligne en demande de sélection de cette ligne, avec l'indication de Ctrl et de Maj ; un clic sur un triangle, ou un double-clic sur une ligne, en demande de déplier ou de replier son nœud ; et, quand l'arbre a le focus, les quatre flèches en demandes de ligne précédente, de ligne suivante, de flèche gauche et de flèche droite. Un clic sur un triangle MUST NOT demander de sélection.

#### Scenario: Clic sur le triangle de l'annuaire
- **WHEN** dans un test sans écran, on clique sur le triangle de la ligne `Annuaire`
- **THEN** l'interface émet une demande de déplier ou de replier la deuxième ligne, et aucune demande de sélection

#### Scenario: Clic, Ctrl+clic et Maj+clic sur des lignes
- **WHEN** dans un test sans écran, on clique sur la ligne `Dupont` de l'arbre, on fait Ctrl+clic sur la ligne `Petit`, puis Maj+clic sur la ligne `Martin`
- **THEN** l'interface émet, dans cet ordre, une demande de sélection de la troisième ligne sans Ctrl ni Maj, de la sixième avec Ctrl, et de la quatrième avec Maj

#### Scenario: Double-clic sur une ligne
- **WHEN** dans un test sans écran, on double-clique sur la ligne `Annuaire`
- **THEN** l'interface émet une demande de déplier ou de replier la deuxième ligne

### Requirement: Focus de l'arbre
L'arbre SHALL prendre le focus du clavier au clic sur l'une de ses lignes. Tant qu'il l'a, les quatre flèches SHALL servir à l'arbre, et non à passer le focus à un autre widget.

#### Scenario: Focus après un clic
- **WHEN** dans un test sans écran, on clique sur la ligne `Annuaire` de l'arbre, puis qu'on presse la flèche bas, puis la flèche gauche
- **THEN** l'interface émet une demande de sélection de la deuxième ligne, une demande de ligne suivante, puis une demande de flèche gauche

### Requirement: Défilement de l'arbre jusqu'à la ligne courante
Quand une flèche change la ligne courante, ou qu'une sélection reçue avec le suivi actif la change, l'interface SHALL faire défiler l'arbre juste assez pour montrer cette ligne.

#### Scenario: Flèche bas sous la dernière ligne visible
- **WHEN** dans un test sans écran, l'arbre d'un annuaire de 50 personnes ne montre que ses premières lignes, qu'on clique sur la dernière ligne visible, puis qu'on presse trois fois la flèche bas
- **THEN** la ligne sélectionnée est dans la zone visible de l'arbre

#### Scenario: Personne révélée hors de la zone visible
- **WHEN** dans un test sans écran, l'arbre d'une application d'essai sur un annuaire de 50 personnes, qui suit la sélection, ne montre que ses premières lignes, et reçoit la cinquantième personne
- **THEN** la ligne de la cinquantième personne est sélectionnée et dans la zone visible de l'arbre

### Requirement: Lignes de l'arbre recalculées à chaque révision
La liste des lignes de l'arbre SHALL être recalculée quand la révision du document change, ou quand un nœud est déplié ou replié, et seulement dans ces cas. Les libellés SHALL n'être calculés que pour les lignes demandées par l'interface, c'est-à-dire les lignes visibles.

#### Scenario: Pas de recalcul sans changement
- **WHEN** l'arbre est préparé plusieurs fois sans changement de révision ni de nœud déplié
- **THEN** la liste des lignes n'est calculée qu'une fois

#### Scenario: Défilement d'un grand arbre
- **WHEN** l'interface demande les lignes 120 à 160 de l'arbre d'un annuaire de 50 000 personnes déplié
- **THEN** seuls les libellés de ces 41 lignes sont calculés

### Requirement: Performances du dépliage
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, en compilation optimisée, le calcul des lignes de l'arbre après avoir déplié l'annuaire SHALL prendre moins de 200 ms. Le programme de mesure de la table SHALL donner cette mesure.

#### Scenario: Mesure sur 100 000 personnes
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** son rapport donne le temps du dépliage de l'annuaire dans l'arbre, qui est de moins de 200 ms

### Requirement: Maître-détail de l'annuaire par l'arbre
Dans l'annuaire, la sélection d'une seule personne dans l'arbre SHALL l'afficher dans le formulaire de la vue `proprietes` et la sélectionner dans la table `personnes`. La sélection de la racine ou de l'annuaire SHALL laisser le formulaire vide et vider la sélection de la table.

#### Scenario: Clic sur une personne de l'arbre
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` est affichée, et l'on clique sur la ligne `Dupont` de l'arbre
- **THEN** à l'image suivante, le champ de texte de libellé `Nom` vaut `Dupont`, et la ligne de `Dupont` est surlignée dans la table

#### Scenario: Clic sur l'annuaire
- **WHEN** dans un test sans écran, on clique sur la cellule `Dupont` de la table, puis sur la ligne `Annuaire` de l'arbre
- **THEN** à l'image suivante, le champ de texte de libellé `Nom` est vide, et aucune ligne de la table n'est surlignée

### Requirement: Icône d'un nœud
Chaque ligne de l'arbre SHALL fournir l'icône de son objet et ses décorations (voir `icons`), calculées à la lecture des lignes visibles, avec les valeurs de la révision courante du document, comme le libellé. Une ligne dont l'objet n'a ni icône ni décoration n'en fournit pas.

#### Scenario: Icônes de l'annuaire
- **WHEN** la présentation est créée, sans interface et sans état de session, pour `test-data/annuaire`
- **THEN** la ligne `Racine` n'a pas d'icône, la ligne `Annuaire` a l'icône `annuaire`, et la ligne `Dupont` l'icône `personne`

#### Scenario: Icône à jour
- **WHEN** dans l'éditeur de modèles, la ligne `Attribut prenom : String` a l'icône `attribut` sans décoration, puis une transaction du document met sa borne supérieure à -1
- **THEN** à la lecture suivante des lignes, la ligne a l'icône `attribut`, décorée de `multiple`

### Requirement: Marque d'erreur d'un nœud
Chaque ligne de l'arbre SHALL indiquer la sévérité la plus grave (`ERROR`, puis `WARNING`, puis `INFO`) des problèmes de validation de son objet et de ses descendants dans le document, que ses nœuds soient dépliés ou repliés. Une ligne sans problème dans sa branche n'a pas de marque. L'indication SHALL suivre la révision courante du document.

#### Scenario: Classe au nom invalide
- **WHEN** dans l'éditeur de modèles, on renomme la classe `Personne` en `2Personne` et applique
- **THEN** les lignes de la classe, du package `annuaire`, du modèle et de l'espace de travail ont la marque d'erreur, et les lignes de la classe `Annuaire` et des types de base ne l'ont pas

#### Scenario: Descendant caché par un nœud replié
- **WHEN** ensuite on replie le package `annuaire`
- **THEN** la ligne du package a toujours la marque d'erreur

#### Scenario: Erreur corrigée
- **WHEN** ensuite on renomme la classe en `Personne` et applique
- **THEN** plus aucune ligne n'a la marque d'erreur

#### Scenario: Avertissement
- **WHEN** dans l'éditeur, on coche `identifier` de l'attribut `prenom` de `Personne`, qui n'a pas de borne inférieure, et applique
- **THEN** les lignes de l'attribut, de la classe, du package, du modèle et de l'espace de travail ont la marque d'avertissement

#### Scenario: La plus grave l'emporte
- **WHEN** ensuite on renomme la classe `Personne` en `2Personne` et applique
- **THEN** la ligne de l'attribut a la marque d'avertissement, et celles de la classe, du package, du modèle et de l'espace de travail la marque d'erreur

### Requirement: Affichage de la marque d'erreur
L'interface SHALL peindre la marque de la sévérité de la ligne, une icône propre à Ortelia incluse dans l'exécutable (erreur, avertissement ou information), dans le coin bas gauche de l'icône de la ligne, par-dessus les décorations de la présentation. Une ligne sans icône ni décoration n'a pas de marque. L'interface SHALL NOT calculer quelles lignes ont une marque, ni laquelle.

#### Scenario: Marque peinte
- **WHEN** dans un test sans écran de l'application egui complète de l'éditeur de modèles, la classe `Personne` est renommée `2Personne` et appliquée
- **THEN** la texture de la marque d'erreur est chargée, et l'arbre est dessiné sans erreur

#### Scenario: Marque d'avertissement peinte
- **WHEN** dans un test sans écran de l'application egui complète de l'éditeur de modèles, l'attribut `prenom` de `Personne`, sans borne inférieure, devient un identifiant
- **THEN** la texture de la marque d'avertissement est chargée, et celle de la marque d'erreur ne l'est pas

### Requirement: Astérisque d'une source modifiée
Le libellé d'une ligne de l'arbre SHALL être précédé de `* ` quand son objet tient la branche d'une source modifiée : la racine pour la cible `/`, l'objet de tête pour une référence simple, l'objet qui porte la référence pour une liste. L'astérisque SHALL disparaître quand la source n'est plus modifiée (enregistrée, rechargée ou remise à vide).

#### Scenario: Annuaire modifié
- **WHEN** dans l'annuaire, le prénom de `Dupont` est modifié et appliqué
- **THEN** la ligne de l'objet `Annuaire` a pour libellé `* Annuaire`, et les lignes des personnes n'ont pas d'astérisque

#### Scenario: Modèle de l'éditeur modifié puis enregistré
- **WHEN** dans une copie de l'éditeur, le nom d'une classe est modifié et appliqué, puis le modèle est enregistré
- **THEN** la ligne du modèle commence par `* ` après la modification, et plus après l'enregistrement

#### Scenario: Source en lecture seule
- **WHEN** l'éditeur est ouvert
- **THEN** la ligne des types de base n'a jamais d'astérisque

### Requirement: Bouton de suivi de la sélection
Un arbre dont le widget déclare `followSelection` SHALL avoir un bouton de suivi de la sélection, actif ou inactif, dont l'état initial est la valeur de la clé. Un clic le fait passer d'un état à l'autre. Changer l'état MUST NOT changer la sélection, ni déplier de nœud, ni envoyer d'événement : il vaut pour les sélections reçues ensuite.

#### Scenario: État initial
- **WHEN** on ouvre l'éditeur, dont l'arbre déclare `"followSelection": true`, sans état de session
- **THEN** le bouton de suivi de l'arbre est actif

#### Scenario: Bouton basculé
- **WHEN** dans l'éditeur, on clique sur le bouton de suivi de l'arbre
- **THEN** le bouton est inactif, la sélection de l'arbre n'a pas changé, et l'arbre n'a envoyé aucun événement

#### Scenario: Arbre sans bouton
- **WHEN** on ouvre l'annuaire, dont l'arbre ne déclare pas `followSelection`
- **THEN** l'arbre n'a pas de bouton de suivi

### Requirement: Réception d'une sélection suivie
Un arbre dont le suivi est actif qui reçoit un événement `Select` SHALL remplacer chaque objet reçu qu'il ne peut pas montrer par son plus proche ancêtre qu'il peut montrer. Il ignore un objet qui n'en a aucun et garde une seule fois un ancêtre obtenu plusieurs fois. Il sélectionne ces objets et déplie les nœuds au-dessus de chacun. Le premier devient la ligne d'ancrage et la ligne courante. L'arbre MUST NOT renvoyer d'événement.

#### Scenario: Attribut d'une classe repliée
- **WHEN** dans l'éditeur, la classe `Personne` est repliée dans l'arbre, et l'arbre, qui suit la sélection, reçoit l'attribut `nom` de `Personne`
- **THEN** la classe `Personne` est dépliée, l'attribut `nom` est sélectionné, sa ligne est surlignée et c'est la ligne courante, et l'arbre n'a envoyé aucun événement

#### Scenario: Condition d'une contrainte
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et que l'arbre, qui suit la sélection, reçoit une `Comparaison` de la condition de la contrainte `bornes`
- **THEN** l'arbre a pour seule sélection la contrainte `bornes`, dont la ligne est montrée et surlignée

#### Scenario: Deux conditions d'une même contrainte
- **WHEN** dans cette copie, l'arbre, qui suit la sélection, reçoit deux conditions de la contrainte `bornes`
- **THEN** l'arbre a pour seule sélection la contrainte `bornes`

#### Scenario: Objet hors de l'arbre
- **WHEN** une vue arbre qui part de `/annuaire` et qui suit la sélection reçoit un événement `Select` qui porte la racine et `Dupont`
- **THEN** l'arbre a pour seule sélection `Dupont`

### Requirement: Affichage du bouton de suivi
L'interface SHALL dessiner le bouton de suivi en haut de l'arbre, au-dessus de ses lignes, par une icône d'Ortelia. Elle montre s'il est actif et lui donne pour nom d'accessibilité et pour infobulle le texte du suivi de la sélection (voir `ui-texts`). Un clic sur le bouton SHALL émettre la demande de basculer le suivi de cet arbre.

#### Scenario: Bouton de l'éditeur
- **WHEN** dans un test sans écran, l'éditeur est ouvert, puis qu'on clique sur le bouton nommé `Suivre la sélection` de l'arbre
- **THEN** le bouton est montré actif avant le clic, l'interface émet la demande de basculer le suivi de l'arbre `arbre`, et le bouton est montré inactif après

### Requirement: Fichier d'une entrée d'une source à plusieurs fichiers
Le libellé de la ligne de l'arbre d'un objet qui tient l'entrée d'un fichier d'une source à plusieurs fichiers (une source `ModelImports`, voir `imported-models`) SHALL être suivi d'une espace et du nom du fichier entre parenthèses, tel qu'il est écrit dans l'import qui l'a fait charger : `Modèle (ortelia:metamodel)`, `Modèle (rh.model.json)`. La même règle SHALL valoir dans l'arbre d'une boîte de choix.

#### Scenario: Métamodèle importé dans l'arbre
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `editor.model.json`, et que l'on déplie le nœud `Modèles importés`
- **THEN** il a pour enfant la ligne `Modèle (ortelia:metamodel)`, avec l'icône du modèle

### Requirement: Nœud intermédiaire d'une liste
Dans une vue arbre, un enfant déclaré avec `group` à `true` SHALL donner, à sa place, un nœud intermédiaire, dont les enfants sont les objets de la référence. Ce nœud a pour libellé celui de la référence dans la classe de l'objet, et pour icône celle de l'enfant (`icon`), s'il en a une. Il SHALL être montré même sans objet, et est alors une feuille. Il compte pour un niveau de `expandLevels`, et se déplie comme les autres ; son état est gardé par objet et par référence. Dans l'arbre d'une boîte de choix ou d'un champ de contenu, `group` est sans effet.

#### Scenario: Listes du réseau
- **WHEN** la présentation de `Reseau` déclare les enfants `stations` et `zones`, chacun avec `group`
- **THEN** le nœud du réseau a deux enfants, `Stations` et `Zones d'alerte`, et les stations sont sous le premier

#### Scenario: Liste vide
- **WHEN** le réseau n'a pas de zone
- **THEN** le nœud `Zones d'alerte` est montré, sans triangle

#### Scenario: Langue changée
- **WHEN** l'on passe l'application en anglais
- **THEN** le nœud a le libellé anglais de la référence, et reste déplié

### Requirement: Sélection d'un nœud intermédiaire
Un nœud intermédiaire n'est pas un objet. Un clic, ou une flèche, SHALL en faire la ligne courante, surlignée, et vider la sélection de l'arbre, qui l'envoie si elle change. Un Ctrl+clic ou un Maj+clic sur lui vaut un clic. Une plage qui le traverse MUST NOT le contenir. La flèche gauche y mène depuis un de ses objets, et de lui à l'objet qui porte la liste.

#### Scenario: Clic sur un nœud intermédiaire
- **WHEN** une station est sélectionnée, et que l'on clique sur `Stations`
- **THEN** `Stations` est seule surlignée, et l'arbre envoie une sélection vide

#### Scenario: Flèches
- **WHEN** la première station est sélectionnée, et que l'on presse la flèche gauche deux fois, puis la flèche gauche
- **THEN** la ligne courante est `Stations`, puis `Stations` est repliée, puis le réseau est sélectionné

#### Scenario: Objet reçu sous un nœud intermédiaire replié
- **WHEN** l'arbre suit la sélection, `Stations` est replié, et l'arbre reçoit une station
- **THEN** `Stations` est déplié, et la station est surlignée

### Requirement: Actions d'un nœud intermédiaire
Quand un nœud intermédiaire est surligné, une action de création SHALL s'appliquer si elle ajoute à sa liste, et l'objet créé va dans l'objet qui la porte. Les autres actions sur la sélection, suppression comprise, MUST NOT s'appliquer. Un objet créé SHALL être montré : les nœuds au-dessus de lui se déplient.

#### Scenario: Menu d'un nœud intermédiaire
- **WHEN** on fait un clic droit sur `Stations`, et que le menu de l'arbre propose d'ajouter une station, d'ajouter une zone et de supprimer
- **THEN** le menu ne propose que d'ajouter une station, et cette action ajoute une station au réseau, sélectionnée

#### Scenario: Suppression du dernier objet
- **WHEN** on supprime la seule station du réseau
- **THEN** le réseau est sélectionné

### Requirement: Marque d'erreur d'un nœud intermédiaire
Un nœud intermédiaire SHALL avoir la marque la plus grave de ses objets, sans celle des autres listes du même objet.

#### Scenario: Zone en erreur
- **WHEN** une zone a une erreur, et aucune station
- **THEN** `Zones d'alerte` et le réseau ont la marque d'erreur, et `Stations` ne l'a pas

### Requirement: Tout déplier
Un arbre dont le widget déclare `expandAll` à `true` SHALL avoir un bouton qui déplie tous ses nœuds dépliables, nœuds intermédiaires compris. La sélection et la ligne courante MUST NOT changer, et aucun événement n'est envoyé.

#### Scenario: Réseau déplié
- **WHEN** un arbre montre un réseau avec ses nœuds intermédiaires repliés, et qu'on demande de tout déplier
- **THEN** l'arbre montre toutes les stations et toutes les zones sous leur nœud, et n'a envoyé aucun événement

### Requirement: Tout replier
Un arbre dont le widget déclare `collapseAll` à `true` SHALL avoir un bouton qui remet ses nœuds dépliés comme à l'ouverture : ceux des niveaux de `expandLevels`, et eux seuls. La sélection MUST NOT changer, et aucun événement n'est envoyé. Si la ligne courante n'est plus montrée, son plus proche ancêtre montré SHALL devenir la ligne courante.

#### Scenario: Retour à l'ouverture
- **WHEN** l'arbre du réseau déclare `"expandLevels": 1`, qu'on déplie tout, puis qu'on demande de tout replier
- **THEN** l'arbre montre le réseau et ses deux nœuds intermédiaires, repliés

#### Scenario: Nœud de départ replié à la main
- **WHEN** on replie le réseau, puis qu'on demande de tout replier
- **THEN** le réseau est de nouveau déplié

#### Scenario: Objet sélectionné caché
- **WHEN** une station est sélectionnée, qu'on demande de tout replier, puis qu'on appuie sur la flèche bas
- **THEN** la station reste sélectionnée après le repli, sans événement envoyé, et la flèche mène à la ligne qui suit `Stations`

### Requirement: Mesure de « Tout déplier »
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, en compilation optimisée, tout déplier SHALL prendre moins de 200 ms. Le programme de mesure de la table SHALL donner cette mesure.

#### Scenario: Mesure du dépliage complet
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** son rapport donne le temps pour tout déplier, qui est de moins de 200 ms

### Requirement: Bandeau d'un arbre
L'interface SHALL dessiner les boutons déclarés d'un arbre au-dessus de ses lignes : tout déplier et tout replier à gauche, le suivi de la sélection à droite. Chacun a une icône d'Ortelia, et son texte (voir `ui-texts`) pour nom d'accessibilité et pour infobulle. Un clic SHALL émettre la demande correspondante, et donner le focus aux lignes de l'arbre. Un arbre sans bouton déclaré MUST NOT avoir de bandeau.

#### Scenario: Boutons de dépliage
- **WHEN** dans un test sans écran, l'arbre de l'annuaire déclare `expandAll` et `collapseAll`, et qu'on clique sur `Tout replier`, puis sur `Tout déplier`
- **THEN** l'interface émet les deux demandes pour l'arbre `arbre`, dans cet ordre, et la flèche bas passe à la ligne suivante de l'arbre

#### Scenario: Aucun bouton déclaré
- **WHEN** l'arbre de l'annuaire ne déclare aucun bouton
- **THEN** ni `Tout déplier`, ni `Tout replier`, ni `Suivre la sélection` n'est montré

### Requirement: Filtre d'un arbre
Un arbre dont le widget déclare `filter` à `true` SHALL avoir un filtre de texte. Le texte est plié et découpé en mots comme pour une table (voir `table-view`) ; un objet est trouvé si son libellé plié contient chaque mot. L'arbre SHALL montrer les objets trouvés, leurs ancêtres dépliés, et ce que les objets trouvés contiennent, replié sauf s'il mène à un autre objet trouvé. Ni l'objet de départ, ni les nœuds intermédiaires ne sont cherchés. Si aucun objet n'est trouvé, l'arbre SHALL être vide. Un filtre vide ou fait d'espaces garde tout l'arbre.

#### Scenario: Station trouvée
- **WHEN** l'arbre du réseau est replié, et qu'on filtre sur `s2`
- **THEN** l'arbre montre le réseau, `Stations` et `S2`, sans `S1` ni `Zones d'alerte`

#### Scenario: Contenu d'un objet trouvé
- **WHEN** un objet trouvé contient des objets dont le libellé ne contient pas le texte
- **THEN** il est montré replié, et le déplier les montre

#### Scenario: Rien de trouvé
- **WHEN** on filtre l'arbre du réseau sur `xyz`, ou sur `stations`
- **THEN** l'arbre est vide

#### Scenario: Libellé modifié pendant le filtre
- **WHEN** l'arbre est filtré sur `s2`, et qu'une modification donne le code `S2` à une autre station
- **THEN** l'arbre montre les deux stations

### Requirement: Dépliage pendant le filtre
Pendant un filtre, plier et déplier MUST NOT changer les nœuds que l'arbre avait dépliés avant lui ; « Tout replier » SHALL revenir au dépliage donné par le filtre. Quand le filtre s'efface, l'arbre SHALL retrouver ses nœuds dépliés d'avant ; si la ligne courante était montrée, ses ancêtres SHALL en plus se déplier, et l'interface défile jusqu'à elle.

#### Scenario: Filtre effacé
- **WHEN** l'arbre du réseau est replié, qu'on filtre sur `s2`, puis qu'on efface le filtre
- **THEN** l'arbre montre de nouveau le réseau et ses deux nœuds intermédiaires repliés

#### Scenario: Objet choisi pendant le filtre
- **WHEN** on filtre sur `s2`, qu'on clique sur `S2`, puis qu'on efface le filtre
- **THEN** `Stations` est déplié, `S2` est surligné, et `Zones d'alerte` reste replié

#### Scenario: Tout replier pendant le filtre
- **WHEN** on filtre sur `s2`, qu'on replie `Stations`, puis qu'on demande de tout replier
- **THEN** `S2` est de nouveau montré

### Requirement: Sélection et filtre d'un arbre
Un objet sélectionné que le filtre cache SHALL rester sélectionné, et un changement du filtre MUST NOT envoyer d'événement. Un objet créé par une action de l'arbre SHALL effacer le filtre. Après une suppression, l'objet qui prend la place SHALL être un objet gardé par le filtre, ou à défaut un de ses ancêtres.

#### Scenario: Objet sélectionné caché par le filtre
- **WHEN** `S1` est sélectionné, qu'on filtre sur `s2`, puis qu'on efface le filtre
- **THEN** `S1` est resté sélectionné, et l'arbre n'a envoyé aucun événement pour le filtre

#### Scenario: Station créée pendant le filtre
- **WHEN** l'arbre est filtré sur `s2`, et qu'une action de l'arbre crée une station
- **THEN** le filtre est vide, et la nouvelle station est montrée et sélectionnée

### Requirement: Mesure du filtre d'un arbre
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, en compilation optimisée, le premier filtre d'un arbre SHALL prendre moins d'une seconde, et chaque filtre suivant moins de 200 ms. Le programme de mesure de la table SHALL donner ces deux mesures.

#### Scenario: Mesure du filtre
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** son rapport donne le temps du premier filtre de l'arbre et celui du suivant, sous leurs seuils

### Requirement: Champ du filtre d'un arbre
L'interface SHALL dessiner le champ du filtre dans le bandeau de l'arbre, après les boutons de dépliage, avec le texte d'invite et le bouton d'effacement du filtre d'une table. Une saisie SHALL émettre le nouveau texte, et garder le focus dans le champ. Un arbre qui ne déclare pas `filter` MUST NOT avoir ce champ.

#### Scenario: Saisie dans l'arbre
- **WHEN** dans un test sans écran, l'arbre de l'annuaire déclare `filter`, et qu'on saisit `dup` dans son champ
- **THEN** l'arbre reçoit le filtre `dup`, saisi lettre par lettre sans perdre le focus

### Requirement: Enfants remplacés par les leurs
Les objets d'un enfant déclaré avec `inline` à `true` MUST NOT avoir de ligne : leurs propres enfants SHALL prendre leur place, dans l'ordre, et de même s'ils sont eux-mêmes remplacés. Avec `group`, ces enfants SHALL être sous le nœud intermédiaire de la référence. L'objet de départ a toujours une ligne.

#### Scenario: Capteurs sans leur station
- **WHEN** la présentation de `Reseau` déclare l'enfant `{ "path": "stations", "inline": true }`
- **THEN** les enfants du nœud du réseau sont les capteurs de la première station, puis ceux de la seconde, sans ligne pour les stations

#### Scenario: Capteurs sous un nœud intermédiaire
- **WHEN** cet enfant déclare aussi `"group": true`
- **THEN** le nœud `Stations` a pour enfants tous les capteurs

#### Scenario: Nœud intermédiaire d'un objet remplacé
- **WHEN** les stations sont remplacées, et que la présentation de `Station` déclare l'enfant `{ "path": "capteurs", "group": true }`
- **THEN** le réseau a un nœud `Capteurs` par station, et la flèche gauche, sur l'un d'eux replié, mène au réseau

### Requirement: Sélection et objets remplacés
Un objet remplacé reçu par l'arbre SHALL être ignoré ; si l'arbre suit la sélection, son plus proche ancêtre qui a une ligne SHALL être sélectionné. Après la suppression du dernier capteur d'une station remplacée, l'objet qui prend la place SHALL avoir une ligne.

#### Scenario: Station reçue
- **WHEN** les stations sont remplacées, que l'arbre suit la sélection, et qu'une table envoie une station
- **THEN** le réseau est sélectionné dans l'arbre

#### Scenario: Capteur reçu
- **WHEN** l'arbre suivi est replié, et qu'il reçoit un capteur
- **THEN** le réseau se déplie, et le capteur est surligné

#### Scenario: Dernier capteur supprimé
- **WHEN** on supprime dans l'arbre le seul capteur d'une station remplacée
- **THEN** le réseau est sélectionné

### Requirement: Lignes de l'arbre dans la hauteur de la vue
Les lignes d'un arbre SHALL défiler dans la hauteur de sa vue, si basse soit-elle : toute ligne peut être montrée entière, dès que la vue a la place d'une ligne sous son bandeau.

#### Scenario: Arbre bas
- **WHEN** dans un test sans écran, une fenêtre de 170 points de haut montre l'arbre d'un annuaire de 50 personnes, qui suit la sélection, et qu'il reçoit la cinquantième personne
- **THEN** la ligne de la cinquantième personne est dans la zone visible de l'arbre

### Requirement: Fond alterné d'un arbre
Une ligne sur deux d'un arbre, dans une vue comme dans un formulaire, SHALL avoir la teinte de fond d'une table (voir « Fond alterné » de `table-view`).

#### Scenario: Arbre de l'annuaire
- **WHEN** dans un test sans écran, on montre l'arbre de l'annuaire
- **THEN** une ligne sur deux a cette teinte
