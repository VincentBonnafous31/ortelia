## MODIFIED Requirements

### Requirement: Période montrée
La courbe SHALL montrer au départ toutes ses mesures et ses lacunes, même sans valeur ou sans fin. La molette SHALL agrandir ou réduire la période autour du pointeur, un glissement la déplacer, un double-clic remontrer tout. La période, écrite au-dessus de la courbe, SHALL NOT dépasser ces instants, ni durer moins d'une seconde. Elle SHALL revenir à tout quand l'objet de départ, les données ou l'attribut du temps changent, et SHALL NOT être gardée dans l'état de session.

#### Scenario: Molette
- **WHEN** la courbe montre dix heures, et que l'on agrandit deux fois autour de la cinquième
- **THEN** elle montre de 2 h 30 à 7 h 30 après la première mesure

#### Scenario: Réduction au-delà de tout
- **WHEN** l'on réduit une courbe qui montre tout
- **THEN** elle montre toujours tout

#### Scenario: Déplacement jusqu'au bord
- **WHEN** l'on déplace une période d'une heure bien avant la première mesure
- **THEN** la courbe montre la première heure

#### Scenario: Autre capteur
- **WHEN** l'on agrandit la courbe de `T1`, puis que l'on clique `T2`
- **THEN** la courbe montre toutes les mesures de `T2`

#### Scenario: Dernière mesure sans valeur
- **WHEN** un capteur a des relevés à 8 h et 9 h, puis un relevé sans valeur à 10 h
- **THEN** la période montrée va de 8 h à 10 h

## ADDED Requirements

### Requirement: Mesure sélectionnée par un clic
Un clic sur la courbe SHALL sélectionner seul ce que le pointeur montre (voir « Mesure sous le pointeur ») : la mesure la plus proche ou, sur une bande, la lacune. Un glissement et un double-clic SHALL NOT sélectionner autre chose que ce que leur premier appui a choisi. Un clic SHALL NOT changer la période.

#### Scenario: Clic près d'une mesure
- **WHEN** la courbe a des relevés à 8 h et 9 h, et que l'on clique à 8 h 40
- **THEN** le relevé de 9 h est seul sélectionné

#### Scenario: Clic sur une lacune
- **WHEN** l'on clique dans la bande d'une lacune
- **THEN** la lacune est seule sélectionnée

#### Scenario: Glissement
- **WHEN** dans un test sans écran, on fait glisser la courbe
- **THEN** l'interface n'émet aucune demande de sélection

#### Scenario: Double-clic
- **WHEN** dans un test sans écran, on double-clique sur la courbe
- **THEN** l'interface émet une demande de sélection, puis celle de tout montrer

### Requirement: Plusieurs mesures sélectionnées
Ctrl+clic SHALL ajouter à la sélection ce que le pointeur montre, ou l'en retirer. Maj+clic SHALL sélectionner tous les objets de la courbe, mesures sans valeur et lacunes comprises, dont l'instant est entre celui du dernier clic et celui du pointeur, dans l'ordre du temps. Les règles sont celles d'une table (voir `table-view`).

#### Scenario: Ctrl+clic
- **WHEN** le relevé de 8 h est sélectionné, et que l'on fait Ctrl+clic sur celui de 10 h, puis encore sur celui de 8 h
- **THEN** les relevés de 8 h et 10 h sont sélectionnés, puis celui de 10 h seul

#### Scenario: Maj+clic à travers une lacune
- **WHEN** un capteur a des relevés à 8 h et 9 h, une lacune à 9 h 30 et un relevé à 12 h, et que l'on clique celui de 9 h, puis Maj+clique celui de 12 h
- **THEN** le relevé de 9 h, la lacune et le relevé de 12 h sont sélectionnés

### Requirement: Envoi de la sélection d'une courbe
Une courbe qui a un canal d'envoi SHALL y envoyer un événement `Select` à chaque changement de sa sélection, par un clic ou par le retrait d'objets du document, avec ses objets dans l'ordre de la liste du document. Elle SHALL NOT en envoyer quand sa sélection ne change pas.

#### Scenario: Pic corrigé
- **WHEN** une courbe envoie sur le canal que reçoivent une table des mêmes mesures et un formulaire, et que l'on clique un point
- **THEN** la table sélectionne la ligne de ce relevé, et le formulaire le montre

