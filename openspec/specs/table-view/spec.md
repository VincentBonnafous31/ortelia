# table-view Specification

## Purpose

Afficher les objets d'une liste de l'application dans une table : colonnes configurées ou déduites du modèle, tri multiple, filtre global, largeur et ordre des colonnes modifiables, avec des performances tenues jusqu'à 100 000 lignes.

## Requirements

### Requirement: Lignes de la table
Une vue table SHALL afficher une ligne par objet de la liste désignée par son chemin de données, depuis la racine ou depuis l'objet reçu (voir « Liste de l'objet reçu »), ou de celles que ce chemin rassemble (voir « Listes rassemblées »), dans l'ordre de la liste tant qu'aucun tri ni filtre ne s'applique.

#### Scenario: Personnes de l'annuaire
- **WHEN** la table de `test-data/annuaire` est calculée, sans tri ni filtre
- **THEN** elle a dix lignes, dans l'ordre de `personnes.json`, la première étant Marie Dupont

### Requirement: Colonnes de la présentation
Les colonnes SHALL être celles de chaque classe concrète que la liste accepte, la classe affichée et ses sous-classes, dans l'ordre du modèle. Pour chacune, elles SHALL être celles de la table de la classe la plus proche, elle-même puis ses classes mères, qui en déclare une (voir `class-presentations`), dans leur ordre ; celles que les classes précédentes ont déjà SHALL être partagées (voir « Colonne partagée par plusieurs classes »). Si aucune sous-classe n'est concrète, ce sont celles de la classe affichée. Quand l'état de session de la vue est restauré, l'ordre des colonnes SHALL être celui qu'il enregistre (voir `session-state`).

#### Scenario: Colonnes configurées
- **WHEN** la présentation de `Personne` déclare les colonnes `nom`, `prenom` et `date_naissance`
- **THEN** la table a ces trois colonnes, dans cet ordre

#### Scenario: Présentation héritée
- **WHEN** la classe affichée n'a pas de présentation et que sa classe mère en a une, qui déclare une table
- **THEN** la table a les colonnes de la présentation de la classe mère

#### Scenario: Table héritée malgré une présentation sans table
- **WHEN** la classe affichée a une présentation qui ne déclare qu'un formulaire, et que sa classe mère déclare une table
- **THEN** la table a les colonnes de la table de la classe mère

#### Scenario: Colonnes de deux sous-classes
- **WHEN** la liste accepte `Releve`, dont la table a les colonnes `instant` et `valeur`, et `Lacune`, dont la table a `instant` et `cause`
- **THEN** la table a les colonnes `instant`, `valeur` et `cause`

#### Scenario: Table de la classe mère seule
- **WHEN** seule leur classe mère `Mesure` déclare une table, de colonne `instant`
- **THEN** la table a la seule colonne `instant`

### Requirement: Colonnes déduites du modèle
Si ni une classe concrète de la liste ni aucune de ses classes mères ne déclare de table, ou si celle de la plus proche ne déclare pas de colonne, ses colonnes SHALL être ses attributs, ceux à plusieurs valeurs et hérités compris, dans l'ordre du modèle (attributs des classes mères d'abord), avec la largeur, l'alignement et le format par défaut de leur type.

#### Scenario: Annuaire sans présentation
- **WHEN** `app.json` ne déclare aucune présentation pour `Personne`
- **THEN** la table a neuf colonnes : `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription` et `notes`

#### Scenario: Présentation sans table
- **WHEN** la présentation de `Personne` ne déclare qu'un libellé, et que `Personne` n'a pas de classe mère
- **THEN** la table a les neuf colonnes déduites du modèle

#### Scenario: Attributs des sous-classes
- **WHEN** `app.json` ne déclare aucune table pour `Mesure`, abstraite, ni pour ses sous-classes `Releve` et `Lacune`
- **THEN** la table a l'attribut de `Mesure`, puis ceux que `Releve` ajoute, puis ceux que `Lacune` ajoute

#### Scenario: Table sans colonne déclarée
- **WHEN** la section table de `Personne` ne déclare que `filter`
- **THEN** la table a les neuf colonnes déduites du modèle

#### Scenario: Attribut à plusieurs valeurs
- **WHEN** `app.json` ne déclare aucune table pour `Station`, dont `tags` est une liste de textes
- **THEN** la table a une colonne `tags`, à la place de cet attribut dans le modèle

### Requirement: Texte des en-têtes
L'en-tête d'une colonne SHALL être le libellé de son attribut, cherché pour la classe affichée si elle a cet attribut, sinon pour la première classe qui l'a. Si l'attribut a une unité, celle qui est affichée (voir `units`) SHALL suivre le libellé entre parenthèses, par son symbole ; dans une colonne partagée, seulement si toutes les classes ont la même unité affichée. L'en-tête d'une colonne lue sur un conteneur SHALL commencer par le libellé de la classe que déclare `of`, suivi de deux-points et de celui de la propriété ; sans `path`, c'est le libellé de la classe seul.

#### Scenario: En-tête avec unité
- **WHEN** la colonne `taille`, d'unité `m`, a pour libellé `Taille`
- **THEN** son en-tête est `Taille (m)`

#### Scenario: Unités différentes
- **WHEN** deux sous-classes ont chacune un attribut `valeur`, l'un en `mm`, l'autre en `degC`, qui partagent une colonne
- **THEN** son en-tête n'a pas d'unité

#### Scenario: En-tête d'une colonne de conteneur
- **WHEN** la table des interventions a les colonnes `{ "of": "Station" }` et `{ "of": "Station", "path": "altitude" }`, d'unité `m`
- **THEN** leurs en-têtes sont `Station` et `Station : Altitude (m)` ; en anglais, le deux-points n'a pas d'espace devant lui

#### Scenario: Unités différentes affichées dans la même
- **WHEN** deux sous-classes ont chacune un attribut `portee`, l'un en `m`, l'autre en `km`, qui partagent une colonne, et que les distances s'affichent en `km`
- **THEN** son en-tête se termine par `(km)`

### Requirement: Tri initial
Au démarrage, la table SHALL être triée selon le tri de l'état de session de sa vue, s'il est restauré (voir `session-state`), même vide ; sinon selon le `sort` de la table de la classe affichée, s'il y en a un ; sinon selon celui de la première classe concrète de la liste dont la table en a un ; sinon dans l'ordre de la liste. Un critère sur un attribut sans colonne SHALL être ignoré. Une table qui ne se trie pas (`sortable` faux, ou sans en-tête) MUST NOT reprendre le tri de l'état de session.

#### Scenario: Tri initial de l'annuaire
- **WHEN** la présentation de `Personne` déclare le tri `nom` croissant, sans état de session
- **THEN** la première ligne est Bernard et la dernière Robert

#### Scenario: Tri de l'état de session
- **WHEN** la présentation de `Personne` déclare le tri `nom` croissant, et que l'état de session restauré enregistre le tri `nom` décroissant
- **THEN** la première ligne est Robert et la dernière Bernard

#### Scenario: Tri retiré par l'utilisateur
- **WHEN** la présentation de `Personne` déclare le tri `nom` puis `prenom`, et que l'état de session restauré enregistre un tri vide
- **THEN** la table est dans l'ordre de la liste

#### Scenario: Tri d'une sous-classe
- **WHEN** `Mesure` ne déclare pas de table, et que celle de sa sous-classe `Releve` est triée par `instant` décroissant
- **THEN** la table des mesures est triée par `instant` décroissant, lacunes comprises

### Requirement: Tri sur une colonne
Si les options de la table ne déclarent pas `sortable` à `false`, un clic simple sur un en-tête SHALL trier sur cette seule colonne, en remplaçant le tri en cours. Les clics suivants sur la même colonne SHALL faire passer son sens de croissant à décroissant, puis à sans tri, puis de nouveau à croissant.

#### Scenario: Cycle du tri
- **WHEN** on clique trois fois sur l'en-tête `nom` d'une table sans tri
- **THEN** la table est triée par nom croissant, puis décroissant, puis revient à l'ordre de la liste

#### Scenario: Remplacement du tri
- **WHEN** la table est triée par `nom` puis `prenom`, et qu'on clique sur `date_naissance`
- **THEN** la table n'est plus triée que par `date_naissance` croissant

#### Scenario: Table qui ne se trie pas
- **WHEN** la section table de `Personne` déclare `"sortable": false` et le tri `nom`, et que l'on clique sur l'en-tête `prenom`
- **THEN** la table reste triée par `nom`, dont l'en-tête garde son indicateur de tri

### Requirement: Tri multiple
Un Maj+clic sur un en-tête SHALL ajouter sa colonne en dernier critère de tri, en sens croissant, si elle n'est pas triée ; sinon il SHALL faire avancer son sens dans le même cycle, et la retirer du tri au passage à « sans tri », sans toucher aux autres critères.

#### Scenario: Ajout d'un second critère
- **WHEN** la table est triée par `situation` croissant, et qu'on fait Maj+clic sur `nom`
- **THEN** la table est triée par situation, puis par nom pour une même situation

#### Scenario: Retrait d'un critère
- **WHEN** la table est triée par `situation` croissant puis `nom` décroissant, et qu'on fait Maj+clic sur `nom`
- **THEN** la table n'est plus triée que par `situation` croissant

### Requirement: Indicateurs de tri
L'en-tête d'une colonne triée SHALL montrer le sens de son tri. Si plusieurs colonnes sont triées, il SHALL montrer aussi son rang, à partir de 1.

#### Scenario: Deux critères
- **WHEN** la table est triée par `situation` croissant puis `nom` décroissant
- **THEN** l'en-tête de `situation` indique croissant et le rang 1, celui de `nom` décroissant et le rang 2, et les autres aucun tri

### Requirement: Ordre des valeurs
Le tri SHALL être stable : à égalité sur tous les critères, l'ordre de la liste est conservé. Les valeurs absentes SHALL venir en dernier, quel que soit le sens. Les nombres, dates et dates-heures SHALL suivre leur ordre naturel, `false` SHALL précéder `true`, et les énumérés SHALL suivre l'ordre de leurs littéraux dans le modèle.

