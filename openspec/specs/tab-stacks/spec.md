# tab-stacks Specification

## Purpose

Empiler des vues à la même place de la fenêtre d'une application, une montrée à la fois, choisie par le titre de son onglet, les autres gardant leur état et suivant la sélection.

## Requirements

### Requirement: Onglet courant montré
Une pile d'onglets SHALL montrer les titres de ses enfants, dans l'ordre de `app.json`, au-dessus du seul enfant courant, qui occupe le reste de sa place. À l'ouverture sans état de session, l'onglet courant SHALL être le premier.

#### Scenario: Pile à l'ouverture
- **WHEN** dans un test sans écran, l'annuaire dont la table `personnes` et le formulaire `proprietes` sont les onglets de la pile `fiches` dessine une image
- **THEN** deux onglets sont montrés, le premier est sélectionné, la table est dessinée sous eux, et le formulaire ne l'est pas

#### Scenario: Pile dans un split
- **WHEN** cette pile est le second enfant du split `general`, de part 0,8
- **THEN** l'arbre est à gauche de la pile, qui occupe environ 800 points d'une fenêtre de 1000

### Requirement: Onglet choisi
Un clic sur le titre d'un onglet SHALL le rendre courant : l'interface émet une intention qui nomme la pile et l'enfant par leurs identifiants, et rien si l'onglet est déjà courant. La présentation SHALL ignorer une intention qui nomme une pile inconnue, ou un enfant que la pile n'a pas. Une saisie en cours dans l'onglet quitté SHALL être lue, comme au départ de son champ.

#### Scenario: Clic sur un titre
- **WHEN** dans un test sans écran, on clique sur l'onglet `proprietes`
- **THEN** l'interface émet une seule intention, qui montre `proprietes` dans `fiches`, et l'image suivante montre le formulaire à la place de la table

#### Scenario: Onglet déjà courant
- **WHEN** on clique sur l'onglet `personnes`, déjà courant
- **THEN** l'interface n'émet aucune intention d'onglet

#### Scenario: Saisie en cours
- **WHEN** on tape `x` dans le champ `Enfants` du formulaire, puis qu'on montre l'onglet de la table sans quitter le champ
- **THEN** la saisie illisible est abandonnée, comme au départ du champ

#### Scenario: Enfant inconnu
- **WHEN** la présentation reçoit l'intention de montrer `arbre` dans `fiches`
- **THEN** l'onglet courant ne change pas

### Requirement: Titre montré
Le titre d'un onglet SHALL être le libellé de sa clé `title` dans la langue courante. Sans `title`, une vue SHALL avoir pour titre son identifiant, et un split ou une pile le titre de son premier enfant.

#### Scenario: Titre traduit
- **WHEN** l'onglet `personnes` déclare un titre de textes `Personnes` et `People`, et que la langue passe du français à l'anglais
- **THEN** son titre passe de `Personnes` à `People`, et l'onglet courant ne change pas

#### Scenario: Split sans titre
- **WHEN** un onglet est un split sans titre, dont la première vue est `personnes`, sans titre
- **THEN** le titre de l'onglet est `personnes`

### Requirement: Vue cachée vivante
Une vue d'un onglet caché SHALL garder son état et suivre les canaux qu'elle reçoit, comme une vue montrée. Recevoir un objet MUST NOT changer l'onglet courant, sauf dans une pile qui suit la sélection (voir « Onglet de l'objet sélectionné »). Un arbre ou une table qu'on montre SHALL défiler jusqu'à sa ligne courante, si un événement reçu pendant qu'il était caché lui en a donné une, même inchangée ; sinon, il SHALL garder son défilement.

#### Scenario: Personne révélée dans un onglet caché
- **WHEN** un arbre qui suit la sélection est dans un onglet caché, qu'on choisit la dernière de 50 personnes dans la table, puis qu'on montre l'onglet de l'arbre
- **THEN** la ligne de cette personne est visible

#### Scenario: Ligne changée dans une table cachée
- **WHEN** une table de 50 personnes, qui ne suit pas la sélection, est dans un onglet caché, qu'on choisit la dernière personne dans une autre vue, puis qu'on montre l'onglet de la table
- **THEN** la ligne de cette personne est visible