#### Scenario: Clic sur le point déjà sélectionné
- **WHEN** un relevé est seul sélectionné, et que l'on clique de nouveau dessus
- **THEN** la courbe n'envoie aucun événement

#### Scenario: Dernier point retiré
- **WHEN** un seul relevé est sélectionné, et qu'on l'en retire par Ctrl+clic
- **THEN** la table qui partage la sélection montre toujours les mesures du capteur, sans sélection

#### Scenario: Mesure supprimée
- **WHEN** deux relevés sont sélectionnés dans une courbe, cachée ou non par un onglet, puis qu'une transaction du document en supprime un
- **THEN** à la préparation suivante, la courbe envoie un événement qui porte le seul relevé restant

### Requirement: Sélection reçue par une courbe
Une courbe qui reçoit un événement `Select` SHALL remplacer sa sélection par les objets reçus qui sont dans sa liste, et ignorer les autres. Elle SHALL NOT envoyer d'événement en retour.

#### Scenario: Ligne cliquée dans la table
- **WHEN** l'on clique la ligne du relevé de 9 h dans une table qui partage la sélection de la courbe
- **THEN** ce relevé est seul sélectionné dans la courbe

#### Scenario: Capteur cliqué
- **WHEN** un relevé est sélectionné, et que l'on clique son capteur dans l'arbre
- **THEN** la courbe montre toujours les mesures de ce capteur, sans rien de sélectionné

### Requirement: Sélection marquée sur la courbe
La courbe SHALL marquer ce qui est sélectionné dans la période montrée : un anneau autour du point d'une mesure, une bande plus forte pour une lacune dont la fin est connue, un trait vertical à l'instant d'une mesure sans valeur ou d'une lacune sans fin. Les anneaux de points trop proches pour être distingués SHALL être réduits à un seul ; au-delà de 30 anneaux, un point plein SHALL remplacer chacun.

#### Scenario: Trois marques
- **WHEN** un relevé, un relevé sans valeur et une lacune terminée sont sélectionnés
- **THEN** la courbe donne à dessiner un anneau, un trait et une bande sélectionnée

#### Scenario: Sélection hors de la période
- **WHEN** le relevé sélectionné n'est pas dans la période montrée
- **THEN** aucune marque n'est donnée à dessiner

#### Scenario: Tout sélectionné
- **WHEN** 100 000 relevés sont montrés et sélectionnés
- **THEN** le nombre de marques à dessiner ne dépend que de la place de la courbe, et ce sont des points pleins

### Requirement: Suivi de la sélection reçue par une courbe
Une courbe dont le widget déclare `followSelection` SHALL avoir, à droite de son titre, le bouton `Suivre la sélection` d'une table. Tant qu'il est actif, une sélection reçue SHALL déplacer la période juste assez pour montrer l'instant du premier objet, sans changer sa durée. Sans bouton actif, la période ne bouge pas, sauf si la courbe était cachée par un onglet quand elle a reçu la sélection.

#### Scenario: Mesure hors de la période
- **WHEN** la courbe suit la sélection et montre de 8 h à 9 h, et que l'on clique dans la table le relevé de 12 h
- **THEN** elle montre de 11 h à 12 h

#### Scenario: Mesure déjà montrée
- **WHEN** la courbe suit la sélection et montre de 8 h à 10 h, et que l'on clique dans la table le relevé de 9 h
- **THEN** elle montre toujours de 8 h à 10 h

#### Scenario: Bouton inactif
- **WHEN** l'on rend inactif le bouton, puis que l'on clique dans la table un relevé hors de la période
- **THEN** la période ne change pas, et le relevé est sélectionné

#### Scenario: Courbe cachée
- **WHEN** une courbe sans suivi, zoomée puis cachée par un onglet, reçoit un relevé hors de sa période, et que l'on montre son onglet
- **THEN** la période a été déplacée jusqu'à ce relevé

#### Scenario: Bouton dessiné
- **WHEN** dans un test sans écran, on clique sur le bouton `Suivre la sélection` d'une courbe
- **THEN** l'interface émet la demande d'en changer l'état