#### Scenario: Valeur absente en dernier
- **WHEN** la table est triée par `situation`, croissant puis décroissant, et qu'une personne n'a pas de situation
- **THEN** cette personne est la dernière ligne dans les deux cas

#### Scenario: Énumérés dans l'ordre du modèle
- **WHEN** la table est triée par `situation` croissant
- **THEN** les célibataires viennent d'abord, puis les mariés, les pacsés, les divorcés et les veufs, quel que soit leur libellé

#### Scenario: Égalité
- **WHEN** la table est triée par `contact_autorise` croissant
- **THEN** les personnes sans autorisation viennent d'abord, et dans chaque groupe les personnes gardent l'ordre de `personnes.json`

### Requirement: Comparaison des textes
Les textes SHALL être comparés après pliage : passage en minuscules, puis décomposition canonique (NFD) et retrait des marques combinantes, comme les accents. À égalité des textes pliés, le tri reste stable.

#### Scenario: Accents et casse
- **WHEN** on trie par ordre croissant les noms `Émile`, `de La Tour`, `Dupont`, `éric` et `Durand`
- **THEN** l'ordre est `de La Tour`, `Dupont`, `Durand`, `Émile`, `éric`

### Requirement: Filtre global
Une table dont les options déclarent `filter` SHALL avoir un filtre de texte. Le texte saisi est plié comme pour le tri, puis découpé en mots aux espaces ; une ligne SHALL être gardée si chaque mot apparaît dans le texte affiché, plié, d'au moins une de ses colonnes montrées. Un filtre vide ou fait d'espaces garde toutes les lignes.

#### Scenario: Deux mots dans deux colonnes
- **WHEN** on saisit `marie dup` dans le filtre de l'annuaire
- **THEN** seule la ligne de Marie Dupont reste

#### Scenario: Recherche dans le texte affiché
- **WHEN** on saisit `1985` dans le filtre, et que la date de naissance s'affiche `12/03/1985`
- **THEN** la ligne de Marie Dupont reste

#### Scenario: Recherche dans le libellé d'un énuméré
- **WHEN** le littéral `PACSE` a pour libellé `Pacsé(e)` et qu'on saisit `pacsé`
- **THEN** seule la personne pacsée reste

#### Scenario: Cases à cocher ignorées
- **WHEN** on saisit `true` dans le filtre, et qu'aucun texte affiché ne contient `true`
- **THEN** aucune ligne ne reste, bien que des personnes aient `contact_autorise` à vrai

#### Scenario: Table sans filtre
- **WHEN** les options de la table ne déclarent pas `filter`
- **THEN** elle ne donne pas de filtre à l'interface

#### Scenario: Colonne masquée
- **WHEN** le filtre `1985` ne trouve qu'une date de naissance, et que l'on masque la colonne `date_naissance`
- **THEN** aucune ligne ne reste ; elle revient quand on montre de nouveau la colonne

### Requirement: Filtre et tri combinés
Les filtres SHALL s'appliquer à l'ordre trié : les lignes gardées restent dans l'ordre du tri. Une table dont les options déclarent `counter` SHALL fournir le nombre de lignes affichées et le nombre total d'objets de la liste ; sans `filter`, ni `columnFilter`, ni filtre préparé, le seul nombre d'objets.

#### Scenario: Compteur
- **WHEN** le filtre ne garde que trois des dix personnes
- **THEN** la table annonce `3 / 10`

#### Scenario: Compteur sans filtre
- **WHEN** les options de la table déclarent `counter` sans `filter` ni `columnFilter`
- **THEN** la table annonce `10`

#### Scenario: Compteur d'une colonne filtrée
- **WHEN** les options de la table déclarent `counter` et `columnFilter` sans `filter`, et que le filtre d'une colonne garde trois des dix personnes
- **THEN** la table annonce `3 / 10`

#### Scenario: Compteur d'un filtre préparé
- **WHEN** la section table de `Personne` déclare `counter` et un filtre préparé sur `situation` égale à `MARIE`, sans `filter` ni `columnFilter`
- **THEN** la table annonce `10 / 10`, puis `3 / 10` quand on choisit ce filtre

### Requirement: Largeur des colonnes
Chaque colonne SHALL avoir une largeur : celle de l'état de session de sa vue, s'il est restauré et l'enregistre (voir `session-state`), sinon celle de sa présentation, sinon une largeur par défaut selon son type, augmentée de la place de l'icône si la colonne montre une icône et sa valeur. Si les options de la table ne déclarent pas `resizable` à `false`, l'utilisateur SHALL pouvoir élargir ou rétrécir une colonne. Son redimensionnement SHALL changer la largeur de cette colonne seulement, et cette largeur SHALL la suivre quand elle change de place.

#### Scenario: Largeur qui suit sa colonne
- **WHEN** on élargit la colonne `nom` à 200 points, puis qu'on la déplace en troisième position
- **THEN** la colonne `nom` a toujours 200 points de large, et les autres colonnes gardent leur largeur

#### Scenario: Largeur par défaut avec une icône
- **WHEN** la colonne `situation` déclare une icône et pas de largeur
- **THEN** elle est plus large que sans icône, de la place de l'icône

#### Scenario: Largeur de l'état de session
- **WHEN** la présentation donne 140 points à la colonne `nom`, et que l'état de session restauré lui en donne 180
- **THEN** la colonne `nom` a 180 points de large

#### Scenario: Largeurs fixes
- **WHEN** la section table de `Personne` déclare `"resizable": false`, et qu'une intention donne 200 points à `nom`
- **THEN** `nom` garde la largeur de sa présentation

### Requirement: Ordre des colonnes
Si les options de la table ne déclarent pas `movable` à `false`, on SHALL pouvoir déplacer une colonne en glissant son en-tête sur une autre position. Les autres colonnes gardent leur ordre relatif ; le tri et le filtre restent inchangés.

#### Scenario: Déplacement d'une colonne
- **WHEN** on dépose l'en-tête de `date_naissance` (troisième) avant celui de `nom` (premier)
- **THEN** l'ordre des colonnes devient `date_naissance`, `nom`, `prenom`, et les lignes ne changent pas

#### Scenario: Colonne déplacée par-dessus une colonne masquée
- **WHEN** la table a `nom`, `taille` masquée et `prenom`, que l'on dépose `nom` sur `prenom`, puis que l'on montre `taille`
- **THEN** l'ordre des colonnes est `taille`, `prenom`, `nom`

#### Scenario: Colonnes fixes
- **WHEN** la section table de `Personne` déclare `"movable": false`, et que dans un test sans écran on glisse l'en-tête `Prénom` sur celui de `Nom`
- **THEN** l'ordre des colonnes n'a pas changé

### Requirement: Index recalculés à chaque révision
L'ordre et la sélection des lignes SHALL être recalculés quand la révision du Document change, et seulement dans ce cas ou quand le tri, le filtre ou les colonnes changent.

#### Scenario: Modification d'une valeur triée
- **WHEN** la table est triée par `nom`, et qu'une transaction du Document renomme Bernard en Zola
- **THEN** à l'image suivante, Zola est la dernière ligne

#### Scenario: Pas de recalcul sans changement
- **WHEN** la table est affichée plusieurs fois sans changement de révision, de tri, de filtre ni de colonnes
- **THEN** l'index des lignes n'est calculé qu'une fois

### Requirement: Seules les lignes visibles sont formatées
Le texte des cellules SHALL n'être calculé que pour les lignes demandées par l'interface, c'est-à-dire les lignes visibles, sauf pour le filtre, qui a besoin du texte de toutes les lignes.

#### Scenario: Défilement d'une grande table
- **WHEN** l'interface demande les lignes 120 à 160 d'une table de 50 000 personnes sans filtre
- **THEN** seules ces 41 lignes sont formatées

### Requirement: Performances du tri et du filtre
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, en compilation optimisée, le tri sur une colonne de texte SHALL prendre moins de 200 ms. La préparation du texte de toutes les lignes pour le filtre SHALL prendre moins d'une seconde, et chaque application d'un filtre ensuite moins de 200 ms. L'ouverture du filtre d'une colonne de textes, avec la liste de ses valeurs, SHALL prendre moins de 200 ms, chaque changement d'un filtre de colonne et le choix d'un filtre préparé aussi.

#### Scenario: Mesure sur 100 000 personnes
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** le tri par `nom` prend moins de 200 ms, la préparation du filtre moins d'une seconde, le filtre `dup` moins de 200 ms, et l'ouverture du filtre de `nom` puis une valeur décochée et le choix d'un filtre préparé moins de 200 ms chacun

### Requirement: Interactions traduites en intentions
L'interface SHALL traduire un clic sur un en-tête en demande de tri (avec l'indication de Maj), un glisser-déposer d'en-tête en déplacement de colonne, un redimensionnement en nouvelle largeur et une saisie dans le filtre en nouveau texte de filtre ; elle SHALL NOT trier, filtrer ni formater elle-même.

#### Scenario: Clic et Maj+clic
- **WHEN** dans un test sans écran, on clique sur l'en-tête `Nom`, puis on fait Maj+clic sur l'en-tête `Prénom`
- **THEN** l'interface émet une demande de tri sur `nom` sans ajout, puis une demande de tri sur `prenom` avec ajout

#### Scenario: Saisie du filtre
- **WHEN** dans un test sans écran, on saisit `dup` dans le champ de filtre
- **THEN** l'interface émet une demande de filtre de texte `dup`

#### Scenario: Glisser-déposer d'un en-tête
- **WHEN** dans un test sans écran, on glisse l'en-tête `Né le` sur celui de `Nom`
- **THEN** l'interface émet une demande de déplacement de la troisième colonne en première position, et aucune demande de tri

### Requirement: Affichage du view-model de la table
L'interface SHALL afficher les en-têtes, leurs indicateurs de tri, le texte des cellules, les cases à cocher, l'icône des lignes et le compteur fournis par la présentation.

