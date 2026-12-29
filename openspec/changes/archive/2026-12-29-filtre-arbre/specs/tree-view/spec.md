## ADDED Requirements

### Requirement: Filtre d'un arbre
Un arbre dont le widget déclare `filter` à `true` SHALL avoir un filtre de texte. Le texte est plié et découpé en mots comme pour une table (voir `table-view`) ; un objet est trouvé si son libellé plié contient chaque mot. L'arbre SHALL montrer les objets trouvés, leurs ancêtres dépliés, et ce que les objets trouvés contiennent, replié sauf s'il mène à un autre objet trouvé. Ni l'objet de départ, ni les nœuds intermédiaires ne sont cherchés. Si aucun objet n'est trouvé, l'arbre SHALL être vide. Un filtre vide ou fait d'espaces garde tout l'arbre.

#### Scenario: Station trouvée
- **WHEN** l'arbre du réseau est replié, et qu'on filtre sur `s2`
- **THEN** l'arbre montre le réseau, `Stations` et `S2`, sans `S1` ni `Zones d'alerte`

#### Scenario: Contenu d'un objet trouvé
- **WHEN** un objet trouvé contient des objets dont le libellé ne contient pas le texte
- **THEN** il est montré replié, et le déplier les montre

#### Scenario: Rien de trouvé
- **WHEN** on filtre l'arbre du réseau sur `xyz`, ou sur `stations`
- **THEN** l'arbre est vide

#### Scenario: Libellé modifié pendant le filtre
- **WHEN** l'arbre est filtré sur `s2`, et qu'une modification donne le code `S2` à une autre station
- **THEN** l'arbre montre les deux stations

### Requirement: Dépliage pendant le filtre
Pendant un filtre, plier et déplier MUST NOT changer les nœuds que l'arbre avait dépliés avant lui ; « Tout replier » SHALL revenir au dépliage donné par le filtre. Quand le filtre s'efface, l'arbre SHALL retrouver ses nœuds dépliés d'avant ; si la ligne courante était montrée, ses ancêtres SHALL en plus se déplier, et l'interface défile jusqu'à elle.

#### Scenario: Filtre effacé
- **WHEN** l'arbre du réseau est replié, qu'on filtre sur `s2`, puis qu'on efface le filtre
- **THEN** l'arbre montre de nouveau le réseau et ses deux nœuds intermédiaires repliés

#### Scenario: Objet choisi pendant le filtre
- **WHEN** on filtre sur `s2`, qu'on clique sur `S2`, puis qu'on efface le filtre
- **THEN** `Stations` est déplié, `S2` est surligné, et `Zones d'alerte` reste replié

#### Scenario: Tout replier pendant le filtre
- **WHEN** on filtre sur `s2`, qu'on replie `Stations`, puis qu'on demande de tout replier
- **THEN** `S2` est de nouveau montré

### Requirement: Sélection et filtre d'un arbre
Un objet sélectionné que le filtre cache SHALL rester sélectionné, et un changement du filtre MUST NOT envoyer d'événement. Un objet créé par une action de l'arbre SHALL effacer le filtre. Après une suppression, l'objet qui prend la place SHALL être un objet gardé par le filtre, ou à défaut un de ses ancêtres.

#### Scenario: Objet sélectionné caché par le filtre
- **WHEN** `S1` est sélectionné, qu'on filtre sur `s2`, puis qu'on efface le filtre
- **THEN** `S1` est resté sélectionné, et l'arbre n'a envoyé aucun événement pour le filtre

#### Scenario: Station créée pendant le filtre
- **WHEN** l'arbre est filtré sur `s2`, et qu'une action de l'arbre crée une station
- **THEN** le filtre est vide, et la nouvelle station est montrée et sélectionnée

### Requirement: Mesure du filtre d'un arbre
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, en compilation optimisée, le premier filtre d'un arbre SHALL prendre moins d'une seconde, et chaque filtre suivant moins de 200 ms. Le programme de mesure de la table SHALL donner ces deux mesures.

#### Scenario: Mesure du filtre
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** son rapport donne le temps du premier filtre de l'arbre et celui du suivant, sous leurs seuils

### Requirement: Champ du filtre d'un arbre
L'interface SHALL dessiner le champ du filtre dans le bandeau de l'arbre, après les boutons de dépliage, avec le texte d'invite et le bouton d'effacement du filtre d'une table. Une saisie SHALL émettre le nouveau texte, et garder le focus dans le champ. Un arbre qui ne déclare pas `filter` MUST NOT avoir ce champ.

#### Scenario: Saisie dans l'arbre
- **WHEN** dans un test sans écran, l'arbre de l'annuaire déclare `filter`, et qu'on saisit `dup` dans son champ
- **THEN** l'arbre reçoit le filtre `dup`, saisi lettre par lettre sans perdre le focus
