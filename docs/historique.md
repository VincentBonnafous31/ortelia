# Historique d'Ortelia

Ce qui a été fait, dans l'ordre, en quelques lignes par étape. Le détail de chaque changement (proposition, conception, tâches) est dans `openspec/changes/archive/`, sous les noms cités ici.

Le projet a commencé le 23 novembre 2026. Il avance par petits incréments, chacun fini quand on peut s'en servir, regroupés en applications jalons : chacune prouve qu'Ortelia sait faire une chose de plus.

## Socle — incrément 0 (24 novembre)

Le workspace Cargo en couches, la CI sous Linux et Windows, le journal, une fenêtre vide.
*Changement : `socle-workspace`.*

## Application 1 — L'annuaire des personnes (25 au 30 novembre)

Une application complète décrite en JSON : charger, montrer, modifier, enregistrer.

| Incrément | Apport | Changements |
|---|---|---|
| 1. Modèle et données | métamodèle, stockage dynamique, document et journal, lecture JSON | `stockage-dynamique`, `modele-et-donnees` |
| 2. Table | tri, filtre, formats, état de session, captures d'images | `captures-images`, `vue-table`, `etat-de-session` |
| 3. Fenêtre partagée | splits, formulaire en lecture seule, sélection par canaux | `conteneur-split`, `formulaire`, `broker-selection` |
| 4. Langue | français et anglais, messages d'erreur traduits | `choix-langue`, `messages-traduits` |
| 5. Édition | copie de travail, Appliquer, enregistrement sûr des fichiers | `edition-formulaire`, `enregistrement` |
| 6. Arbre | arbre, libellé d'un objet, sélection partagée à trois | `arbre` |
| 8. Ajouter, supprimer | actions, menus contextuels, raccourcis | `actions` |

## Application 2 — L'éditeur de modèles (30 novembre au 10 décembre)

Ortelia édite ses propres modèles, sans écran écrit pour cela. C'est ce qui a demandé le plus de mécanismes généraux.

| Incrément | Apport | Changements |
|---|---|---|
| 7. Métamodèle décrit avec lui-même | un fichier de modèle se lit comme une donnée | `metamodele` |
| 9. Lisibilité | sections de présentation héritées, gabarits de libellé, icônes conditionnelles | `libelles-et-descripteurs`, `icones` |
| 10. Références | liens entre objets, choix d'une cible, suppression d'un objet désigné | `references-non-contenantes`, `choix-reference`, `suppression-designee` |
| 11. Validation | règles du modèle, conditions structurées, contraintes déclarées | `validation`, `conditions-etendues`, `contraintes` |
| 12. Sources et menus | menus déclarés, valeurs par défaut, Nouveau, Ouvrir, Enregistrer sous | `menus`, `valeurs-par-defaut`, `essai-boite-fichier`, `sources` |
| 13. Types et contenus | champs montrés selon une condition, contenu édité dans un formulaire | `types-de-donnee`, `visibilite-champs`, `edition-contenu` |
| 14. Boîte de choix | un chemin se choisit dans un arbre | `boite-de-choix` |

## Application 3 — Le mode design (11 au 28 décembre)

Refaire l'annuaire depuis un dossier vide, sans écrire une ligne de JSON.

| Incrément | Apport | Changements |
|---|---|---|
| 15. Modèle compris | erreurs de compilation pendant l'édition, valeurs typées, vue des problèmes | `compilation-tolerante`, `comparaisons-typees`, `vue-problemes` |
| 16. Plusieurs modèles | noms qualifiés, imports, modèles importés visibles | `noms-qualifies`, `imports`, `modeles-importes` |
| 17. Fenêtre de design | l'éditeur inclus dans l'exécutable, l'application qui suit le modèle édité | `essai-fenetres`, `fenetre-design`, `apercu-modele` |
| 18. `app.json` décrit par un modèle | la configuration se lit comme une donnée | `format-configuration`, `modele-configuration` |
| 19. Éditeur de la configuration | édition, aperçu, chemins choisis et suivis, application nouvelle ou en panne | `configuration-design`, `apercu-configuration`, `chemins-configuration`, `nouvelle-application` |
| 20. Libellés | une table avec une colonne par langue, textes créés sur place, suivi du modèle | `table-libelles`, `creation-texte`, `synchro-libelles` |
| Icônes | choix par l'image, bibliothèque de 354 icônes, icônes dans les tables | `selecteur-icones`, `bibliotheque-icones`, `icones-table`, `noeud-icones` |
| 21. Présentations | onglets, éléments en arbre rangés à la souris, une ligne par classe | `onglets`, `elements-formulaire`, `glisser-deposer`, `table-presentations` |
| 22. Disposition | vues ajoutées, configurées, empilées et déplacées dans la fenêtre même | `menu-disposition`, `nouvelle-vue`, `pile-onglets`, `deplacer-vues` |
| 23. Actions et menus | actions proposées pour une vue, menus en arbre, jalon testé | `table-actions`, `actions-vue`, `menus-arbre`, `jalon-annuaire` |
| Retours | sept gestes corrigés après l'essai du jalon à la main | `retours-annuaire` |