#### Scenario: Table de l'annuaire affichée
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine une image
- **THEN** les en-têtes `Nom` et `Prénom`, la cellule `Dupont` et le compteur `10 / 10` sont présents

### Requirement: Sélection par clic
Un clic sur une ligne SHALL la sélectionner seule, à la place de toute la sélection précédente, objets cachés par le filtre compris. Elle SHALL devenir la ligne d'ancrage et la ligne courante.

#### Scenario: Deux clics
- **WHEN** dans l'annuaire, on clique sur la ligne de `Dupont`, puis sur celle de `Martin`
- **THEN** seul `Martin` est sélectionné

### Requirement: Sélection par Ctrl+clic
Un Ctrl+clic sur une ligne SHALL l'ajouter à la sélection si elle n'y est pas, et l'en retirer sinon, sans changer le reste de la sélection. Elle SHALL devenir la ligne d'ancrage et la ligne courante.

#### Scenario: Ajout d'une ligne
- **WHEN** on clique sur la ligne de `Dupont`, puis on fait Ctrl+clic sur celle de `Martin`
- **THEN** `Dupont` et `Martin` sont sélectionnés

#### Scenario: Retrait d'une ligne
- **WHEN** `Dupont` et `Martin` sont sélectionnés, et qu'on fait Ctrl+clic sur la ligne de `Dupont`
- **THEN** seul `Martin` est sélectionné

### Requirement: Sélection d'une plage par Maj+clic
Un Maj+clic sur une ligne SHALL sélectionner, à la place de la sélection précédente, les lignes affichées de la ligne d'ancrage jusqu'à elle, incluses. La ligne d'ancrage SHALL rester la même, et la ligne cliquée SHALL devenir la ligne courante. Sans ligne d'ancrage affichée, un Maj+clic SHALL agir comme un clic. Avec Ctrl et Maj à la fois, Maj l'emporte.

#### Scenario: Plage vers le bas
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Dupont`, puis qu'on fait Maj+clic sur celle de `Lefebvre`
- **THEN** `Dupont`, `Durand`, `Garcia` et `Lefebvre` sont sélectionnés, et eux seuls

#### Scenario: Plage vers le haut
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Lefebvre`, puis qu'on fait Maj+clic sur celle de `Dupont`
- **THEN** `Dupont`, `Durand`, `Garcia` et `Lefebvre` sont sélectionnés, et eux seuls

#### Scenario: Plage réduite depuis la même ancre
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Dupont`, qu'on fait Maj+clic sur celle de `Lefebvre`, puis Maj+clic sur celle de `Durand`
- **THEN** `Dupont` et `Durand` sont sélectionnés, et eux seuls

#### Scenario: Ancrage caché par le filtre
- **WHEN** on clique sur la ligne de `Dupont`, qu'on filtre sur `martin`, puis qu'on fait Maj+clic sur la ligne de `Martin`
- **THEN** seul `Martin` est sélectionné

### Requirement: Sélection au clavier
Quand la table a le focus du clavier, la flèche bas SHALL sélectionner seule la ligne affichée qui suit la ligne courante, et la flèche haut celle qui la précède. La ligne atteinte SHALL devenir la ligne d'ancrage et la ligne courante. Sans ligne courante affichée, l'une ou l'autre flèche SHALL sélectionner seule la première ligne. Au bout de la table, la flèche SHALL ne rien changer.

#### Scenario: Flèche bas
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Dupont`, puis qu'on presse la flèche bas
- **THEN** seul `Durand` est sélectionné

#### Scenario: Flèche haut sur la première ligne
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Bernard`, la première, puis qu'on presse la flèche haut
- **THEN** seul `Bernard` est sélectionné, et la table n'envoie aucun événement pour la flèche

#### Scenario: Sans ligne courante
- **WHEN** l'annuaire est trié par `nom`, que la table n'a pas de ligne courante, et que la présentation reçoit la demande de ligne suivante
- **THEN** seul `Bernard` est sélectionné

### Requirement: Focus de la table
La table SHALL prendre le focus du clavier au clic sur l'une de ses lignes. Tant qu'elle l'a, les flèches haut et bas SHALL servir à la sélection, et non à passer le focus à un autre widget.

#### Scenario: Focus après un clic
- **WHEN** dans un test sans écran, on clique sur la cellule `Dupont`, puis qu'on presse deux fois la flèche bas
- **THEN** l'interface émet une demande de sélection de la ligne de `Dupont`, puis deux demandes de ligne suivante

### Requirement: Défilement jusqu'à la ligne courante
Quand une flèche change la ligne courante, l'interface SHALL faire défiler la table juste assez pour montrer cette ligne.

#### Scenario: Flèche bas sous la dernière ligne visible
- **WHEN** dans un test sans écran, une table de 50 personnes ne montre que ses premières lignes, qu'on clique sur la dernière ligne visible, puis qu'on presse trois fois la flèche bas
- **THEN** la cellule de la ligne sélectionnée est dans la zone visible de la table

### Requirement: Sélection gardée par objet
La sélection SHALL être un ensemble d'objets, et non de positions : elle SHALL rester la même quand le tri, le filtre, l'ordre ou la largeur des colonnes changent.

#### Scenario: Nouveau tri
- **WHEN** `Dupont` est sélectionné dans l'annuaire trié par `nom`, et que l'on trie par `prenom`
- **THEN** `Dupont` est toujours seul sélectionné, et la ligne surlignée est la sienne, à sa nouvelle place

### Requirement: Objet sélectionné caché par le filtre
Un objet sélectionné que le filtre cache SHALL rester sélectionné, sans ligne surlignée, et sa ligne SHALL être de nouveau surlignée quand le filtre la montre. Un changement du filtre MUST NOT envoyer d'événement.

#### Scenario: Personne cachée puis montrée
- **WHEN** `Martin` est sélectionné dans l'annuaire, qu'on filtre sur `dup`, puis qu'on efface le filtre
- **THEN** pendant le filtre, `Martin` est toujours sélectionné, aucune ligne n'est surlignée, et la vue `proprietes` montre toujours `Martin` ; après, la ligne de `Martin` est surlignée

### Requirement: Objet retiré de la sélection
Un objet retiré du document SHALL sortir de la sélection, dès la préparation qui suit la transaction qui l'a retiré.

#### Scenario: Personne supprimée
- **WHEN** `Dupont` et `Martin` sont sélectionnés, puis qu'une transaction du document supprime `Dupont`
- **THEN** après la préparation suivante, seul `Martin` est sélectionné

#### Scenario: Liste remplacée
- **WHEN** `Dupont` est sélectionné, puis que la branche `/annuaire/personnes` est remplacée par une autre liste
- **THEN** après la préparation suivante, rien n'est sélectionné

### Requirement: Envoi de la sélection
Une table qui a un canal d'envoi SHALL y envoyer un événement `Select` à chaque changement de sa sélection, par l'utilisateur ou par le retrait d'objets du document. Les objets SHALL y être dans l'ordre de la liste du document. Elle MUST NOT envoyer d'événement quand sa sélection ne change pas. Une table du document des problèmes envoie les objets fautifs, et seulement aux changements faits par l'utilisateur (voir `problems-view`).

#### Scenario: Plage dans l'ordre du document
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Dupont`, puis qu'on fait Maj+clic sur celle de `Lefebvre`
- **THEN** le dernier événement envoyé porte `Dupont`, `Durand`, `Lefebvre` et `Garcia`, dans l'ordre du fichier `personnes.json`

#### Scenario: Clic sur la ligne déjà sélectionnée
- **WHEN** `Dupont` est seul sélectionné, et qu'on clique de nouveau sur sa ligne
- **THEN** la table n'envoie aucun événement

#### Scenario: Retrait envoyé
- **WHEN** `Dupont` et `Martin` sont sélectionnés, puis qu'une transaction du document supprime `Dupont`
- **THEN** à la préparation suivante, la table envoie un événement `Select` qui porte le seul objet `Martin`

#### Scenario: Problème retiré sans envoi
- **WHEN** dans l'éditeur, le problème d'un nom d'attribut invalide est sélectionné dans la table des problèmes, puis on corrige ce nom et applique
- **THEN** à la préparation suivante, la table des problèmes n'envoie aucun événement

### Requirement: Surlignage des lignes sélectionnées
La présentation SHALL indiquer, pour chaque ligne affichée, si son objet est sélectionné, et l'interface SHALL surligner les lignes sélectionnées.

#### Scenario: Deux lignes sélectionnées
- **WHEN** l'annuaire est trié par `nom`, et que `Dupont` et `Martin` sont sélectionnés
- **THEN** la deuxième et la sixième ligne sont sélectionnées, et les autres ne le sont pas

### Requirement: Réception d'une sélection
Une table qui reçoit un événement `Select` SHALL remplacer sa sélection par les objets reçus qui sont dans sa liste, objets cachés par le filtre compris, et ignorer les autres. Le premier d'entre eux SHALL devenir la ligne d'ancrage et la ligne courante. La table MUST NOT défiler, sauf si elle suit la sélection (voir « Suivi de la sélection reçue »), ou si sa pile d'onglets la montre pour cet événement (voir `tab-stacks`).

#### Scenario: Table synchronisée
- **WHEN** deux tables des personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit, et qu'on sélectionne `Dupont`, puis `Martin` par Ctrl+clic, dans `a`
- **THEN** `b` a pour sélection `Dupont` et `Martin`, et ses lignes sont surlignées

#### Scenario: Objet hors de la liste
- **WHEN** la table `b`, qui reçoit le canal `c`, reçoit un événement `Select` qui porte l'objet `Annuaire` et la personne `Dupont`
- **THEN** `b` a pour seule sélection `Dupont`

#### Scenario: Pas de défilement
- **WHEN** dans un test sans écran, deux tables de 50 personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit, ne montrent que leurs premières lignes, et que `a` envoie la sélection de la cinquantième personne
- **THEN** `b` a pour sélection la cinquantième personne, et la cellule de sa première ligne est toujours visible

