# chart-view Specification

## Purpose

La vue courbe montre dans le temps les valeurs des objets d'une liste, avec les lacunes qu'ils déclarent : elle fait voir une forme, un pic ou un trou qu'une table ne montre pas.

## Requirements

### Requirement: Points d'une courbe
Une vue courbe SHALL montrer un point par objet de sa liste qui est de la classe de sa série, ou d'une sous-classe, et qui a un instant (`x`) et une valeur (`y`). Les points SHALL être reliés dans l'ordre des instants, quel que soit l'ordre de la liste. Une date sans heure vaut minuit, en UTC. Un objet sans instant n'est pas montré.

#### Scenario: Mesures dans le désordre
- **WHEN** un capteur a, dans cet ordre, des relevés à 10 h, 8 h et 9 h
- **THEN** la courbe relie ceux de 8 h, 9 h et 10 h

#### Scenario: Relevé sans instant
- **WHEN** un des trois relevés n'a pas d'instant
- **THEN** la courbe a deux points

### Requirement: Courbe interrompue
La courbe SHALL s'interrompre à chaque objet de la série sans valeur, et à chaque objet d'une classe de `gaps`, à l'instant de son début. Une lacune dont la fin est connue et suit son début SHALL être montrée par une bande, de l'un à l'autre. Un point isolé entre deux interruptions SHALL rester visible. Une mesure absente que rien ne déclare n'interrompt pas la courbe.

#### Scenario: Lacune entre deux relevés
- **WHEN** un capteur a des relevés à 8 h et 9 h, une lacune de 9 h 30 à 11 h 30, puis des relevés à 12 h et 13 h
- **THEN** la courbe a deux suites de deux points, et une bande de 9 h 30 à 11 h 30

#### Scenario: Valeur absente
- **WHEN** le relevé de 9 h n'a pas de valeur, entre ceux de 8 h et de 10 h
- **THEN** la courbe a deux suites d'un point, et aucune bande

#### Scenario: Lacune sans fin
- **WHEN** la lacune de 9 h 30 n'a pas de fin
- **THEN** la courbe s'interrompt, et n'a pas de bande

### Requirement: Courbe de l'objet reçu
Une courbe qui déclare `from` SHALL suivre les règles d'une table qui le déclare (voir `table-view`) : elle montre la liste de l'objet reçu, ou de celui dont la liste contient l'objet reçu, et rien si les objets reçus n'en ont pas un seul en commun. Une pile d'onglets qui suit la sélection SHALL la compter parmi les vues qui montrent l'objet.

#### Scenario: Capteur cliqué
- **WHEN** l'on clique le capteur `T1` dans l'arbre, puis `T2`
- **THEN** la courbe montre les mesures de `T1`, puis celles de `T2`

#### Scenario: Mesure cliquée
- **WHEN** l'on clique une mesure de `T2` dans une table
- **THEN** la courbe montre les mesures de `T2`

#### Scenario: Station cliquée
- **WHEN** l'on clique une station
- **THEN** la courbe est vide

### Requirement: Courbe à jour
La courbe SHALL suivre les modifications du document. Une courbe cachée par un onglet SHALL NOT calculer ses points avant d'être montrée.

#### Scenario: Valeur changée
- **WHEN** l'on change la valeur d'un relevé dans sa fiche
- **THEN** le point de la courbe a la nouvelle valeur

### Requirement: Unité d'une courbe
Les valeurs SHALL être montrées dans l'unité en vigueur de leur attribut (voir `units`), dont le symbole suit le libellé de la valeur, au-dessus de la courbe. Si l'unité est lue dans les données, l'axe SHALL avoir celle du conteneur des mesures.

#### Scenario: Unité lue dans le capteur
- **WHEN** le capteur a l'unité `degC`
- **THEN** le titre de la valeur est `Valeur (°C)`

