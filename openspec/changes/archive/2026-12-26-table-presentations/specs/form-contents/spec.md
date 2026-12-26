## ADDED Requirements

### Requirement: Une ligne par objet désigné
Une table de contenu qui déclare `rowPer` SHALL avoir, dans le formulaire de l'objet montré, une ligne par objet que cette référence peut désigner, dans l'ordre du document, que la liste ait un objet qui le désigne ou non ; les lignes dont la référence n'est pas résolue viennent ensuite. Elle MUST NOT avoir de bouton d'ajout, et la cellule de cette référence MUST NOT se modifier. Montrer une telle table MUST NOT rendre le formulaire modifié.

#### Scenario: Cible sans objet
- **WHEN** dans une application d'essai, trois classes peuvent être désignées, et que la liste n'a un objet que pour la deuxième
- **THEN** la table a trois lignes, dans l'ordre du document, et les boutons Appliquer et Annuler sont désactivés

#### Scenario: Ligne vide remplie
- **WHEN** l'on coche une case de la première ligne, puis que l'on applique
- **THEN** la liste a deux objets, dont un qui désigne la première classe, et aucun pour la troisième

#### Scenario: Ligne vidée
- **WHEN** l'on sélectionne la deuxième ligne, clique sur « Supprimer », puis applique
- **THEN** la liste n'a plus d'objet pour la deuxième classe, dont la ligne est toujours là, vide et sélectionnée

#### Scenario: Cible ajoutée
- **WHEN** un objet que la référence peut désigner est ajouté au document
- **THEN** la table a une ligne de plus

### Requirement: Case d'un contenu dans une cellule
Dans une telle table, un contenu montré par le widget `ContentForm` SHALL être une colonne de cases, qui créent et retirent son objet comme la case de son formulaire. Ses autres contenus MUST NOT avoir de colonne.

#### Scenario: Case décochée
- **WHEN** l'on décoche une case, puis que l'on clique sur Annuler
- **THEN** la case est de nouveau cochée, et le contenu de son objet est celui d'avant

### Requirement: Formulaire de la ligne sélectionnée
Sous une telle table SHALL se montrer le formulaire complet de l'objet de la ligne sélectionnée, sans la référence de `rowPer`, ou une invitation à sélectionner une ligne. L'onglet courant de ce formulaire SHALL être gardé d'une ligne à l'autre, et la ligne sélectionnée SHALL le rester après Appliquer. Un objet reçu que ce formulaire montre SHALL sélectionner sa ligne et montrer son onglet. La place que le formulaire laisse libre SHALL aller à un contenu montré sous la table avant d'aller à la table.

#### Scenario: Sans sélection
- **WHEN** aucune ligne n'est sélectionnée
- **THEN** une invitation vient sous la table

#### Scenario: Boîte ouverte depuis une ligne
- **WHEN** aucune modification n'est en cours, et que l'on choisit, depuis le formulaire de la ligne sélectionnée, une icône que la boîte déclare dans le document
- **THEN** le champ de cette ligne montre l'icône choisie

#### Scenario: Ligne gardée après Appliquer
- **WHEN** l'on modifie une valeur dans le formulaire de la ligne sélectionnée, puis que l'on applique
- **THEN** la même ligne est sélectionnée, et son formulaire montre la nouvelle valeur