### Requirement: Interactions de sélection traduites en intentions
L'interface SHALL traduire un clic sur une ligne en demande de sélection de cette ligne, avec l'indication de Ctrl et de Maj, et, quand la table a le focus, les flèches haut et bas en demandes de ligne précédente et suivante. Elle SHALL NOT calculer la sélection elle-même.

#### Scenario: Clic, Ctrl+clic et Maj+clic sur des lignes
- **WHEN** dans un test sans écran, l'annuaire étant trié par `nom`, on clique sur la cellule `Dupont`, on fait Ctrl+clic sur la cellule `Martin`, puis Maj+clic sur la cellule `Garcia`
- **THEN** l'interface émet, dans cet ordre, une demande de sélection de la deuxième ligne sans Ctrl ni Maj, de la sixième avec Ctrl, et de la quatrième avec Maj

#### Scenario: Flèches dans le filtre
- **WHEN** dans un test sans écran, on clique dans le champ de filtre, puis qu'on presse la flèche bas
- **THEN** l'interface n'émet aucune demande de ligne suivante

### Requirement: Icône d'une cellule
La cellule d'une colonne qui déclare une icône (voir `app-config`) SHALL avoir, en plus de sa valeur, une icône calculée pour l'objet de la ligne, avec les valeurs courantes du document :
- `ObjectIcon` : l'icône et les décorations que la présentation de la classe de l'objet donne dans le jeu de la vue (voir `icons`), sans marque de validation ;
- `ConditionalIcon` : l'image de son attribut `image`, sinon l'icône de sa première règle vraie, sinon son icône par défaut, sinon aucune, et ses décorations vraies, selon les règles d'une section `icon`.

Une condition SHALL pouvoir porter sur toute propriété de l'objet de la ligne, montrée ou non par la table. Une colonne qui ne déclare pas d'icône n'en a pas, et une colonne déduite du modèle non plus.

#### Scenario: Icône de l'objet
- **WHEN** dans une copie de l'annuaire, la colonne `nom` déclare `"icon": { "_type_": "ObjectIcon" }`
- **THEN** la cellule `Dupont` de cette colonne a l'icône `personne` et le texte `Dupont`, et les autres colonnes n'ont pas d'icône

#### Scenario: Première règle vraie
- **WHEN** la colonne `situation` a une règle `situation` égal à `MARIE` donne `mariage`, puis une règle `situation` renseignée donne `autre`
- **THEN** l'icône est `mariage` pour une personne mariée, `autre` pour une personne célibataire, et une personne sans situation n'en a pas

#### Scenario: Condition sur une autre propriété
- **WHEN** la colonne `nom` a une décoration de condition `contact_autorise` égal à `false`
- **THEN** les cellules des trois personnes dont `contact_autorise` vaut `false` ont cette décoration, que la table montre ou non la colonne `contact_autorise`

#### Scenario: Valeur modifiée
- **WHEN** une transaction du document change la situation d'une personne de `CELIBATAIRE` en `MARIE`
- **THEN** à la révision suivante, l'icône de sa cellule est `mariage`

#### Scenario: Classe sans icône
- **WHEN** la colonne `nom` déclare `ObjectIcon`, et que la présentation de `Personne` n'a pas de section `icon`
- **THEN** l'application s'ouvre, et les cellules de cette colonne ont leur texte, sans icône

### Requirement: Valeur masquée
Une colonne qui déclare `"hideValue": true` SHALL ne montrer dans ses cellules que leur icône : ni texte, ni case à cocher. Sa valeur SHALL être donnée à part, comme texte de la cellule, un booléen valant le texte de `vrai` ou de `faux` dans la langue courante, et une valeur absente n'ayant pas de texte. Le tri, l'en-tête et le filtre de la colonne SHALL être ceux de sa valeur, comme si elle était montrée. L'icône SHALL suivre l'alignement déclaré de la colonne (`align`), et être centrée sinon.

#### Scenario: Case à cocher remplacée
- **WHEN** la colonne `contact_autorise` masque sa valeur, avec une règle `contact_autorise` égal à `true` donne `autorise` et l'icône par défaut `interdit`
- **THEN** la cellule d'une personne qui autorise le contact a l'icône `autorise`, sans case, et le texte `vrai`

#### Scenario: Tri d'une valeur masquée
- **WHEN** la colonne `situation` masque sa valeur, et que l'on trie par elle
- **THEN** les lignes sont dans l'ordre des littéraux du modèle, comme si la valeur était montrée

#### Scenario: Filtre d'une valeur masquée
- **WHEN** la même colonne masque sa valeur, et que l'on saisit `pacsé` dans le filtre
- **THEN** seule la personne pacsée reste

### Requirement: Icônes calculées pour les lignes montrées
Les conditions d'une colonne SHALL n'être évaluées que pour les lignes demandées par l'interface, sauf celles qui comparent un objet à ses voisins (`Unique`, voir `conditions`) : leurs icônes SHALL être calculées pour toutes les lignes une seule fois par révision, les valeurs des voisins n'étant comptées qu'une fois.

#### Scenario: Défilement d'une grande table
- **WHEN** l'interface demande les lignes 120 à 160 d'une table de 50 000 personnes dont une colonne a deux règles sans `Unique`
- **THEN** les conditions ne sont évaluées que pour ces 41 lignes

#### Scenario: Nom en double
- **WHEN** la colonne `nom` de cette table a une règle dont la condition est la négation de `Unique` sur `nom`, et que la table est montrée plusieurs fois sans changement de révision
- **THEN** les cellules des personnes de même nom ont l'icône de cette règle, et les valeurs n'ont été comptées qu'une fois

### Requirement: Dessin d'une icône dans une cellule
L'interface SHALL dessiner l'icône d'une cellule comme celle d'une ligne d'arbre (voir `icons`), au bord gauche de la cellule, la valeur gardant son alignement dans la place qui reste. Cette place SHALL être la même sur toutes les lignes de la colonne, avec ou sans icône. Le texte d'une valeur masquée SHALL être l'infobulle de sa cellule et le nom de son icône pour l'accessibilité. L'interface MUST NOT calculer quelle icône montrer.

#### Scenario: Textes alignés
- **WHEN** dans un test sans écran, la colonne `situation` montre une icône pour les personnes mariées seulement
- **THEN** les textes de la colonne ont le même bord gauche, et l'icône d'une personne mariée est à gauche de son texte

#### Scenario: Nombre aligné à droite
- **WHEN** dans un test sans écran, la colonne `nombre_enfants` déclare une icône par défaut
- **THEN** les icônes ont le même bord gauche, et les nombres le même bord droit

#### Scenario: Valeur masquée nommée
- **WHEN** dans un test sans écran, la colonne `situation` masque sa valeur
- **THEN** la cellule d'une personne mariée contient une image nommée `Marié(e)`, et aucun texte

#### Scenario: Clic sur une icône
- **WHEN** dans un test sans écran, on clique sur l'icône d'une cellule
- **THEN** l'interface émet la demande de sélection de sa ligne

### Requirement: Suivi de la sélection reçue
Une table dont le widget déclare `followSelection` SHALL avoir, à droite de son bandeau, un bouton `Suivre la sélection`, le même que celui d'un arbre, qui se clique pour changer d'état. Tant qu'il est actif, la table qui reçoit un événement `Select` SHALL défiler juste assez pour montrer sa ligne courante, une fois. Un objet caché par le filtre reste caché, et la table ne défile pas : son filtre MUST NOT changer. Rendre le bouton actif ne fait rien défiler avant l'événement suivant.

#### Scenario: Ligne reçue montrée
- **WHEN** dans un test sans écran, deux tables de 50 personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit et le suit, ne montrent que leurs premières lignes, et que `a` envoie la sélection de la cinquantième personne
- **THEN** la cellule de cette personne est visible dans `b`

#### Scenario: Suivi inactif
- **WHEN** on rend inactif le bouton de `b`, et que `a` envoie la sélection de la cinquantième personne
- **THEN** `b` la sélectionne et ne défile pas

#### Scenario: Personne cachée par le filtre
- **WHEN** `b` est filtrée par `dup`, et que `a` envoie la sélection de `Martin`
- **THEN** `b` garde son filtre et ses lignes, et a `Martin` pour sélection

### Requirement: Liste de l'objet reçu
Une table qui déclare `from` SHALL montrer la liste, ou les listes rassemblées, que son chemin atteint depuis un objet de départ, donné par les objets reçus : chacun, s'il est de la classe `from` ou d'une sous-classe, sinon celui d'où le chemin l'atteint. Elle SHALL y sélectionner les objets reçus. Elle SHALL être vide avant le premier événement, quand cet objet n'est pas le même pour tous, et quand il n'est plus dans le document. Changer de liste SHALL garder colonnes, tri, filtre et largeurs, sans rien envoyer.

#### Scenario: Capteur sélectionné
- **WHEN** l'arbre envoie sur un canal que reçoit la table `mesures`, qui part de `Capteur`, et qu'on y sélectionne le capteur `T1`, puis `T2`
- **THEN** la table montre les mesures de `T1`, puis celles de `T2`, sans sélection

#### Scenario: Autre objet sélectionné
- **WHEN** on sélectionne ensuite une station dans l'arbre
- **THEN** la table est vide

#### Scenario: Mesure reçue
- **WHEN** la table reçoit une mesure de `T1`, envoyée par une autre vue
- **THEN** elle montre les mesures de `T1`, et cette mesure est sélectionnée

#### Scenario: Capteurs différents
- **WHEN** l'événement porte `T1` et `T2`, ou une mesure de chacun
- **THEN** la table est vide

#### Scenario: Mesure sélectionnée dans la table
- **WHEN** la table montre les mesures de `T1`, envoie et reçoit le même canal, et qu'on y clique sur une mesure
- **THEN** elle montre toujours les mesures de `T1`, et le formulaire montre la mesure

#### Scenario: Tri gardé
- **WHEN** la table est triée par instant décroissant et filtrée par `2026`, et qu'on sélectionne un autre capteur
- **THEN** les mesures de ce capteur sont triées et filtrées de même

#### Scenario: Capteur supprimé
- **WHEN** la table montre les mesures de `T1`, et qu'on supprime `T1`
- **THEN** la table est vide, puis montre la liste de l'objet que l'arbre sélectionne, s'il est un capteur