#### Scenario: Unité choisie dans le menu
- **WHEN** l'on choisit `K` pour les températures
- **THEN** un relevé de 20 °C est au niveau 293,15, et le titre est `Valeur (K)`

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

### Requirement: Axe des valeurs ajusté
L'axe des valeurs SHALL couvrir les valeurs de la période montrée, avec une marge, y compris le bout des lignes qui entrent dans cette période ou en sortent. Ses graduations SHALL suivre une suite 1, 2, 5, avec les décimales de leur pas et le séparateur de la langue.

#### Scenario: Pic hors de la période
- **WHEN** une mesure vaut 100, les autres entre 10 et 12, et que la période montrée exclut le pic et ses voisines
- **THEN** l'axe ne monte pas à 100

#### Scenario: Valeurs égales
- **WHEN** toutes les mesures valent 20
- **THEN** l'axe couvre des valeurs de part et d'autre de 20

#### Scenario: Décimales
- **WHEN** le pas de l'axe est de 0,5, en français
- **THEN** ses textes sont de la forme `12,0` et `12,5`

### Requirement: Axe du temps gradué
Les graduations du temps SHALL être à des instants ronds : secondes, minutes, heures, jours, lundis, premiers du mois ou de l'année, en UTC, avec un écart minimal entre deux textes. Un texte SHALL donner l'heure, et le jour à minuit ; à l'échelle des jours, le jour, avec l'année le 1er janvier ; à l'échelle des mois, le mois, et l'année en janvier.

#### Scenario: Une journée
- **WHEN** la courbe montre du 31 décembre 2026 à 12 h au 1er janvier 2027 à 12 h, avec la place de huit textes, en français
- **THEN** ses graduations sont `12:00`, `18:00`, `1 janv. 2027`, `06:00` et `12:00`

#### Scenario: Une année
- **WHEN** la courbe montre de novembre 2026 à mars 2027, avec la place de six textes, en français
- **THEN** ses graduations sont `nov.`, `déc.`, `2027`, `févr.` et `mars`

### Requirement: Mesure sous le pointeur
Le pointeur sur la courbe SHALL montrer la mesure de la période la plus proche de son instant : un repère sur le point, son instant, et sa valeur avec son unité, écrits comme dans une table. Sur une bande, il SHALL montrer qu'il n'y a pas de valeur, et les bornes de la lacune.

#### Scenario: Entre deux mesures
- **WHEN** le pointeur est à 8 h 40, entre un relevé de 8 h et un de 9 h à 12,3 °C
- **THEN** la mesure montrée est celle de 9 h, `12,3 °C`

#### Scenario: Sur une lacune
- **WHEN** le pointeur est dans la bande d'une lacune
- **THEN** le texte montré dit qu'il n'y a aucune valeur, du début à la fin de la lacune

### Requirement: Courbe sans mesure
Une courbe qui n'a aucun point à montrer SHALL le dire par un texte, sans axe.

#### Scenario: Capteur sans mesure
- **WHEN** le capteur reçu n'a pas de mesure
- **THEN** la vue montre `Aucune valeur`

### Requirement: Courbe d'un grand nombre de mesures
La courbe SHALL ne donner à dessiner que les points de la période montrée et leurs voisins immédiats. Elle SHALL ne recalculer ses points qu'à une modification du document, à un changement d'objet ou d'unité.

#### Scenario: Période courte
- **WHEN** un capteur a 100 000 mesures, et que la courbe en montre dix
- **THEN** douze points au plus sont donnés à dessiner

#### Scenario: Image sans changement
- **WHEN** deux images se suivent sans intention ni modification
- **THEN** les points ne sont pas recalculés

### Requirement: Courbe nommée
La courbe SHALL avoir un nom accessible : le libellé de la valeur avec son unité, la période montrée et le nombre de mesures.

#### Scenario: Nom lu
- **WHEN** la courbe montre les trois mesures d'un capteur
- **THEN** son nom contient `Valeur (°C)`, les deux instants de la période et `3`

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
