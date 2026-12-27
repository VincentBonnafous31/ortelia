## MODIFIED Requirements

### Requirement: Arbre de disposition fourni par la présentation
La couche de présentation SHALL fournir l'arbre de disposition de la fenêtre principale, calculé depuis `window.content` : pour chaque split, son identifiant, sa direction, ses enfants dans l'ordre de `app.json` et la part de chaque enfant ; pour chaque pile d'onglets, son identifiant, ses enfants dans l'ordre, le titre de chacun et l'onglet courant ; pour chaque vue, son identifiant et son widget. L'interface ne calcule pas cet arbre. Sans `window.content`, la présentation SHALL NOT fournir d'arbre.

#### Scenario: Disposition de l'annuaire
- **WHEN** la présentation est créée, sans interface et sans état de session, pour `examples/annuaire`
- **THEN** l'arbre de disposition est le split horizontal `general`, dont les enfants sont la vue arbre `arbre`, de part 0,2, puis le split horizontal `principal`, de part 0,8, dont les enfants sont la vue table `personnes`, de part 0,65, puis la vue formulaire `proprietes`, de part 0,35

#### Scenario: Splits imbriqués
- **WHEN** la présentation est créée pour une application dont le contenu est un split horizontal de la vue `a` et d'un split vertical `droite` des vues `b` et `c`
- **THEN** l'arbre de disposition a pour racine le split horizontal, dont le second enfant est le split vertical `droite`, d'enfants `b` puis `c`

### Requirement: Disposition fixe
La structure de la disposition SHALL être celle de `app.json` : l'interface SHALL NOT afficher d'autres onglets que ceux des piles déclarées (voir `tab-stacks`), ni de barre de titre de vue, et SHALL NOT permettre de déplacer une vue par glisser-déposer. Seules les séparations des splits bougent, et seul l'onglet courant d'une pile change. En mode design, le menu de la disposition change `app.json` (voir `layout-editor`), et la structure suit.

#### Scenario: Pas d'onglets
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine une image
- **THEN** aucun onglet ni aucun bouton portant le nom d'une vue n'est présent

#### Scenario: Vue glissée
- **WHEN** dans un test sans écran, on glisse le pointeur depuis le milieu de la vue formulaire `proprietes` jusqu'au bord gauche de la fenêtre de l'annuaire
- **THEN** l'arbre reste à gauche, la table des personnes garde sa place et sa largeur, et l'interface n'émet aucune intention de déplacement de séparation
