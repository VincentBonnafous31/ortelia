# Feuille de route — Application 1 « Annuaire des personnes »

*2026-11-24, incrément 1 précisé puis réalisé le 2026-11-25 ; incrément 6 redéfini le 2026-11-29 : l'arbre, les contraintes passant à la fin de l'éditeur de modèles ; incrément 8 ajouté le 2026-11-30 : ajouter et supprimer une personne, après le métamodèle décrit avec lui-même (incrément 7, `feuille-de-route.md`). Proposé, à valider. Vue d'ensemble et principes : [`feuille-de-route.md`](feuille-de-route.md).*

Le modèle et les données d'abord, sans interface ; puis une table, un formulaire en lecture seule, la langue, l'édition et l'arbre. Chaque incrément ajoute une brique qu'on peut voir ou tester.

`examples/annuaire/` contient le modèle (`annuaire.model.json`), les données (`personnes.json`) et la configuration (`app.json`). Ces fichiers s'enrichissent d'un incrément à l'autre : l'`app.json` actuel ne contient que ce qu'utilise l'incrément 1, le modèle et les sources.

| Inc. | Contenu | Essai technique en début d'incrément |
|---|---|---|
| 1 | Modèle et données, sans interface | S1 : stockage dynamique |
| 2 | Vue avec une table | captures d'images : lavapipe sous Linux, retenu |
| 3 | Split et panneau de propriétés en lecture seule | S3 : `egui_tiles` |
| 4 | Choix de la langue | — |
| 5 | Éditer et enregistrer | — |
| 6 | Arbre | — |
| 8 | Ajouter et supprimer une personne | — |

L'incrément 7, entre les deux, rend le métamodèle descriptible par lui-même (`feuille-de-route.md`).

---

## Incrément 1 — Modèle et données, sans interface

Aucune interface : on charge le modèle, `app.json` et les personnes, et on vérifie les données par des tests unitaires. C'est la base de tout le reste, et l'essai S1 permet d'itérer sur le stockage avant de bâtir dessus.

L'incrément compte deux changements OpenSpec :

| Changement | Contenu |
|---|---|
| `stockage-dynamique` (essai S1) | métamodèle, Store d'objets, constructeur, lecteur JSON ; mesures et choix du stockage |
| `modele-et-donnees` | `app.json`, erreurs claires, validation par le modèle, modification et notification, JSON Schema |

### Essai S1 : stockage dynamique

- **Un modèle d'essai représentatif**, distinct de l'annuaire : un réseau de stations météo (`examples/reseau-meteo/`).
  - Arbre de contenance de profondeur 4, listes polymorphes, héritage sur trois niveaux, tous les types de base.
  - Des milliers de zones (polygones ou cercles) découpées en mailles de 4 sommets, comme les données qu'affichera une carte.
- **Des fichiers générés de 500 Mo** (`cargo xtask gen-data`), avec un profil « texte » et un profil « numérique ».
- **Deux implémentations centrées sur l'objet**, et non une table par classe, derrière la même API :
  - un bloc de valeurs typées par objet ;
  - un tas d'objets, dont les cases sont décrites par la classe.
- **Mesures** : mémoire (pic, après chargement, allocations), temps de chargement, accès aux attributs et navigation, modification.
- **Critères, dans l'ordre** :
  1. accès et navigation, qui feront la performance de l'affichage (tri des tables, extraction des polygones de la carte, expressions) ;
  2. mémoire ;
  3. chargement.

  À résultats proches, on prend la variante la plus simple. Les seuils seront fixés au vu des résultats.
- **Résultat** (`docs/essais/s1-stockage.md`) : le bloc de valeurs typées par objet est retenu, devenu le type `Store`. Il est le plus rapide pour naviguer (remontée vers le conteneur, extraction des sommets), au prix d'environ 1,5 fois la taille du fichier en mémoire, contre 0,85 fois pour le tas d'objets.

### Contenu de l'incrément

