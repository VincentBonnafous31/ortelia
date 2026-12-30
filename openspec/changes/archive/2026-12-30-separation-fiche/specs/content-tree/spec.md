## MODIFIED Requirements

### Requirement: Affichage d'un contenu en arbre
L'interface SHALL dessiner les nœuds comme ceux d'un arbre de la fenêtre, dans une zone qui défile seule. Avec une fiche, cette zone SHALL avoir la taille que donne `form-contents` (« Place de la fiche ») ; sans fiche, la hauteur de ses lignes, au plus ce qui reste de la partie visible du formulaire, ou dix lignes s'il en reste moins. Le nœud d'un objet ajouté ou reçu SHALL être amené dans la partie visible, une fois. Un clic sur une ligne, un triangle ou un bouton SHALL produire l'intention correspondante.

#### Scenario: Clic sur une ligne
- **WHEN** dans un test sans écran, on clique sur la ligne d'un groupe, puis sur son triangle
- **THEN** l'interface émet la sélection de ce nœud, puis son repli

#### Scenario: Long formulaire
- **WHEN** l'arbre a cinquante nœuds et une fiche dessous, et que l'on sélectionne un nœud
- **THEN** les premiers réglages de ce nœud se voient dessous

#### Scenario: Place laissée libre
- **WHEN** l'arbre a cinquante nœuds, et que l'on sélectionne un nœud qui a peu de réglages, puis un autre qui en a beaucoup
- **THEN** l'arbre garde sa hauteur, et chaque ligne sa place