#### Scenario: Listes rassemblées de l'objet reçu
- **WHEN** une table déclare `from` `Reseau` et les données `/stations/interventions`, et reçoit une intervention
- **THEN** elle montre les interventions de toutes les stations de son réseau, et cette intervention est sélectionnée

### Requirement: Lignes de la table dans la hauteur de la vue
Les lignes d'une table SHALL défiler dans la hauteur de sa vue, si basse soit-elle : toute ligne peut être montrée entière, dès que la vue a la place d'une ligne sous ses en-têtes.

#### Scenario: Table basse
- **WHEN** dans un test sans écran, une fenêtre de 170 points de haut montre une table de 50 personnes qui suit la sélection, et qu'elle reçoit la cinquantième personne
- **THEN** la cellule de cette personne est dans la zone visible de la table

### Requirement: Colonne partagée par plusieurs classes
Deux classes d'une même liste SHALL partager la colonne de leurs propriétés de même nom : chaque ligne y montre celle de sa classe, avec le format, l'icône et le masquage de valeur que déclare la table de sa classe. La largeur et l'alignement SHALL être ceux de la première classe qui les déclare. L'unité imposée et le nombre de décimales de la première classe qui les déclare SHALL valoir pour toute la colonne ; une classe dont la propriété a une unité d'une autre grandeur SHALL garder la sienne. Une ligne dont la classe n'a pas la propriété, ou dont la table ne la montre pas, SHALL y avoir une cellule vide.

#### Scenario: Cellule vide
- **WHEN** la table des mesures a une colonne `cause`, que seule `Lacune` a
- **THEN** la ligne d'un relevé y est vide, et celle d'une lacune montre sa cause

#### Scenario: Même nom dans deux classes
- **WHEN** deux sous-classes déclarent chacune un attribut `valeur`
- **THEN** la table a une seule colonne `valeur`, où chaque ligne montre l'attribut de sa classe

#### Scenario: Icône d'une seule classe
- **WHEN** la colonne `instant` n'a une icône que dans la table de `Lacune`
- **THEN** seules les lignes des lacunes ont une icône, et toutes les valeurs de la colonne restent alignées

#### Scenario: Valeur masquée d'une seule classe
- **WHEN** seule la table de `Lacune` masque la valeur de la colonne `instant`
- **THEN** la ligne d'une lacune montre son icône seule, que sa valeur nomme pour un lecteur d'écran, et celle d'un relevé montre sa valeur

#### Scenario: Unité imposée par une seule classe
- **WHEN** deux sous-classes ont chacune un attribut `portee`, l'un en `m`, l'autre en `km`, et que seule la table de la seconde déclare `"unit": "km"` et `"decimals": 1`
- **THEN** toutes les lignes sont en kilomètres, avec une décimale, et l'en-tête se termine par `(km)`

### Requirement: Tri d'une colonne partagée
Une ligne sans valeur dans la colonne triée, parce que sa classe n'a pas la propriété ou qu'elle n'est pas renseignée, SHALL être à la fin, dans les deux sens. Des valeurs de types différents SHALL être groupées par type. Des nombres dont l'unité du modèle diffère d'une classe à l'autre SHALL être comparés dans l'unité affichée, quand il y en a une, entiers et décimaux ensemble ; de même dans la table d'un formulaire.

#### Scenario: Tri sur l'attribut d'une sous-classe
- **WHEN** on trie la table des mesures par `valeur`, croissant puis décroissant
- **THEN** les relevés sont dans l'ordre demandé, et les lacunes restent à la fin

#### Scenario: Types différents
- **WHEN** une colonne partagée montre un entier pour une classe et une date pour l'autre, et qu'on la trie
- **THEN** les entiers sont ensemble, dans l'ordre, et les dates aussi

#### Scenario: Énumérés différents
- **WHEN** une colonne partagée montre un énuméré pour une classe et un autre pour la seconde, et qu'on la trie
- **THEN** les littéraux de chaque énuméré sont ensemble, dans l'ordre de leur déclaration

#### Scenario: Tri de deux unités du modèle
- **WHEN** une colonne partagée montre 1250 m pour une classe et 12 km pour l'autre, que les distances s'affichent en `km`, et qu'on la trie
- **THEN** `1,25` est avant `12`

### Requirement: Options d'une table
Une vue table SHALL avoir les options d'une seule section `table` : celle de la classe affichée, déclarée par elle ou par sa plus proche classe mère, sinon celle de la première classe concrète de la liste qui en a une, dans l'ordre du modèle ; dans le jeu de présentations de la vue. Sans aucune section, elle SHALL avoir les options par défaut : ni filtre, ni nombre d'éléments, ni icône de l'objet, ni filtre par colonne, ni filtre préparé, ni colonnes au choix ; un en-tête, un tri, des colonnes que l'on élargit et déplace, des réglages gardés, des lignes de hauteur normale et un fond alterné. La table du document des problèmes SHALL avoir un filtre, le nombre d'éléments et un en-tête.

#### Scenario: Options de la classe affichée
- **WHEN** `Mesure`, abstraite, a une section table sans colonne qui déclare `filter`, et que ses sous-classes `Releve` et `Lacune` ont chacune la leur, avec des colonnes et sans option
- **THEN** la table des mesures a un filtre, et les colonnes de `Releve` et de `Lacune`

#### Scenario: Options d'une sous-classe
- **WHEN** `Mesure` n'a pas de section table, et que celle de `Releve`, sa première sous-classe, déclare `counter`
- **THEN** la table des mesures a le nombre d'éléments

#### Scenario: Aucune section
- **WHEN** aucune de ces classes n'a de section table
- **THEN** la table n'a ni filtre ni nombre d'éléments, et ses en-têtes sont montrés

#### Scenario: Table des problèmes
- **WHEN** une vue table montre le document des problèmes
- **THEN** elle a un filtre et le nombre d'éléments

### Requirement: Icône de l'objet d'une ligne
Une table dont les options déclarent `objectIcon` SHALL montrer, avant la première colonne, l'icône de l'objet de chaque ligne, celle de sa présentation (voir `icons`). Un objet sans icône laisse la place vide. Cette place MUST NOT être une colonne : elle ne se trie, ne se déplace ni ne s'élargit, et l'état de session n'en dit rien.

#### Scenario: Icône d'une station
- **WHEN** la section table de `Personne` déclare `objectIcon`, et que sa section icône donne `personne` par défaut
- **THEN** chaque ligne donne l'icône `personne`, et la table a les mêmes colonnes que sans l'option

#### Scenario: Icône qui compare des voisins
- **WHEN** une règle de l'icône compare un objet aux autres de sa liste
- **THEN** ce qu'elle choisit est calculé une fois par révision du document, et non à chaque image

### Requirement: En-tête masqué
Une table dont les options déclarent `header` à `false` SHALL NOT montrer d'en-têtes. Elle SHALL garder le tri, l'ordre et le choix des colonnes de sa présentation : aucun geste ne les rendrait à l'utilisateur.

#### Scenario: Table sans en-tête
- **WHEN** dans un test sans écran, la section table de `Personne` déclare `"header": false`
- **THEN** aucun en-tête n'est présent, les lignes sont triées par `nom`, et un clic sur une ligne la sélectionne

### Requirement: Dessin du bandeau d'une table
L'interface SHALL dessiner sur une ligne, au-dessus des en-têtes, les boutons d'une table, la liste de ses filtres préparés, son filtre de texte, son nombre d'éléments et son bouton de suivi, pour ceux qu'elle a. Une table qui n'en a aucun SHALL NOT avoir de bandeau : ses lignes en prennent la place.

#### Scenario: Table sans bandeau
- **WHEN** dans un test sans écran, une table n'a ni bouton, ni filtre préparé, ni filtre, ni nombre d'éléments, ni suivi
- **THEN** son en-tête est en haut de la vue

#### Scenario: Nombre d'éléments seul
- **WHEN** dans un test sans écran, la section table de `Personne` ne déclare que l'option `counter`
- **THEN** le texte `10` est présent, et aucun champ de filtre

### Requirement: Colonnes masquées
Une colonne que la section table déclare `hidden` SHALL être masquée au départ : la table SHALL NOT en montrer l'en-tête ni les cellules, et garder sa place parmi les autres. Une colonne que plusieurs classes partagent est masquée au départ si toutes la déclarent ainsi. Le tri initial SHALL pouvoir porter sur une colonne masquée. Dans les intentions de l'interface, le rang d'une colonne est celui qu'elle a parmi les colonnes montrées.

#### Scenario: Colonne masquée au départ
- **WHEN** la section table de `Personne` a les colonnes `nom`, `taille` masquée et `prenom`
- **THEN** la table montre `nom` puis `prenom`, et un clic sur le deuxième en-tête trie par `prenom`

#### Scenario: Tri par une colonne masquée
- **WHEN** cette section trie par `taille` décroissante
- **THEN** la première ligne est la personne la plus grande, et aucun en-tête n'a d'indicateur de tri

#### Scenario: Colonne partagée masquée par une seule classe
- **WHEN** `Releve` et `Lacune` ont chacune la colonne `instant`, et que seule celle de `Lacune` est masquée
- **THEN** la table des mesures montre la colonne `instant`

### Requirement: Colonnes au choix
Une vue table dont les options déclarent `columnChoice` SHALL laisser montrer et masquer chacune de ses colonnes. Elle SHALL proposer celles de sa section table, puis les autres propriétés des classes concrètes de sa liste : leurs attributs, hérités compris, puis leurs références sans contenance, masquées au départ, avec la largeur, l'alignement et le format par défaut de leur type. Deux classes partagent une colonne de même nom. Une colonne masquée puis montrée SHALL retrouver sa place et sa largeur. Masquer une colonne SHALL retirer du tri son critère, si la table se trie, et effacer son filtre. La dernière colonne montrée SHALL NOT pouvoir être masquée. Sans `columnChoice`, la table SHALL NOT proposer de choix.

