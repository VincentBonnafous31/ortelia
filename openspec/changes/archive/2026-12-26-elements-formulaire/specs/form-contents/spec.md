## MODIFIED Requirements

### Requirement: Affichage du détail
L'interface SHALL dessiner le détail sous les lignes de la table, comme un contenu en lignes. Une table qui a un détail SHALL prendre au plus la moitié de la partie visible du formulaire, ou davantage si le reste du formulaire laisse de la place libre, ses lignes défilant alors seules ; quand elle rétrécit, la ligne sélectionnée SHALL rester visible. L'interface SHALL NOT calculer le contenu du détail.

#### Scenario: Longue table avec un détail
- **WHEN** dans un test sans écran, une table de cent lignes a un détail, et que l'on sélectionne sa première ligne
- **THEN** la première ligne du détail est dans la partie visible du formulaire, sans le faire défiler

#### Scenario: Place laissée libre sous une table
- **WHEN** une table de cent lignes a un détail court, et que l'on clique dans la dernière ligne entièrement visible
- **THEN** la table remplissait la vue avant le clic ; elle laisse la place au détail au relâchement du bouton de la souris, et la ligne, où la saisie commence, reste visible
