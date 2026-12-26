## ADDED Requirements

### Requirement: Déplacer un nœud à la souris
Un nœud d'un contenu en arbre SHALL pouvoir être glissé et déposé à une autre place du même arbre, avec son contenu et ses références, dans la copie de travail seulement. Le nœud déposé SHALL devenir le nœud sélectionné, ses ancêtres dépliés ; la saisie en cours SHALL être lue avant le déplacement. Commencer un geste SHALL NOT changer la sélection. Un geste abandonné (Échap, ou bouton relâché hors d'une place possible) SHALL NOT rien changer. Dans une source en lecture seule, et sur un écran tactile, où le doigt fait défiler les lignes, un nœud SHALL NOT se glisser.

#### Scenario: Champ déposé dans un groupe
- **WHEN** l'on dépose le champ `notes` sur le milieu du groupe `Identité`
- **THEN** il est le dernier élément du groupe, il est sélectionné, et le document n'a pas changé

#### Scenario: Groupe déplacé avec son contenu
- **WHEN** l'on dépose dans un onglet un groupe de trois champs, dont l'un a un libellé choisi, puis que l'on applique
- **THEN** l'onglet contient le groupe, avec ses trois champs dans leur ordre et le même libellé

#### Scenario: Annuler après un dépôt
- **WHEN** l'on dépose un champ dans un groupe, puis que l'on clique sur Annuler
- **THEN** le champ est revenu à sa place

#### Scenario: Saisie en cours
- **WHEN** l'on tape un chemin dans les réglages d'un champ, puis que l'on dépose un autre nœud
- **THEN** le chemin tapé est gardé dans la copie de travail

#### Scenario: Lecture seule
- **WHEN** l'objet montré vient d'une source en lecture seule
- **THEN** aucune place n'est proposée pour ses nœuds

### Requirement: Place désignée par le pointeur
La place SHALL dépendre de la ligne sous le pointeur, de la hauteur dans cette ligne et, sous la dernière ligne d'un nœud, du niveau. Sur un nœud qui accepte le nœud glissé, le quart haut SHALL désigner la place avant lui, le quart bas celle d'après, et le reste la fin de son contenu ; sur un autre, chaque moitié SHALL désigner la place avant ou après. Sous un nœud déplié qui a des enfants, la place d'après SHALL être celle qui précède son premier enfant. Sous le dernier nœud visible d'un ou de plusieurs ancêtres, la place SHALL être après celui, du nœud à ces ancêtres, dont le retrait est le plus proche à gauche du pointeur ; si celui-ci n'accepte pas le nœud glissé, après le plus proche qui l'accepte, vers la racine d'abord.

Une place SHALL être refusée si la liste n'accepte pas la classe du nœud ou est pleine, si elle est dans le nœud glissé lui-même, ou si le nœud y est déjà. Une liste sans ordre SHALL n'accepter qu'un nœud venu d'une autre liste.

#### Scenario: Entre deux champs
- **WHEN** l'on dépose le champ `notes` sur le quart haut du champ `prenom` d'un groupe
- **THEN** il est dans ce groupe, juste avant `prenom`

#### Scenario: Avant le premier enfant
- **WHEN** l'on dépose un champ sur le quart bas du groupe `Identité`, déplié
- **THEN** il est le premier élément du groupe

#### Scenario: Après un groupe déplié
- **WHEN** un groupe déplié est le dernier élément du formulaire, et que l'on dépose un champ sous son dernier champ, le pointeur au retrait du groupe
- **THEN** le champ est après le groupe, au premier niveau

#### Scenario: Au niveau du dernier champ
- **WHEN** dans le même cas, le pointeur est au retrait du dernier champ
- **THEN** le champ est le dernier élément du groupe

#### Scenario: Champ sur un élément `Tabs`
- **WHEN** l'on glisse un champ sur un élément `Tabs`, qui n'accepte que des onglets
- **THEN** les places proposées sont avant lui, ou après lui s'il est replié ; jamais directement dans sa liste d'onglets

#### Scenario: Groupe dans lui-même
- **WHEN** l'on glisse un groupe sur l'un de ses champs
- **THEN** aucune place n'est proposée

#### Scenario: Place actuelle
- **WHEN** l'on glisse un champ sur le quart haut de celui qui le suit
- **THEN** aucune place n'est proposée, et le dépôt ne change rien

### Requirement: Affichage d'un déplacement à la souris
Pendant un geste, l'interface SHALL montrer la place que donne la présentation : un trait entre deux lignes, qui commence au retrait du niveau de la place, ou un cadre autour du nœud qui recevra le nœud glissé. Sans place, elle SHALL NOT rien montrer et SHALL donner au pointeur la forme d'un refus. La ligne du nœud glissé SHALL être atténuée. L'arbre SHALL défiler quand le pointeur est près de son bord haut ou bas, et garder sa hauteur jusqu'à la fin du geste. L'interface SHALL NOT décider elle-même si une place est possible. Un clic sans mouvement SHALL sélectionner la ligne, comme avant.

#### Scenario: Dépôt dans un test sans écran
- **WHEN** l'on presse le bouton sur un nœud, que l'on déplace le pointeur sur le milieu d'un groupe, puis que l'on relâche
- **THEN** l'interface émet une seule intention, le déplacement de ce nœud dans ce groupe, et aucune sélection

#### Scenario: Échap
- **WHEN** l'on appuie sur Échap pendant un geste, puis que l'on relâche le bouton
- **THEN** aucune intention n'est émise

#### Scenario: Long arbre
- **WHEN** un arbre de cinquante nœuds défile, et que l'on tient un nœud près de son bord bas
- **THEN** l'arbre défile vers le bas, et le nœud peut être déposé sur une ligne qui n'était pas visible au début du geste

#### Scenario: Clic simple
- **WHEN** l'on clique sur une ligne sans bouger le pointeur
- **THEN** l'interface émet la sélection de ce nœud, et aucun déplacement
