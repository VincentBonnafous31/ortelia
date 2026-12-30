## ADDED Requirements

### Requirement: Objet d'une ligne ouvert
Une table de contenu dont le widget déclare `openRows` SHALL ouvrir ses lignes : un double-clic sur une ligne, hors d'une cellule qui se modifie, envoie un événement `Select` qui porte l'objet de cette ligne dans le document, sur le canal d'envoi (`send`) de la vue formulaire. La vue SHALL montrer elle-même cet objet si elle reçoit ce canal et a un formulaire pour lui. Une ligne sans objet dans le document MUST NOT rien envoyer, ni une vue sans canal d'envoi, ni la table d'une boîte de création. Ouvrir une ligne SHALL être possible dans une source en lecture seule.

Si la copie de travail est modifiée, la boîte « Modifications non appliquées » SHALL d'abord demander Appliquer ou Abandonner (voir `form-editing`) ; l'événement est envoyé après la réponse, pour la même ligne. Une ligne créée dans la copie SHALL être ouverte après Appliquer ; après Abandonner, elle n'existe plus, et rien n'est envoyé. La boîte MUST NOT s'ouvrir pour une ligne qui n'a d'objet ni dans le document, ni dans la copie : il n'y a rien à ouvrir.

#### Scenario: Objet ouvert
- **WHEN** dans une application d'essai, le formulaire d'une station montre ses capteurs dans une table qui déclare `openRows`, envoie et reçoit le canal d'un arbre, et que l'on double-clique sur la ligne d'un capteur
- **THEN** l'arbre a ce capteur pour sélection, et le formulaire montre le capteur

#### Scenario: Vue sans canal d'envoi
- **WHEN** la même vue ne déclare pas `send`
- **THEN** le double-clic sélectionne la ligne, et rien d'autre ne change

#### Scenario: Table dont les lignes ne s'ouvrent pas
- **WHEN** la table ne déclare pas `openRows`, et que la vue envoie sur le canal de l'arbre
- **THEN** le double-clic sélectionne la ligne, et rien n'est envoyé

#### Scenario: Ligne ajoutée puis ouverte
- **WHEN** l'on ajoute un capteur dans la table, double-clique sur sa ligne, puis répond Appliquer
- **THEN** le document a ce capteur, et le formulaire le montre

#### Scenario: Modification abandonnée
- **WHEN** l'on ajoute un capteur, double-clique sur sa ligne, puis répond Abandonner
- **THEN** le document est inchangé, et le formulaire montre toujours la station

#### Scenario: Ligne existante ouverte après Abandonner
- **WHEN** l'on ajoute un capteur, double-clique sur la ligne d'un autre, qui est dans le document, puis répond Abandonner
- **THEN** le document est inchangé, et le formulaire montre cet autre capteur

#### Scenario: Double-clic traduit en intention
- **WHEN** dans un test sans écran, on double-clique sur une cellule en texte d'une ligne, puis sur une case à cocher d'une autre
- **THEN** l'interface demande une fois d'ouvrir une ligne, la première

## MODIFIED Requirements

### Requirement: Case d'un contenu dans une cellule
Dans une telle table, un contenu montré par le widget `ContentForm` SHALL être une colonne de cases, qui créent et retirent son objet comme la case de son formulaire. Ses autres contenus MUST NOT avoir de colonne. Si la table a une fiche à onglets, cocher une case SHALL y montrer l'onglet de l'objet créé ; la décocher SHALL laisser l'onglet montré.

#### Scenario: Case décochée
- **WHEN** l'on décoche une case, puis que l'on clique sur Annuler
- **THEN** la case est de nouveau cochée, et le contenu de son objet est celui d'avant

#### Scenario: Onglet de la case cochée
- **WHEN** dans une application d'essai, une telle table a une fiche dont le deuxième onglet montre le contenu d'une colonne, que le premier onglet est montré, et que l'on coche une case de cette colonne
- **THEN** le deuxième onglet est montré, et il l'est toujours quand on décoche la case

### Requirement: Poignée d'une liste avec fiche
Partout ailleurs, dans une autre fiche, un groupe ou un onglet, ou avant d'autres éléments, la fiche SHALL suivre le défilement de ce qui la contient, et le bord de la liste du côté de la fiche SHALL se glisser. La liste SHALL garder au moins deux lignes, et au plus la hauteur visible. Avec la fiche à droite, la hauteur de la liste SHALL être celle de ses lignes, au plus la hauteur visible. Un champ de la fiche atteint au clavier SHALL être amené dans la partie visible, où que soit cette fiche.

#### Scenario: Poignée glissée
- **WHEN** dans la fenêtre de design, l'onglet « Table » de la présentation de `Personne` montre ses colonnes, et que l'on glisse de 40 points vers le bas le bord de leur table
- **THEN** cette table a 40 points de plus, et la fiche de la colonne commence 40 points plus bas

#### Scenario: Champ atteint au clavier
- **WHEN** dans un test sans écran, une fiche à droite de sa liste dépasse le bas de la vue, et que son dernier champ prend le focus au clavier
- **THEN** ce champ est dans la partie visible

#### Scenario: Autre objet
- **WHEN** l'on choisit ensuite la présentation d'une autre classe, qui a une table
- **THEN** la table de ses colonnes a la hauteur choisie pour `Personne`
