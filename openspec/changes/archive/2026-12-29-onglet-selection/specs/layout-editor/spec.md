## MODIFIED Requirements

### Requirement: Déposer dans une pile
Déposé au milieu d'une vue, le contenu SHALL se mettre dans un onglet juste après elle, dans sa pile ou dans une nouvelle qui prend sa place, comme « Ajouter une vue », « dans un onglet ». Déposé sur le titre d'un onglet, il SHALL se mettre avant lui dans sa moitié gauche, après lui dans sa moitié droite. Son onglet SHALL devenir courant. Une pile MUST NOT être déposée dans une autre pile. Un déplacement MUST NOT laisser une pile dans une autre à la place d'un conteneur disparu : ses onglets passent alors dans l'autre, qui suit la sélection (`followSelection`) si l'une des deux la suivait.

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

#### Scenario: Pile fondue dans une autre
- **WHEN** la pile `pile` a pour onglets `arbre` et un split de la vue `b` et de la pile `fiches`, qui suit la sélection, et qu'on dépose `b` sur la moitié droite du titre `arbre`
- **THEN** les onglets de `pile` sont `arbre`, `b`, puis ceux de `fiches`, et `pile` suit la sélection
