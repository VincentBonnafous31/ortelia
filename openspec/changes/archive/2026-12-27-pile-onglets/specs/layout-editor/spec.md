## ADDED Requirements

### Requirement: Vue ajoutée dans un onglet
« Ajouter une vue » SHALL proposer aussi `dans un onglet`. Sur l'enfant d'une pile, la vue vide ajoutée SHALL venir juste après lui dans cette pile ; sur une pile, à la fin de celle-ci ; ailleurs, une pile nouvelle SHALL prendre la place et le poids du niveau, et contenir le niveau puis la vue. La vue ajoutée SHALL être l'onglet courant.

#### Scenario: Pile créée
- **WHEN** l'annuaire est en mode design, en français, et qu'on ajoute une vue dans un onglet sur `personnes`
- **THEN** le premier enfant du split `principal` est la pile `onglets-1`, de part 0,65, dont les onglets sont `personnes` puis `vue-1`, qui est courant

#### Scenario: Onglet ajouté à une pile
- **WHEN** ensuite on montre l'onglet `personnes` et on ajoute une vue dans un onglet sur `personnes`
- **THEN** la pile a pour onglets `personnes`, `vue-2` puis `vue-1`, sans pile nouvelle, et `vue-2` est courant

### Requirement: Split mis en onglets
Un split SHALL proposer `Mettre en onglets`, et une pile `Mettre côte à côte` et `Mettre l'un sous l'autre`. Le conteneur SHALL garder son identifiant, son poids, son titre, sa place et ses enfants, dans le même ordre, et les vues leur contenu.

#### Scenario: Aller et retour
- **WHEN** on choisit `Mettre en onglets` sur le split `principal`, puis `Mettre côte à côte` sur la pile obtenue
- **THEN** `principal` est d'abord une pile de `personnes` et `proprietes`, puis de nouveau un split horizontal, aux parts 0,65 et 0,35

#### Scenario: Contenu gardé
- **WHEN** la table est filtrée par `dup`, puis qu'on met le split `principal` en onglets
- **THEN** la table est toujours filtrée par `dup`

### Requirement: Onglet déplacé
Une pile SHALL proposer `Déplacer l'onglet courant à gauche` et `Déplacer l'onglet courant à droite`, qui échangent l'onglet courant avec son voisin et le gardent courant. L'entrée SHALL être grisée quand il n'y a pas de voisin de ce côté.

#### Scenario: Onglet déplacé à droite
- **WHEN** la pile a pour onglets `personnes`, courant, puis `proprietes`, et qu'on déplace l'onglet courant à droite
- **THEN** les onglets sont `proprietes` puis `personnes`, toujours courant, et le menu propose ensuite de le déplacer à gauche seulement

## MODIFIED Requirements

### Requirement: Menu de la disposition
En mode design, un clic droit n'importe où dans une vue de la fenêtre principale SHALL ouvrir un menu qui montre un sous-menu par niveau : la vue, puis chaque split et chaque pile d'onglets qui la contient, du plus proche au plus lointain, puis la fenêtre. Un niveau SHALL être nommé par son genre et son identifiant. Hors du mode design, et dans la fenêtre de design, ces entrées MUST NOT être présentes.

#### Scenario: Niveaux d'une vue de l'annuaire
- **WHEN** l'annuaire est en mode design, en français, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu montre `Vue : proprietes`, `Split : principal`, `Split : general`, puis `Fenêtre`

#### Scenario: Clic droit sur un champ
- **WHEN** dans un test sans écran, l'annuaire étant en mode design, on fait un clic droit sur le champ `Prénom` du formulaire
- **THEN** le même menu s'ouvre

#### Scenario: Après les actions de l'application
- **WHEN** l'annuaire est en mode design, et qu'on fait un clic droit sur la ligne `Dupont` de la table
- **THEN** la ligne est sélectionnée, et le menu montre `Ajouter une personne`, `Supprimer`, un séparateur, puis les niveaux de la vue `personnes`

#### Scenario: Hors du mode design
- **WHEN** l'annuaire n'est pas en mode design, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** aucun menu ne s'ouvre

### Requirement: Ajouter une vue
« Ajouter une vue », sur une vue, un split ou une pile d'onglets, SHALL proposer quatre côtés : à droite, à gauche, au-dessus et au-dessous. Un nouveau split SHALL prendre la place, le poids et le titre d'onglet de ce niveau, et contenir ce niveau et une vue vide, dans l'ordre du côté choisi, à parts égales. Rien d'autre MUST NOT changer.

#### Scenario: Vue ajoutée à droite
- **WHEN** l'annuaire est en mode design, et qu'on ajoute une vue à droite de `arbre`
- **THEN** le premier enfant du split `general` est un split horizontal de part 0,2, dont les enfants sont `arbre` puis la vue vide `vue-1`, de part 0,5 chacun ; le split `principal` est inchangé

#### Scenario: Vue ajoutée sous toute la fenêtre
- **WHEN** on ajoute une vue au-dessous du split `general`
- **THEN** le contenu de la fenêtre est un split vertical, dont les enfants sont `general`, avec ses parts, puis la vue vide ajoutée

#### Scenario: Vue ajoutée à côté d'un onglet
- **WHEN** l'onglet `personnes` d'une pile a un titre, et qu'on ajoute une vue à droite de `personnes`
- **THEN** l'onglet est un split de `personnes` et de la vue ajoutée, sous le même titre

### Requirement: Identifiants donnés
Une vue, un split et une pile d'onglets ajoutés SHALL recevoir un identifiant : `vue-`, `split-` ou `onglets-` en français, `view-`, `split-` ou `tabs-` en anglais, suivi du plus petit nombre à partir de 1 qu'aucun autre contenu de la fenêtre n'a déjà.

#### Scenario: Premier nombre libre
- **WHEN** la configuration a déjà les vues `vue-1` et `vue-3`, et qu'on ajoute une vue en français
- **THEN** elle a pour identifiant `vue-2`

### Requirement: Supprimer une vue
« Supprimer », sur une vue, SHALL demander confirmation dans une boîte de la fenêtre principale qui la nomme. À la confirmation, la vue est supprimée et ses voisines gardent leurs proportions. Un split ou une pile à qui il ne resterait qu'un enfant SHALL disparaître : cet enfant prend sa place, son poids et son titre d'onglet. Dans une pile qui reste, l'onglet suivant, ou à défaut le dernier, SHALL devenir courant. Les sources, les canaux, les actions et les données MUST NOT changer.

#### Scenario: Split qui disparaît
- **WHEN** l'annuaire est en mode design, qu'on supprime la vue `proprietes` et qu'on confirme
- **THEN** le split `general` a pour enfants `arbre`, de part 0,2, et `personnes`, de part 0,8, et le split `principal` n'existe plus

#### Scenario: Trois enfants
- **WHEN** un split a trois vues de poids 50, 30 et 20, qu'on supprime la dernière et qu'on confirme
- **THEN** il garde les deux autres, de parts 0,625 et 0,375

#### Scenario: Dernière vue
- **WHEN** le contenu de la fenêtre est une seule vue, qu'on la supprime et qu'on confirme
- **THEN** la fenêtre n'a plus de contenu, et montre le bouton « Ajouter une vue »

#### Scenario: Suppression abandonnée
- **WHEN** l'on répond Annuler dans la boîte
- **THEN** la configuration n'est pas changée

#### Scenario: Onglet supprimé
- **WHEN** une pile a trois onglets, qu'on supprime la vue du deuxième, courant, et qu'on confirme
- **THEN** la pile garde les deux autres, et l'ancien troisième est courant
