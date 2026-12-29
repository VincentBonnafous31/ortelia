# Feuille de route

Ce qui reste à faire. Ce qui est fait en est retiré ([`historique.md`](historique.md)).

Les trois applications jalons sont terminées : l'annuaire, l'éditeur de modèles, et l'annuaire refait en mode design. La suite se construit avec de nouvelles applications, qui disent ce qui manque : les deux premières sections donnent les étapes de celle en cours et de la prochaine, les autres rangent par thème ce qui n'est pas encore planifié.

- [En cours : réseau de stations météo](#en-cours--réseau-de-stations-météo)
- [Ensuite : application de logs](#ensuite--application-de-logs)
- [Modèle](#modèle)
- [Lecture des données](#lecture-des-données)
- [Sources](#sources)
- [Plugins](#plugins)
- [Fenêtres et vues](#fenêtres-et-vues)
- [Ergonomie](#ergonomie)
- [Table](#table)
- [Formulaire](#formulaire)
- [Arbre à colonnes](#arbre-à-colonnes)
- [Autres widgets](#autres-widgets)
- [Carte et globe](#carte-et-globe)
- [Mode design](#mode-design)
- [Applications prévues](#applications-prévues)

---

## En cours : réseau de stations météo

L'application se construit dans le mode design, vue par vue ; une fonction qui manque se code quand une vue la demande.

| Vue | Montre |
|---|---|
| Réseau (arbre) | les stations et leurs capteurs |
| Stations, Alertes (tables) | les stations ; les zones d'alerte, avec leur niveau en icône |
| Mesures (table) | les mesures du capteur sélectionné |
| Interventions (table) | les interventions de toutes les stations |
| Courbe | les valeurs du capteur dans le temps, trous compris |
| Fiche (formulaire) | l'objet sélectionné, quelle que soit sa classe |
| Problèmes (table) | les erreurs de validation |
| Globe | les stations et les zones d'alerte |

3. **Travail sur l'arbre** :
   - l'objet sélectionné dans l'arbre montré par sa table, même sous un autre onglet (une alerte fait passer devant l'onglet Alertes).
4. **Vue Mesures** :
   - une table qui suit la sélection : son chemin part de l'objet reçu, et non de la racine ;
   - des colonnes venant des sous-classes (la valeur d'un relevé, la cause d'une lacune) ;
   - le filtre par colonne ;
   - un essai avec de gros volumes.
5. **Vue Interventions** :
   - une table qui rassemble les listes de plusieurs objets ;
   - une colonne lue sur le parent (le nom de la station) ;
   - le regroupement des lignes.
6. **Unités** : conversion, et choix de l'unité affichée ou saisie.
7. **Courbe** : axe du temps, seuils, sélection partagée.
8. **Plusieurs fenêtres** pour une application, la sélection restant commune.
9. **Globe 3D** ([principes](#carte-et-globe)), dès que son prototype est prêt ; cette étape peut passer avant d'autres.

## Ensuite : application de logs

Afficher de gros volumes de logs, en lecture seule : une table des lignes (heure, niveau en icône, origine, message), un filtre, et la fiche de la ligne sélectionnée, selon sa classe.

1. **Fichier d'essai volumineux** : un générateur (`cargo xtask gen-data --model log`), jusqu'à 500 Mo. Les données sont inventées : un vrai log contient des noms et des chemins.
2. **Un objet par ligne** (JSON Lines) : un format de source de plus, à côté de `Json`.
3. **Classe donnée par une autre clé que `_type_`**, par exemple `reason` :
   - la source déclare la clé, et la classe de chacune de ses valeurs (`compiler-message` donne `Message`) ; c'est un premier cas de la [correspondance](#lecture-des-données) entre un fichier et le modèle, qui ne change pas ;
   - à décider : la classe d'une valeur inconnue, pour qu'une ligne imprévue n'empêche pas d'ouvrir le fichier.
4. **Construction rapide** : l'import JSON lit un extrait du fichier, reconnaît la clé qui distingue les classes, et propose le modèle ; les vues se font ensuite en mode design.
5. **Gros volumes** : mesurer l'ouverture, la mémoire, le tri et le filtre au-delà de 100 000 lignes, puis décider s'il faut lire le fichier par parties.
6. À confirmer : suivre un fichier qui grandit ; lire un log en texte, découpé par un motif.

## Modèle

- **Créer un modèle à partir d'un fichier** XSD ou CSV.
- **Exporter** un modèle en JSON Schema.
- **Voir un modèle en diagramme**, à la manière des diagrammes de classes UML, en 3D. À préciser.
- **Valeur par défaut au sens d'EMF** : un attribut absent vaut sa valeur par défaut, et n'est pas écrit quand il lui est égal. Aujourd'hui, c'est une valeur initiale, posée à la création.
- **Attributs multivalués**, quand une application en aura besoin.
- **Noms selon les imports** : le Store résout un nom dans tout le document, alors qu'un fichier de modèle ne voit que ses imports directs. Un nom valable pour la compilation peut donc être signalé ambigu dans la fenêtre de design. Correction de fond : résoudre les références d'une branche dans le périmètre de son modèle.

## Lecture des données

- **Correspondance déclarée dans `app.json`** entre la forme d'un fichier et celle du modèle :
  - lire la classe d'un objet dans une autre clé que `_type_` ([application de logs](#ensuite--application-de-logs)) ;
  - renommer un attribut ;
  - convertir une valeur simple (table de valeurs, unité, format de date) ;
  - calculer une valeur, par des nœuds de calcul ajoutés aux conditions, ou par un langage d'expressions si cet arbre devient trop lourd à écrire (essai de Rhai et de CEL à faire à ce moment-là).

  Exemple : des positions GeoJSON `[lon, lat]` lues comme des objets `Point`.
- **Lecteur XML**, avec import de XSD.

## Sources

- **Vue des sources** : un bouton de la barre d'état ouvre la liste des sources, avec leur emplacement, leur état et leurs erreurs de lecture ; ou un widget déclaré. Une application sans arbre verrait ainsi ce qui est modifié.
- **Plusieurs fichiers pour une même source**. Les modèles importés de la fenêtre de design en sont un premier cas ; reste une source générique, dont les fichiers viennent des données ou sont ouverts par l'utilisateur.
- **Source REST**, après un essai :
  - fusion avec les objets déjà présents, rapprochés par leur identifiant ;
  - changements écrits dans le journal ;
  - à décider : objets absents de la réponse, objet en cours d'édition.
- **Rafraîchissement périodique** d'une source.

## Plugins

- Plugins natifs, trousse de développement (SDK) et modèle de projet de plugin.
- Plugin de lecture : il connaît le modèle et crée les objets directement par le constructeur.
- Source fournie par un plugin, dans la forme des sources actuelles.

## Fenêtres et vues

- **Vues ouvertes à la volée** : un onglet par objet.
- **Menus des autres widgets et des vues** : bandeau d'un arbre ou d'un formulaire, menu porté par la vue, entrées dynamiques comme les fichiers récents. À confirmer : toujours utile ?
- **Vue des problèmes** : colonnes configurables, et sélection de l'objet fautif depuis les avertissements de la configuration.
- **État de session** : position et maximisation de la fenêtre, nœuds dépliés des arbres ; réglages propres à chaque utilisateur, dans son dossier personnel.

## Ergonomie

- **Conditions** : un composant plus simple à lire et à construire.
- **Formulaires**, bonnes pratiques à appliquer :
  - libellé et champ sur la même ligne, libellés alignés à droite ;
  - peu de niveaux imbriqués ;
  - un champ sans objet rendu non modifiable plutôt que masqué (aujourd'hui, une condition ne sait que masquer) ;
  - une taille minimale qui montre tout le texte.

## Table

- **Ajouter, retirer ou masquer une colonne sans le mode design**.
- **Déclarer ce qu'une table permet** : trier, redimensionner, déplacer, ajouter ou retirer une colonne ; montrer l'en-tête et les lignes ; garder les réglages.
- **Défiler jusqu'à la sélection reçue**, au choix.

- choix d'affichage du bandeau (filtre, nombre d'élement). Afficher ou masquer le nombre d'élement, activer ou pas le filtre rapide, ajout la possibilité d'ajouter des filtres plus évolué base sur des conditions
- ajouter des actions d'export configurable: csv, xml, json

- ajouter un style d'une ligne ou cellule suivant une condition (a voir pour définir un style à partir d'un CSS)

- **Filtre et icône de l'objet dans la section table** : les options `filter` et `objectIcon` du widget **Table du contenu** se déclarent dans la section table de la présentation, comme les colonnes, et valent pour toutes les tables de la classe. Le widget ne les redéfinit plus.

## Formulaire

- **Texte avec aide à la saisie** : un champ qui propose des valeurs, venues de la configuration ou d'un plugin.
- **Énuméré à plusieurs valeurs** : une case par littéral. Demande les attributs multivalués.
- **Curseur** : un entier choisi entre deux bornes.
- **Disposition** : reprendre ce qui manque de MigLayout (alignement, groupes de taille, écarts).
- **Application immédiate**, champ par champ, au choix.
- **Références d'un contenu en cours d'édition** : les garder par objet et non par nom, pour qu'elles suivent un renommage et que les conditions les traversent avant Appliquer.
- **Contenu revenu à son état de départ** : ne plus le compter comme une modification.

## Arbre à colonnes

Un arbre avec des colonnes, construit sur l'arbre actuel, déjà dessiné comme une table d'une colonne. À décider : colonnes cherchées par nom d'attribut dans chaque classe, ou déclarées par classe ; tri entre frères.

## Autres widgets

- **Gantt**.

## Carte et globe

Le globe est développé à part, dans le projet [Mercatia](https://github.com/VincentBonnafous31/mercatia). Principes retenus :

- une bibliothèque indépendante, dans son propre dépôt, utilisable par toute application Rust ; un seul moteur pour la carte 2D et le globe 3D ;
- des couches comme dans Ortelia : un cœur sans interface ni GPU, un rendu wgpu, une intégration egui mince ;
- une réimplémentation des concepts de NASA World Wind (couches, tuiles, niveaux de détail), non un portage ;
- la même version de wgpu qu'eframe (30 avec egui 0.37), donc des montées de version communes.

Charge visée : des milliers de zones et un million de sommets drapés sur le relief, avec survol et sélection, à 60 images par seconde. Le Store y suffit ; le risque est dans le rendu.

## Mode design

- **Éditeur de SVG**, pour retoucher une icône sans autre programme.
- **Ajouter un modèle par une boîte de fichier**, et modifier un modèle importé.

## Applications prévues

- **Sorties VTT** : gérer ses sorties et éditer des parcours. Demande la carte ou le globe.