- **Métamodèle intégré** (changement 1) : packages, classes avec héritage simple, attributs, contenance, énumérés, types de données.
- **Modèle de l'annuaire enrichi** (changement 2) : un attribut par type de donnée (entier, décimal, booléen, énuméré, date-heure) et un texte long, pour que le formulaire de l'incrément 3 ait de quoi afficher chacun de ses widgets. Les données d'exemple suivent.
- **Lecture des fichiers de modèle** (changement 1), puis **lecture de `app.json`** (changement 2), avec des erreurs claires : clés inconnues, références introuvables. À ce stade, `app.json` ne contient que `model` et `sources`.
- **Lecture des données en trois étages** (`architecture-couches.md`, § 9) : un lecteur de format, une couche de correspondance, puis un constructeur, seule API de création des objets. À l'incrément 1, il n'y a qu'un lecteur JSON en flux et la correspondance identité : nom de clé = nom d'attribut, `_type_` pour la classe concrète (changement 1), et `target` pour la partie de la racine qu'alimente une source (changement 2).
- **Validation des données par le modèle lui-même** (changement 2), sans JSON Schema pour les données :
  - attribut inconnu ou valeur de mauvais type : le chargement est refusé, et toutes les erreurs sont rassemblées (avec un plafond et le total), chacune avec son chemin dans le modèle ;
  - attribut obligatoire absent : l'objet est chargé, avec un diagnostic ;
  - le message montré à l'utilisateur peut citer la valeur fautive, le journal jamais.
- **Lire puis intégrer** (changement 2, `architecture-couches.md`, D30 et D32) :
  - un lecteur remplit toujours un fragment neuf (un Store détaché et les objets de sa branche), sans liste des changements ;
  - l'intégration greffe le fragment sur sa branche (`/`, `/annuaire/personnes`…) en remplaçant son contenu, sans recopier les objets, et ne produit qu'un seul changement ;
  - à l'ouverture, la racine désignée par `app.json` et les objets intermédiaires des cibles sont créés d'abord ; chaque source alimente sa propre branche ;
  - la fusion avec des objets existants viendra avec la source REST.
- **Création, lecture, modification et suppression d'objets**, couvertes par des tests unitaires (changements 1 et 2).
- **Notification des modifications** (changement 2, `architecture-couches.md`, D31) : toute modification passe par une transaction du Document, seul à modifier le Store. Le Document tient un numéro de révision et le journal des changements (créations, suppressions, anciennes et nouvelles valeurs, remplacements de branche).
  - La présentation lira la révision et les changements depuis celle qu'elle a vue, sans observateurs, pour savoir qu'un cache est périmé, par exemple l'index trié de la table.
  - Le même journal servira à Appliquer / Annuler et à l'indicateur « modifié » (voir `architecture-couches.md`, § 3).
- **JSON Schema des fichiers de configuration** (`app.json`, `*.model.json`, changement 2), généré depuis les types Rust : validation et autocomplétion dans l'éditeur de texte, tant que ces fichiers s'écrivent à la main.

**Fini quand** : mesures de S1 consignées et choix du stockage arrêté (changement 1) ; le modèle, `app.json` et `personnes.json` se chargent, et des fichiers fautifs produisent des erreurs claires ; les tests de création, modification, suppression et notification passent (changement 2).

**Résultat** : l'ouverture de `examples/annuaire/app.json` (`AppContext::open`) compile le modèle, crée la racine et l'annuaire, puis y greffe les dix personnes ; les erreurs de `app.json`, du modèle et des données sont rassemblées, chacune avec son fichier ou son chemin, et le journal ne contient aucune valeur des données. `cargo xtask gen-schemas` génère les schémas de `schemas/`, que la CI vérifie.

---

## Incrément 2 — Vue avec une table

On ajoute à la fenêtre une vue contenant la table des personnes.

Contenu :
- `app.json` complété : fenêtre (titre, taille), container `View`, présentation de la classe `Personne` (colonnes, tri initial).
- Création de la vue et de sa table à la lecture de `app.json`.
- Liaison de la table aux données (`/annuaire/personnes`) et à la présentation de `Personne`.
- Widget table : colonnes, tri multiple, filtre, largeur et ordre des colonnes, format des dates.
- En-têtes de colonnes lus dans les libellés de `app.json`, dans la première langue de `languages` : l'incrément 4 la prendra du système et ajoutera le choix. Un libellé manquant s'affiche `#clé#` (par exemple `#Personne.prenom#`), sans repli sur l'autre langue, et devient un avertissement.
- **Fait** (changement `vue-table`) : `app.json` au format 0.4 (langues, libellés, présentations, fenêtre), table de l'annuaire (tri multiple au clic et au Maj+clic, filtre insensible aux accents et à la casse, compteur, largeur et ordre des colonnes, formats des nombres et des dates), boîtes d'erreur d'ouverture et de sources en échec, barre des avertissements, chemin de l'application en argument (`ortelia [chemin]`). Sur 100 000 personnes générées (`cargo xtask gen-data --model annuaire`, mesure `table-bench` en release dans WSL2) : tri initial 41 ms, tri par `nom` 8 ms, préparation du filtre 90 à 113 ms, filtre `dup` 2 à 4 ms.
- État de session : la disposition de la table (largeurs, ordre, tri, filtre) et la taille de la fenêtre sont enregistrées à la fermeture et restaurées à l'ouverture. `app.json`, définition partagée et versionnée de l'application, n'est jamais modifié par l'utilisation. **Fait** (changement `etat-de-session`) :
  - le fichier d'état est rangé à côté de `app.json` : `app.session.json` (plus généralement, le nom du fichier de l'application, `.json` devenant `.session.json`), ignoré par git ; le supprimer ramène la disposition de `app.json` ;
  - il est écrit à la fermeture normale de la fenêtre, par un fichier temporaire renommé, et restauré avec indulgence : éléments disparus oubliés, colonnes nouvelles ajoutées à la fin, valeurs ramenées dans leurs bornes, fichier illisible ou d'une autre version ignoré avec un avertissement dans le journal, où le texte du filtre n'apparaît jamais ;
  - la position de la fenêtre et l'état maximisé ne sont pas enregistrés ; l'état propre à chaque utilisateur, dans son dossier personnel, viendra plus tard, sans changer de format.