#### Scenario: Propriété sans colonne montrée
- **WHEN** la section table de `Personne` déclare `columnChoice` et les colonnes `nom` et `prenom`, et que l'on montre `taille`
- **THEN** la table a les colonnes `nom`, `prenom` et `taille`, avec les tailles de chacun

#### Scenario: Propriétés proposées
- **WHEN** l'on demande les colonnes au choix de cette table
- **THEN** ce sont `nom` et `prenom`, montrées, puis les sept autres attributs de `Personne`, masqués

#### Scenario: Référence sans contenance proposée
- **WHEN** une classe a une référence sans contenance que sa section table ne déclare pas
- **THEN** elle est proposée après les attributs, et ses cellules montrent les identifiants des objets désignés

#### Scenario: Place retrouvée
- **WHEN** l'on élargit `nom` à 200 points, le masque, puis le montre
- **THEN** `nom` est de nouveau la première colonne, large de 200 points

#### Scenario: Tri d'une colonne masquée
- **WHEN** la table est triée par `nom` puis `prenom`, et que l'on masque `nom`
- **THEN** elle est triée par `prenom` seul

#### Scenario: Dernière colonne montrée
- **WHEN** l'on masque `prenom`, puis `nom`
- **THEN** `nom` reste montré

#### Scenario: Colonnes sans choix
- **WHEN** la section table de `Personne` ne déclare pas `columnChoice`, et qu'une intention masque `nom`
- **THEN** la table ne propose aucune colonne, et `nom` reste montré

### Requirement: Colonnes rétablies
Une vue table dont les colonnes sont au choix SHALL pouvoir les rétablir : celles que montre sa présentation, dans leur ordre et avec leur largeur. Les filtres SHALL être gardés, et le tri aussi, sauf ceux d'une colonne alors masquée.

#### Scenario: Colonnes rétablies
- **WHEN** l'on montre `taille`, la met en première position, élargit `nom`, trie par `taille` puis `nom`, puis rétablit les colonnes
- **THEN** la table a les colonnes `nom` et `prenom`, avec leurs largeurs de départ, et est triée par `nom`

### Requirement: Menu des colonnes
Dans une vue table dont les colonnes sont au choix, un clic droit sur un en-tête SHALL ouvrir un menu avec une case par colonne au choix, dans l'ordre de la table, nommée par son en-tête, puis « Rétablir les colonnes » (« Reset columns » en anglais). Cocher ou décocher une case SHALL laisser le menu ouvert. La case de la dernière colonne montrée SHALL être inactive. Quand la fenêtre est trop basse pour toutes les cases, elles SHALL défiler, et « Rétablir les colonnes » rester visible. Sans choix, un clic droit sur un en-tête SHALL NOT ouvrir de menu.

#### Scenario: Case décochée
- **WHEN** dans un test sans écran, on fait un clic droit sur l'en-tête `Nom`, puis on décoche `Nom` dans le menu
- **THEN** l'interface émet l'intention de masquer cette colonne, l'en-tête `Nom` n'est plus là, et le menu est toujours ouvert

#### Scenario: Colonnes rétablies par le menu
- **WHEN** dans ce menu, on clique sur « Rétablir les colonnes »
- **THEN** l'interface émet l'intention de rétablir les colonnes, et le menu se ferme

#### Scenario: Clic droit sans choix
- **WHEN** dans un test sans écran, on fait un clic droit sur un en-tête d'une table sans `columnChoice`
- **THEN** aucun menu n'est ouvert, et la table n'est pas triée

#### Scenario: Menu plus haut que la fenêtre
- **WHEN** dans un test sans écran, la fenêtre a 180 points de haut, et que l'on fait un clic droit sur l'en-tête `Nom` d'une table à neuf colonnes au choix
- **THEN** « Rétablir les colonnes » est dans la fenêtre

### Requirement: Filtre d'une colonne
Une vue table dont les options déclarent `columnFilter` SHALL laisser filtrer chacune de ses colonnes montrées. Une ligne SHALL être gardée si le filtre de chaque colonne la garde, et si elle convient au filtre de texte. Une ligne dont la classe n'a pas la propriété de la colonne SHALL être traitée comme une ligne sans valeur. Le filtre d'une colonne SHALL la suivre quand elle change de place, et SHALL être effacé quand on la masque. Changer un filtre SHALL agir aussitôt. On SHALL pouvoir effacer le filtre d'une colonne, ou tous les filtres de la table, celui de texte et le filtre préparé compris. Un filtre ne dépend pas de la langue : la changer SHALL garder les mêmes lignes.

#### Scenario: Deux colonnes filtrées
- **WHEN** la table des personnes ne garde que `MARIE` pour `situation`, puis les tailles à partir de `1,7`
- **THEN** elle ne montre que les personnes mariées d'au moins 1,70 m

#### Scenario: Filtre de colonne et filtre de texte
- **WHEN** la table ne garde que `MARIE` pour `situation`, et que l'on saisit `dup` dans le filtre de texte
- **THEN** elle ne montre que les lignes qui conviennent aux deux

#### Scenario: Colonne filtrée déplacée
- **WHEN** `situation` est filtrée, et qu'on la met en première position
- **THEN** la première colonne est filtrée, et les lignes n'ont pas changé

#### Scenario: Colonne filtrée masquée
- **WHEN** `situation` est filtrée, et qu'on la masque
- **THEN** la table montre toutes ses lignes, et de même quand on montre de nouveau `situation`

#### Scenario: Langue changée
- **WHEN** la table ne garde que `MARIE`, et que l'on passe l'application en anglais
- **THEN** elle montre les mêmes lignes

#### Scenario: Tous les filtres effacés
- **WHEN** `situation` et `taille` sont filtrées, que le filtre de texte est `dup`, et que l'on efface tous les filtres
- **THEN** la table montre toutes ses lignes, et le filtre de texte est vide

#### Scenario: Colonnes sans filtre
- **WHEN** la section table de `Personne` ne déclare pas `columnFilter`, et qu'une intention ouvre le filtre de `nom`
- **THEN** aucun filtre n'est ouvert

### Requirement: Colonne filtrée par ses valeurs
Le filtre d'une colonne de textes, d'énumérés, de booléens ou de références SHALL proposer les valeurs que cette colonne a dans les lignes gardées par les autres filtres : chacune une fois, avec son texte affiché et son nombre de lignes, dans l'ordre du tri de la colonne ; puis `Aucune valeur` (`No value` en anglais) s'il y a des lignes sans valeur, un texte vide en étant une. Un booléen SHALL y être montré par `vrai` ou `faux`. Il en est de même d'une colonne que plusieurs classes partagent avec des types différents.

Chaque valeur SHALL avoir une case. Décocher une valeur SHALL écarter ses lignes et elles seules : une valeur nouvelle est gardée. Une case `(tout)` (`(all)`) SHALL cocher ou décocher d'un coup toutes les valeurs : une fois toutes décochées, seules celles que l'on coche ensuite sont gardées, et une valeur nouvelle ne l'est pas. Une valeur que la liste ne montre pas, parce qu'un autre filtre la cache, SHALL garder son état. Quand toutes les valeurs de la colonne sont cochées, la colonne SHALL NOT être filtrée. Au-delà de huit valeurs, un texte SHALL permettre de les chercher, de la même règle que le filtre de texte ; `(tout)` agit alors sur les valeurs trouvées.

#### Scenario: Valeurs proposées
- **WHEN** l'on ouvre le filtre de `situation` dans la table des personnes
- **THEN** il propose chaque situation présente, par son libellé et dans l'ordre du modèle, avec son nombre de personnes, toutes cochées

#### Scenario: Valeur décochée
- **WHEN** on décoche `MARIE`, puis qu'une transaction donne à une personne une situation que personne n'avait
- **THEN** aucune personne mariée n'est montrée, et cette personne l'est

#### Scenario: Une seule valeur
- **WHEN** on décoche `(tout)`, puis coche `MARIE`
- **THEN** seules les personnes mariées sont montrées, et une personne à qui une transaction donne une situation nouvelle ne l'est pas

#### Scenario: Valeurs laissées par les autres filtres
- **WHEN** la table ne garde que `MARIE` pour `situation`, et que l'on ouvre le filtre de `nom`
- **THEN** il ne propose que les noms des personnes mariées ; celui de `situation`, lui, propose toujours toutes les situations

#### Scenario: Valeur cochée de nouveau
- **WHEN** on décoche `MARIE`, puis la coche
- **THEN** la colonne n'est plus filtrée

#### Scenario: Valeur écartée que la liste ne montre pas
- **WHEN** on décoche `Dupont` pour `nom`, saisit `martin` dans le filtre de texte, décoche puis coche `Martin`, et vide le filtre de texte
- **THEN** `Dupont` n'est toujours pas montré

#### Scenario: Valeurs cherchées
- **WHEN** on décoche `(tout)` dans le filtre de `nom`, cherche `du`, puis coche `(tout)`
- **THEN** seules les personnes dont le nom contient `du` sont montrées

#### Scenario: Lignes sans valeur
- **WHEN** une personne n'a pas de `situation`, et que l'on décoche `Aucune valeur`
- **THEN** elle n'est plus montrée, et les autres le sont

#### Scenario: Booléens
- **WHEN** l'on ouvre le filtre de `contact_autorise` et décoche `faux`
- **THEN** seules les personnes à la case cochée sont montrées

#### Scenario: Colonne partagée
- **WHEN** l'on ouvre le filtre de `valeur` dans la table des mesures, colonne que `Lacune` n'a pas
- **THEN** les lacunes comptent parmi les lignes sans valeur

### Requirement: Colonne filtrée par des bornes
Le filtre d'une colonne de nombres, de dates ou de dates-heures SHALL avoir deux bornes facultatives, `De` et `À` (`From` et `To` en anglais), comprises toutes deux, saisies dans la forme des champs de formulaire (voir `form-editing`). Pour une date-heure, une date seule SHALL être acceptée, dans la forme de la colonne ou dans celle de la langue : du début de ce jour, ou jusqu'à sa fin. De même, la borne haute SHALL comprendre toutes les dates-heures que la colonne écrit comme elle, jusqu'à la fin de la minute si les secondes ne sont pas montrées. Une borne que l'on ne peut pas lire SHALL être sans effet et signalée. Chaque borne SHALL montrer, tant qu'elle est vide, la plus petite ou la plus grande valeur des lignes gardées par les autres filtres.

