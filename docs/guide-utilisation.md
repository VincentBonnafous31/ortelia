# Construire une application avec Ortelia

Ce guide montre comment créer une application sans écrire de JSON. La première partie explique les notions et les gestes ; la suite refait pas à pas deux exemples : l'annuaire de `examples/annuaire`, en partant d'un dossier vide, puis le réseau météo de `examples/reseau-meteo`, en partant d'un JSON Schema.

Les textes cités sont ceux de l'interface en français.

- [Les notions](#les-notions)
- [Les gestes](#les-gestes)
- [Pas à pas : l'annuaire](#pas-à-pas--lannuaire)
- [Pas à pas : le réseau météo](#pas-à-pas--le-réseau-météo)

---

## Les notions

Une application est un dossier :

| Fichier | Contenu |
|---|---|
| `app.json` | l'application : sources, textes, présentations, vues, menus |
| `*.model.json` | le modèle : ce que sont les données |
| les fichiers de données | un fichier JSON par source |
| `icons/` | les icônes, en SVG |
| `app.session.json` | vos réglages (tailles, séparations, tri, langue) ; le supprimer ramène ceux de l'application |

**Le modèle** décrit des classes, leurs attributs et leurs références. Une référence *contient* ses objets (un annuaire contient des personnes) ou les *désigne* (une personne désigne son responsable). Tous les objets forment un arbre, qui part d'un objet de la **classe racine**.

**Une source** remplit une branche de cet arbre avec un fichier.

**Une présentation** dit comment une classe se montre partout : son libellé, son icône, ses colonnes, son formulaire, ses enfants dans un arbre, l'aspect de ses lignes. Une classe hérite des présentations de ses super-classes, section par section. Sans présentation, Ortelia déduit une table et un formulaire du modèle.

**Une vue** est une place dans une fenêtre : une table, un arbre, une courbe ou un formulaire.

**La sélection** se partage entre des vues : cliquer dans l'une montre l'objet dans les autres.

**Une action** crée ou supprime des objets, enregistre, ouvre un fichier. Elle est déclarée une fois, puis citée par les menus et les bandeaux. Une action qui n'est pas déclarée n'existe pas.

---

## Les gestes

### Ouvrir le mode design

`ortelia --design <dossier>`, ou **Affichage > Mode design** (Ctrl+Maj+D). Un dossier vide donne une application nouvelle.

Deux fenêtres sont ouvertes :

- la **fenêtre de l'application**, qui montre le résultat et où l'on dispose les vues ;
- la **fenêtre de design**, avec l'arbre du modèle et de la configuration, un formulaire, et la liste des problèmes en bas. Cliquer sur un problème montre l'objet fautif.

**Appliquer** valide un formulaire, et l'application suit aussitôt. **Enregistrer** (Ctrl+S) écrit les fichiers ; rien n'est écrit avant, sauf les icônes, copiées quand on les choisit.

Si la barre d'état dit **Aperçu non à jour**, le modèle ou la configuration a une erreur : l'application garde son dernier état valide. Un clic donne la raison.

### Construire le modèle

Un clic droit sur un nœud propose ce qu'il peut contenir. Dans une classe :

- **Borne inférieure** `1` rend une propriété obligatoire ; **Borne supérieure** `*` en fait une liste.
- Un **attribut** dont la borne supérieure est `*`, ou au moins 2, a une [liste de valeurs](#listes-de-valeurs), comme `"tags": ["cote", "vent"]`. **Valeurs distinctes** signale celles qui s'y répètent.
- **Identifiant** marque l'attribut qui nomme un objet, celui que les références écrivent.
- Un **type de donnée** ajoute des règles à un type de base : motif, longueurs, bornes.
- Une **contrainte** est une condition que chaque objet doit remplir, avec sa sévérité et son message. Le bouton `…` d'un chemin le choisit dans un arbre.
- Un **import** rend visibles les classes d'un autre fichier de modèle.

**Partir d'un fichier.** Un clic droit sur le nœud **Modèle** propose **Nouveau package depuis un fichier JSON ou JSON Schema…**. Une boîte montre les classes et les énumérés trouvés, et demande le nom du package et celui de la classe racine. Rien ne change avant **Créer**.

Avec un **fichier de données**, si l'application n'a encore ni classe racine ni source, le fichier devient sa source : ses données se chargent aussitôt. Le modèle obtenu est un point de départ, à relire :

- aucune propriété n'est obligatoire, et aucun attribut n'est un identifiant ;
- un attribut est un énuméré quand toutes ses valeurs sont en majuscules ; un littéral absent du fichier manque ;
- une clé `_type_` donne une sous-classe ;
- une liste de textes, de nombres ou de codes devient un attribut à plusieurs valeurs ;
- une clé qui n'est pas un nom (`wind-speed`), une liste de listes ou une liste qui contient `null` n'est pas reprise : la boîte la cite, et le fichier ne devient pas une source, car le modèle ne saurait pas le relire.

Avec un **JSON Schema**, le modèle est plus complet : propriétés obligatoires, bornes, valeurs par défaut, types de donnée, héritage, et titres repris comme libellés. Un schéma ne contient pas de données : ajouter ensuite leur source sous **Application**, et choisir son fichier par le bouton `…`. La boîte peut citer :

- le **contenu non repris**, comme une liste de listes : un fichier qui en contient ne se lira pas ;
- les **règles du schéma non reprises**, comme `multipleOf` : les fichiers se lisent, mais Ortelia ne vérifie pas ces règles. `required` y figure pour une clé qu'Ortelia peut ne pas écrire : une liste vide, une valeur absente, un `_type_` que la place de l'objet donne déjà ;
- ce qui est **à vérifier**, comme des formes possibles réunies dans une seule classe.

Le schéma n'est lu qu'une fois, et aucun autre fichier ni aucune adresse qu'il cite n'est ouvert.

#### Listes de valeurs

Un attribut à plusieurs valeurs s'écrit entre crochets dans un fichier : `"seuils": [1.5, 2.25]`. Son type, ses règles et son unité sont ceux de chaque valeur.

- **Affichage** : les valeurs sont sur une ligne, séparées par des virgules, ou par des points-virgules pour des décimaux (`1,5; 2,25`). Au-delà de cent valeurs, la cellule finit par `…`. Le tri, les filtres et les exports les lisent toutes.
- **Table** : elle se trie par la première valeur, puis par la deuxième. Le filtre d'une colonne propose chaque valeur une fois : en garder une montre tous les objets qui l'ont, même avec d'autres. Un objet dont une valeur est entre les deux bornes reste aussi.
- **Conditions** : **contient** cherche une valeur égale, et **parmi…** au moins une valeur de la liste donnée. **Est renseigné** est faux pour une liste vide.
- **Formulaire** : la liste s'y lit, mais ne s'y modifie pas encore. Une liste obligatoire d'un objet neuf garde donc son erreur ; l'objet s'enregistre quand même.

Un identifiant, une courbe et un sélecteur demandent un attribut à une seule valeur.

Changer la borne supérieure convertit les données : une valeur devient la seule de la liste ; d'une liste, seule la première est gardée, et la barre d'état compte les autres jusqu'à ce que la borne revienne.

**Valeurs d'un énuméré.** Le nom d'un littéral n'a que des lettres, des chiffres et `_`. Si le fichier écrit autre chose, comme `en-cours`, le champ **Texte dans les fichiers** du littéral le dit.

Renommer un élément met à jour ce qui le cite. Changer le modèle garde les données qui lui conviennent encore ; la barre d'état compte les valeurs perdues.

### Disposer la fenêtre

Tout se fait dans la fenêtre de l'application :

- **clic droit** dans une vue : ajouter une vue d'un côté ou dans un onglet, la supprimer, la déplacer vers une autre fenêtre, égaliser les tailles, garder la taille de la fenêtre ;
- **glisser** le bandeau d'une vue ou le titre d'un onglet : près d'un bord pour la mettre à côté, au milieu pour l'empiler ;
- **tirer** une séparation : elle s'arrête quand une table ou un arbre n'a plus que deux lignes ;
- **le bouton du bandeau** retourne la vue sur ses réglages : son genre, ses données, le fichier qui les remplit, les vues avec qui elle partage sa sélection, les boutons et le filtre d'un arbre, ses actions. Le filtre d'une table se règle dans la présentation de sa classe.

Une table montre une liste de l'application, ou une liste de l'objet sélectionné dans une autre vue : ces données-là se présentent comme `Capteur de la sélection : /mesures (Mesure)`, et demandent une sélection partagée. Elle peut aussi rassembler les listes de plusieurs objets : `/stations/interventions (Intervention)` montre celles de toutes les stations. Une table de la sélection est vide quand l'objet choisi n'a pas cette liste. Dans une table qui rassemble des listes, une action qui ajoute un objet le met dans la liste des lignes sélectionnées : elle est grisée sans ligne sélectionnée, ou si les lignes ne sont pas toutes de la même liste. La case **Suivre la sélection** lui donne un bouton, et elle défile alors jusqu'à la ligne choisie ailleurs.

Quand la présentation de la classe laisse **Choisir les colonnes**, un clic droit sur un en-tête de la table ouvre leur liste : celles de la présentation, puis les autres propriétés de la classe. **Rétablir les colonnes** revient à celles du départ. Ce choix se garde avec les réglages de l'utilisateur, sans changer l'application.

Quand elle coche **Filtre par colonne**, chaque en-tête a un entonnoir, plein si la colonne est filtrée :

- un texte, un énuméré, un booléen ou une référence se filtre par ses valeurs : une case par valeur présente, avec son nombre de lignes. **(tout)** les coche ou les décoche d'un coup. Au-delà de huit valeurs, un champ les cherche, et **(tout)** n'agit que sur celles qu'il trouve ;
- un nombre ou une date se filtre par deux bornes, **De** et **À**, comprises. Pour une date-heure, la date seule suffit. Une borne en rouge n'a pas pu être lue, et ne compte pas ;
- **Aucune valeur** garde ou écarte les lignes dont la cellule est vide.

Quand la présentation déclare des **filtres préparés**, une liste au-dessus de la table les propose après **Toutes les lignes**. On en choisit un seul à la fois.

Tous ces filtres s'ajoutent, et celui d'une colonne ne propose que ce que les autres laissent. Ils agissent aussitôt, et se retrouvent à l'ouverture suivante.

Dans la fenêtre de design, la case **Montrer l'onglet de l'objet sélectionné** d'une pile d'onglets fait passer devant l'onglet dont une vue montre l'objet choisi ailleurs, dans un arbre par exemple. L'onglet courant reste s'il le montre déjà.

### Ouvrir plusieurs fenêtres

Une application peut montrer des vues dans d'autres fenêtres que la principale, par exemple sur un second écran. Elles partagent les mêmes données et la même sélection : choisir un capteur dans l'une montre ses mesures dans l'autre. Les raccourcis de l'application, comme Ctrl+S, agissent dans toutes.

En mode design, clic droit dans une vue, **Fenêtres > Ajouter une fenêtre** : elle s'ouvre, vide, avec son bouton **Ajouter une vue**. Ses vues se disposent et se règlent comme celles de la fenêtre principale.

Pour déplacer une vue d'une fenêtre à l'autre :

- **clic droit**, **Déplacer vers**, puis la fenêtre : la vue se met à droite de ce qu'elle montre. **Nouvelle fenêtre** en crée une pour elle ;
- **glisser** son bandeau ou son onglet jusqu'à l'autre fenêtre, qui doit être visible, à côté ou sur un autre écran. Sous Wayland, le système ne dit pas où sont les fenêtres : seul le menu convient.

Dans la fenêtre de design, le nœud **Fenêtre : …**, après **Fenêtre**, règle son identifiant, son titre (sans lui, c'est l'identifiant), sa taille, et la case **Ouverte au démarrage**, qui l'ouvre au premier lancement. Ensuite, chaque fenêtre se retrouve ouverte ou fermée, à sa taille et à sa place, comme on l'a laissée. Sous Wayland, c'est le système qui la place. Supprimer ce nœud supprime aussi les vues de la fenêtre.

Pour que l'utilisateur l'ouvre depuis un menu, nœud **Actions** : ajouter **Ouvrir une fenêtre**, choisir la fenêtre, puis citer l'action dans un menu. Son libellé est le titre de la fenêtre si l'on n'en donne pas. La même entrée fait passer devant une fenêtre déjà ouverte. Une fenêtre qu'aucune entrée n'ouvre donne un avertissement : une fois fermée, on ne pourrait plus la rouvrir, sauf en mode design, par **clic droit > Fenêtres**.

Fermer une de ces fenêtres ne ferme pas l'application, et garde ses saisies. Fermer la fenêtre principale les ferme toutes. Quand une boîte de dialogue est ouverte dans une fenêtre, les autres attendent la réponse.

### Écrire les textes

Nœud **Libellés** : la table des langues, et celle des textes, avec une colonne par langue. Un élément du modèle reçoit un libellé dès qu'il a un nom ; ce texte suit ses renommages tant qu'on ne l'a pas changé.

Un titre ou un menu cite un texte par sa clé. Le bouton `+` après le champ crée ce texte sur place. **Synchroniser…** trouve les libellés manquants et les textes inutiles.

### Présenter les classes

Nœud **Présentations** : une ligne par classe, une case par section. Cocher une case écrit une section de départ ; on peut en cocher pour plusieurs classes avant d'appliquer. Chaque classe a son nœud sous celui-ci, dont le formulaire montre les sections en onglets. Un double-clic sur la ligne d'une classe ouvre ce nœud, et propose d'abord d'appliquer s'il reste des modifications.

Ces présentations suivent le modèle : celle d'une classe naît avec elle, sans section, et disparaît avec elle ; elle ne se supprime pas seule. Pour une application plus ancienne, **Synchroniser les présentations…** crée celles qui manquent, et supprime celles dont la classe n'existe plus.

Un **jeu de présentations**, lui, ne contient que les classes qu'il présente autrement : cocher une case y ajoute une classe, et **Supprimer** l'en retire.

Ailleurs, une table a souvent une fiche : un clic ne fait que sélectionner la ligne, les flèches passent à la voisine, et tout se modifie dans la fiche. Tirer la séparation donne plus de place à l'une ou à l'autre.

La plupart des listes ont leurs boutons à gauche, en icônes : ajouter (un menu s'il y a plusieurs classes), supprimer, monter, descendre et, dans un arbre, entrer dans l'élément précédent ou en sortir.

- **Libellé / Icône / Style / Arbre** : le nom d'un objet (un attribut, ou un texte comme `{prenom} {nom}`), son icône, avec des règles et des décorations selon des conditions, le [style](#styles) de ses lignes, et ce qu'un arbre montre sous lui. Dans le texte d'un libellé, la partie entre `<i>` et `</i>` est en italique dans les arbres, et disparaît quand rien de ce qu'elle cite n'a de valeur : `{name} <i><- {superClass}</i>`.
- **Table** : les colonnes, leur largeur et leur format, une icône et un [style](#styles) par colonne, le tri de départ. L'onglet **Options** règle le reste : les en-têtes, l'icône de l'objet au début de chaque ligne, le filtre, celui de chaque colonne et le nombre d'éléments. Cinq cases y disent ce que l'utilisateur change : trier, élargir et déplacer les colonnes, les choisir, et garder ces réglages d'une ouverture à l'autre. **Fond alterné** teinte une ligne sur deux. **Hauteur des lignes** vaut pour toutes : **Serrée** montre le plus de lignes à la fois ; dans une ligne **Grande**, un texte long passe sur deux lignes, ce qui convient à un commentaire ; dans un formulaire où l'on modifie les cellules, la ligne reste au moins aussi haute que ses champs. Dans un formulaire, une table ne suit que les deux premières, et ses colonnes ne se filtrent pas. L'onglet **Filtres préparés** donne un nom et un libellé à une condition, de la même sorte que celles des icônes. **Actif à l'ouverture** choisit ce filtre au départ ; un seul peut l'être. Les filtres préparés ne servent que dans les vues. Ces réglages valent pour toutes les tables de la classe, vues et formulaires ; pour en avoir de différents dans une vue, lui donner un autre jeu de présentations. Sans section **Table**, une table n'a ni filtre ni nombre d'éléments. Sans colonne déclarée, elle a une colonne par attribut. Une liste d'objets de plusieurs classes a les colonnes de chacune, et une cellule est vide quand la classe de la ligne n'a pas la propriété. Pour n'en garder que certaines, cocher **Table** sur la classe mère : ses sous-classes en héritent. Le **Conteneur** d'une colonne, ou d'un critère de tri, est la classe d'un objet qui contient celui de la ligne : la colonne montre alors une propriété de cet objet, ou son libellé si le **Chemin** est vide, comme la station de chaque intervention ; un formulaire ne montre pas ces colonnes. Une colonne **Masquée** est prête, avec sa largeur et son format, mais ne se montre pas au départ.
- **Formulaire** : les champs, en arbre, que l'on range à la souris dans des groupes et des onglets. Chacun peut n'être visible que sous une condition (**Visible si**). **Champs manquants** ajoute les attributs que rien ne montre. Le widget **Contenu et fiche** montre une liste en table ou en arbre, et la fiche de la ligne sélectionnée. La table se lit, et sa fiche, qui a tous les champs, modifie. **Table modifiable sur place** convient aux listes que l'on remplit en série : on tape dans la table, et la fiche n'a que le reste. Une colonne que le formulaire de la classe ne montre pas ne se modifie que dans une telle table. **Lignes qui s'ouvrent**, dans une table du contenu, ouvre l'objet d'une ligne par un double-clic : il est envoyé sur le canal d'envoi de la vue formulaire, et le formulaire le montre s'il reçoit ce canal. **Place des boutons** met ceux d'une table ou d'un arbre **Au-dessus**, avec leur texte, ou **À gauche**, en icônes : une ligne de moins en hauteur, et le nom de chacun dans son infobulle.
- **Comportement des champs** : un champ non modifiable, une valeur montrée par un texte, un bouton de choix ou de création.

Les dates se formatent par motif : `dd/MM/yyyy`, `d MMMM yyyy`.

### Choisir une icône

Le bouton `…` d'un champ d'icône ouvre une boîte à deux onglets. **Mes images** montre le dossier `icons`, et **Importer un fichier…** y copie un SVG. **Bibliothèque** propose des icônes par thème, dans la couleur et le fond voulus.

### Styles

Un style est un aspect qui a un nom : couleur du texte et du fond, gras, italique, souligné, barré, chasse fixe (tous les caractères de la même largeur). Nœud **Styles** de l'application : une ligne par style. Une couleur se choisit par sa pastille : une palette, puis **Autre couleur…** pour toutes les autres. Son code se tape aussi, comme en CSS : `#` suivi de six chiffres hexadécimaux, `#b3261e`. Un fond sans couleur de texte donne un texte noir ou blanc, le plus lisible des deux.

Une présentation choisit ensuite les styles, à deux endroits (une [courbe](#montrer-une-courbe) choisit elle-même les siens) :

- **pour toute la ligne** : onglet **Libellé / Icône / Style / Arbre**, case **Style** ;
- **pour une colonne** : onglet **Table**, case **Style** de la colonne sélectionnée.

Chacun a un style par défaut et des règles, avec les mêmes conditions que les icônes. La première règle vraie donne le style, et elle seule. Quand la ligne et la colonne ont un style, la couleur de la colonne l'emporte, et le reste s'ajoute : une cellule peut être barrée par sa ligne et grasse par sa colonne.

Le même champ sert à toute application : pour un attribut texte, choisir le widget **Couleur** dans le formulaire de la classe. Ses tables montrent alors la pastille devant le code.

Les styles valent dans les tables des vues et dans celles des formulaires. Une ligne sélectionnée garde les couleurs de la sélection.

### Montrer une courbe

Le genre **Courbe** montre dans le temps les valeurs d'une liste, comme les mesures d'un capteur. Ses **Données** ne proposent que les listes dont une classe a une date et un nombre. Appliquer remplit le reste : la classe, l'instant et la valeur de la **série**, et la **lacune**, s'il y a une classe à deux dates et sans nombre. Pour en changer, nœud de la vue dans la fenêtre de design, onglet **Séries**.

- **Molette** : agrandir ou réduire la période autour du pointeur. **Glisser** : la déplacer. **Double-clic** : tout remontrer. L'axe des valeurs s'ajuste à ce que l'on voit.
- **Pointeur** : la mesure la plus proche, sa valeur et son instant, ou les bornes d'une lacune.
- **Clic** : sélectionner ce que le pointeur montre, une mesure ou une lacune. Si la vue partage sa sélection, la fiche montre la mesure, et la table sa ligne. **Ctrl+clic** en ajoute ou en retire une, **Maj+clic** prend tout ce qui est entre deux instants.
- Ce qui est sélectionné, ici ou dans une autre vue, est marqué : un anneau autour d'une mesure, ou un point plein quand il y en a beaucoup ; une bande plus forte pour une lacune ; un trait pour une mesure sans valeur. Avec **Suivre la sélection**, coché dans la configuration de la vue, la période se déplace pour montrer la mesure choisie ailleurs ; sa durée ne change pas.
- La ligne s'interrompt à une lacune, marquée d'une bande, et à une mesure sans valeur. Si des mesures manquent sans lacune déclarée, la ligne passe d'une mesure à la suivante.
- Une courbe a une seule grandeur, dans l'unité choisie au menu. Pour en comparer deux, mettre deux vues l'une au-dessous de l'autre.

**Les seuils** sont des lignes horizontales tiretées, avec leur texte et leur valeur. Nœud de la vue dans la fenêtre de design, onglet **Seuils**, deux sortes :

- **Seuil fixe** : une valeur, son unité et un texte, comme le gel à 0 `degC`. Il ne paraît que sur les courbes de sa grandeur : pas sur celle d'un vent.
- **Seuil lu dans un attribut** : la valeur d'un attribut de l'objet qui contient les mesures, comme le maximum de chaque thermomètre. **Conteneur** est la classe de cet objet ; le texte est le libellé de l'attribut.

L'axe s'étend pour montrer un seuil tant que la courbe garde la moitié de la hauteur. Un seuil trop loin n'est pas tracé, et peut donc disparaître quand on agrandit une période calme : un double-clic remontre toute la courbe. La couleur de la ligne est celle de son [style](#styles), s'il en a un.

**La couleur des points** se règle dans l'onglet **Séries**, case **Style des points** de la série sélectionnée : un style par défaut et des règles, comme pour une colonne. Seule la couleur du style sert, celle du texte, sinon celle du fond : un style au texte blanc sur fond rouge donnerait un point blanc, mieux vaut en faire un pour la courbe. Un point coloré se voit même quand la courbe a trop de mesures pour marquer les autres. Si plusieurs tombent au même endroit, c'est la couleur de la première règle qui se voit.

### Unités

Le champ **Unité** d'un attribut numérique, ou d'un type de donnée, dit dans quelle unité sont les valeurs des fichiers. Son bouton `…` montre les grandeurs qu'Ortelia connaît (angle, distance, température, durée, surface, vitesse) et leurs unités. Une unité absente de la liste se saisit : elle suit le libellé, comme `Pression (hPa)`, mais ne se convertit pas.

Une latitude et une longitude sont des angles à part. Créer pour chacune un **type de donnée** de type de base `Float`, d'unité `deg` ou `rad`, et choisir sa **Coordonnée** : **Latitude** ou **Longitude**. Les attributs de ces types s'affichent alors, au choix, en degrés décimaux, en radians ou en degrés, minutes et secondes : `48°26'39,12" N`. Changer leur écriture ne change pas celle des autres angles, comme un azimut. En degrés, minutes et secondes :

- on saisit `48°26'39,12" N`, `48 26 39,12 N`, `48°26'` ou simplement `48,4442` ; le sens se donne par une lettre (`N`, `S`, `E`, `W` ou `O`) ou par un signe ;
- les secondes ont deux décimales au plus, ou trois de moins que les **Décimales** du champ ou de la colonne ;
- un export CSV garde les degrés décimaux.

L'unité peut aussi changer d'un objet à l'autre : les relevés d'un thermomètre sont en °C, ceux d'un anémomètre en m/s. Cocher alors **Unité lue sur un conteneur** dans l'attribut des relevés, puis choisir la classe du conteneur, `Capteur`, et son attribut de type `String` qui nomme l'unité, `unite`. Une table écrit cette unité dans chaque cellule (`10,1 °C`), un formulaire la garde dans le libellé. Trier une telle colonne groupe les lignes par grandeur ; un filtre par bornes demande de n'en garder d'abord qu'une. Pour l'attribut qui nomme l'unité, le widget **Unité** donne la liste des unités connues, rangées par grandeur. Changer l'unité d'un capteur ne convertit pas ses relevés : cela dit autrement ce que signifient les nombres enregistrés.

Pour laisser l'utilisateur choisir, ajouter l'entrée **Choix des unités** à un menu de la fenêtre. Elle donne un sous-menu par grandeur du modèle, ou un pour chaque grandeur connue si une unité se lit sur un conteneur. Champs, tables, filtres et export CSV montrent alors l'unité choisie, et ce que l'on saisit se lit dans cette unité. Les données ne changent pas : les fichiers restent dans l'unité du modèle. Le choix est gardé d'une session à l'autre.

Un champ et une colonne ont aussi leurs propres réglages. Ce sont ceux du widget **Nombre** d'un champ, et ceux de la fiche d'une colonne :

- **Unité** : une unité de la même grandeur, que le menu ne change pas. Une altitude peut ainsi rester en mètres quand les distances sont en milles. Elle ne se choisit pas pour une valeur qui lit son unité sur un conteneur ;
- **Décimales** : le nombre exact de décimales, de 0 à 10, zéros compris. Un champ montre la valeur complète tant que l'on y saisit. Tri, conditions et fichiers gardent la valeur réelle ; un export CSV aussi, dans l'unité de la colonne ;
- **Place de l'unité**, pour un champ : dans le libellé, après le champ, ou dans une liste. Cette liste change l'unité de ce champ seul, dans cette vue ; pour une latitude ou une longitude, elle change toutes les coordonnées de la vue ; **Unité par défaut** revient à celle du réglage ou du menu. Le choix est gardé d'une session à l'autre.

Au survol, une valeur convertie ou arrondie montre sa valeur complète et celle du modèle : `1,234 km (1234 m)`.

Sans **Décimales**, une valeur convertie s'affiche avec six chiffres significatifs. Le libellé d'un objet, dans un arbre par exemple, n'est jamais converti.

Clic droit sur **Application**, **Unités de l'application** ajoute un nœud **Unités**, à deux onglets :

- **Grandeurs** : une grandeur nouvelle, comme `débit`, ou une unité de plus pour une grandeur d'Ortelia, dont on reprend le nom. **Facteur** et **Décalage** convertissent vers l'unité de référence de la grandeur, celle de facteur 1 et de décalage 0 : `référence = valeur × facteur + décalage`. Un pied (`ft`) a pour facteur `0,3048`.
- **Unités affichées** : celles de l'ouverture, tant que l'utilisateur n'a rien choisi. Celle des latitudes et des longitudes a son champ, **Coordonnées**.

### Choisir un fichier

Le bouton `…` du champ **Fichier** d'une source ouvre la boîte de fichier du système. Le chemin écrit est relatif au dossier de l'application si le fichier y est, absolu sinon. Un fichier qui n'existe pas encore se saisit au clavier.

Vos propres données peuvent avoir ce bouton, pour la notice d'un appareil par exemple. Sous **Application**, **Nouveau sélecteur de fichier** le déclare, avec l'extension à montrer (`pdf`), ou sans extension pour tous les fichiers ; puis **Comportement des champs**, dans la présentation de la classe, le donne à un attribut de texte. Le chemin part alors du dossier du fichier de données.

### Actions et menus

Le plus simple est de cocher les actions proposées dans la configuration d'une vue : Ortelia crée l'action, son texte et son raccourci.

Nœud **Actions** : toutes les actions, leur libellé et leur raccourci. Les entrées d'un bandeau, d'un menu contextuel ou de la barre se rangent en arbre, dans le formulaire de la vue ou de la fenêtre. **Barre par défaut** écrit dans la configuration la barre qu'Ortelia montre d'elle-même, pour la modifier.

### Exporter une table

Dans la configuration d'une table, cocher **Exporter en CSV…**, **Exporter en JSON…** ou **Exporter en XML…**. Le bouton écrit dans un fichier ce que la table montre : les colonnes visibles, dans leur ordre, et toutes les lignes que les filtres gardent, dans l'ordre du tri. Pour ne pas exporter une colonne, la masquer ; pour n'exporter que quelques lignes, filtrer.

- **CSV** est pour un tableur. En français, les cellules sont séparées par des points-virgules et les nombres s'écrivent `1,72` ; en anglais, par des virgules et `1.72`. Pour un autre choix, nœud **Actions**, sélectionner l'action : **Séparateur** (point-virgule, virgule ou tabulation) et **Séparateur décimal** (virgule ou point). Le même choix sert alors dans toutes les langues. Pour proposer deux formats, déclarer deux actions.
- **JSON** et **XML** sont pour un autre programme : ils portent les noms du modèle, et non les libellés.

Un tableur calcule une cellule dont le texte commence par `=` : n'ouvrir ainsi que des données dont l'origine est sûre.

### Réparer une application

Une application qui ne s'ouvre pas donne ses erreurs dans une boîte. **Ouvrir en mode design** permet de les corriger là où elles sont, si ses fichiers se lisent encore.

---

## Pas à pas : l'annuaire

Le test `directory_from_an_empty_folder` (`crates/ortelia-presentation/src/preview/tests/milestone.rs`) fait les mêmes gestes, dans le même ordre, et compare le résultat avec `test-data/annuaire`, la copie de l'exemple figée pour les tests : une étape changée ici se change aussi là-bas.

### 1. Ouvrir un dossier vide

Créer un dossier vide nommé `annuaire`, puis ouvrir Ortelia dessus en mode design :

```bash
mkdir ~/annuaire
ortelia --design ~/annuaire
```

Deux fenêtres s'ouvrent : la fenêtre principale, vide, et la fenêtre de design. Rien n'est écrit dans le dossier avant Enregistrer, sauf les icônes, copiées quand on les choisit.

### 2. Ajouter l'anglais

Fenêtre de design, nœud **Libellés** : dans la table des langues, ajouter une ligne, taper `en` dans **Code**, puis Appliquer.

Les libellés des éléments du modèle seront créés tout seuls, dans les deux langues, au fur et à mesure de l'étape suivante.

### 3. Construire le modèle

Un élément se crée par un clic droit sur son parent dans l'arbre, qui propose les créations possibles. Le premier champ de son formulaire a le focus : on tape son nom, on remplit le reste, puis Appliquer.

1. Sur **Modèle** : un package `annuaire`.
2. Sur le package : trois classes, `Racine`, `Annuaire` et `Personne`.
3. Sur la classe `Racine` : une référence `annuaire`, de type `Classe : Annuaire`.
4. Sur la classe `Annuaire` : une référence `personnes`, de type `Classe : Personne`, de borne supérieure `*`.
5. Sur le package : un énuméré `SituationFamiliale`, puis sur cet énuméré les littéraux `CELIBATAIRE`, `MARIE`, `PACSE`, `DIVORCE` et `VEUF`.
6. Sur le package : un type de donnée `TexteLong`, de type de base `String`.
7. Sur la classe `Personne`, neuf attributs :

| Nom | Type | Autre réglage |
|---|---|---|
| `nom` | `String` | borne inférieure `1` |
| `prenom` | `String` | |
| `date_naissance` | `Date` | |
| `nombre_enfants` | `Int` | |
| `taille` | `Float` | unité `m` |
| `contact_autorise` | `Boolean` | |
| `situation` | `SituationFamiliale` | |
| `inscription` | `DateTime` | |
| `notes` | `TexteLong` | |

### 4. Choisir la classe racine

Nœud **Application** : nom `Annuaire des personnes` et, dans **Modèle de données**, racine `Classe : Racine`. Appliquer.

### 5. Disposer les vues

Tout se fait dans la fenêtre principale. Une vue ajoutée se présente retournée sur sa configuration.

1. **Ajouter une vue** : genre **Arbre**, données `/ (Racine)`, identifiant `arbre`. Appliquer.
2. Clic droit dans cette vue, **Vue : arbre > Ajouter une vue > à droite**. Garder ce qui est proposé : genre **Table**, données `/annuaire/personnes`, nouveau fichier `personnes.json`, sélection partagée avec `arbre`, identifiant `personnes`. Cocher **Bandeau** et **Menu** pour `Ajouter : Personne` et pour `Supprimer`. Appliquer.
3. Retourner la vue `arbre` par le bouton de son bandeau. Cocher **Menu** pour les deux actions, qui existent maintenant. Appliquer.
4. Clic droit dans la table, **Vue : personnes > Ajouter une vue > à droite** : genre **Formulaire**, sélection partagée, identifiant `proprietes`. Appliquer. La vue invite à sélectionner un objet : elle montrera le formulaire de celui qu'on choisit dans la table ou l'arbre.
5. Tirer les deux séparations : environ un cinquième de la fenêtre pour l'arbre, puis deux tiers du reste pour la table.

### 6. Écrire les textes

Nœud **Libellés** : remplacer les noms par les textes voulus dans les colonnes `fr` et `en` de la table, puis Appliquer. Un texte anglais encore égal au nom de l'élément est signalé à traduire.

| Élément | fr | en |
|---|---|---|
| `action-ajouter-personne` | Ajouter une personne | Add a person |
| `Classe : Racine` | Racine | Root |
| `Classe : Annuaire` | Annuaire | Directory |
| `Classe : Personne` | Personne | Person |
| `Racine.annuaire` | Annuaire | Directory |
| `Annuaire.personnes` | Personnes | People |
| `Personne.nom` | Nom | Last name |
| `Personne.prenom` | Prénom | First name |
| `Personne.date_naissance` | Né le | Born |
| `Personne.nombre_enfants` | Enfants | Children |
| `Personne.taille` | Taille | Height |
| `Personne.contact_autorise` | Contact | Contact |
| `Personne.situation` | Situation | Status |
| `Personne.inscription` | Inscription | Registered |
| `Personne.notes` | Notes | Notes |
| `SituationFamiliale.CELIBATAIRE` | Célibataire | Single |
| `SituationFamiliale.MARIE` | Marié(e) | Married |
| `SituationFamiliale.PACSE` | Pacsé(e) | Civil union |
| `SituationFamiliale.DIVORCE` | Divorcé(e) | Divorced |
| `SituationFamiliale.VEUF` | Veuf, veuve | Widowed |

### 7. Présenter les classes

Nœud **Présentations** : la table a une ligne par classe.

1. Cocher **Arbre** pour `Racine` ; **Icône** et **Arbre** pour `Annuaire` ; **Libellé**, **Icône**, **Formulaire** et **Table** pour `Personne`. Appliquer : les sections sont déjà remplies, sauf l'icône. Chaque classe a son nœud sous **Présentations**.
2. Double-clic sur `Annuaire`, onglet **Libellé / Icône / Style / Arbre** : bouton `…` de **Icône par défaut**, onglet **Bibliothèque**, choisir `carnet`. Appliquer.
3. Nœud **Présentation : Personne**, même onglet : choisir `personne` de la même façon ; le chemin proposé pour le libellé est `nom`. Appliquer.
4. Nœud **Icônes** : renommer l'identifiant `carnet` en `annuaire`. Appliquer. La présentation suit.
5. Nœud **Présentation : Personne**, onglet **Table** : elle a une colonne par attribut ; dans son onglet **Options**, le filtre et le nombre d'éléments sont cochés. Supprimer la colonne `notes`. Largeurs `140` pour `nom` et `120` pour `prenom` ; format `dd/MM/yyyy` pour `date_naissance`. Onglet **Tri** : ajouter deux critères, `nom` puis `prenom`.
6. Onglet **Formulaire** : il a un champ par attribut.
   - Sélectionner `Champ : nom`, ajouter un **Groupe**. Bouton `+` de son libellé : clé `personne-identite`, `Identité`, `Identity`. Glisser dans ce groupe les champs `nom`, `prenom` et `date_naissance`, dans cet ordre.
   - `Champ : date_naissance` : le widget **Date** est déjà là ; format `d MMMM yyyy`.
   - Sélectionner `Champ : inscription`, ajouter un **Séparateur**.
   - `Champ : notes` : widget **Zone de texte** de `5` lignes ; cellule du libellé de `2` colonnes prises ; cellule de `2` colonnes prises, **Nouvelle ligne** cochée.
7. Appliquer.

### 8. Finir la fenêtre

1. Nœud **Canal : selection** : identifiant `personne`. Appliquer.
2. Nœud **Fenêtre** : bouton `+` du titre, clé `annuaire-titre`, `Annuaire`, `Directory` ; largeur `1000`, hauteur `700`. Appliquer.
3. Nœuds **Split** : identifiants `general` pour celui de toute la fenêtre et `principal` pour l'autre. Appliquer après chacun.
4. Nœud **Vue : arbre** : niveaux dépliés `2`. Appliquer.

### 9. Saisir, enregistrer, rouvrir

1. Fenêtre principale : **Ajouter une personne** (Ctrl+N), taper `Martin` : le champ **Nom** du formulaire a déjà le focus. Appliquer.
2. Ctrl+S, puis **Enregistrer le modèle et les données** dans la boîte qui s'ouvre. Le dossier contient `app.json`, `annuaire.model.json`, `personnes.json` et `icons`.
3. Fermer Ortelia, puis rouvrir le dossier sans `--design` : l'annuaire s'ouvre avec `Martin`.
4. Pour comparer avec l'exemple, fermer, copier `examples/annuaire/personnes.json` dans le dossier et rouvrir, à côté d'une copie de `examples/annuaire` : mêmes vues, mêmes textes dans les deux langues, mêmes menus.

### Écarts attendus avec l'exemple

- L'icône de l'annuaire est celle de la bibliothèque (`icons/carnet.svg`), et l'image de `personne.svg` aussi, au lieu des dessins de l'exemple.
- Les références `Racine.annuaire` et `Annuaire.personnes` ont un libellé, créé avec elles ; l'exemple n'en déclare pas et rien ne le montre.
- Le champ `inscription` déclare son widget **Date et heure**, écrit d'avance ; l'exemple laisse le widget par défaut, qui est le même.
- L'exemple déclare la classe `Personne` pour la vue `proprietes` ; ce n'est pas nécessaire, le formulaire suit l'objet sélectionné.
- Les valeurs par défaut sont écrites (`"upperBound": 1`), et l'ordre des clés, des libellés et des présentations diffère.

---

## Pas à pas : le réseau météo

Ce second exemple part de fichiers existants : un JSON Schema donne le modèle, un fichier de données le remplit. Il montre ce que l'annuaire ne montre pas : un modèle importé, des classes dérivées, des contraintes, des icônes selon une condition, des contenus en table, des onglets et la vue des problèmes. L'application est en français seulement.

### 1. Préparer le dossier

Créer un dossier nommé `reseau-meteo`, y copier `reseau.schema.json` et `reseau-exemple.json` de `examples/reseau-meteo`, puis ouvrir Ortelia dessus en mode design :

```bash
mkdir ~/reseau-meteo
cp examples/reseau-meteo/reseau.schema.json examples/reseau-meteo/reseau-exemple.json ~/reseau-meteo
ortelia --design ~/reseau-meteo
```

### 2. Importer le modèle

1. Fenêtre de design, clic droit sur **Modèle** : **Nouveau package depuis un fichier JSON ou JSON Schema…**, choisir `reseau.schema.json`.
2. La boîte montre 22 classes, 5 énumérés et 3 types de donnée. Garder le package `reseau` et la classe racine `Reseau`. **Créer**.

Les libellés viennent des titres du schéma. Les types `Code`, `Latitude` et `Longitude` portent ses règles : un motif pour l'un, des bornes pour les autres.

### 3. Charger les données

Clic droit sur **Application**, **Nouvelle source de fichier** : identifiant `reseau`, cible `/`, format `JSON`, puis bouton `…` de **Fichier** et choisir `reseau-exemple.json`. Appliquer.

Les vues ajoutées ensuite montrent aussitôt ces données : douze stations et cinq zones d'alerte.

### 4. Compléter le modèle

Un schéma ne dit ni les identifiants ni les unités. Appliquer après chaque élément.

1. Classes `Station` et `ZoneAlerte`, attribut `code` : cocher **Identifiant**.
2. Donner leur **Unité** à ces attributs, par le bouton `…` du champ. Elle suit le libellé, comme dans `Altitude (m)`, et permettra de choisir l'unité affichée.

| Classe | Attribut et unité |
|---|---|
| `Station` | `altitude` : `m` |
| `Capteur` | `frequence_s` : `s` |
| `Thermometre` | `plage_min` et `plage_max` : `degC` |
| `Anemometre` | `hauteur_mat` : `m` |
| `Pluviometre` | `surface_cm2` : `cm2` |
| `Camera` | `orientation_deg` : `deg` |
| `Maintenance` | `duree_h` : `h` |
| `Cercle` | `rayon_km` : `km` |

3. Types de donnée `Latitude` et `Longitude` : **Unité** `deg`, et **Coordonnée** du même nom. Les attributs de ces types, dans `Station` et dans `Point`, pourront se montrer en degrés, minutes et secondes.
4. Classe `Releve`, attribut `valeur` : cocher **Unité lue sur un conteneur** ; classe du conteneur `Capteur`, attribut de l'unité `unite`. Chaque relevé prend ainsi l'unité de son capteur.
5. Clic droit sur la classe, **Nouvelle contrainte**, pour chacune de ces cinq règles. La condition dit ce qui doit être vrai, le message ce qui ne va pas quand elle ne l'est pas. Le message se crée par le bouton `+` de son champ, ou se choisit parmi les textes existants par son bouton `…` ; les chemins se choisissent aussi par `…`.

| Classe | Nom | Condition | Message |
|---|---|---|---|
| `Station` | `code_unique` | **Unicité** de `code` | clé `contrainte-code-unique` : Ce code est déjà pris. |
| `Station` | `position` | **Et** : **Valeur renseignée** `latitude`, **Valeur renseignée** `longitude` | clé `contrainte-position` : La station n'a pas de position : elle manquera sur une carte. |
| `ZoneAlerte` | `code_unique` | **Unicité** de `code` | choisir `contrainte-code-unique`, qui existe déjà |
| `ZoneAlerte` | `periode` | **Comparaison d'attributs**, `fin` `>` `debut` | clé `contrainte-periode` : La fin précède le début. |
| `Thermometre` | `plage` | **Comparaison d'attributs**, `plage_max` `>` `plage_min` | clé `contrainte-plage` : La plage de mesure est inversée. |

La contrainte `position` a la sévérité **Avertissement** ; les autres gardent **Erreur**. Une comparaison dont une valeur manque ne signale rien : l'alerte Z-003, qui n'a pas de fin, respecte `periode`. Pour exiger une valeur, donner à l'attribut une borne inférieure de 1, ou utiliser **Valeur renseignée**, comme `position`.

### 5. Présenter les classes

Les présentations viennent avant les vues : la configuration d'un arbre propose une action par liste qu'il montre.

Nœud **Styles**, en ajouter huit, puis appliquer :

| Nom | Texte | Fond | Cases cochées |
|---|---|---|---|
| `code` | | | **Chasse fixe** |
| `hors-service` | `#808080` | | **Barré** |
| `alerte-jaune` | | `#f2cc3a` | |
| `alerte-orange` | | `#e8842c` | |
| `alerte-rouge` | | `#b3261e` | **Gras** |
| `gel` | `#1593a5` | | |
| `mesure-douteuse` | `#d9691e` | | |
| `mesure-fausse` | `#d03030` | | |

Nœud **Présentations**. Les icônes se choisissent par le bouton `…`, onglet **Bibliothèque**, avec leur couleur. Double-cliquer sur la ligne d'une classe : son nœud s'ouvre, et tout se règle dans ses onglets. Appliquer après chaque classe.

**`Reseau`**, onglet **Libellé / Icône / Style / Arbre** : cocher **Icône** (`carte`, bleu), **Libellé** et **Arbre**, déjà remplis. Pour chacun des deux enfants de l'arbre, cocher **Nœud intermédiaire** et choisir son icône : `relais radio`, vert, pour `stations` ; `avertissement`, vert, pour `zones`. L'arbre aura ainsi un nœud par liste. (**Remplacer par ses enfants** saute un niveau : cochée pour `stations`, cette case montre directement les équipements, sans ligne pour les stations.)

**`Station`** :

1. Onglet **Libellé / Icône / Style / Arbre**.
   - **Icône** : `relais radio`, vert. Ajouter une règle, de condition **Comparaison** : chemin `active`, valeur `faux` ; son icône est `relais radio`, gris.
   - **Libellé** : vider **Chemin**, puis bouton `+` de **Texte** : clé `libelle-station`, texte `{nom} ({code})`.
   - **Style** : ajouter une règle de style `hors-service`, de condition **Comparaison** : chemin `active`, valeur `faux`.
   - **Arbre** : supprimer `interventions` des enfants.
2. Onglet **Formulaire**.
   - Sélectionner `Champ : latitude`, ajouter un **Groupe** ; bouton `+` de son libellé : clé `groupe-position`, texte `Position`. Y glisser `latitude`, `longitude` et `altitude`, dans cet ordre.
   - `Champ : latitude`, `Champ : longitude` et `Champ : altitude` : widget **Nombre**, **Place de l'unité** : **Dans une liste**. Choisir `DMS` dans la liste de la latitude changera aussi la longitude.
   - Sélectionner `Champ : description`, ajouter un **Champ** de chemin `interventions`. Widget **Contenu et fiche**, **Liste** : **Table du contenu**. **Place de la fiche** : **En dessous**, ou **À droite** pour essayer. La séparation entre la table et la fiche se tire à la souris, et un double-clic lui rend sa place de départ ; elle est la même pour toutes les stations, et retrouvée à l'ouverture suivante. Les colonnes viennent de la présentation d'`Intervention`, ci-dessous ; une intervention se modifie dans sa fiche.
   - `Champ : description` : widget **Zone de texte** de `3` lignes.
3. Onglet **Table**, puis **Options** : cocher **Filtre par colonne**, **Icône de l'objet** et **Choisir les colonnes** ; le filtre et le nombre d'éléments le sont déjà. Onglet **Colonnes** : cocher **Masquée** pour `latitude` et `longitude`, de largeur `100`, et supprimer `description` : un clic droit sur un en-tête les proposera toutes les trois. Colonne `code` : cocher **Style**, de style par défaut `code`. Onglet **Tri** : ajouter un critère, `code`. Onglet **Filtres préparés**, en ajouter trois ; le libellé se crée par son bouton `+` :

   | Nom | Libellé | Condition |
   |---|---|---|
   | `en-service` | `filtre-en-service`, `En service` | **Comparaison** : `active`, `vrai` |
   | `hors-service` | `filtre-hors-service`, `Hors service` | **Comparaison** : `active`, `faux` |
   | `synoptiques` | `filtre-synoptiques`, `Synoptiques en service` | **Et**, de deux comparaisons : `categorie`, `SYNOPTIQUE` et `active`, `vrai` |

**`Intervention`**, onglet **Table** : cocher **Table** ; dans **Options**, cocher **Filtre par colonne**, **Icône de l'objet** et **Choisir les colonnes**, et décocher **Filtre** ; dans **Colonnes**, ne garder que `date` et `technicien`. Les trois sortes d'intervention en héritent. La vue des interventions de toutes les stations aura ses propres réglages, à l'étape 7.

**`Mesure`**, onglet **Table** : cocher **Table** ; dans **Options**, cocher **Filtre par colonne** et **Choisir les colonnes** ; dans **Colonnes**, supprimer toutes les colonnes. Il reste le filtre et le nombre d'éléments ; les colonnes sont celles des relevés et des lacunes. Deux filtres préparés, de condition **Instance d'une classe** : `releves`, `Relevés`, pour `Releve`, et `lacunes`, `Lacunes`, pour `Lacune`.

**`Releve`**, onglet **Table** : cocher **Table** ; dans **Colonnes**, ne garder que `instant`, `valeur` et `qualite`, et donner `1` aux **Décimales** de `valeur`. Les options restent celles de `Mesure`.

**`Equipement`** : cocher **Libellé**, qui propose `numero_serie`, et **Arbre**. Les capteurs et la caméra en héritent.

**Une icône pour chaque sorte d'équipement et d'intervention** :

| Classe | Icône | Couleur |
|---|---|---|
| `Thermometre` | `thermomètre` | rouge |
| `Anemometre` | `cyclone` | cyan |
| `Pluviometre` | `pluie` | bleu |
| `Camera` | `appareil photo` | violet |
| `Maintenance` | `clé plate` | brun |
| `Panne` | `éclair` | rouge |
| `Etalonnage` | `règle` | violet |

**`Thermometre`**, **`Anemometre`** et **`Pluviometre`**, onglet **Formulaire** : cocher **Formulaire**, déjà rempli, puis donner à `Champ : unite` le widget **Unité**.

**`ZoneAlerte`** :

1. **Icône** : `avertissement`, vert. Ajouter trois règles de condition **Comparaison** sur `niveau`, avec la même icône : `JAUNE` en ocre, `ORANGE` en orange, `ROUGE` en rouge.
2. **Libellé** : `code`, déjà proposé. **Arbre** : supprimer les deux enfants.
3. Onglet **Table**, puis **Options** : décocher **Filtre** et cocher **Filtre par colonne**. Onglet **Colonnes** : icône de la colonne `niveau`, **Icône de l'objet**, qui reprend les règles ci-dessus. Cocher aussi son **Style**, avec trois règles de condition **Comparaison** sur `niveau` : `JAUNE`, `ORANGE` et `ROUGE` donnent `alerte-jaune`, `alerte-orange` et `alerte-rouge`. Colonne `code` : style par défaut `code`. Onglet **Tri** : critère `niveau`, **Décroissant** : un énuméré se trie dans l'ordre de ses littéraux. Deux filtres préparés : `en-cours`, `En cours`, de condition **Non** puis **Valeur renseignée** sur `fin` ; `orange-rouge`, `Orange ou rouge`, de condition **Valeur parmi** sur `niveau`, avec les valeurs `ORANGE` et `ROUGE`.
4. Onglet **Formulaire** : après `Champ : fin`, ajouter un **Champ** `emprise`, de widget **Formulaire du contenu**, puis un **Champ** `mailles`, de widget **Contenu et fiche**, **Liste** : **Table du contenu**. La fiche d'une maille montrera ses coins.

**`Polygone`** et **`Maille`**, onglet **Formulaire** : ajouter un **Champ** `sommets` au premier et `coins` à la seconde, de widget **Table du contenu** : une table seule, sans fiche.

### 6. Disposer les vues

Fenêtre principale, puis une seconde fenêtre pour les mesures.

1. **Ajouter une vue** : identifiant `reseau`, genre **Arbre**, données `/ (Reseau)`. Cocher **Tout déplier**, **Tout replier** et **Filtrer**, et **Menu** pour toutes les actions. Appliquer.
2. Clic droit dans l'arbre, **Vue : reseau > Ajouter une vue > à droite** : identifiant `stations`, genre **Table**, données `/stations`, sélection partagée. Cocher **Bandeau** et **Menu** pour `Ajouter : Station` et `Supprimer`. Appliquer.
3. Clic droit dans la table, **Vue : stations > Ajouter une vue > à droite** : identifiant `fiche`, genre **Formulaire**, sélection partagée. Appliquer.
4. **Vue : stations > Ajouter une vue > dans un onglet** : identifiant `alertes`, genre **Table**, données `/zones`, sélection partagée. Cocher **Bandeau** et **Menu** pour `Ajouter : Zone d'alerte` et `Supprimer`. Appliquer.
5. **Vue : alertes > Ajouter une vue > dans un onglet** : identifiant `interventions`, genre **Table**, données `/stations/interventions (Intervention)`, sélection partagée. Cocher **Bandeau** et **Menu** pour `Ajouter : Maintenance`, `Ajouter : Panne`, `Ajouter : Étalonnage` et `Supprimer`. Appliquer. La table a les interventions de toutes les stations ; il lui manque le nom de la station, que l'étape suivante ajoute.
6. **Onglets : onglets-1 > Ajouter une vue > au-dessous**. Cette vue montrera les problèmes, qui ne sont pas des données de l'application : elle se règle dans la fenêtre de design. Nœud **Vue : vue-1**, sous **Fenêtre** : identifiant `problemes`, widget **Widget table**, document `ortelia:problems`, données `/problems`, canal envoyé `Canal : selection`. Appliquer.
7. Clic droit dans une vue, **Fenêtres > Ajouter une fenêtre**. Dans la fenêtre `fenetre-1` qui s'ouvre, **Ajouter une vue** : identifiant `mesures`, genre **Table**, données `Capteur de la sélection : /mesures (Mesure)`, sélection partagée avec les vues de la fenêtre principale. Cocher **Suivre la sélection**. Appliquer. La table reste vide jusqu'au choix d'un capteur. Elle réunit les colonnes des relevés (`valeur`, `qualite`) et des lacunes (`fin`, `cause`).
8. Dans la même fenêtre, **Vue : mesures > Ajouter une vue > au-dessous** : identifiant `courbe`, genre **Courbe**, sélection partagée. Les données proposées, `Capteur de la sélection : /mesures (Mesure)`, sont les bonnes. Cocher **Suivre la sélection**. Appliquer. La table et la courbe montrent les mesures du même capteur.
9. Fenêtre de design, nœud **Vue : courbe** :
   - onglet **Séries**, clic sur la série, cocher **Style des points**, avec deux règles de condition **Comparaison** sur `qualite` : `FAUSSE` donne `mesure-fausse`, puis `DOUTEUSE` donne `mesure-douteuse` ;
   - onglet **Seuils**, un **Seuil fixe** : bouton `+` du texte, clé `seuil-gel`, texte `Gel` ; valeur `0`, unité `degC`, style `gel` ;
   - puis deux **Seuils lus dans un attribut**, de conteneur `Thermometre` : `plage_min` et `plage_max`.

   Appliquer. La courbe du capteur T-17 a quatre points orange et la ligne du gel. Ses limites, -40 et 60,5 °C, sont trop loin pour être tracées : avec `16` pour **Plage max.** dans sa fiche, la ligne paraît.
10. Dans la fenêtre principale, tirer les séparations : un cinquième de la fenêtre pour l'arbre ; dans le reste, trois cinquièmes pour les tables ; un peu plus d'un quart de leur hauteur pour les problèmes.

### 7. Finir la fenêtre

1. Nœud **Application** : nom `Réseau de stations météo`. Appliquer.
2. Nœud **Fenêtre** : bouton `+` du titre, clé `titre`, texte `Réseau de stations météo` ; largeur `1300`, hauteur `800`. Bouton **Barre par défaut**, puis, sous le menu Affichage, ajouter un **Menu**, dont le libellé est un nouveau texte de clé `menu-unites`, `Unités`, et sous lui **Choix des unités**. Appliquer. **Affichage > Unités** propose alors chaque grandeur du modèle : avec `km` pour les distances, l'altitude de Brest-Guipavas, 94 m, se montre `0,094` ; avec `km/h` pour les vitesses, seules les mesures des anémomètres changent.
3. Nœuds **Vue : stations**, **Vue : alertes** et **Vue : interventions** : bouton `+` de **Titre de l'onglet**, clés `onglet-stations`, `onglet-alertes` et `onglet-interventions`, textes `Stations`, `Alertes` et `Interventions`. Appliquer après chacun. Puis nœud **Fenêtre : fenetre-1** : identifiant `fenetre-mesures`, bouton `+` du titre, clé `titre-mesures`, texte `Mesures` ; largeur `900`, hauteur `700` ; cocher **Ouverte au démarrage**. Appliquer.
4. Nœud **Onglets : onglets-1** : cocher **Montrer l'onglet de l'objet sélectionné**. Appliquer. Un clic sur une zone d'alerte dans l'arbre fait passer devant l'onglet `Alertes` ; un clic sur un capteur montre ses mesures dans l'autre fenêtre. Un clic sur un point de la courbe ouvre sa mesure dans la fiche, et la table défile jusqu'à sa ligne.
5. Clic droit sur **Application**, **Nouveau jeu de présentations** : nom `toutes-interventions`. Sur la ligne `Intervention` de sa table, cocher **Table**. Appliquer, puis ouvrir cette présentation par un double-clic, onglet **Table**. Dans **Options**, cocher **Filtre par colonne**, **Icône de l'objet** et **Choisir les colonnes**. Dans **Colonnes**, ne garder que `date` et `technicien`, puis ajouter une colonne, de **Conteneur** `Station` et sans chemin, et la monter en tête. Dans **Tri**, un critère : `date`, **Décroissant**. Appliquer.
6. Nœud **Vue : interventions** : **Jeu de présentations** `toutes-interventions`. Appliquer. Chaque ligne commence par sa station. Le formulaire d'une station garde, lui, les réglages de la présentation par défaut.

7. Nœud **Actions** : ajouter **Exporter en CSV**, **Exporter en JSON** et **Exporter en XML**, identifiants `exporter-csv`, `exporter-json` et `exporter-xml`, puis **Ouvrir une fenêtre**, identifiant `ouvrir-mesures`, fenêtre `Fenêtre : fenetre-mesures`. Appliquer. Nœud **Fenêtre** : sous le menu Affichage, ajouter une **Entrée d'action**, `ouvrir-mesures`, et la monter en tête. Appliquer. **Affichage > Mesures** rouvre la seconde fenêtre.
8. Nœud **Vue : stations**, onglet **Bandeau** : ajouter un **Menu**, dont le libellé est un nouveau texte de clé `menu-exporter`, `Exporter`, et sous lui une entrée par export. Appliquer, puis de même pour **Vue : mesures** et **Vue : interventions**.

### 8. Enregistrer et essayer

Ctrl+S dans la fenêtre de design, fermer, puis rouvrir le dossier sans `--design`. Appliquer chacune de ces erreurs, puis regarder la vue des problèmes ; un clic sur une ligne montre l'objet fautif.

| Objet | Saisie | Problèmes |
|---|---|---|
| Quimper | code `BRS-01` | deux erreurs, sur Quimper et sur Brest-Guipavas : Ce code est déjà pris. |
| Lannion | latitude vide | un avertissement : La station n'a pas de position : elle manquera sur une carte. |
| Rennes | latitude `148` | une erreur : la valeur est supérieure au maximum 90, qui vient du schéma |
| Z-001 | fin `11/03/2026 06:00:00` | une erreur : La fin précède le début. |

Fermer sans enregistrer pour garder les données de départ.

### Écarts attendus avec l'exemple

`examples/reseau-meteo` a été obtenu par ces mêmes gestes. Ses fichiers ont ensuite été mis en forme : l'ordre des clés diffère, et les valeurs par défaut (`"hideValue": false`) n'y sont pas écrites.