- Essai des tests par captures d'images (egui_kittest, features `wgpu` et `snapshot`) : choisir entre une machine macOS de la CI (vrai GPU) et le rendu logiciel lavapipe sous Linux. C'est le niveau 3 de la stratégie de tests de l'interface (`CLAUDE.md`) ; les niveaux 1, 2 et 4 existent depuis l'incrément 0. **Fait** (changement `captures-images`, compte rendu `docs/essais/captures-images.md`) :
  - les captures sont comparées sous Linux avec lavapipe, sur le runner `ubuntu-26.04` de la CI, contre des références produites dans WSL2, sans aucun pixel fautif ;
  - sous macOS (Metal) et Windows (WARP), l'anticrénelage du texte diffère, et une scène riche dépasse la tolérance ;
  - la fenêtre principale a sa capture, celle de la table de l'annuaire depuis le changement `vue-table`, ainsi que la boîte d'erreur d'ouverture.

**Fini quand** : `app.json` affiche les personnes ; 50 000 personnes défilent de façon fluide ; la disposition est retrouvée au redémarrage ; la plateforme des captures d'images est choisie. **Rempli** : les quatre critères le sont, le dernier par `etat-de-session`.

---

## Incrément 3 — Split et panneau de propriétés en lecture seule

On scinde la fenêtre : la table à gauche, à droite un panneau de propriétés qui affiche la personne sélectionnée. Pas encore d'édition.

Essai technique, en début d'incrément :
- S3 : `egui_tiles` avec egui 0.37, pour les containers. **Fait** (changement `conteneur-split`, compte rendu `docs/essais/s3-conteneurs.md`) : egui_tiles est retenu, tous les critères sont vérifiés par des tests du dépôt (split sans onglets ni glisser-déposer, split imbriqué, table dans une tuile, séparation glissée et double-cliquée dans un test sans écran, parts retrouvées après fermeture, capture sous lavapipe).

L'incrément est découpé en trois changements OpenSpec :
1. `conteneur-split` : essai S3 et container `Split`, avec une vue vide à droite de la table ;
2. `formulaire` : sa description dans `app.json`, son modèle dans la présentation et son dessin, d'abord vide, dans la vue de droite ;
3. `broker-selection` : la sélection dans la table, et la vue des propriétés, qui écoute la sélection et affiche le formulaire de la classe de l'objet sélectionné.

Contenu :
- `app.json` complété : container `Split`, vue des propriétés, présentation du formulaire de `Personne`.
- Container `Split`, dont la position de la séparation va dans l'état de session. **Fait** (changement `conteneur-split`) :
  - `app.json` au format 0.5 : le contenu de la fenêtre est un arbre de splits (`horizontal` ou `vertical`, au moins deux enfants, `weights` facultatifs, ramenés à des parts de somme 1) et de vues, dont le nouveau widget `Empty` ; vues et splits partagent un même espace d'identifiants ;
  - l'annuaire est un split `principal` : la table `personnes` sur 65 % de la largeur, la vue vide `proprietes` sur 35 % ;
  - la structure est fixe (ni onglets, ni glisser-déposer des vues) ; la séparation se glisse, et un double-clic partage également l'espace ;
  - les parts de chaque split vont dans `app.session.json` (clé `containers`, sans changer de version de format), et sont restaurées à l'ouverture ; des parts d'un nombre faux ou non strictement positives sont ignorées.