## Ménage (28 décembre)

La documentation est réécrite par thème, sans l'histoire de chaque décision. Le code est rangé sans changer de comportement : les fichiers de plus de 2 000 lignes sont découpés par responsabilité, les tests de toute l'application ont leur dossier, et la crate vide prévue pour un langage d'expressions est retirée (`decoupage-code`). Les tests lisent leurs propres applications, dans `test-data/`, et `examples/` peut évoluer librement.

## Application 4 — Le réseau de stations météo (depuis le 28 décembre)

Construire une application plus riche dans le mode design, et coder ce qui manque quand une vue le demande.

| Étape | Apport | Changements |
|---|---|---|
| 1. Créer un modèle | un modèle déduit d'un fichier JSON, qui devient la source de l'application, ou tiré d'un JSON Schema ; texte des littéraux dans les fichiers ; fichier d'une source choisi dans la boîte du système | `import-json`, `import-json-schema`, `selecteur-fichier` |
| 2. Première version | l'exemple `reseau-meteo` et son pas à pas ; après l'essai : une contrainte respectée quand une valeur manque, son message choisi parmi les textes, un nœud intermédiaire par liste dans un arbre, une table de contenu aux colonnes de la présentation, une fiche dessous ou à droite d'une table ou d'un arbre | `retours-meteo`, `noeuds-intermediaires`, `contenu-et-fiche` |
| 3. Travail sur l'arbre | un bandeau aux boutons choisis en mode design : tout déplier, tout replier, suivre la sélection ; un filtre rapide, qui garde les ancêtres des objets trouvés ; des objets remplacés par leurs enfants ; l'onglet de l'objet sélectionné, qui passe devant | `bandeau-arbre`, `filtre-arbre`, `enfants-arbre`, `onglet-selection` |
| 4. Table | la liste de l'objet sélectionné, pour les mesures d'un capteur ; le défilement jusqu'à la sélection reçue, au choix ; les colonnes de toutes les classes d'une liste ; la super-classe d'une classe, en italique, dans l'arbre de design ; les options d'une table dans la présentation de sa classe ; les colonnes au choix de l'utilisateur ; un filtre par colonne ; des filtres préparés ; des styles nommés, choisis par des conditions pour une ligne ou une colonne ; un champ de couleur, avec sa palette, et la pastille dans les tables ; la hauteur des lignes, avec les textes longs sur deux lignes, et un fond alterné plus visible ; les options d'une table dans leur onglet ; les lignes d'une table cachée calculées seulement quand on la montre ; les listes de plusieurs objets rassemblées dans une table, comme les interventions de toutes les stations, avec des colonnes lues sur l'objet qui les contient ; l'export de ce que montre une table, en CSV, en JSON ou en XML | `table-et-selection`, `colonnes-sous-classes`, `libelle-italique`, `options-table`, `colonnes-au-choix`, `filtre-colonne`, `filtres-prepares`, `styles-nommes`, `champ-couleur`, `aspect-lignes`, `onglet-options`, `gros-volumes`, `listes-rassemblees`, `export-table` |
| 5. Ergonomie | une liste et sa fiche, dans un formulaire, séparées par un trait que l'on tire : leur taille ne change plus à chaque sélection, et se retrouve à l'ouverture suivante ; une table avec une fiche en textes, où un clic ne fait que sélectionner et où la fiche seule modifie ; les boutons d'une liste en icônes, à sa gauche, au choix ; un contour arrondi pour chaque onglet, celui de l'onglet courant ouvert sur ce qu'il montre ; un nœud par présentation dans l'arbre de design, qu'un double-clic ouvre depuis la table des classes, et un formulaire qui peut envoyer sur un canal ; une présentation par classe, qui naît et disparaît avec elle | `separation-fiche`, `table-en-textes`, `boutons-en-colonne`, `onglets-visibles`, `presentations-arbre`, `presentations-synchronisees` |
| 6. Unités | une valeur montrée et saisie dans l'unité choisie par l'utilisateur, grandeur par grandeur, sans changer les données ; des grandeurs et des unités propres à l'application ; l'unité d'un attribut ou d'un type de donnée choisie dans une boîte ; l'unité d'une valeur lue sur l'objet qui la contient, comme celle d'une mesure sur son capteur, et choisie dans une liste ; l'unité, les décimales et la place de l'unité d'un champ ou d'une colonne, avec une liste qui ne change que ce champ, et la valeur du modèle au survol ; les latitudes et les longitudes en degrés décimaux, en radians ou en degrés, minutes et secondes, changées ensemble dans une fiche | `unites`, `unite-du-conteneur`, `champ-unite`, `coordonnees` |
| 7. Courbe | une vue qui montre dans le temps les mesures du capteur sélectionné, interrompue par ses lacunes, avec la valeur sous le pointeur ; la période s'agrandit à la molette ; un clic sur un point sélectionne sa mesure, et une mesure sélectionnée ailleurs est marquée sur la courbe ; des lignes tiretées montrent ses seuils, fixes ou propres à chaque capteur, et les mesures douteuses ou fausses ont leur couleur | `courbe`, `courbe-et-selection`, `seuils` |
| 8. Plusieurs fenêtres | des vues dans d'autres fenêtres que la principale, sur un second écran par exemple, avec la même sélection et les mêmes raccourcis ; une entrée de menu les ouvre, et chacune se retrouve ouverte ou fermée, à sa place ; en mode design, elles se créent, se disposent comme la principale, et une vue passe de l'une à l'autre par le menu ou à la souris | `fenetres`, `fenetres-design` |
| 9. Listes de valeurs | un attribut à plusieurs valeurs, textes, nombres, dates ou codes : lu et écrit dans les fichiers, tiré d'un fichier JSON ou d'un JSON Schema, validé, montré, trié, filtré valeur par valeur, exporté et testé par les conditions | `listes-de-valeurs` |

