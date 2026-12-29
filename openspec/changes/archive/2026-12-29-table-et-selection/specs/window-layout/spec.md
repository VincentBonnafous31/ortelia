## ADDED Requirements

### Requirement: Hauteur minimale d'une vue à lignes
Une séparation déplacée SHALL s'arrêter avant de cacher les deux dernières lignes visibles d'une vue table ou arbre, en-têtes, bandeau, barre d'outils et titres d'onglets compris. Une vue qui ne peut plus se réduire SHALL pousser la suivante, sauf au double-clic. Une vue déjà plus basse, parce que la fenêtre a été réduite, MUST NOT être réduite davantage ; elle peut être agrandie. Seul l'onglet montré d'une pile compte.

#### Scenario: Séparation tirée jusqu'au bout
- **WHEN** dans un test sans écran, trois tables de 50 personnes sont l'une au-dessus de l'autre, et qu'on tire la séparation des deux dernières jusqu'en haut de la fenêtre
- **THEN** les deux premières tables montrent chacune deux lignes entières

#### Scenario: Pointeur revenu
- **WHEN** le pointeur, toujours pressé, revient ensuite à la place de départ de la séparation
- **THEN** la séparation revient sous lui

#### Scenario: Table sous un onglet
- **WHEN** dans un test sans écran, une table est au-dessus d'une pile de deux tables, et qu'on tire leur séparation jusqu'en bas de la fenêtre
- **THEN** la table de l'onglet montré a deux lignes entières visibles

#### Scenario: Double-clic sans place
- **WHEN** on double-clique sur une séparation dont l'une des voisines passerait sous sa hauteur minimale, dans un split de trois vues
- **THEN** cette voisine garde sa hauteur minimale, et la troisième vue ne change pas

## MODIFIED Requirements

### Requirement: Séparation déplacée traduite en intention
Quand l'utilisateur déplace une séparation, l'interface SHALL émettre une intention qui désigne le split par son identifiant et donne les nouvelles parts de ses enfants ; elle SHALL NOT en émettre tant qu'aucune séparation n'a été déplacée. Un double-clic sur une séparation SHALL partager également l'espace entre ses deux voisins, dans la limite de leur hauteur minimale, et émettre aussi cette intention. À la fin du geste (bouton relâché, ou double-clic), l'interface SHALL émettre une seule intention de fin, qui désigne le split.

#### Scenario: Séparation glissée
- **WHEN** dans un test sans écran, on glisse la séparation entre la table et le formulaire de l'annuaire de 80 points vers la gauche, dans une fenêtre de 1000 points de large
- **THEN** l'interface émet une intention de déplacement du split `principal`, dont la première part vaut environ 0,55, et la table occupe environ 440 points de large

#### Scenario: Double-clic sur la séparation
- **WHEN** dans un test sans écran, on double-clique sur la séparation entre la table et le formulaire de l'annuaire
- **THEN** l'interface émet une intention de déplacement du split `principal` aux parts 0,5 et 0,5

#### Scenario: Aucune séparation déplacée
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine dix images sans interaction
- **THEN** l'interface n'émet aucune intention de déplacement de séparation

#### Scenario: Fin du geste
- **WHEN** dans un test sans écran, on glisse cette séparation pendant trois images, puis qu'on relâche le bouton
- **THEN** l'interface émet l'intention de fin du split `principal` une seule fois, après la dernière intention de déplacement

#### Scenario: Séparation pressée sans bouger
- **WHEN** dans un test sans écran, on presse puis relâche le bouton sur cette séparation, sans la déplacer
- **THEN** l'interface n'émet ni intention de déplacement, ni intention de fin