- Formulaire **déduit du modèle** (widgets simples : `text`, `textArea`, `number`, `checkbox`, `combo`, `radio`, `date`, `dateTime`), mise en page en grille, champs en lecture seule. **Fait** (changement `formulaire`) :
  - `app.json` au format 0.6 : la présentation d'une classe peut déclarer un formulaire (`form`) : une grille (`columns`, poids `grow`) et des éléments polymorphes, `Field` (attribut, widget, clé de libellé, cellules du libellé et du widget), `Group` (titre, grille et éléments propres), `Separator` et `Text` ; une cellule couvre `span` colonnes et peut commencer une ligne (`newRow`) ;
  - huit widgets de champ, chacun vérifié contre le type de son attribut : `TextField`, `TextArea` (`rows`), `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField` et `DateTimeField` (`format`) ; un champ sans widget prend celui du type de son attribut ;
  - nouveau widget de vue `Form`, qui nomme sa classe ; le formulaire est celui de la présentation de la classe ou de sa classe mère la plus proche, sinon il est déduit du modèle (un champ par attribut) ;
  - grille en flux dans la présentation, indépendante des formulaires : placement des cellules et largeurs des colonnes depuis les minimums que mesure l'interface ;
  - dessin en lecture seule (texte sélectionnable, cases, listes et boutons radio désactivés), groupes dans un cadre titré, défilement dans les deux sens ; chaque widget est relié à son libellé pour l'accessibilité ;
  - les valeurs de l'objet montré sont relues à chaque image : un objet supprimé ou d'une autre classe n'est pas montré ; dans l'annuaire, la vue de droite montre le formulaire vide de `Personne`, en attendant le broker ;
  - capture de référence `form` (Dupont), sous lavapipe.
- Broker de sélection : la table pilote le panneau de propriétés. **Fait** (changement `broker-selection`) :
  - `app.json` au format 0.7 : une vue n'a plus que son identifiant et son widget, qui porte ses clés (`data` passe dans le widget `Table`) ; `channels` déclare les canaux de l'application ; un widget envoie sur un canal (`send`, la table seulement) et en reçoit (`receive`, la table et le formulaire) ; la classe du widget `Form` devient facultative ;
  - vérification : canal déclaré deux fois, canal inconnu, canal reçu deux fois par un widget ; avertissements pour un canal écouté que personne n'envoie et pour un canal inutilisé ;
  - broker sans état dans la présentation : un événement générique (type `Select`, objets), livré pendant le traitement de l'intention à chaque widget qui reçoit le canal, sauf à l'émetteur, sans observateurs ni renvoi ;
  - sélection dans la table : clic, Ctrl+clic, Maj+clic depuis la ligne d'ancrage, flèches haut et bas quand la table a le focus (avec défilement jusqu'à la ligne courante) ; gardée par objet, elle suit le tri, reste sur un objet caché par le filtre et perd les objets retirés du document ; lignes sélectionnées surlignées ; non enregistrée dans l'état de session ;
  - formulaire : il montre l'objet du dernier `Select` reçu s'il n'en porte qu'un, et reste vide sinon ; sans classe déclarée, il prend le formulaire de la classe de l'objet, et les formulaires de toutes les classes concrètes sont construits à l'ouverture ;
  - annuaire : la table `personnes` envoie sur le canal `personne`, que reçoit le formulaire de la vue `proprietes` ; capture `form` renouvelée, `Dupont` sélectionné.
- Notés pour plus tard, dans la table : un réglage du défilement jusqu'à une sélection reçue (une table qui reçoit une sélection ne défile pas), et l'affichage ou le masquage des colonnes.

**Fini quand** : choix de S3 tranché ; la sélection d'une personne l'affiche dans le formulaire, avec un widget par type d'attribut ; la disposition, séparation comprise, est retrouvée au redémarrage. **Rempli** : les trois critères le sont, le deuxième par `broker-selection`. L'incrément 3 est terminé.

---

## Incrément 4 — Choix de la langue