#### Scenario: Défilement gardé
- **WHEN** cette table, montrée, reçoit une autre personne, qu'on montre un autre onglet, puis qu'on revient à elle
- **THEN** elle ne défile pas

#### Scenario: Sélection reçue par un formulaire caché
- **WHEN** la table est l'onglet courant, qu'on y sélectionne `Dupont`, puis qu'on montre l'onglet du formulaire
- **THEN** l'onglet courant est resté celui de la table jusque-là, et le formulaire montre `Dupont`

#### Scenario: État gardé
- **WHEN** la table est filtrée par `dup`, qu'on montre l'onglet du formulaire, puis qu'on revient à la table
- **THEN** elle est toujours filtrée par `dup`

### Requirement: Modifications non appliquées signalées
Le titre d'un onglet SHALL être précédé de `* ` tant qu'un formulaire qu'il contient, à toute profondeur, a des modifications non appliquées.

#### Scenario: Saisie cachée
- **WHEN** on change le `prenom` de `Dupont` dans le formulaire sans l'appliquer, puis qu'on montre l'onglet de la table
- **THEN** le titre de l'onglet du formulaire est `* proprietes`, et redevient `proprietes` après Annuler

### Requirement: Onglet de l'objet sélectionné
Une pile qui déclare `followSelection` SHALL, après la livraison d'un événement `Select` qui porte au moins un objet, montrer un onglet dont une vue, à toute profondeur, a reçu l'événement et montre l'un des objets. Une table ou un arbre montre un objet s'il le sélectionne, même caché par un filtre ou sous un nœud replié ; une table qui déclare `from` montre aussi l'objet dont elle montre la liste ; un formulaire, s'il a un formulaire pour l'objet reçu, ou pour celui dont il en montre une ligne. L'onglet courant SHALL rester s'il a une telle vue, ou s'il contient le widget qui a envoyé l'événement. Sinon, le premier onglet qui en a une, dans l'ordre d'`app.json`, SHALL devenir courant ; sans aucun, l'onglet courant ne change pas. Une saisie en cours dans l'onglet quitté SHALL être lue, comme pour un onglet choisi. Une sélection qui a seulement perdu des objets retirés du document MUST NOT changer d'onglet. Dans l'onglet ainsi montré, une table ou un arbre qui sélectionne l'objet SHALL défiler jusqu'à sa ligne courante.

#### Scenario: Objet d'un autre onglet
- **WHEN** l'arbre envoie sur un canal que reçoivent les tables `stations` et `zones`, onglets d'une pile qui suit la sélection, et qu'on sélectionne une zone dans l'arbre, puis une station
- **THEN** l'onglet courant est `zones`, la zone sélectionnée dans sa table, puis `stations`

#### Scenario: Pile sans l'option
- **WHEN** la même pile ne déclare pas `followSelection`, et qu'on sélectionne une zone dans l'arbre
- **THEN** la table `zones` la sélectionne, et l'onglet courant reste `stations`

#### Scenario: Objet déjà montré
- **WHEN** le second onglet, courant, est une autre table des stations, et qu'on sélectionne une station dans l'arbre
- **THEN** l'onglet courant ne change pas

#### Scenario: Objet qu'aucun onglet ne montre
- **WHEN** l'onglet courant est `zones`, et qu'on sélectionne dans l'arbre l'objet de départ, puis rien
- **THEN** l'onglet courant reste `zones`

#### Scenario: Sélection venue de l'onglet courant
- **WHEN** l'onglet courant est la table `stations`, qui envoie sur ce canal, que le second onglet est une autre table des stations, et qu'on clique sur une station dans la première
- **THEN** la seconde table sélectionne la station, et l'onglet courant reste `stations`

#### Scenario: Objet retiré de la sélection
- **WHEN** une station et une zone sont sélectionnées dans l'arbre, que l'onglet courant est `stations`, et qu'on y supprime la station
- **THEN** l'arbre ne sélectionne plus que la zone, et l'onglet courant reste `stations`

