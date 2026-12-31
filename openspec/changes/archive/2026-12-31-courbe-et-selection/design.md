# Conception

## Context

Une table et un arbre partagent déjà le module `selection` (`RowSelection`) : un ensemble d'objets, l'ancre d'un Maj+clic, la ligne courante, et un compteur qui dit à l'interface de défiler. Ces règles ne connaissent des lignes que deux opérations, l'objet d'un rang et le rang d'un objet (`VisibleRows`, comme une interface Java). La courbe a la même liste d'objets, dans l'ordre du temps.

## Goals / Non-Goals

**Goals** : passer d'un pic à sa mesure et retour, avec les gestes et les réglages déjà connus d'une table ; rester fluide à 100 000 points.

**Non-Goals** : une sélection propre à la courbe, comme une période ; des actions sur ce qui est sélectionné.

## Decisions

**1. La courbe reprend `RowSelection`.** Ses « lignes » sont tous ses objets datés : mesures, mesures sans valeur et lacunes, dans l'ordre du temps. Maj+clic les prend donc comme la table triée par instant. L'ordre complet n'est calculé qu'au clic : le garder coûterait 1,6 Mo pour 100 000 mesures, le calculer moins d'une milliseconde.

**2. Un seul type pour ce qui interrompt la ligne** (`ortelia-presentation`, module `chart`). Une mesure sans valeur et une lacune deviennent un `Blank` : un instant, une fin facultative, un objet. Il remplace les deux listes d'instants de coupure et de bandes, et porte l'objet qu'il faut maintenant pour le sélectionner.

**3. Le clic donne un instant, pas un rang.** `ChartIntent::Click { at, toggle, range }` : la présentation cherche ce que le pointeur montrait par la même fonction que `reading`. L'interface n'a donc aucun rang à connaître, et le clic ne peut pas choisir autre chose que ce qui était affiché.

**4. Le double-clic sélectionne aussi**, par son premier clic. *Écarté* : attendre de savoir si un second clic vient, ce qui retarderait chaque sélection d'un tiers de seconde. Le second clic ne demande que de tout montrer.

**5. Le suivi déplace la période dans la présentation.** Pour une table, l'interface défile quand le compteur de `RowSelection` change. La période d'une courbe est tenue par la présentation : `prepare` compare donc ce compteur au dernier vu, une fois les points calculés, et déplace la période. Un onglet caché suit la même voie : il ne calcule ses points qu'une fois montré.

**6. Marques calculées une fois** par changement de la sélection ou des points, et non à chaque image : chercher 100 000 objets dans un ensemble doublerait le temps d'une image. `Plot` donne les anneaux, les bandes et les traits de la période, les anneaux réduits à un par place de l'écran. Au-delà de 30, des points pleins : les anneaux se chevauchent et cachent la ligne, et 16 000 d'entre eux demandent 2 millions de sommets et 45 ms par image, autant de points moins d'une milliseconde.

**7. La période de départ s'étend aux mesures sans valeur et aux lacunes sans fin.** Sinon, leur trait serait hors de l'axe quand elles sont les dernières.

**8. Un événement livré dit de quel objet la vue émettrice montre la liste** (`broker`), et une table ou une courbe qui le reçoit sans objet garde la sienne si c'est la même (`list_path`). Un clic sur un nœud intermédiaire de l'arbre envoie aussi un événement sans objet : là, les mesures s'effacent comme avant. *Écartés* : garder la liste dans tous les cas, ce qui la laisserait après ce clic ; faire envoyer le capteur par la courbe à la place de sa sélection vide, ce qui changerait la fiche.

**9. État de session** : une clé facultative de plus, `charts`, de la même forme que `trees`. *Écarté* : mettre les courbes dans `trees`, dont le nom mentirait, ou renommer cette clé, ce qui ferait perdre l'état des fichiers existants.

**10. Aspect** (`ortelia-ui-egui`) : l'anneau, le trait et la bande prennent la couleur du texte, et non celle de la courbe, réservée à la valeur ; le repère du pointeur reste plein.

## Risks / Trade-offs

- [Un double-clic pour tout remontrer change la sélection, donc la fiche] → accepté par le porteur du projet ; la courbe reste montrée, car la pile garde l'onglet d'où vient la sélection.
- [Une sélection de milliers de mesures cache la ligne sous les anneaux] → un anneau par place de l'écran, puis des points au-delà de 30.
- [Une courbe existante ne déclare que `receive`] → elle marche comme avant ; sa configuration montre « Inchangée », comme pour une table dans ce cas.