- Menu de configuration avec le choix de la langue.
- Langue au démarrage : celle choisie par l'utilisateur, sinon celle du système si l'application la propose (`languages` de `app.json`), sinon la première de la liste.
- Libellés FR/EN : ceux de `app.json`, déjà lus depuis l'incrément 2, et ceux d'Ortelia (menus, messages d'erreur), avec un mécanisme de traduction à choisir pour ces derniers.
- Internationaliser **tous** les messages d'Ortelia, en particulier les erreurs à l'ouverture d'une application. À l'incrément 2, l'interface mélange les deux langues :
  - les textes de l'interface (« Filtrer », « Quitter », barre des avertissements…) sont des constantes en français de `ortelia-presentation` ;
  - les erreurs et diagnostics (de `app.json`, du modèle, des sources) sont des phrases en anglais, écrites par l'implémentation de `Display` dans `ortelia-config`, `ortelia-model` et `ortelia-service`, puis affichées telles quelles dans la boîte d'erreur ;
  - certains messages viennent du système ou des bibliothèques (`No such file or directory (os error 2)`, erreurs de syntaxe de serde_json).

  Piste : les couches basses rendent des erreurs structurées (un genre et ses paramètres : chemin, ligne, nom de classe…), et la présentation en fait le texte dans la langue choisie, comme pour les libellés. Le journal reste en anglais.
- La langue choisie est enregistrée dans l'état de session.

L'incrément est découpé en deux changements OpenSpec :
1. `choix-langue` : la langue courante, son choix et son changement, le mécanisme de traduction, et les textes propres à Ortelia ;
2. `messages-traduits` : les erreurs, avertissements et diagnostics des couches basses (configuration, modèle, données, système) passent par les mêmes catalogues.

Contenu :
- Langue courante, menu et textes d'Ortelia. **Fait** (changement `choix-langue`) :
  - une seule langue courante pour les libellés de `app.json`, les textes d'Ortelia et les conventions des valeurs ; au démarrage, la langue choisie et enregistrée, sinon la première langue du système que l'application propose (code exact, puis langue seule), sinon la première de `languages` ; les langues du système sont lues par l'exécutable seulement (crate `sys-locale`) et journalisées avec la langue retenue ;
  - barre de menus, menu « Affichage », sous-menu « Langue » : les langues de `languages`, chacune dans son propre nom (`Français`, `English`), la langue courante cochée, grisé avec une seule langue ; pas de barre de menus pour une application qui ne s'ouvre pas ;
  - changement de langue à chaud : en-têtes, littéraux, valeurs, formulaires, titre de la fenêtre native, textes d'Ortelia et avertissements des libellés manquants recalculés, sans perdre le tri, le filtre (refait sur les textes de la nouvelle langue), les colonnes, les parts des splits, la sélection ni l'objet montré ;
  - textes d'Ortelia par Fluent, catalogues français et anglais inclus dans l'exécutable, pluriels de chaque langue, catalogues vérifiés par des tests ; français pour une langue française, anglais pour toute autre ; le journal, la sortie d'erreur et la ligne de commande restent en anglais ;
  - `app.json` au format 0.8 : le titre de la fenêtre devient une clé de libellé (`annuaire.titre` : `Annuaire`, `Directory`) ;
  - la langue choisie est enregistrée dans `app.session.json` (clé `language`) ; une langue que l'application ne propose plus est ignorée ; une application qui ne s'ouvre pas affiche sa boîte dans la langue enregistrée, sinon dans celle du système, sinon en anglais ;
  - captures `main_window` et `form` renouvelées avec la barre de menus, nouvelle capture `main_window_en`.
- Erreurs, avertissements et diagnostics des couches basses traduits. **Fait** (changement `messages-traduits`) :
  - chaque erreur, avertissement ou diagnostic de la configuration, des modèles, des données et du système donne l'identifiant de son message et ses paramètres, rendus dans la langue courante par la présentation, et rendus à nouveau à chaque changement de langue ;
  - erreurs JSON de `app.json` et des modèles reconnues par les phrases de serde (syntaxe, clé inconnue avec les clés permises, clé absente, valeur inconnue, type incorrect) ; erreurs système par leur genre (fichier introuvable, accès refusé, dossier, texte qui n'est pas UTF-8) ; erreurs impossibles pour une application vérifiée données comme erreurs internes ;
  - la boîte d'erreur d'ouverture est traduite, une ligne par erreur de `app.json` ; la sortie d'erreur et le journal restent en anglais, sans valeur des données ;
  - catalogues découpés par origine (`ui`, `config`, `model`, `data`, `system`) ; un test vérifie sur un exemple de chaque variante que son message existe dans les deux langues, avec les mêmes paramètres, et que chaque message sert ;
  - capture `open_error` renouvelée.

**Fini quand** : l'application s'affiche en français ou en anglais, et tous les libellés et messages affichés sont traduits, erreurs à l'ouverture comprises. **Rempli** : les libellés, les textes d'Ortelia et le titre de la fenêtre par `choix-langue`, les messages d'erreur par `messages-traduits`. L'incrément 4 est terminé.

---

## Incrément 5 — Éditer et enregistrer

- Le panneau de propriétés devient éditable, avec les mêmes widgets.
- Édition sur copie, avec Appliquer / Annuler. L'application immédiate, champ par champ, viendra plus tard.
- Après Appliquer, la table se met à jour (notification de l'incrément 1).
- Indicateur « modifié » et enregistrement du fichier JSON.

L'incrément est découpé en deux changements OpenSpec :
1. `edition-formulaire` : la copie de travail du formulaire, la saisie dans ses widgets, Appliquer et Annuler, le calendrier, la boîte des modifications non appliquées ;
2. `enregistrement` : l'écriture du fichier JSON, l'indicateur « modifié » et la question à la fermeture d'une application modifiée.

Contenu :
- Édition dans le formulaire. **Fait** (changement `edition-formulaire`) :
  - le formulaire tient une copie de travail de l'objet montré, qui ne retient que les valeurs changées : un champ non modifié suit la révision du document ; boutons Appliquer et Annuler sous le formulaire, hors de sa zone de défilement, grisés tant que la copie est identique à l'objet ; Appliquer écrit les champs modifiés en une seule transaction, et la table se recalcule (tri, filtre) en gardant sa sélection ;
  - les huit widgets de champ deviennent modifiables ; le texte d'un nombre, d'une date ou d'une date-heure est lu au départ du champ ou à Entrée, selon la langue (virgule ou point en français) et le motif du champ s'il est réversible, sinon celui de la langue ; un texte illisible revient à la valeur de la copie, sans message ; pas de validation (contraintes, incrément 9) ;
  - calendrier propre à Ortelia, dans la langue courante : mois et année en listes, mois voisins, jour de la date marqué ; celui d'egui_extras est écarté, ses textes étant en anglais ;
  - une autre sélection reçue avec une copie modifiée ouvre la boîte « Modifications non appliquées » (Appliquer ou Abandonner), qu'Échap ne ferme pas ; la copie est gardée au changement de langue, abandonnée à la fermeture ;
  - captures `form`, `main_window` et `main_window_en` renouvelées, nouvelles captures `unapplied_changes` et `date_picker`.
- Enregistrement. **Fait** (changement `enregistrement`) :
  - menu « Fichier » avant « Affichage », avec « Enregistrer » (Ctrl+S), grisé sans modification, et « Quitter » ;
  - Enregistrer écrit chaque source modifiée depuis sa lecture ou son dernier enregistrement, et seulement elles, jamais une source en échec ; écriture JSON en flux, symétrique de la lecture (indentée, une clé par ligne, clés dans l'ordre du modèle), par un fichier temporaire renommé ; 100 000 personnes en environ 40 ms ;
  - un échec de l'écriture ouvre la boîte « Enregistrement impossible », le fichier restant intact ;
  - titre de la fenêtre précédé d'un astérisque tant qu'il y a des modifications non enregistrées (`*Annuaire`) ;
  - fermer la fenêtre avec des modifications ouvre la boîte « Modifications non enregistrées » (Enregistrer, Ne pas enregistrer, Annuler) ;
  - `examples/annuaire/personnes.json` réécrit dans la forme d'Ortelia ; captures de la barre de menus renouvelées, nouvelle capture `unsaved_changes`.

**Fini quand** : on sélectionne une personne, on la modifie, on applique, la table montre la modification, on enregistre ; le fichier relu contient la modification. **Rempli** : jusqu'à « la table montre la modification » par `edition-formulaire`, l'enregistrement et la relecture par `enregistrement`. L'incrément 5 est terminé.

---

## Incrément 6 — Arbre

On ajoute une vue qui montre l'arbre des objets depuis la racine : le nœud `Racine`, en dessous l'annuaire, et en dessous ses personnes. L'arbre est le premier widget qui parcourt la contenance ; l'éditeur de modèles s'en servira pour montrer un modèle (incrément 9).

Contenu :
- **Libellé d'un objet**, déclaré dans la présentation de sa classe et hérité par les sous-classes. Dans un premier temps, c'est la valeur d'un attribut, mise en forme comme dans une cellule de la table et recalculée au changement de langue. Sans libellé déclaré, ou si l'attribut n'a pas de valeur, c'est le libellé de la classe. Le libellé d'un objet servira aussi ailleurs (listes de références de l'application 2, titres) ; un gabarit (`{prenom} {nom}`) ou une expression viendront plus tard.
- **Enfants d'un objet dans l'arbre**, déclarés dans la présentation de sa classe, dans une section propre à l'arbre, à côté de la table et du formulaire : les références de contenance montrées comme enfants, dans l'ordre déclaré. Sans déclaration, toutes les références de contenance, dans l'ordre du modèle, comme le formulaire déduit du modèle. Les enfants d'une référence restent dans l'ordre de la liste.
- **Widget `Tree`**, dans une nouvelle vue : son nœud de départ (`data`, la racine `/` dans l'annuaire) et ses canaux. Les nœuds se déplient et se replient à la souris et au clavier.
- **Sélection** : l'arbre envoie sa sélection sur un canal et reçoit celle des autres widgets ; dans l'annuaire, l'arbre, la table et le formulaire se suivent.
- **Volume** : jusqu'à 100 000 personnes sous un seul nœud. Seules les lignes visibles sont dessinées, comme dans la table.
- `app.json` complété : libellé de `Personne`, enfants de `Racine` et de l'annuaire, fenêtre partagée entre l'arbre, la table et le formulaire.

L'incrément tient en un seul changement OpenSpec, `arbre`. L'arbre est dessiné comme une table d'une seule colonne, pour que le TreeTable (un arbre avec des colonnes, `feuille-de-route.md`, pistes) n'ait plus qu'à y ajouter des colonnes.

Notés pour plus tard :
- une option de la table et de l'arbre pour déplier et défiler jusqu'à une sélection reçue : dans cet incrément, une sélection reçue est seulement sélectionnée ;
- les nœuds dépliés de l'arbre dans l'état de session, qui demandent de désigner un objet d'une ouverture à l'autre.

**Fini quand** : l'arbre de l'annuaire montre la racine, l'annuaire et ses personnes, chacune avec son libellé ; un clic sur une personne de l'arbre la montre dans le formulaire et la sélectionne dans la table ; l'annuaire de 100 000 personnes se déplie et défile de façon fluide.

**Fait** (changement `arbre`) :
- `app.json` au format 0.9 : libellé d'une présentation (`label`, l'attribut qui nomme ses objets), enfants d'un arbre (`tree`, les références de contenance montrées), widget `Tree` (`data`, `expandLevels`, `send`, `receive`), vérifiés contre le modèle ; dans l'annuaire, `Personne` nommée par `nom`, enfants de `Racine` et de l'annuaire déclarés, et fenêtre partagée par le split `general` entre la vue arbre `arbre` (un cinquième de la largeur) et le split `principal` de la table et du formulaire ;
- libellé d'un objet préparé en une règle par classe, à l'ouverture et au changement de langue ; libellés manquants des classes qu'un arbre peut montrer signalés comme les autres ;
- arbre sans nœud en mémoire : les nœuds dépliés, et la liste des lignes visibles recalculée à chaque révision du document ou pliage ; deux niveaux dépliés à l'ouverture dans l'annuaire ; ni nœuds dépliés ni sélection dans l'état de session ;
- sélection de la table partagée avec l'arbre (clic, Ctrl+clic, Maj+clic, flèches haut et bas), flèches droite et gauche pour déplier, replier, aller au premier enfant ou au parent ; événement dans l'ordre de l'arbre ; dans l'annuaire, l'arbre, la table et le formulaire se suivent ;
- dessin en table d'une colonne (retrait, triangle `⏷` / `⏵` nommé `Replier` / `Déplier`, libellé), seules les lignes visibles étant demandées ; focus, flèches et défilement partagés avec la table ;
- dépliage de l'annuaire de 100 000 personnes mesuré par `table-bench` : moins d'une milliseconde (seuil : 200 ms) ;
- captures `main_window`, `main_window_en`, `form`, `date_picker`, `unapplied_changes` et `unsaved_changes` renouvelées, toutes montrant l'arbre ;
- après l'essai manuel : un libellé plus large que l'arbre n'est plus coupé, l'arbre défile sur le côté ; la barre de défilement horizontale de l'arbre et de la table est en bas de la vue.

**Rempli** : l'arbre de l'annuaire montre la racine, l'annuaire et ses personnes, nommées par leur `nom` ; un clic sur une personne de l'arbre la montre dans le formulaire et la sélectionne dans la table (tests sans écran) ; le dépliage de 100 000 personnes prend moins d'une milliseconde, et l'essai manuel a confirmé la fluidité. L'incrément 6 est terminé.

---

## Incrément 8 — Ajouter et supprimer une personne

Jusqu'ici, on modifie les personnes du fichier, sans pouvoir en ajouter ni en retirer. On ajoute les deux actions, depuis la table et depuis l'arbre. Ce sont les premières actions qui changent la structure des données : l'éditeur de modèles (incrément 9) s'en servira pour créer et supprimer packages, classes et attributs.

Contenu :
- **Ajouter une personne** depuis la table (dans sa liste) ou depuis l'arbre (sur l'annuaire) : la personne créée est sélectionnée, montrée dans le formulaire, prête à être renseignée.
- **Supprimer** la personne sélectionnée, ou toutes les personnes sélectionnées, depuis la table ou l'arbre.
- **Actions déduites du modèle** : les créations possibles viennent des références de contenance (la liste de la table, les contenances de l'objet de l'arbre), pour qu'elles servent telles quelles dans l'éditeur de modèles.
- Une transaction du Document par action : la table, l'arbre et le formulaire suivent, l'astérisque du titre apparaît, et « Enregistrer » écrit le fichier.

À décider au début de l'incrément :
- où se déclenchent les actions : menu contextuel (clic droit), boutons, touche Suppr, menu « Édition » ;
- une confirmation avant de supprimer, ou une annulation (annuler et refaire) ;
- les valeurs d'une personne créée (vide, valeurs par défaut du modèle) et sa place dans la liste (à la fin, après la sélection) ;
- une personne créée qui ne respecte pas les bornes du modèle (`nom` obligatoire) avant d'être renseignée : la validation est prévue plus tard ;
- des actions déclarées dans `app.json` ou seulement déduites du modèle.

**Fini quand** : depuis la table ou depuis l'arbre, on ajoute une personne, on la renseigne dans le formulaire, on supprime une ou plusieurs personnes, et l'enregistrement les garde (relues à l'ouverture suivante).

**Décidé au début de l'incrément** (changement `actions`) :
- des actions **déclarées dans `app.json`** (une liste `actions`, polymorphe par `_type_` : `Create`, `Delete`) et **citées par les widgets** : bandeau (`toolbar`) et menu contextuel (`contextMenu`) de la table, menu contextuel de l'arbre ; quand une action s'applique se déduit de sa définition et de la sélection, sans condition à écrire ; pas de menu « Édition » pour l'instant ;
- des raccourcis déclarés (`Ctrl+N`, `Delete`), actifs quand la table ou l'arbre qui propose l'action a le focus ;
- une **confirmation** avant de supprimer, pas d'annulation : le journal ne garde pas le contenu des objets supprimés ;
- une personne créée **vide**, placée après la dernière personne sélectionnée de la table (à la fin sans sélection, et depuis l'arbre) ; la validation de `nom`, obligatoire, viendra plus tard (à la relecture, son absence donne le diagnostic déjà connu) ;
- après une suppression, l'objet qui prend la place des objets supprimés est sélectionné (la ligne suivante, sinon la précédente ; dans l'arbre, le frère suivant, sinon le précédent, sinon le parent).

**Fait** (changement `actions`) :
- `app.json` au format 0.11 : actions `Create` (`owner`, `reference`, `class` facultative) et `Delete` (`class` facultative), libellé et raccourci, citées par `toolbar` et `contextMenu` ; vérifiées contre le modèle et contre le widget qui les cite (une action qui ne pourrait jamais s'appliquer est refusée), raccourci lu dans une forme unique, `Ctrl+S` réservé ; dans l'annuaire, `ajouter-personne` (`Ctrl+N`) et `supprimer-personne` (`Delete`) dans le bandeau et le menu de la table, et dans le menu de l'arbre ;
- applicabilité et cible calculées par la présentation, un même calcul pour griser un bouton, masquer une entrée du menu et exécuter ; menu contextuel calculé pour la sélection que le clic droit va produire ;
- création en une transaction : la table efface son filtre, l'arbre déplie le parent, l'objet créé est sélectionné, la vue défile jusqu'à lui, et le formulaire le montre ; suppression après une boîte de confirmation (titre, texte nommant l'objet ou donnant leur nombre, avec ou sans contenu), en une transaction ; noms des touches traduits (`Suppr`, `Maj`) ;
- enregistrement d'une source dont l'objet qui tient la branche est supprimé : la source est modifiée et s'écrit vide (`[]`) ;
- dessin : boutons sur la ligne du filtre, qui passent à la ligne dans une vue étroite, menus contextuels de la table et de l'arbre, raccourcis lus avant Ctrl+S ; captures renouvelées avec le bandeau, et deux nouvelles, `delete_confirmation` et `tree_context_menu`.

**Rempli** (tests sans écran) : depuis la table ou depuis l'arbre, on ajoute une personne, on la renseigne (`Zola`) dans le formulaire, on enregistre, et l'annuaire rouvert a onze personnes ; deux personnes supprimées puis enregistrées manquent à la relecture. L'essai manuel l'a confirmé. L'incrément 8 est terminé.