Une case `Aucune valeur`, avec le nombre de ces lignes, SHALL dire si les lignes sans valeur sont gardées. Tant que l'utilisateur ne la change pas, elle est cochée sans borne, et décochée dès qu'il y en a une.

#### Scenario: Borne basse
- **WHEN** on saisit `1,8` dans la borne `De` de `taille`
- **THEN** seules les personnes d'au moins 1,80 m sont montrées, et aucune personne sans taille

#### Scenario: Deux bornes d'une date
- **WHEN** on saisit `12/03/1985` dans les deux bornes de `date_naissance`
- **THEN** seules les personnes nées ce jour sont montrées

#### Scenario: Jour d'une date-heure
- **WHEN** on saisit la date d'inscription d'une personne, sans l'heure, dans les deux bornes de `inscription`
- **THEN** cette personne est montrée

#### Scenario: Borne haute d'une date-heure sans secondes
- **WHEN** `inscription` a le format `yyyy-MM-dd HH:mm`, une inscription est à `17:20:45`, et on saisit sa date et `17:20` dans la borne `À`
- **THEN** cette personne est montrée

#### Scenario: Jour dans le format de la colonne
- **WHEN** `inscription` a le format `yyyy-MM-dd HH:mm`, et on saisit `2024-03-11`, puis `11/03/2024`, dans la borne `À`
- **THEN** les deux sont lues, et gardent les personnes inscrites jusqu'à la fin de ce jour

#### Scenario: Borne illisible
- **WHEN** on saisit `12/03` dans la borne `De` de `date_naissance`
- **THEN** la borne est signalée, et toutes les lignes sont montrées

#### Scenario: Lignes sans valeur gardées
- **WHEN** on saisit `1,8` dans la borne `De` de `taille`, puis coche `Aucune valeur`
- **THEN** les personnes sans taille sont montrées aussi

#### Scenario: Valeurs extrêmes montrées
- **WHEN** l'on ouvre le filtre de `date_naissance`
- **THEN** les bornes, vides, montrent la date de la personne la plus âgée et celle de la plus jeune, écrites comme on les saisit

#### Scenario: Bornes effacées
- **WHEN** on saisit `1,8`, puis vide la borne
- **THEN** la colonne n'est plus filtrée

### Requirement: Fenêtre du filtre d'une colonne
Dans une vue table dont les colonnes se filtrent, chaque en-tête SHALL avoir un entonnoir à son bord droit, après l'indicateur de tri, plein quand la colonne est filtrée. Un clic dessus SHALL ouvrir sous l'en-tête le filtre de cette colonne, son premier champ ayant le focus, et SHALL NOT trier la table. Échap, Entrée dans un champ, un clic en dehors ou un nouveau clic sur l'entonnoir SHALL le fermer ; cocher une valeur SHALL le laisser ouvert. Il SHALL se terminer par « Effacer le filtre », inactif sans filtre, et, si la table a un autre filtre, par « Effacer tous les filtres » (« Clear the filter » et « Clear all filters » en anglais), qui le ferment aussi. Seules les valeurs visibles d'une longue liste SHALL être dessinées. Un libellé trop long pour la place que laissent l'indicateur et l'entonnoir SHALL être coupé par « … », et montré en entier au survol.

#### Scenario: Valeur décochée à l'écran
- **WHEN** dans un test sans écran, on clique sur l'entonnoir de `Situation`, puis sur la case d'une situation
- **THEN** l'interface émet l'intention d'écarter cette valeur, le filtre reste ouvert, la table n'est pas triée, et l'entonnoir de `Situation` est plein

#### Scenario: Filtre fermé
- **WHEN** ce filtre est ouvert, et que l'on clique dans la table, ou que l'on appuie sur Échap
- **THEN** l'interface émet l'intention de le fermer

#### Scenario: Borne saisie à l'écran
- **WHEN** dans un test sans écran, on clique sur l'entonnoir de `Taille`, tape `1,8`, puis appuie sur Entrée
- **THEN** la borne `De` vaut `1,8`, et le filtre est fermé

#### Scenario: Table sans filtre de colonne
- **WHEN** la section table ne déclare pas `columnFilter`
- **THEN** ses en-têtes n'ont pas d'entonnoir

### Requirement: Filtres préparés
Une vue table dont la section déclare des filtres préparés SHALL en proposer la liste, dans leur ordre et sous leur libellé, après « Toutes les lignes » (`All rows` en anglais). L'utilisateur SHALL en choisir un seul, ou « Toutes les lignes ». À l'ouverture, celui que la section déclare `active` SHALL être choisi, et sinon « Toutes les lignes ». La table SHALL ne garder que les lignes dont l'objet respecte la condition du filtre choisi ; un objet qui n'est pas de la classe de la section ne la respecte pas. Ce filtre SHALL s'ajouter au filtre de texte et à ceux des colonnes, dont les valeurs proposées SHALL être celles des lignes qu'il garde. Le choix SHALL suivre l'objet : une modification qui rend la condition vraie ou fausse montre ou cache sa ligne.

#### Scenario: Filtre choisi
- **WHEN** la section table de `Personne` déclare le filtre `maries`, sur `situation` égale à `MARIE`, et que l'utilisateur le choisit
- **THEN** la table ne montre que Dupont, Durand et Moreau ; elle montre de nouveau les dix personnes quand il choisit « Toutes les lignes »

#### Scenario: Actif à l'ouverture
- **WHEN** ce filtre est déclaré `active`, et que l'annuaire s'ouvre
- **THEN** la table ne montre que Dupont, Durand et Moreau, et ce filtre est choisi dans la liste

#### Scenario: Avec les autres filtres
- **WHEN** le filtre `maries` est choisi, que la colonne `taille` est bornée à partir de `1,7`, et que le filtre de texte est `mor`
- **THEN** la table ne montre que Moreau

#### Scenario: Valeurs d'une colonne
- **WHEN** le filtre `maries` est choisi, et que l'on ouvre le filtre de la colonne `situation`
- **THEN** il ne propose que `Marié(e)`, avec trois lignes

#### Scenario: Objet modifié
- **WHEN** le filtre `maries` est choisi, et que la situation de Durand devient `VEUF`
- **THEN** la table ne montre plus que Dupont et Moreau

#### Scenario: Liste de plusieurs classes
- **WHEN** `Mesure` n'a pas de section table, que celle de `Releve`, sa première sous-classe, déclare un filtre préparé sur sa qualité, et que l'utilisateur le choisit
- **THEN** la table des mesures ne montre que les relevés de cette qualité, et aucune lacune

#### Scenario: Langue changée
- **WHEN** le filtre `maries` est choisi, et que l'on passe l'application en anglais
- **THEN** la liste montre les libellés anglais, et la table les mêmes lignes

#### Scenario: Condition gardée
- **WHEN** le filtre `maries` est choisi, puis que l'on tape trois lettres dans le filtre de texte
- **THEN** la condition n'est pas évaluée de nouveau

#### Scenario: Tous les filtres effacés
- **WHEN** le filtre `maries` est choisi, que la colonne `taille` est filtrée, et que l'on efface tous les filtres
- **THEN** la table montre les dix personnes, et « Toutes les lignes » est choisi

### Requirement: Liste des filtres préparés
L'interface SHALL montrer dans le bandeau, avant le filtre de texte, une liste déroulante du libellé choisi, nommée « Filtre préparé » (`Prepared filter` en anglais) dans l'arbre d'accessibilité. Un choix SHALL agir aussitôt et fermer la liste. Un libellé trop long SHALL être coupé par « … », et montré entier au survol. La liste, le filtre et le nombre d'éléments SHALL NOT se recouvrir : ce qui ne tient pas sur la ligne passe à la suivante. Une table sans filtre préparé SHALL NOT avoir cette liste.

#### Scenario: Choix dans la liste
- **WHEN** dans un test sans écran, on ouvre la liste de la table des personnes et clique sur `Mariés`
- **THEN** la liste se ferme et montre `Mariés`, et la table n'a plus que trois lignes

#### Scenario: Bandeau étroit
- **WHEN** dans un test sans écran, une table a une liste, un filtre et un nombre d'éléments, dans une vue de 700, de 420, puis de 180 points de large
- **THEN** les trois sont dans la vue, sans se recouvrir ; à 180 points, le filtre est sous la liste

#### Scenario: Table sans filtre préparé
- **WHEN** dans un test sans écran, la section table ne déclare aucun filtre préparé
- **THEN** le bandeau n'a pas de liste

### Requirement: Hauteur des lignes
Toutes les lignes d'une vue table SHALL avoir la même hauteur, que donnent ses options : 16 points pour `compact`, 20 pour `normal`, 28 pour `medium` et 36 pour `large`. Le défilement jusqu'à une ligne, et les deux lignes qu'une vue garde quand on la réduit, SHALL en tenir compte.

#### Scenario: Quatre hauteurs
- **WHEN** dans un test sans écran, la section table de `Personne` déclare tour à tour `compact`, `normal`, `medium` et `large`
- **THEN** ses lignes ont 16, 20, 28 et 36 points de haut

#### Scenario: Contenu d'une ligne serrée
- **WHEN** dans un test sans écran, une table aux lignes `compact` montre l'icône de l'objet, un texte et une case à cocher
- **THEN** chacun est au milieu de la hauteur de sa ligne, et le texte n'est pas rogné

#### Scenario: Dernière ligne d'une table aux grandes lignes
- **WHEN** dans un test sans écran, une vue basse montre une table de 50 personnes aux grandes lignes, qui suit la sélection, et qu'elle reçoit la cinquantième personne
- **THEN** la cellule de cette personne est entière dans la zone visible de la table