#### Scenario: Pile dans un onglet
- **WHEN** la table `zones` est dans une pile, second onglet d'une autre, que toutes deux suivent la sélection, et qu'on sélectionne une zone dans l'arbre
- **THEN** chacune des deux piles montre l'onglet qui contient `zones`

#### Scenario: Formulaire dans un onglet
- **WHEN** une pile qui suit la sélection a pour onglets la table `stations` et un formulaire de la classe `Zone`, et qu'on sélectionne une zone dans l'arbre, puis une station
- **THEN** l'onglet courant est le formulaire, puis la table

#### Scenario: Liste de l'objet dans un onglet
- **WHEN** une pile qui suit la sélection a pour onglets la table `stations` et la table `mesures`, qui part de `Capteur`, et qu'on sélectionne un capteur dans l'arbre, puis une station
- **THEN** l'onglet courant est `mesures`, puis `stations`

#### Scenario: Ligne courante inchangée
- **WHEN** une station est sélectionnée dans l'arbre, qu'on montre l'onglet `zones`, puis qu'on ajoute une autre station à la sélection par Ctrl+clic dans l'arbre
- **THEN** l'onglet courant est `stations`, et sa table défile jusqu'à la première station, sa ligne courante

#### Scenario: Ligne visible
- **WHEN** dans un test sans écran, la table `personnes` de 50 personnes est dans un onglet caché d'une pile qui suit la sélection, et qu'on clique sur la cinquantième dans l'arbre
- **THEN** l'onglet de la table est montré, et la ligne de cette personne est visible

### Requirement: Contour des titres d'une pile
Les titres d'une pile SHALL être dessinés comme ceux d'un formulaire (voir « Contour des titres » de `form-tabs`) : leur ligne va d'un bord à l'autre de la pile, et s'interrompt sous le titre courant.

#### Scenario: Pile de deux vues
- **WHEN** dans un test sans écran, une pile montre la seconde de ses deux vues
- **THEN** la ligne va du bord gauche de la pile au bord gauche du second titre, puis de son bord droit au bord droit de la pile

#### Scenario: Autre onglet choisi
- **WHEN** dans un test sans écran, on clique sur le titre de la première vue
- **THEN** la ligne s'interrompt sous ce titre, et passe sous le second

### Requirement: Lignes d'une table cachée
Le système SHALL ne calculer les lignes d'une vue table (tri, filtres, icônes et styles qui comparent un objet à ses voisins) que si aucun onglet ne la cache, à toute profondeur. Montrée de nouveau, elle SHALL avoir les lignes du document présent, avec son tri et ses filtres. Tant qu'elle est cachée, sa sélection SHALL suivre le document et les canaux comme celle d'une table montrée. Le programme de mesure de la table SHALL donner le temps d'une modification du document avec une table triée et filtrée cachée par un onglet.

#### Scenario: Modification pendant que la table est cachée
- **WHEN** la table de l'annuaire, filtrée par `dup`, est cachée par un onglet, et qu'une autre personne reçoit le nom `Dupuis`
- **THEN** les lignes de la table ne sont pas calculées, puis, quand on montre son onglet, elles le sont une fois et contiennent cette personne

#### Scenario: Onglet dans un onglet
- **WHEN** la table est l'onglet courant d'une pile, elle-même dans un onglet qui n'est pas courant, et que le document change
- **THEN** ses lignes ne sont pas calculées

#### Scenario: Retour sans modification
- **WHEN** on cache la table puis on la montre de nouveau, sans rien modifier
- **THEN** ses lignes ne sont pas calculées de nouveau

#### Scenario: Personne supprimée pendant que la table est cachée
- **WHEN** la personne sélectionnée dans la table cachée est supprimée du document
- **THEN** la table envoie sa nouvelle sélection, vide, sans attendre d'être montrée

#### Scenario: Suppression demandée pour une table cachée
- **WHEN** une action supprime la personne sélectionnée d'une table cachée dont le document a changé
- **THEN** la personne de la ligne suivante, dans l'ordre du tri de la table, est sélectionnée
