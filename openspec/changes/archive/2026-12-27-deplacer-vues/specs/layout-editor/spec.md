## ADDED Requirements

### Requirement: Contenu pris à la souris
En mode design, l'utilisateur SHALL pouvoir prendre une vue par son bandeau, ou l'enfant d'une pile par le titre de son onglet, et le déposer à une autre place de la fenêtre principale. Le dépôt SHALL être une transaction sur la configuration éditée, que la fenêtre montre aussitôt. Le contenu déplacé SHALL garder son identifiant, son titre, son widget, son état et ses réglages en cours. Rien ne SHALL pouvoir être pris quand la disposition n'est pas modifiable, quand la fenêtre n'a qu'une vue, ni hors du mode design.

#### Scenario: Vue gardée
- **WHEN** la table est filtrée par `dup`, un réglage de sa configuration est en cours, et qu'on la dépose au-dessous de `proprietes`
- **THEN** la table est toujours filtrée par `dup`, et son bandeau montre toujours `personnes *`

#### Scenario: Une seule transaction
- **WHEN** on dépose une vue ailleurs
- **THEN** la révision de la configuration éditée augmente d'une seule, et `app.json` n'est pas écrit

#### Scenario: Disposition non modifiable
- **WHEN** un formulaire de la fenêtre principale a des modifications non appliquées
- **THEN** aucune vue ne peut être prise, et une intention de déplacement ne change rien

#### Scenario: Geste de l'interface
- **WHEN** dans un test sans écran, on glisse le bandeau de `proprietes` jusqu'à la moitié gauche de l'arbre, près de son bord, puis qu'on relâche
- **THEN** l'interface émet la seule intention que la présentation donne pour cette place

#### Scenario: Geste abandonné
- **WHEN** on tient une vue au-dessus d'une autre, et qu'on appuie sur Échap avant de relâcher
- **THEN** aucune intention n'est émise

### Requirement: Déposer à côté
Déposé dans le quart d'une vue le plus proche d'un de ses bords, le contenu SHALL se mettre de ce côté d'elle, ou de la pile dont elle est un onglet. Si elle est déjà dans un split de cette direction, il SHALL s'y insérer ; sinon un nouveau split SHALL prendre sa place et contenir les deux, à parts égales, comme « Ajouter une vue ». Déposé à moins de 12 points d'un bord de la fenêtre, il SHALL se mettre le long de ce bord, à côté de tout le reste ; un titre d'onglet reste un titre, même contre ce bord. Un déplacement MUST NOT laisser un split dans un autre de même direction à la place d'un conteneur disparu : ses enfants passent alors dans l'autre, avec leur part.

#### Scenario: Sous une autre vue
- **WHEN** dans l'annuaire, on dépose `proprietes` au bas de `arbre`
- **THEN** la fenêtre est `general` : un split vertical de `arbre` et `proprietes`, de part 0,2, puis `personnes`, de part 0,8

#### Scenario: Ordre changé
- **WHEN** on dépose `proprietes` à gauche de `personnes`
- **THEN** le split `principal` a pour enfants `proprietes`, de part 0,35, puis `personnes`, de part 0,65

#### Scenario: Direction changée
- **WHEN** on dépose `proprietes` au bas de `personnes`
- **THEN** le second enfant de `general` est un split vertical de `personnes` et `proprietes`, de part 0,8, et le split `principal` n'existe plus

#### Scenario: Le long de la fenêtre
- **WHEN** on dépose `arbre` contre le bord bas de la fenêtre
- **THEN** le contenu de la fenêtre est un split vertical de `principal` puis de `arbre`

#### Scenario: Pas de split imbriqué
- **WHEN** la fenêtre est `arbre` à côté d'un split vertical `split-1` de `personnes` et `proprietes`, et qu'on dépose `arbre` contre le bord bas de la fenêtre
- **THEN** le contenu de la fenêtre est `split-1`, d'enfants `personnes`, `proprietes` et `arbre`

#### Scenario: Onglet sorti de sa pile
- **WHEN** la pile `fiches` a les onglets `personnes`, courant, et `proprietes`, et qu'on dépose `personnes` près de son propre bord droit
- **THEN** la pile disparaît, et `proprietes` puis `personnes` sont côte à côte dans `general`

### Requirement: Parts après un déplacement
Un contenu inséré dans un split existant SHALL recevoir la part moyenne de ses enfants, et les autres SHALL garder leurs proportions entre eux ; les poids de ce split SHALL être écrits en pourcentages entiers de somme 100. Dans le split qu'il quitte, les enfants qui restent SHALL garder leurs proportions. Un contenu déplacé dans son propre split SHALL garder sa part.

#### Scenario: Tailles de l'utilisateur
- **WHEN** les trois enfants de `general` ont été mis à 0,5, 0,25 et 0,25 avant le mode design, et qu'on dépose `personnes`, le dernier, au bas de `arbre`, le premier
- **THEN** `general` donne 0,67 au nouveau split et 0,33 à `proprietes`

#### Scenario: Troisième enfant
- **WHEN** on dépose `proprietes` à droite de `arbre`
- **THEN** `general` a trois enfants, `arbre`, `proprietes` et `personnes`, de parts 0,14, 0,33 et 0,53

### Requirement: Déposer dans une pile
Déposé au milieu d'une vue, le contenu SHALL se mettre dans un onglet juste après elle, dans sa pile ou dans une nouvelle qui prend sa place, comme « Ajouter une vue », « dans un onglet ». Déposé sur le titre d'un onglet, il SHALL se mettre avant lui dans sa moitié gauche, après lui dans sa moitié droite. Son onglet SHALL devenir courant. Une pile MUST NOT être déposée dans une autre pile.

#### Scenario: Pile créée
- **WHEN** on dépose `proprietes` au milieu de `personnes`
- **THEN** le second enfant de `general` est la pile `onglets-1`, de part 0,8, d'onglets `personnes` et `proprietes`, courant, et le split `principal` n'existe plus

#### Scenario: Onglets rangés
- **WHEN** la pile `fiches` a les onglets `personnes` et `proprietes`, et qu'on dépose le titre `personnes` sur la moitié droite du titre `proprietes`
- **THEN** les onglets sont `proprietes` puis `personnes`, courant

#### Scenario: Titre en haut de la fenêtre
- **WHEN** les titres de la pile sont contre le bord haut de la fenêtre, et qu'on dépose `personnes` à 4 points de ce bord, sur la moitié droite du titre `proprietes`
- **THEN** les onglets sont `proprietes` puis `personnes`

#### Scenario: Vue ajoutée entre deux onglets
- **WHEN** on dépose `arbre` sur la moitié gauche du titre `proprietes`
- **THEN** la pile a pour onglets `personnes`, `arbre`, courant, puis `proprietes`

### Requirement: Marque de la place
Pendant le geste, l'interface SHALL teinter la place que donne la présentation : la moitié de la vue du côté choisi, la vue entière pour un onglet, une barre au bord d'un titre, une bande le long de la fenêtre. Une place où le dépôt ne changerait rien, ou serait impossible, MUST NOT être marquée, et y relâcher MUST NOT rien changer. La marque montre le côté, non la taille finale.

#### Scenario: Place sans effet
- **WHEN** on tient `proprietes` près du bord droit de `personnes`, ou au-dessus d'elle-même
- **THEN** aucune place n'est donnée

#### Scenario: Côté marqué
- **WHEN** on tient `proprietes` près du bord gauche de `personnes`
- **THEN** la marque est la moitié gauche de `personnes`