### Requirement: Texte d'une cellule sur plusieurs lignes
Une cellule SHALL montrer son texte sur autant de lignes entières que la hauteur de la ligne en contient : deux pour `large`, une sinon. Le texte SHALL passer à la ligne entre deux mots ; un saut de ligne de la valeur y reste une espace (voir `value-formats`). S'il ne tient pas, il SHALL finir par `…`, et l'infobulle de la cellule le donner en entier. Il SHALL garder l'alignement et le style de la cellule, et être centré en hauteur.

#### Scenario: Commentaire dans une grande ligne
- **WHEN** dans un test sans écran, une cellule aux grandes lignes a un texte une fois et demie plus large que sa colonne
- **THEN** il est écrit en entier, sur deux lignes, dans la hauteur de sa ligne

#### Scenario: Texte plus long que deux lignes
- **WHEN** dans un test sans écran, ce texte est cinq fois plus large que sa colonne
- **THEN** il est écrit sur deux lignes, et finit par `…`

#### Scenario: Texte aligné à droite
- **WHEN** dans un test sans écran, la colonne de ce texte est alignée à droite
- **THEN** ses deux lignes finissent au bord droit de la cellule

#### Scenario: Ligne normale
- **WHEN** dans un test sans écran, une cellule d'une ligne normale a un texte plus large que sa colonne
- **THEN** il est écrit sur une ligne, et finit par `…`

### Requirement: Fond alterné
Une table dont les options déclarent `striped` SHALL avoir une teinte de fond une ligne sur deux, selon la place des lignes et non leur objet. Cette teinte SHALL s'écarter d'au moins 8 niveaux sur 255 du fond de la fenêtre, en thème clair comme en thème sombre, et une case à cocher vide SHALL rester visible dessus. Le fond d'un style et celui de la sélection SHALL la couvrir. Sans `striped`, toutes les lignes SHALL avoir le fond de la fenêtre.

#### Scenario: Une ligne sur deux
- **WHEN** dans un test sans écran, on montre la table des personnes, en thème clair puis en thème sombre
- **THEN** une ligne sur deux a la teinte, d'un bord à l'autre de la table

#### Scenario: Table sans fond alterné
- **WHEN** dans un test sans écran, la section table de `Personne` déclare `"striped": false`
- **THEN** aucune ligne n'a la teinte

### Requirement: Listes rassemblées
Une table dont le chemin de données traverse des listes SHALL montrer les objets de toutes les listes qu'il atteint : ceux du premier objet de la première liste, puis ceux du suivant, et ainsi de suite, chacun dans l'ordre de sa liste. Le tri, les filtres, le compteur, la sélection, l'envoi et la réception SHALL porter sur l'ensemble, comme sur une seule liste.

#### Scenario: Interventions de toutes les stations
- **WHEN** une table a pour données `/stations/interventions`, que la première station a deux interventions, la deuxième aucune et la troisième une
- **THEN** elle a trois lignes : les deux de la première station, puis celle de la troisième, et son compteur indique `3`

#### Scenario: Station supprimée
- **WHEN** l'on supprime la première station, une de ses interventions étant sélectionnée dans la table
- **THEN** la table n'a plus que l'intervention de la troisième, et sa sélection est vide

#### Scenario: Station déplacée
- **WHEN** la troisième station passe avant la première
- **THEN** son intervention est la première ligne

#### Scenario: Intervention reçue
- **WHEN** la table reçoit la sélection de l'intervention de la troisième station
- **THEN** cette ligne est sélectionnée ; la sélection d'une station, elle, ne change pas les lignes

### Requirement: Colonne lue sur un conteneur
Une colonne qui déclare `of` SHALL montrer, pour chaque ligne, le plus proche conteneur de cette classe, ou d'une de ses sous-classes, à une hauteur quelconque : la valeur de sa propriété `path`, ou, sans `path`, le libellé de cet objet dans le jeu de présentations de la vue. Elle SHALL avoir l'alignement, le format et la comparaison que la même propriété a dans la table de cette classe ; un libellé est comparé et filtré comme un texte ; changer de langue SHALL retirer le filtre d'une colonne de libellés, dont les textes changent. Une ligne sans tel conteneur SHALL avoir une cellule vide. L'icône et le style de la colonne sont ceux de l'objet de la ligne, comme dans toute colonne. Deux classes d'une même liste SHALL partager la colonne de même `of` et de même `path` ; elle MUST NOT être partagée avec une colonne des objets de la liste, même de même nom.

#### Scenario: Nom de la station
- **WHEN** la table des interventions de toutes les stations a les colonnes `{ "of": "Station", "path": "nom" }` et `date`
- **THEN** chaque ligne montre le nom de la station qui contient l'intervention

#### Scenario: Libellé de la station
- **WHEN** elle a la colonne `{ "of": "Station" }`, et que le libellé de `Station` est le gabarit `{code} {nom}`
- **THEN** chaque ligne montre le code et le nom de la station

#### Scenario: Tri et filtre
- **WHEN** l'on trie par la colonne de la station, puis ne garde que `Aigoual` dans l'entonnoir de cette colonne
- **THEN** les interventions sont groupées par station, dans l'ordre des textes, puis seules celles de l'Aigoual restent ; le filtre de texte global trouve aussi le nom d'une station

#### Scenario: Filtre d'un libellé et langue
- **WHEN** l'on ne garde qu'une station dans l'entonnoir de la colonne des libellés, puis change de langue
- **THEN** cette colonne n'a plus de filtre, et toutes les interventions sont montrées ; le filtre d'une autre colonne reste

#### Scenario: Station renommée
- **WHEN** l'on change le nom d'une station dans son formulaire, puis applique
- **THEN** les lignes de ses interventions montrent le nouveau nom

#### Scenario: Même nom de propriété
- **WHEN** la table a les colonnes `{ "of": "Station", "path": "code" }` et `code`, un attribut de la classe des lignes
- **THEN** elle a deux colonnes, triées et filtrées chacune pour elle

### Requirement: Bornes d'une colonne à plusieurs unités
Les bornes du filtre d'une colonne partagée dont l'unité du modèle diffère d'une classe à l'autre SHALL valoir, pour toutes ses lignes, dans l'unité affichée, quand il y en a une.

#### Scenario: Bornes de deux unités du modèle
- **WHEN** une colonne partagée montre `1,25`, stocké en mètres, et `12`, stocké en kilomètres, et que l'on saisit la borne basse `5`
- **THEN** seule la ligne de `12` est gardée

### Requirement: Liste gardée quand la sélection se vide
Une table qui déclare `from` et reçoit un événement sans objet SHALL vider sa sélection. Elle SHALL garder sa liste si la vue qui l'envoie montre la liste du même objet de départ, ou celle d'un objet contenu dans celui-ci ; sinon elle SHALL être vide.

#### Scenario: Sélection vidée
- **WHEN** deux tables montrent les mesures de `T1`, qu'une mesure est sélectionnée dans la première, et qu'on l'en retire par Ctrl+clic
- **THEN** la seconde montre toujours les mesures de `T1`, sans sélection, et aucun onglet ne change

#### Scenario: Sélection vidée ailleurs
- **WHEN** une table montre les mesures de `T1`, sélectionné dans l'arbre, et qu'on l'en retire par Ctrl+clic
- **THEN** la table est vide

#### Scenario: Sélection vidée dans une liste rassemblée
- **WHEN** une table montre les mesures de tous les capteurs d'une station, une autre celles de `T1`, un de ces capteurs, et qu'on retire de la sélection la seule mesure sélectionnée dans la seconde
- **THEN** la première montre toujours les mesures de la station, sans sélection

### Requirement: Colonne d'une liste de valeurs
Une colonne SHALL pouvoir montrer un attribut à plusieurs valeurs (voir `value-formats`). Son tri SHALL comparer les premières valeurs, puis les deuxièmes, et ainsi de suite, dans l'ordre de leur type ; une liste qui commence une autre plus longue SHALL la précéder, et une ligne sans valeur venir en dernier. Le filtre de texte SHALL chercher dans toutes les valeurs, même celles que la cellule ne montre pas.

#### Scenario: Tri
- **WHEN** quatre stations ont pour `seuils` `2`, puis `1, 3`, puis `1`, puis rien, et que l'on trie par `seuils` croissant
- **THEN** l'ordre est `1`, `1, 3`, `2`, puis la station sans valeur

#### Scenario: Filtre de texte
- **WHEN** une station a 150 `tags`, dont le dernier est `phare`, et que l'on saisit `phare` dans le filtre
- **THEN** sa ligne reste

### Requirement: Filtre d'une colonne de listes
Le filtre d'une colonne de listes SHALL avoir la forme de celui d'une colonne du même type (voir « Colonne filtrée par ses valeurs » et « Colonne filtrée par des bornes »), appliqué à chaque valeur. Il SHALL proposer chaque valeur des listes une fois, avec le nombre de lignes qui l'ont, et garder une ligne dont au moins une valeur est gardée. Avec des bornes, il SHALL garder une ligne dont au moins une valeur est entre elles.

#### Scenario: Valeurs proposées
- **WHEN** trois stations ont pour `tags` `cote, vent`, puis `vent`, puis rien, et que l'on ouvre le filtre de `tags`
- **THEN** il propose `cote` avec une ligne, `vent` avec deux, et `Aucune valeur` avec une

#### Scenario: Une seule valeur gardée
- **WHEN** on décoche `(tout)`, puis coche `cote`
- **THEN** seule la première station est montrée

#### Scenario: Valeur décochée
- **WHEN** toutes les valeurs sont cochées, et que l'on décoche `vent`
- **THEN** la première station reste montrée, pour `cote`, et la deuxième ne l'est plus

#### Scenario: Bornes
- **WHEN** deux stations ont pour `seuils` `1, 10` et `1, 3`, et que l'on saisit les bornes 5 et 20
- **THEN** seule la première est montrée

#### Scenario: Valeur entre les bornes
- **WHEN** une station a pour `seuils` `1, 10`, et que l'on saisit les bornes 4 et 6
- **THEN** elle n'est pas montrée : aucune de ses valeurs n'est entre ces bornes