**Taille et tests** (29 décembre). L'exécutable Windows passe de 28 à 21 Mo en s'arrêtant à la première panique, et la CI suit sa taille. Le journal s'écrit directement, sans fil en arrière-plan : une ligne prend quelques microsecondes, et une panique y est toujours. Tous les tests sont dans leur propre fichier.

## Les essais techniques

Chaque choix de bibliothèque ou de structure risqué a été précédé d'un essai court, dont le programme a été retiré ensuite.

**Stockage des objets** (25 novembre). Deux dispositions ont été mesurées sur des fichiers de 500 Mo. Un bloc de valeurs par objet donne l'accès le plus rapide (la remontée vers le conteneur, de 1,3 à 1,5 fois plus vite) ; un tas d'objets contigus prend 0,85 fois la taille du fichier en mémoire au lieu de 1,5. *Retenu : le bloc par objet*, l'accès et la navigation passant en premier. Si la mémoire devait primer un jour, la piste est une case de 8 octets au lieu de 16, le type venant du modèle.

**Captures d'images** (26 novembre). Quatre plateformes de CI comparées. *Retenu : lavapipe sous Linux*, identique au pixel près entre WSL2 et la CI. macOS et Windows dessinent autrement le bord des caractères.

**Conteneurs de la fenêtre** (27 novembre). *Retenu : egui_tiles*, avec ses simplifications désactivées. Son glisser-déposer a été écarté plus tard : il change son propre arbre, et non la configuration.

**Icônes** (2 décembre). *Retenu : le SVG*, lu et vérifié à l'ouverture, dessiné par egui_extras. Un PNG serait flou aux échelles 1,5 et 2.

**Boîte de fichier** (8 décembre). *Retenu : rfd, en appel asynchrone.* Il utilise la boîte du système sans paquet à installer pour compiler. L'appel synchrone figerait la fenêtre.

**Fenêtres multiples** (14 décembre). *Retenu : une seconde fenêtre native, `show_viewport_immediate`.* Son dessin emprunte l'état de l'application ; l'autre forme d'egui demanderait de le partager derrière un verrou.

**Globe 3D** (1er et 2 janvier). Le globe de Mercatia essayé dans une vue de l'application météo, sur une branche non fusionnée. *Retenu : l'intégrer après des corrections de Mercatia.* La scène se construit dans la présentation, sans dépendre du rendu ; une image prend 1,5 ms sur un ordinateur de bureau, et rien n'est dessiné au repos. Deux manques à corriger d'abord : le bord des zones reste flou de près, et les points n'ont pas de taille à l'écran. Compte rendu dans le changement `essai-globe`.

Deux essais prévus n'ont pas eu lieu, faute de besoin : un langage d'expressions (S2), les conditions structurées ayant suffi, et la source REST (S4).

## Ce que l'on en retient

- **Une brique générale plutôt qu'un écran.** Les tables du mode design (libellés, icônes, actions, présentations) sont des options d'un widget de formulaire, utilisables par toute application.
- **Le document est la seule vérité.** Un geste dans la fenêtre, un champ du formulaire et une boîte écrivent tous une transaction ; l'affichage en découle.
- **Dire où est l'erreur.** Une erreur porte sa position, de la lecture du fichier jusqu'au champ encadré.
- **Essayer à la main change le résultat.** Plusieurs écrans ont été refaits après un essai : la table des libellés, qui ressemblait à une liste de champs ; la configuration d'une vue, d'abord prévue dans une boîte ; les sept gestes du jalon.
