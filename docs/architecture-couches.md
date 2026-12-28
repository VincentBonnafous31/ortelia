# Architecture en couches : une interface interchangeable

*2026-11-23. Proposé, à valider. Objectif fixé par le porteur du projet : séparer fortement les couches modèle et service, pour pouvoir remplacer l'interface (egui ↔ GPUI), voire disposer de deux implémentations et choisir laquelle utiliser. Questions Q18 à Q20 tranchées le même jour : egui est la seule interface réalisée, sans essai comparatif (§ 8). Complété le 2026-11-25 : lecture des données (§ 9, D28 à D30), puis fragment, Document et sources (D30 révisée, D31, D32) ; le 2026-11-28 : événements entre widgets (§ 10, D33 à D35) ; le 2026-11-29 : édition dans un formulaire (§ 12, D39) et écriture des données (§ 13, D40) ; le 2026-11-30 : arbre et libellé d'un objet (§ 14, D41 et D42).*

---

## 1. Le constat : séparer modèle et service ne suffit pas

Ce qui rend coûteux un changement d'interface, ce n'est pas l'accès aux données : c'est **toute la logique d'affichage qui n'est pas du dessin**.
- Table : colonnes visibles, tri multiple, filtre, regroupement, texte formaté de chaque cellule.
- Formulaire : choix du widget pour chaque attribut, libellés, valeurs, messages de validation, copie en cours d'édition, Appliquer / Annuler.
- Arbre : nœuds, libellés, enfants.
- Disposition : vues, piles d'onglets, sliders, onglet actif, ratios.
- Broker de sélection, actions et menus, raccourcis, palette de commandes.
- Libellés traduits, formats de date, unités.
- État de session, et toute la logique du mode design (ajouter un container, configurer une vue…).

Si cette logique vit dans le code egui, une seconde interface devrait tout réécrire. Il faut donc une **couche de présentation** qui calcule *quoi* afficher, sans savoir *comment* c'est dessiné : c'est le principe MVVM (modèle-vue-vue-modèle), ou des composants « sans tête » (*headless*). Les implémentations d'interface deviennent de simples moteurs de rendu.

---

## 2. Les crates et la règle de dépendance

```
ortelia  (exécutable)        choisit l'interface (features Cargo, option --ui)
  ├── ortelia-ui-egui   ┐    dessin uniquement : affiche les view-models
  └── ortelia-ui-gpui   ┘    et traduit clics et touches en intentions
          │
  ortelia-presentation       view-models (table, formulaire, arbre, disposition),
          │                  broker, intentions et actions, libellés, formats, unités,
          │                  état de session, logique du mode design
          │
  ortelia-service            sources (JSON…), tâches de fond, validation, hôte des plugins
          │
  ortelia-config   ortelia-expr      format de app.json et migrations ; expressions
          │
  ortelia-model              métamodèle, stockage dynamique, constructeur, API de modification, révisions

  ortelia-plugin-sdk         interface stable pour les plugins (ne dépend que du modèle)
```

Le globe 3D et la carte seront une bibliothèque externe, dans son propre dépôt (voir `feuille-de-route.md`) : son cœur sans interface sert la présentation, son rendu wgpu et son widget egui servent `ortelia-ui-egui`.

**Règle** : une couche ne connaît que les couches situées en dessous d'elle. Aucune crate sous `ortelia-ui-*` ne dépend d'egui ou de GPUI.

- Le compilateur la fait respecter : une crate ne peut utiliser que les dépendances déclarées dans son `Cargo.toml`. Pour un développeur Java, c'est l'équivalent de modules dont les dépendances sont vérifiées à la compilation.
- La CI le vérifie explicitement : l'arbre de dépendances de `ortelia-presentation` ne doit contenir ni egui ni GPUI.

---

## 3. Le contrat entre la présentation et l'interface

Trois sens de circulation :

| Sens | Mécanisme |
|---|---|
| **Lire** | L'interface lit les view-models. Pour les gros volumes, elle ne demande que ce qui est visible (lignes 120 à 160 de la table) : rien n'est recopié à chaque image. |
| **Écrire** | Toute action de l'utilisateur devient une **intention** envoyée à la présentation : sélectionner, trier, modifier un champ, appliquer, lancer une action, redimensionner une colonne… Les menus, les raccourcis, la palette de commandes et le mode design passent par ce même canal. |
| **Être prévenu** | La présentation expose un numéro de révision et appelle un « demandeur de rafraîchissement » fourni par l'interface quand quelque chose change (y compris à la fin d'une tâche de fond). |

Esquisse en Rust (les traits jouent le rôle des interfaces Java) :

```rust
// Dans ortelia-presentation : aucune dépendance vers egui ou GPUI.
pub enum Intent {
    Select { view: ViewId, objects: Vec<ObjectId> },
    SortBy { view: ViewId, column: usize, add_to_sort: bool },
    EditField { form: FormId, field: FieldId, value: Value },
    Apply { form: FormId },
    RunAction { action: ActionId, target: Option<ObjectId> },
    ResizeColumn { view: ViewId, column: usize, width: f32 },
    // ...
}

/// Fourni par l'interface : egui appelle `request_repaint()`, GPUI notifie sa vue.
pub trait RepaintRequester: Send + Sync {
    fn request_repaint(&self);
}

impl AppState {
    pub fn table(&self, view: ViewId) -> &TableViewModel; // lire
    pub fn dispatch(&mut self, intent: Intent);          // écrire
    pub fn revision(&self) -> u64;                        // a-t-il changé ?
}
```

Ce contrat convient aux deux bibliothèques :
- **egui** (mode immédiat) relit les view-models à chaque image et compare la révision ;
- **GPUI** (mode hybride, la vue se redessine quand on la notifie) s'abonne au demandeur de rafraîchissement.

### Ce qui reste dans chaque interface

- Le dessin, la mise en page fine, le thème.
- L'état éphémère : position de défilement, survol, focus.

L'état **persistant** (largeurs et ordre des colonnes, ratios des sliders, onglet actif, tri) est tenu par la présentation, dans l'état de session (D18). Il survit donc à un changement d'interface. Petite contrainte : egui mémorise lui-même les largeurs de colonnes ; l'interface egui devra les synchroniser par des intentions `ResizeColumn`.

### Le catalogue des widgets devient une donnée

La présentation décrit chaque champ par un type de widget (`text`, `combo`, `date`…) et ses options. Chaque interface fournit un rendu par type. Si une interface ne sait pas encore rendre un type, elle affiche « non pris en charge » au lieu de planter : une seconde interface peut donc être construite progressivement.

Mis en place par le changement `formulaire` (incrément 3) :
- **Un catalogue partagé.** Dans `app.json`, le widget d'une vue (`Table`, `Empty`, `Form`) et celui d'un champ de formulaire (`TextField`, `TextArea`, `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField`, `DateTimeField`) sont deux énumérations, chacune limitée à ce que son contexte accepte. Quand une table entrera dans un formulaire, la même définition deviendra une variante des deux : c'est le même widget, avec les mêmes options.
- **Des noms de `_type_` uniques dans tout `app.json`** (`View`, `Split`, `Field`, `Group`, `Text`, `TextField`…) : quand la configuration sera décrite par un modèle, chacun sera une classe d'un même paquetage. D'où `TextField`, et non `Text`, qui est le texte fixe d'un formulaire.
- **La grille dans la présentation.** Le placement des cellules (en flux, avec `span` et `newRow`) et les largeurs des colonnes (minimums, puis le reste partagé selon les poids `grow`) sont des fonctions pures de `ortelia-presentation` (module `grid`), testées sans interface et sans lien avec les formulaires.
- **Les mesures par l'interface.** Seule l'interface connaît les polices : à chaque image, elle mesure la largeur minimale de chaque cellule (textes mesurés, minimums fixes par genre de widget) et les donne à la grille, qui rend les positions et les largeurs ; l'interface dessine chaque cellule dans son rectangle. Aucune mesure n'est gardée d'une image à l'autre.

---

## 4. Choisir l'interface

| Option | Avantages | Inconvénients |
|---|---|---|
| **À la compilation** (features Cargo : un exécutable par interface) | exécutable plus léger, compilation plus rapide | deux exécutables à distribuer si l'on veut les deux |
| **À l'exécution** (les deux compilées, `ortelia --ui gpui`) | un seul exécutable | plus gros, compilation plus longue (GPUI est lourd) |

Retenu (Q19) : des features Cargo, avec par défaut une seule interface compilée. Si les deux le sont, l'option `--ui` choisit au lancement. On obtient les deux modes sans rien imposer. Tant qu'egui est la seule interface, l'option `--ui` n'est pas réalisée.

---

## 5. egui ou GPUI : ce que l'on sait

D'après la documentation consultée (GPUI Kit 0.10, ex-« gpui-component » de Longbridge, et GPUI lui-même) :

| Besoin | egui 0.37 | GPUI + GPUI Kit |
|---|---|---|
| Disposition à onglets et sliders | `egui_tiles` (compatibilité à vérifier) ou maison | **fournie** : panneaux redimensionnables, onglets déplaçables, imbrication |
| Table de 100 000 lignes | `egui_extras` (virtualisée, éprouvée dans le prototype) | **fournie** : défilement virtuel, colonnes fixes et redimensionnables, tri |
| Graphiques (N1) | `egui_plot` | **fournis** (courbes, barres, aires…) |
| Sélecteur de date | `egui_extras` | fourni |
| **Globe 3D** (rendu GPU personnalisé) | **natif** : rendu wgpu dans un panneau | **pas d'API publique trouvée** pour un rendu GPU personnalisé ; il faudrait rendre le globe hors écran puis l'afficher comme image, ce qui est plus coûteux |
| Simplicité pour le vibecoding | mode immédiat, très direct | modèle d'entités et de contextes, plus exigeant pour un débutant en Rust |
| Stabilité de l'API | change à chaque version mineure | issue de l'éditeur Zed, change aussi souvent |

**Lecture** : GPUI Kit fournit plus de composants prêts à l'emploi (disposition, table, graphiques) ; egui reste nettement plus simple pour le globe 3D, qui est le point le plus risqué du projet. Les deux options sont crédibles : c'est précisément pourquoi la séparation en couches est utile.

Le globe illustre la règle. Ce sera une bibliothèque séparée, dont le cœur (tuiles, projections, sélection, préparation de la scène) ne dépend d'aucune interface : seul le rendu final est propre à chacune.

---

## 6. Recommandation

1. **Concevoir pour deux interfaces, n'en réaliser qu'une : egui.** Deux interfaces complètes doubleraient tout le travail d'affichage. La couche de présentation rend une seconde interface possible plus tard, sans refonte.
2. **Tester la présentation sans interface.** L'essentiel du comportement (tri, filtre, formulaires générés, broker, mode design) se teste alors par des tests unitaires, sans fenêtre, ce qui est très favorable au vibecoding et à la CI. Ces tests prouvent aussi que la présentation ne dépend d'aucune interface.
3. **Pas d'essai comparatif** (Q20). L'essai S7 (même tranche avec egui et avec GPUI) n'est pas prévu. Le contrat de la section 3 sera validé par la réalisation de l'interface egui et par les tests de la présentation.

Même sans seconde interface, la couche de présentation reste utile : elle se teste sans fenêtre, et elle cantonne à `ortelia-ui-egui` les changements d'API qu'egui apporte à chaque version mineure.

---

## 7. Décisions proposées

- **D25.** Une couche `ortelia-presentation` sans aucune dépendance vers une bibliothèque d'interface porte toute la logique d'affichage (view-models, broker, intentions, formats, état de session, mode design).
- **D26.** Les interfaces (`ortelia-ui-egui` ; une seconde, par exemple `ortelia-ui-gpui`, reste possible mais n'est pas planifiée) ne font que dessiner et traduire les événements en intentions. Le choix se fait par features Cargo, avec l'option `--ui` si plusieurs sont compilées.
- **D27.** La règle de dépendance est vérifiée par la CI, et la présentation est couverte par des tests sans interface.

---

## 8. Questions

**Q18.** Pourquoi le prototype est-il passé de GPUI à egui ? Qu'est-ce qui vous fait garder GPUI en option ?
> Le prototype a commencé avec GPUI, puis est passé à egui après avoir constaté que la suite ArtCraft utilise cette bibliothèque. Pas d'attachement fort à GPUI : c'est une possibilité, pas un objectif.

**Q19.** Choix de l'interface : à la compilation (un exécutable par interface), à l'exécution (un seul exécutable), ou les deux comme proposé ?
> Les deux, comme proposé (§ 4). L'option `--ui` ne sera réalisée que si une seconde interface existe.

**Q20.** Faut-il réaliser l'essai S7 (même tranche avec egui et GPUI) avant de choisir la première interface ?
> Non, et aucun essai S7 n'est prévu. egui est la seule interface réalisée.

---

## 9. Lecture des données : format, correspondance, constructeur

*2026-11-25. Décisions prises en préparant l'incrément 1 (changements OpenSpec `stockage-dynamique`, puis `modele-et-donnees`).*

```
  fichier JSON ---> lecteur JSON ---+
  (XML plus tard)   (ortelia-service)|
                                     +--> correspondance --+
                                          (identite pour   |
                                          l'instant)       v
  plugin de lecture ---------------------------------> constructeur ---> fragment
  (connait le modele)                                (ortelia-model)   (Store detache,
                                                                        objets de tete
                                                                        d'une branche)
                                                                           |
                                                       absorption, sans recopie des objets
                                                                           v
  app.json : racine, sources --> Document : Store + revision + journal
  (ortelia-config)               greffe du fragment sur sa branche (/, /stations,
                                 /annuaire/personnes...), en remplacant son contenu,
                                 en une transaction
```

- **Le lecteur de format** ne connaît que la syntaxe. Le lecteur JSON lit en flux, sans arbre intermédiaire.
- **La correspondance** relie la forme du fichier à celle du modèle. La forme du fichier ne dicte pas celle du modèle : des positions GeoJSON `[lon, lat]` peuvent devenir des objets `Point`. Par défaut, c'est la correspondance identité : nom de clé = nom d'attribut ou de référence, `_type_` pour la classe concrète. Des règles déclarées dans `app.json` viendront plus tard (`feuille-de-route.md`, pistes).
- **Le constructeur** est la seule API de création des objets. Le lecteur l'appelle dans l'ordre du fichier (début d'objet, valeurs, fin d'objet), comme un `ContentHandler` SAX. Il convertit les valeurs données en texte (XML, dates JSON) selon le type de l'attribut : il n'y a qu'une conversion, pour tous les formats. Il produit aussi les erreurs, avec le chemin de la donnée depuis la racine de l'application. Il ne s'arrête pas à la première : il les rassemble (les 100 premières et leur total), ainsi que les diagnostics des attributs obligatoires sans valeur.
- **Le fragment** est ce que remplit le constructeur : un Store détaché, avec les objets de tête d'une branche (un objet pour la racine ou une référence simple, une liste pour une référence multiple). Il peut changer de thread.
- **Le Document** possède le Store de l'application. Il est seul à le modifier, par des transactions qui augmentent sa révision et s'ajoutent à son journal.

**Décisions**

- **D28.** La lecture des données passe par trois étages : lecteur de format, correspondance, constructeur. Le constructeur, dans `ortelia-model`, est la seule voie de création des objets pour tous les lecteurs.
- **D29.** Un plugin de lecture connaît le modèle et appelle directement le constructeur. L'interface C du constructeur ne fait passer que des identifiants, des textes et des valeurs simples ; `ortelia-plugin-sdk` n'aura besoin que de `ortelia-model`.
- **D30.** Lire un fragment, puis le greffer sur sa branche, en remplaçant son contenu.
  - Un lecteur remplit toujours un fragment neuf, sans liste des changements. La lecture peut donc se faire en tâche de fond, sans toucher aux données affichées.
  - La greffe absorbe le Store du fragment dans celui du Document, sans recopier les objets ni les textes, et ne fait mourir que les objets de la branche. Elle s'enregistre comme un seul changement, qui donne la branche et ses nouveaux objets.
  - La fusion, par rapprochement sur l'identifiant métier (avec la source REST), donnera plus tard les vraies différences.
- **D31.** Un Store brut, un Document seul à le modifier.
  - Hors de `ortelia-model`, le Store ne se lit que par `Document::store()` ; ses méthodes de modification ne sont visibles que dans la crate.
  - Toute modification passe par une transaction (`Document::edit`), qui enregistre ses changements à sa fin : anciennes et nouvelles valeurs, créations, suppressions, remplacements de branche.
  - La présentation lit la révision du Document et les changements depuis la révision qu'elle a vue, sans observateurs ni rappels : c'est elle qui décide quand regarder.
- **D32.** Une racine désignée par `app.json`, un fichier par branche.
  - `model.root` désigne la classe de la racine ; chaque source a pour cible une branche, `/` ou `/r1/…/rn`, vérifiée contre le modèle avant toute lecture.
  - À l'ouverture, la racine et le squelette (les objets intermédiaires des cibles) sont créés dans une première transaction, puis chaque source est lue et greffée sur sa branche, dans l'ordre de `app.json`, en une transaction par source.
  - Deux sources n'alimentent jamais la même branche, ni une branche à l'intérieur de l'autre. Une source en échec n'empêche pas l'ouverture : sa branche reste vide, et son état donne ses erreurs.

## 10. Événements entre widgets : le broker

*2026-11-28, changement `broker-selection`.*

La sélection d'une table doit atteindre le formulaire qui la montre, sans que l'un connaisse l'autre. Plus tard, d'autres événements suivront le même chemin : « centrer sur » ou « zoomer sur » avec la carte.

**La vue n'est que le conteneur de son widget.** Dans `app.json`, une vue n'a que son identifiant et son widget ; le widget porte toutes ses clés : ses données (`data` d'une table), ses canaux (`send`, `receive`) et, pour un formulaire, sa classe. C'est le widget qui envoie et reçoit. Une table placée un jour dans un formulaire aura ainsi ses données et ses canaux comme celle d'une vue. Dans ce changement, seul le widget d'une vue envoie ou reçoit, et il est désigné par l'identifiant de sa vue ; un widget de champ ajoutera le chemin du champ à cette adresse, sans changer le principe.

**Des canaux nommés, déclarés dans `app.json`.** `channels` liste les canaux ; un widget envoie sur un canal et en reçoit plusieurs. La vérification construit la table de routage : pour chaque canal, les widgets qui y envoient et ceux qui le reçoivent, dans l'ordre de la fenêtre. Deux couples maître-détail sur deux canaux ne se gênent pas.

**Un événement générique.** Un type et une liste d'objets, désignés par leur identifiant interne (jamais réutilisé). Le seul type est `Select` : il porte toute la sélection du widget qui l'envoie, dans l'ordre de la liste du document, et une liste vide l'efface. L'événement ne nomme pas sa source : un widget qui reçoit n'a pas à savoir qui envoie.

**Une livraison sans observateurs.** Comme pour le Document (D31), aucun abonnement de l'interface, aucun rappel. La présentation possède toutes les vues : elle livre l'événement pendant le traitement de l'intention (ou de la révision du document) qui l'a produit, à chaque widget qui reçoit le canal, sauf à l'émetteur. En Java, ce serait un bus d'événements synchrone dont la liste d'abonnés vient de la configuration.

**Pas de renvoi.** Recevoir ne rend rien : un widget qui applique un événement n'en envoie pas, ni sur le même canal, ni sur un autre. Deux tables qui envoient et reçoivent le même canal restent synchronisées sans boucle.

**L'interface transmet le geste, pas la sélection.** L'esquisse du § 3 (`Select { view, objects }`) faisait calculer la sélection par l'interface. L'intention transmet le clic (avec Ctrl et Maj) ou la flèche ; l'ancre, la plage et le basculement restent dans la présentation, testés sans fenêtre.

**Les formulaires restent déclarés par classe**, dans `presentations`, et toutes les vues qui montrent le formulaire d'une classe le partagent. Un formulaire sans classe déclarée prend celui de la classe de l'objet reçu ; les formulaires de toutes les classes concrètes sont alors construits à l'ouverture, pour que leurs libellés manquants soient signalés au lancement.

**Décisions**

- **D33.** Un broker sans état, à canaux nommés déclarés dans `app.json`.
  - Un événement a un type et des objets ; `Select` porte toute la sélection de son émetteur.
  - La présentation le livre tout de suite, à chaque widget qui reçoit le canal sauf à l'émetteur, dans l'ordre de la fenêtre, sans observateurs ni file d'attente.
  - Un widget qui reçoit n'envoie rien ; un widget sans canal d'envoi n'envoie rien.
  - Le broker ne garde aucun événement. Le dernier événement de chaque canal, utile aux actions et aux vues ouvertes en cours de session, viendra avec elles.
- **D34.** La vue est le conteneur de son widget : le widget porte ses données et ses canaux, et c'est lui qui envoie et reçoit.
- **D35.** Les formulaires sont déclarés par classe et partagés par les vues qui les montrent ; un formulaire sans classe suit la classe de l'objet montré.

---

## 11. Langue de l'interface et textes d'Ortelia

**Une seule langue courante.** L'application ouverte a une langue courante, l'une des `languages` de `app.json`. Elle sert à tout ce qui s'affiche : les libellés de `app.json`, les textes propres à Ortelia et les conventions des valeurs (virgule décimale, noms des mois). Une langue des textes d'Ortelia réglable à part de celle des libellés ferait deux réglages pour une seule interface, sans besoin connu.

**La langue au démarrage est calculée par la présentation, sans lire le système.** C'est la langue choisie par l'utilisateur et enregistrée dans l'état de session, si l'application la propose encore ; sinon la première langue préférée du système qui s'en rapproche (le code entier, puis la langue seule : `fr-CA` donne `fr`) ; sinon la première de `languages`. Seul l'exécutable `ortelia` lit les langues du système (crate `sys-locale`) et les transmet à la présentation : les tests, les captures d'images et les mesures ouvrent les applications sans elles, et ne dépendent pas du poste qui les lance. Une langue venue du système n'est pas enregistrée : l'application suit le système tant que l'utilisateur n'a rien choisi.

**Le changement de langue est une intention**, comme le reste : la présentation recalcule les libellés de chaque vue par les mêmes fonctions qu'à l'ouverture, sans reconstruire la disposition. Le tri, le filtre, les colonnes, les parts des splits, la sélection et l'objet montré ne changent pas ; seul le filtre est refait sur les textes de la nouvelle langue.

**Les textes d'Ortelia sont des messages Fluent**, dans des catalogues inclus dans l'exécutable (dossiers `locales/fr/` et `locales/en/` de `ortelia-presentation`, un fichier par origine : `ui`, `config`, `model`, `data`, `system`), l'équivalent d'un `ResourceBundle` par langue en Java, avec les pluriels de chaque langue. Côté Rust, un enum donne à chaque message son identifiant et ses paramètres typés ; un test vérifie que les deux catalogues ont les mêmes messages, avec les mêmes paramètres, et que chacun se rend sans erreur. Les textes sont en français pour une langue courante française, en anglais pour toute autre. La présentation les rend, et l'interface ne fait que les afficher.

**Le journal reste en anglais.** Rien ne passe des catalogues au journal, à la sortie d'erreur ou à la ligne de commande : le journal écrit le `Display` anglais des erreurs, la fenêtre leur texte traduit.

**Les messages des couches basses sont un identifiant et des paramètres.** Les couches 0 à 2 ne connaissent ni Fluent ni les langues : chaque erreur, avertissement ou diagnostic qui peut s'afficher donne, par le trait `ToUserMessage` de `ortelia-model`, un `UserMessage` : l'identifiant de son message et ses paramètres (texte, nombre, liste, message imbriqué), comme une `MessageSourceResolvable` de Spring. La présentation le rend dans la langue courante, de façon générique, et le rend à nouveau à chaque changement de langue. Le `Display` anglais reste le texte du journal et de la sortie d'erreur, et ne cite jamais une valeur des données ; le message pour l'utilisateur peut citer la valeur fautive, réduite à 40 caractères. Les erreurs JSON des fichiers de configuration sont reconnues par les phrases de serde et serde_json (`JsonError`), les erreurs système par leur genre (`io::ErrorKind`) ; les erreurs qui ne peuvent pas arriver pour une application vérifiée sont des erreurs internes, données dans leur texte anglais. Un test vérifie, sur un exemple de chaque variante, que chaque message existe dans les deux langues avec les mêmes paramètres, et que chaque message des catalogues sert.

**Décisions**

- **D36.** Une seule langue courante pour toute l'application, calculée par la présentation depuis le choix enregistré et les langues du système, que seul l'exécutable lit ; un changement de langue est une intention, qui garde l'état de l'affichage.
- **D37.** Les textes d'Ortelia sont des messages Fluent, dans des catalogues français et anglais inclus dans l'exécutable et vérifiés par des tests, rendus par la présentation ; le journal, la sortie d'erreur et la ligne de commande restent en anglais.
- **D38.** Les messages des couches basses sont un identifiant et des paramètres (`ToUserMessage`), rendus dans la langue courante par la présentation ; les couches basses ne dépendent pas de Fluent, et leur `Display` anglais reste le texte du journal.

---

## 12. Édition dans un formulaire : la copie de travail

*2026-11-29, changement `edition-formulaire`.*

Le formulaire montré à l'incrément 3 devient éditable. Le Document reste seul à modifier le Store (D31) : le formulaire ne l'écrit qu'à Appliquer, en une seule transaction.

**La copie ne retient que les différences.** Le formulaire garde, pour l'objet montré, la liste des valeurs que l'utilisateur a changées, et rien d'autre ; un champ lit d'abord cette liste, puis le Store. Un champ non modifié suit donc la révision du document sans code de plus, et une valeur ramenée à celle de l'objet sort de la liste : les boutons redeviennent grisés. Une copie complète, prise à la sélection, aurait dû être rafraîchie à chaque révision et comparée champ par champ.

**Une saisie en cours, gardée en texte.** Le texte d'un nombre ou d'une date n'est lu qu'au départ du champ (ou à Entrée) ; pendant la frappe, la présentation garde le texte exact du champ qui a le focus, et le rend tel quel à l'interface. Un texte lisible devient une valeur de la copie, un texte illisible est abandonné : la copie ne contient que des valeurs. Le texte d'un champ de texte est la valeur elle-même. La lecture est l'inverse de l'affichage, dans le même motif : on saisit ce qu'on voit.

**Le formulaire diffère sa réaction, pas le broker.** Une sélection reçue alors que la copie est modifiée n'est pas appliquée : le formulaire la garde, et la présentation ouvre la boîte « Modifications non appliquées ». Appliquer ou Abandonner, puis le formulaire montre ce que portait le dernier événement reçu. Le broker reste sans état et livre toujours tout de suite (D33). Une réponse « Rester » aurait demandé de rendre à la table son ancienne sélection, donc de faire renvoyer un événement par un widget qui en reçoit un, ce que le broker interdit.

**L'état de l'affichage reste dans la présentation**, calendrier compris : ouvert ou non, mois montré, semaines du mois, intentions des mois voisins. L'interface dessine et traduit les clics en intentions ; elle ne garde rien d'une image à l'autre, sinon ce qu'egui garde de lui-même (le curseur d'un champ de texte).

**Décisions**

- **D39.** Un formulaire édite une copie de travail de l'objet montré, faite des seules valeurs changées et d'une saisie en cours gardée en texte ; Appliquer l'écrit en une transaction du Document, Annuler l'abandonne. Une sélection reçue avec une copie modifiée attend la réponse de l'utilisateur dans le formulaire, le broker restant sans état.

## 13. Écriture des données : la révision enregistrée de chaque source

*2026-11-29, changement `enregistrement`.*

L'écriture est symétrique de la lecture (§ 9), avec la correspondance identité : l'écrivain JSON (`ortelia-service`) parcourt la branche d'une source dans le Store et l'écrit en flux, sans arbre intermédiaire, avec une clé par attribut ou par référence de contenance, `_type_` en tête quand la classe déclarée a des sous-classes, et les valeurs dans la forme que le lecteur accepte. Le fichier relu donne les mêmes objets et les mêmes valeurs. La mise en page d'origine n'est pas gardée : indentation de deux espaces, une clé par ligne, clés dans l'ordre du modèle, attributs sans valeur et listes vides omis. Le fichier est stable d'un enregistrement à l'autre.

**Rien n'est tronqué.** Le fichier est d'abord écrit à côté, dans un fichier temporaire du même dossier, puis renommé ; un échec laisse le fichier d'origine intact et supprime le fichier temporaire. L'état de session s'écrit par la même fonction.

**La révision enregistrée.** Chaque source chargée retient la révision du Document à laquelle sa branche a été lue ou écrite pour la dernière fois. Elle est modifiée si une transaction suivante touche sa branche : un objet de la branche changé, créé ou supprimé, ou la branche remplacée. Le journal des transactions (D31) suffit : ni drapeau posé par les transactions, ni comparaison au fichier. Une valeur ramenée à sa valeur d'origine compte donc encore. La présentation ne le recalcule que si la révision a changé, ou après une écriture. Une source en échec n'est jamais modifiée, donc jamais écrite : son fichier n'a pas été lu.

**Rien de lu n'est perdu.** Une valeur refusée à la lecture fait échouer toute sa source. Une source chargée a donc dans le Document toutes les valeurs de son fichier, et l'écrire ne perd rien. Ses diagnostics (attributs obligatoires absents) restent vrais après l'écriture.

**La fermeture interceptée.** L'interface annule la fermeture demandée par le système quand l'application a des modifications non enregistrées, et la présentation pose la question (Enregistrer, Ne pas enregistrer, Annuler). Quand la présentation demande de quitter, la fermeture n'est plus annulée.

**Décisions**

- **D40.** Une source s'écrit par la correspondance identité, en flux, par un fichier temporaire renommé. Chaque source retient la révision de sa dernière lecture ou écriture ; elle est modifiée quand le journal du Document montre un changement dans sa branche depuis cette révision. Enregistrer n'écrit que les sources modifiées, jamais une source en échec.

## 14. Arbre et libellé d'un objet

*2026-11-30, changement `arbre`.*

**Le libellé d'un objet.** Un nœud d'arbre nomme un objet par son libellé : la valeur d'un attribut, déclarée par la présentation de sa classe (`label`, ou celle de la super-classe la plus proche qui a une présentation ; règle revue au § 17), mise en forme comme dans une case de table ; sans attribut déclaré, ou quand l'attribut n'a pas de valeur, le libellé de la classe. Le libellé se prépare en une règle par classe, à la création du widget et à chaque changement de langue, pour les seules classes que le widget peut montrer (calculées sur le modèle, depuis la classe de départ, par les références d'enfants et leurs sous-classes concrètes). Le libellé d'un nœud visible est alors une lecture et une mise en forme, sans recherche de libellé : c'est une `Map<EClass, ILabelProvider>` préparée à l'ouverture. Les listes de références et les titres s'en serviront plus tard.

**Les enfants d'un nœud.** Ce sont les objets des références de contenance que déclare la présentation de sa classe (`tree`, dans l'ordre déclaré), ou, sans déclaration, de toutes ses références de contenance, héritées d'abord. Ils sont préparés une fois par classe.

**Les lignes visibles, recalculées à la révision.** L'arbre ne garde ni nœud ni élément par objet, à la différence d'un `TreeViewer` qui crée ses `TreeItem` : il garde l'ensemble des nœuds dépliés, et la liste des lignes visibles (objet, profondeur, présence d'enfants), recalculée par un parcours en profondeur des seuls nœuds dépliés quand la révision du Document ou un pliage change. Le parcours se fait avec une pile explicite, un modèle pouvant être profond. Les objets supprimés quittent les nœuds dépliés et la sélection à la révision suivante. Les libellés ne sont calculés que pour les lignes que l'interface dessine.

**La sélection partagée.** La sélection de l'arbre suit les règles de la table (clic, Ctrl+clic, Maj+clic, flèches), sur les lignes affichées : une seule structure, `RowSelection`, à laquelle chaque widget donne ses lignes par un trait. L'événement envoyé donne les objets dans l'ordre de l'arbre ; un objet reçu n'est gardé que si l'arbre peut le montrer, sans rien déplier.

**Dessiné comme une table d'une colonne.** L'interface dessine l'arbre avec la table d'egui_extras, à une colonne : retrait par profondeur, triangle, libellé. Le TreeTable ajoutera des colonnes à la même table, et des cases à la même présentation, plutôt que de remplacer un widget d'arbre sans colonnes.

**Décisions**

- **D41.** Le libellé d'un objet est la valeur d'un attribut déclaré par la présentation de sa classe, ou à défaut le libellé de la classe ; il est préparé en une règle par classe, à la création du widget et à chaque changement de langue.
- **D42.** Un arbre garde ses nœuds dépliés et la liste de ses lignes visibles, recalculée quand la révision du Document ou un pliage change ; il partage la sélection de la table, et l'interface le dessine comme une table d'une colonne, que le TreeTable complétera.

## 15. Le métamodèle décrit avec lui-même

*2026-11-30, changement `metamodele`.*

**Un fichier de modèle est une donnée.** L'éditeur de modèles (application 2) édite les `*.model.json` comme les données d'une application dont le modèle est le métamodèle (`examples/model-editor/metamodel.model.json`), avec la correspondance identité (§ 9) : une clé du fichier est un attribut ou une référence de contenance de la classe de l'objet, et rien d'autre. Le format et le métamodèle doivent donc accepter exactement les mêmes fichiers.

**Les littéraux en objets.** Un énuméré contient ses littéraux comme des objets `EnumLiteral` qui portent leur nom, à la manière d'Ecore (`EEnum` et `EEnumLiteral`), plutôt qu'une liste de textes : un attribut multivalué demanderait le Store, le lecteur, l'écriture, la table et le formulaire, pour un seul usage. Le format 0.2 des fichiers de modèle écrit donc `"literals": [{ "name": "MARIE" }, …]`. Le Store, la présentation et les libellés ne voient pas la différence : le modèle compilé garde la liste des noms. Le même format retire ce que le métamodèle ne décrivait pas : le type de base d'un énuméré (un littéral est rangé par sa position), une sévérité de contrainte libre (désormais `ERROR`, `WARNING` ou `INFO`).

**Le métamodèle exact, gardé par le schéma.** Les types serde qui lisent les fichiers de modèle sont la référence du format, et le schéma JSON généré (`schemas/model.schema.json`) en est la description lisible. Un test compare le métamodèle compilé au schéma versionné : pour chaque sorte d'objet, mêmes clés que les attributs et références de la classe, hérités compris ; une clé obligatoire a une borne inférieure de 1, une liste est une référence multiple. Une nouvelle sorte d'objet du format doit avoir sa classe. Un format qui évolue sans le métamodèle, ou l'inverse, fait échouer la CI. Les types des valeurs ne sont pas comparés : les références par nom (`superClass`, `type`, `refersTo`) restent des identifiants, vérifiés plus tard.

**Pas de `$schema` dans les fichiers.** Un chemin relatif vers `schemas/` ne vaut plus rien dès que l'application est copiée ou déployée ailleurs, et la clé n'est pas une donnée du métamodèle. `app.json` (format 0.10) et les fichiers de modèle la refusent, comme toute clé inconnue. La validation reste celle qu'Ortelia fait à l'ouverture, avec ses messages traduits ; les schémas ne servent qu'à l'éditeur de texte, qui, dans le dépôt, les associe aux fichiers par leur nom (`.vscode/settings.json` : `app.json`, `*.model.json`).

**Décisions**

- **D43.** Les littéraux d'un énuméré sont des objets contenus (`EnumLiteral`) ; le métamodèle décrit exactement le format des fichiers de modèle, et un test le compare au schéma généré de ces fichiers.
- **D44.** Les fichiers de configuration ne désignent pas leur schéma : la clé `$schema` est refusée, la validation se fait à l'ouverture, et l'éditeur de texte du dépôt associe les schémas aux fichiers par leur nom.

## 16. Actions

*2026-11-30, changement `actions`.*

**Des actions déclarées, citées par les widgets.** Une action est un objet de `app.json`, polymorphe par `_type_` comme les conteneurs de la fenêtre : `Create` (créer un objet d'une classe dans une référence de contenance d'un `owner`) ou `Delete` (supprimer les objets sélectionnés, d'une classe facultative). Elle est déclarée une fois, dans la liste `actions`, avec son libellé (une clé libre) et son raccourci facultatif, puis citée par identifiant dans le bandeau (`toolbar`) d'une table et dans le menu contextuel (`contextMenu`) d'une table ou d'un arbre. La vérification de `ortelia-config` résout les classes et la référence, lit le raccourci dans une forme unique (`Ctrl`, `Shift`, `Alt` dans cet ordre, puis la touche), refuse `Ctrl+S` pris par « Fichier > Enregistrer », et refuse une action qui ne pourrait jamais s'appliquer au widget qui la cite : un `Create` dont la référence n'est pas la liste de la table, ou que l'arbre ne montre pas sous `owner` (même règle des enfants que l'arbre, fonction commune).

**L'applicabilité déduite, avec la cible.** On n'écrit pas de condition : la présentation déduit si une action s'applique de sa définition et de la sélection du widget. Une seule fonction répond à « s'applique-t-elle ? » et « sur quoi ? » : la cible d'un `Create` est l'objet qui tient la liste d'une table, ou l'objet sélectionné seul d'un arbre, d'une sous-classe de `owner`, dont la référence n'est pas pleine (référence simple déjà remplie, ou liste à sa borne supérieure) ; celle d'un `Delete`, les objets sélectionnés, tous de la classe demandée, la racine exclue. Le même calcul grise un bouton du bandeau, masque une entrée du menu, et exécute l'action : un bouton actif fait toujours ce qu'il montre, et un raccourci sans cible ne fait rien. Le menu contextuel est calculé pour la sélection que le clic droit va produire (la ligne seule si elle n'était pas sélectionnée), sans rien modifier : l'interface ne l'attache que s'il n'est pas vide.

**L'exécution par `AppState`.** Exécuter demande le document, la vue qui agit et le broker : c'est une partie de `AppState`, comme l'enregistrement. Rien ne s'exécute pendant une boîte. Une création est une transaction ; la vue sélectionne l'objet créé seul, la table en effaçant son filtre, l'arbre en dépliant le parent, et l'interface défile jusqu'à lui ; la sélection part sur le canal de la vue, et un formulaire avec une copie modifiée ouvre la boîte des modifications non appliquées (§ 12). Une suppression ouvre d'abord une boîte de confirmation, avec les objets figés ; sur la confirmation, la vue calcule l'objet qui prendra la place tant que les objets existent encore (la ligne visible suivante d'une table, sinon la précédente ; le frère suivant dans un arbre, sinon le précédent, sinon l'ancêtre le plus proche), puis une transaction supprime les objets et leur contenu, et la vue sélectionne cet objet. L'interface ne fait que dessiner les entrées et lire les raccourcis quand le widget a le focus, avant Ctrl+S.

**La source vidée par la suppression de l'objet qui la tient.** Supprimer l'objet qui tient la branche d'une source (l'annuaire, par l'arbre) ne laisse aucune trace dans le journal de cette source : son fragment n'a pas changé, il n'est plus atteignable. `AppContext` garde donc, par source, si cet objet était vivant au dernier enregistrement ; s'il est mort depuis, la source est modifiée, et l'enregistrement écrit une branche vide (`[]`).

**Décisions**

- **D45.** Les actions sont déclarées dans `app.json` et citées par les widgets ; leur applicabilité et leur cible sont déduites par la présentation de leur définition et de la sélection, sans condition écrite, et le même calcul dessine et exécute ; l'exécution, avec la confirmation d'une suppression et la sélection qui suit, est faite par `AppState`.
- **D46.** Une source dont l'objet qui tient la branche meurt est modifiée, et s'enregistre vide.

**Menus.** *2026-12-08, changement `menus`.* La barre de menus, le bandeau d'une table et les menus contextuels ont une seule structure d'entrées, polymorphes par `_type_` : `Menu` (un libellé et ses propres entrées, à toute profondeur), `Item` (une action citée par son identifiant), `Separator` et `Languages` (une entrée par langue de l'application). Les entrées sont contenues dans le widget ou dans `window.menu`, les actions restent déclarées une fois et citées. Sans `window.menu`, la barre est celle d'Ortelia, « Fichier » (Enregistrer, Ctrl+S ; Quitter) et « Affichage » (Langue), construite à l'ouverture avec deux actions implicites : barre par défaut et barre déclarée passent par le même code. Deux actions de la fenêtre s'ajoutent à `Create` et `Delete` : `SaveAll` et `Quit`, au libellé et au raccourci facultatifs (textes d'Ortelia par défaut) ; elles s'appliquent sans widget (`SaveAll` quand l'application est modifiée, `Quit` toujours) et leur entrée donne directement l'intention existante, `Save` ou `RequestClose`. La présentation calcule, à chaque image, des nœuds de menu (`MenuNode`) : libellés dans la langue courante, entrée active ou non, intention d'un clic. Ce qui ne s'applique pas est grisé dans la barre et le bandeau (un sous-menu dont aucune entrée ne peut être choisie aussi), omis d'un menu contextuel (un sous-menu vidé disparaît, puis les séparateurs en tête, en fin ou doublés). L'interface dessine les nœuds par une seule fonction récursive. Les raccourcis des actions d'un widget agissent quand il a le focus ; ceux des actions de la fenêtre, citées par une entrée, agissent partout, lus d'abord et exactement (sans Maj ni Alt en trop, donc sans prendre une combinaison d'une vue) ; pendant la saisie dans un champ, seuls ceux qui ont Ctrl ou Alt agissent, et la vérification refuse qu'une action de la fenêtre partage son raccourci avec une autre action.

- **D78.** Les entrées de menu sont une enum contenue (`Menu`, `Item`, `Separator`, `Languages`), récursive par la liste des entrées d'un `Menu` ; un `Item` cite une action déclarée. `toolbar`, `contextMenu` et `window.menu` en sont des listes (`app.json` au format 0.17).
- **D79.** `SaveAll` et `Quit` sont des actions de la fenêtre, sans widget : libellé et raccourci facultatifs, intention `Save` ou `RequestClose` portée par leur entrée ; `Intent::Action` reste réservé aux actions d'un widget.
- **D80.** La vérification parcourt les entrées récursivement : action inconnue ou citée deux fois dans une même liste, menu vide, langues au premier niveau d'un widget, et dans la barre une entrée du premier niveau qui n'est pas un `Menu` ou une action d'un widget sont refusés. Le raccourci d'une action de la fenêtre est unique parmi toutes les actions, la barre par défaut comptant comme un `SaveAll` de Ctrl+S.
- **D81.** Un seul modèle de menu dans la présentation (`MenuNode`) pour la barre, le bandeau et les menus contextuels, construit par une fonction récursive en mode gris ou élagué ; les libellés des actions citées et des menus déclarés sont cherchés à l'ouverture et au changement de langue, une clé manquante montrée `#clé#`. Pendant une boîte, aucune entrée de la barre n'est active.
- **D82.** Les raccourcis des actions de la fenêtre sont lus d'abord, partout, exactement (ni Maj ni Alt en trop), puis ceux de la vue focalisée ; dans un champ de saisie, seuls ceux qui ont Ctrl ou Alt agissent.
- **D83.** L'interface dessine les nœuds par une seule fonction récursive : un `Menu` est un `menu_button` d'egui, sous-menu dans un menu et bouton déroulant dans le bandeau.

## 17. Présentation d'une classe

*2026-12-02, changement `libelles-et-descripteurs`.*

**Chaque section héritée séparément.** La présentation d'une classe déclare des sections indépendantes : le libellé (`label`), la table (`table`), le formulaire (`form`) et l'arbre (`tree`). Chacune est prise à la classe la plus proche qui la déclare : la classe elle-même, puis ses classes mères, de la plus proche à la plus lointaine. Une présentation qui ne déclare pas une section ne masque pas celle d'une classe plus haute : la présentation d'un énuméré qui ne déclare que ses enfants dans l'arbre garde le libellé déclaré pour sa classe mère. Jusqu'ici (§ 14), la présentation de la classe la plus proche qui en avait une s'appliquait en bloc. La règle est écrite une fois, dans `ortelia-config` (`CheckedApp::label_of`, `table_of`, `form_of`, `tree_children`), et sert aussi à la vérification des actions d'un arbre ; la présentation l'appelle à la création des widgets et au changement de langue, jamais à chaque image. Aucune présentation « résolue » n'est précalculée par classe : la recherche est rare, et il faudrait aussi fusionner les descripteurs attribut par attribut.

**Le gabarit d'un libellé.** Le libellé d'une présentation déclare soit un attribut (`path`), soit un gabarit (`text`) : une clé de `labels` dont le texte cite des attributs entre accolades, `Package : {name}` en français et `Package: {name}` en anglais ; `{{` et `}}` écrivent une accolade. Deux clés facultatives, dont la vérification exige exactement une, plutôt qu'un enum serde sans étiquette : son erreur ne dirait ni la classe ni la clé, et la forme du fichier ne serait plus descriptible par le métamodèle, qui ne connaît le polymorphisme que par `_type_`. Le gabarit est analysé et vérifié à l'ouverture, dans chaque langue où sa clé a un texte (module `template` de `ortelia-config`) : un attribut inconnu ou booléen, une accolade seule, un nom vide sont des erreurs de configuration, vues dès l'ouverture et non au passage à l'anglais en cours de session. La présentation reçoit, par langue, une suite de textes et d'attributs ; en mode run, un libellé n'est qu'une concaténation de valeurs mises en forme comme dans une case de table. Un attribut sans valeur donne un texte vide, les espaces de début et de fin sont enlevées, et si le gabarit cite des attributs dont aucun n'a de valeur, le libellé est celui de la classe. Sans texte dans la langue courante, le libellé est `#clé#`, et la clé est signalée comme manquante. La clé d'un gabarit est une clé libre, jamais signalée comme ne désignant rien.

**Les descripteurs de propriété.** La section `features` d'une présentation décrit des attributs de sa classe, à la manière des descripteurs de propriété d'EMF.Edit. Une entrée déclare si le champ de l'attribut est modifiable (`editable`, vrai par défaut) et des valeurs stockées montrées par un texte (`values` : une valeur et une clé de libellé, `-1` montré `*`), pour un entier, un décimal, une date ou une date-heure. Pour une classe et un attribut, le descripteur est l'entrée de la classe la plus proche qui décrit cet attribut, prise en entier : l'héritage se fait attribut par attribut, et non section par section (`CheckedApp::feature_of`). Une vue qui déclare sa classe, une table ou un formulaire de classe déclarée, prend les descripteurs de cette classe pour tous les objets qu'elle montre, sous-classes comprises, comme elle prend déjà les libellés de leurs attributs : les formats sont construits une fois par colonne ou par champ, et non par objet ; un libellé d'objet et un formulaire sans classe prennent ceux de la classe réelle de l'objet. Les valeurs s'écrivent dans la forme des fichiers de données, lue par la fonction du constructeur (`parse_canonical`, module `value` de `ortelia-model`) : une seule définition de la forme canonique, que les conditions et les valeurs par défaut reprendront. La vérification refuse une valeur illisible ou citée deux fois, et deux valeurs de même texte dans une langue (espaces de bord et casse ignorées), dont la saisie serait ambiguë ; elle n'exige pas qu'un texte ne se lise pas comme une valeur, car la lecture des nombres et des dates dépend des conventions de la langue, connues de la présentation seule. Les textes des valeurs passent par le format des valeurs de la présentation (`ValueFormat`), rempli là où il est construit : une cellule, un champ du formulaire et un libellé montrent le texte, la saisie de ce texte donne la valeur, le filtre d'une table trouve le texte montré, et le tri ordonne toujours les valeurs stockées. Un champ non modifiable est désactivé dans tout formulaire de la classe, déclaré ou déduit, et la copie de travail ignore toute intention qui le vise. Les clés des textes des valeurs sont libres.

**Décisions**

- **D47.** Chaque section de la présentation d'une classe (libellé, table, formulaire, arbre) est prise à la classe la plus proche qui la déclare, la classe elle-même puis ses classes mères ; la règle est écrite une fois dans `ortelia-config`. Un libellé désigne un attribut ou un gabarit, vérifié à l'ouverture dans chaque langue et rendu en mode run par simple concaténation. Les descripteurs de propriété sont hérités attribut par attribut ; ils rendent un champ non modifiable et montrent des valeurs par un texte, à l'affichage comme à la saisie, par le format des valeurs.

## 18. Icônes et conditions

*2026-12-02, changement `icones`.*

**Des fichiers SVG lus à l'ouverture.** Les icônes d'une application sont déclarées dans `app.json` (liste `icons` : un identifiant et un fichier SVG relatif au dossier de `app.json`) et citées par les présentations. `ortelia-config` vérifie les identifiants (doublon, icône inconnue, icône jamais citée signalée par un avertissement) ; `ortelia-service` lit chaque fichier après la vérification et l'analyse avec usvg (sans polices : un `<text>` est ignoré), pour refuser à l'ouverture un fichier absent ou un SVG illisible, comme une erreur de configuration, avec les erreurs de toutes les icônes rassemblées. Les octets lus sont gardés par `AppContext` et partagés (`Arc<[u8]>`) : l'interface ne lit jamais de fichier. `ortelia-ui-egui` les enregistre auprès d'egui à sa première image (`ctx.include_bytes`, URI `bytes://ortelia/icon/<indice>.svg`) et les trame par le chargeur SVG d'egui_extras (resvg, même version que usvg), synchrone quand les octets sont en mémoire : l'icône paraît dès la première image, et les captures restent déterministes. Le SVG est tramé à la résolution de l'écran, net à toute échelle (`docs/essais/icones.md`). Le SVG plutôt que le PNG : un seul fichier par icône, quelle que soit l'échelle.

*Depuis le changement `conditions-etendues`, les conditions sont dans `ortelia-model` et ont de nouvelles formes : voir § 21.*

**Des conditions structurées.** Une règle d'icône ou une décoration porte une condition, objet de `app.json` polymorphe par `_type_` : `Compare` (un attribut, un opérateur `EQ`, `NE`, `LT`, `LE`, `GT` ou `GE`, et une valeur écrite dans la forme des fichiers de données, lue par `parse_canonical`), `IsSet` (un attribut a une valeur), `And` et `Or` (une liste non vide) et `Not`. Pas de langage d'expressions : la forme reste descriptible par le métamodèle et vérifiable champ par champ, et `ortelia-expr` reste libre pour les calculs. `ortelia-config` vérifie chaque condition contre la classe de la présentation (attribut inconnu, valeur illisible pour le type, ordre sur un type non ordonné : seuls les nombres et les dates sont ordonnés) et la donne résolue (`CheckedCondition`) ; `ortelia-presentation` l'évalue sur un objet (module `condition`), en lisant le Store, sans recherche de nom ni allocation. Un attribut sans valeur ne satisfait aucune comparaison. Les mêmes conditions serviront aux champs visibles ou modifiables, aux filtres et aux styles.

**L'icône d'un objet, préparée par classe.** La section `icon` d'une présentation déclare une icône par défaut, des règles (la première vraie remplace l'icône par défaut) et des décorations (une petite icône dans un coin pour chaque condition vraie). Elle est héritée comme les autres sections (§ 17), en entier. La présentation prépare la section de chaque classe montrée une fois, à la création du widget (module `object_icon`, comme `object_label`), puis calcule l'icône d'une ligne visible à la lecture, avec les valeurs de la révision courante : rien à refaire au changement de langue. L'arbre la fournit par ligne (`TreeRef::icon`), le bandeau du formulaire pour l'objet montré ; l'interface dessine l'icône (16 points) et ses décorations dans leur coin, sans rien calculer. La table n'a pas d'icônes pour l'instant.

**Décisions**

- **D48.** Les icônes sont des fichiers SVG déclarés dans `app.json`, lus et validés par `ortelia-service` à l'ouverture (absent ou illisible : erreur de configuration), tramés par egui_extras dans `ortelia-ui-egui`. Les conditions sont des objets structurés polymorphes par `_type_`, vérifiés par `ortelia-config` contre la classe et évalués par `ortelia-presentation` ; depuis le changement `conditions-etendues`, elles sont définies, vérifiées et évaluées par `ortelia-model` (§ 21, D62). L'icône d'un objet (règles et décorations) est préparée par classe à la création du widget, comme le libellé, et calculée à la lecture des lignes visibles.

## 19. Références non contenantes et sources en lecture seule

*2026-12-06, changement `references-non-contenantes`.*

**Une référence qui désigne sans contenir.** Une référence d'un fichier de modèle (format 0.3) déclare si elle contient ses objets (`containment`, vrai par défaut, pour ne réécrire aucun modèle existant). Une référence non contenante désigne des objets de sa classe cible, ou de ses sous-classes, par la valeur de leur attribut identifiant (`identifier`), comme un `EReference` d'Ecore sans `containment` désigne un objet par son URI. La compilation exige que la cible ait exactement un identifiant, hérités compris, stocké comme un texte. La clé `refersTo` d'un attribut disparaît : les références par nom du métamodèle (super-classe, type d'un attribut ou d'une référence, type de base d'un type de donnée) sont désormais de vraies références, et non plus des identifiants vérifiés plus tard (§ 15).

**Liens et références non résolues dans le Store.** Le Store garde une référence non contenante simple dans une case de son objet : rien, un lien vers l'objet désigné, ou une référence **non résolue**, qui garde l'identifiant lu dans l'arène des textes. Une liste est une suite de liens et de références non résolues, dans une table à part. Les cases restent de 16 octets. Un lien ne contient pas sa cible : les parcours de l'arbre de contenance (enfants, conteneur, sous-arbre) l'ignorent, et une opération de contenance sur une référence non contenante est une erreur de programmation, comme un `ClassCastException`, que la configuration rend impossible.

**La résolution à l'ouverture, hors du journal.** La lecture garde les identifiants ; `AppContext::open` les résout une fois, après la dernière source (`Document::resolve_links`), par un index des identifiants des objets des classes désignées. Un identifiant porté par un seul objet donne un lien ; aucun ou plusieurs, une référence non résolue, signalée par la validation (§ 20). C'est une écriture du Store hors d'une transaction : le texte écrit ne change pas, aucune source n'est modifiée. Un modèle sans référence non contenante ne paie rien. Depuis le changement `validation`, une référence non résolue l'est aussi de nouveau à la fin de chaque transaction (§ 20). Le journal ne cite jamais un identifiant lu, seulement la source, le chemin, les classes et des compteurs.

**La suppression d'une cible.** Supprimer un objet désigné change ses liens en références non résolues qui gardent son identifiant : l'objet qui portait la référence reste, et le fichier enregistré garde le même texte. Le parcours ne se fait que si une classe supprimée peut être désignée : supprimer des personnes ne coûte rien de plus.

**Écrire par l'identifiant actuel.** L'écriture donne à un lien l'identifiant actuel de sa cible : renommer une classe renomme toutes les références qui la désignent, dans les libellés comme dans les fichiers. Changer un identifiant rend donc modifiées toutes les sources qui contiennent un lien vers l'objet.

**Montrer une référence.** La configuration résout un chemin montré (libellé, gabarit, colonne, champ, condition `IsSet`) en un attribut ou une référence non contenante ; les chemins de branche (cibles, données, enfants d'arbre, `Create`) refusent une référence non contenante. La présentation montre l'identifiant de la cible, ou celui que garde une référence non résolue, joints par `, ` pour une liste ; une colonne les trie et les filtre comme des textes. Le champ d'une référence multiple est un champ de texte désactivé ; celui d'une référence simple est une liste des cibles (changement `choix-reference`, voir plus bas).

**Les sources en lecture seule.** Une source déclarée `readOnly` est lue et désignée comme les autres, jamais écrite ni comptée parmi les sources modifiées. `AppContext` dit si un objet est dans sa branche, s'il la tient, ou s'il est l'objet d'une source dont la cible est une référence simple. La présentation s'en sert pour désactiver les champs de ces objets (la copie de travail ignore toute intention qui les vise) et pour l'applicabilité des actions : ni création dans la branche, ni suppression d'un objet de la branche, de l'objet qui la tient, ou de l'objet d'une source simple. L'éditeur de modèles lit ainsi les types de base (`base-types.json`) comme des objets `BaseType` que le type d'un attribut désigne, sous la racine `Workspace` de `editor.model.json`.

**Choisir une cible** (*changement `choix-reference`*). Le champ d'une référence non contenante simple est par défaut une liste déroulante (`ComboBox`) ; `TextField` y reste accepté, pour un texte non modifiable, et une référence multiple n'accepte que `TextField`. Le format de `app.json` ne change pas. Les candidats sont calculés par la présentation, et seulement pendant que la liste est ouverte : les objets vivants de la classe cible et de ses sous-classes, toutes sources confondues, dans l'ordre du document (parcours en profondeur des contenances depuis la racine), avec l'icône et le libellé de l'arbre. Ils sont précédés d'une entrée vide si la référence est facultative, et de l'identifiant d'une référence non résolue, marqué « (introuvable) ». Aucun candidat n'est écarté : les cycles d'héritage seront signalés par la validation. La copie de travail du formulaire (§ 12) garde aussi les cibles choisies ; Appliquer les écrit dans la même transaction que les valeurs. Le journal reçoit un **changement de lien** (`Change::Linked` : l'objet, la référence, l'ancien et le nouveau lien, chacun un objet, l'identifiant gardé d'une référence non résolue, ou rien), distinct d'un changement de valeur, car un lien n'est pas une valeur typée. Une cible supprimée, ou d'une autre classe, est refusée. Changer un lien ne rend modifiée que la source de l'objet : aucun identifiant ne change.

**Supprimer un objet désigné** (*changement `suppression-designee`*). Avant d'ouvrir la boîte de confirmation d'une suppression, la présentation demande au Store les références non contenantes qui désignent l'un des objets à supprimer ou l'un de leurs descendants, portées par des objets qui restent (`Store::referrers`). Le Store ne tient pas d'index d'une cible vers ses références : un parcours du document, dans son ordre, suffit pour cet usage rare, et il ne se fait que si le modèle a des références non contenantes et qu'un objet supprimé peut être désigné (l'annuaire n'en paie rien). Sans référence trouvée, la boîte ne change pas. Sinon, elle les nomme (libellé de l'objet et de la propriété, dix au plus) et propose trois réponses : **vider les références**, **garder les identifiants**, ou annuler. Vider se fait dans la transaction de la suppression, avant elle : une référence simple est vidée (`Change::Linked`), et chaque entrée d'une liste qui désigne un objet supprimé est retirée (`Change::Unlinked`, de la dernière position à la première, pour que chaque position enregistrée soit celle de la liste au moment du retrait). Les sources des objets qui désignaient deviennent donc modifiées. Garder laisse la suppression rendre les références non résolues, hors du journal, comme avant. Une référence portée par un objet d'une source en lecture seule n'est jamais vidée : elle devient non résolue, quelle que soit la réponse. Une suppression hors de la boîte (remplacement d'une branche par une source) rend toujours les références non résolues.

**Décisions**

- **D49.** Une référence non contenante est gardée dans le Store comme un lien ou comme une référence non résolue qui garde l'identifiant lu ; elle est résolue une fois à l'ouverture, hors du journal, et la suppression d'une cible change ses liens en références non résolues. L'écriture donne l'identifiant actuel de la cible.
- **D50.** Une source peut être en lecture seule : lue et désignée comme les autres, jamais écrite ; ses objets ne sont ni modifiés, ni créés, ni supprimés depuis l'interface.
- **D51.** Une référence simple se choisit dans une liste dont la présentation calcule les candidats à la demande, dans l'ordre du document ; le changement d'un lien est une transaction du Document, enregistrée dans le journal comme un changement de lien.
- **D52.** Supprimer un objet désigné nomme dans la boîte de confirmation les références qui le désignent, trouvées par un parcours du document, et laisse l'utilisateur les vider, dans la transaction de la suppression et dans le journal, ou les garder non résolues ; une référence d'une source en lecture seule n'est jamais vidée.

## 20. Validation

*2026-12-07, changement `validation`.*

**Des règles déduites du modèle, dans la couche 0.** La validation signale ce qui, dans un document, ne respecte pas son modèle : une valeur obligatoire absente ou une référence qui a moins d'éléments que sa borne inférieure, une valeur hors d'une facette de son type de donnée (motif, `min`, `max`, `minLength`, `maxLength`, en caractères), un identifiant porté par plusieurs objets qu'une même référence non contenante peut désigner, une référence non contenante non résolue. Les règles ne lisent que le modèle et le Store : elles sont dans `ortelia-model` (module `validation`), et pourront servir hors de l'interface. Un **problème** donne son objet, sa propriété, sa position dans une liste, son genre de règle et sa sévérité (`ERROR` pour toutes les règles intégrées ; l'énuméré `Severity` des contraintes) ; son message passe par un identifiant et des paramètres (D38), rendu dans la langue courante à l'affichage. Il ne cite jamais la valeur fautive : le journal reste sans donnée, et le cadre est sur le champ qui la montre. Les problèmes sont rangés dans l'ordre du document, que donne un seul parcours en profondeur depuis la racine, sans tri ; un index des identifiants désignables est construit une fois par validation, seulement si le modèle a des références non contenantes.

**Les facettes, compilées par attribut.** La compilation du modèle donne à un attribut les facettes de son type de donnée (jusqu'à D106, elle fusionnait celles d'une chaîne de types de donnée), dans une `Facets` partagée par `Arc` entre les attributs d'un même type (un `std::shared_ptr<const Facets>`). Les motifs sont compilés une fois, par la crate `regex`, dont la recherche est en temps linéaire : un motif écrit par l'utilisateur ne peut pas bloquer l'interface. Un motif invalide est une erreur du modèle. Comme `pattern` de JSON Schema, un motif cherche une correspondance n'importe où dans le texte : celui qui veut tout le texte s'ancre (`^…$`).

**La copie de travail validée.** Les règles propres à un objet (valeur obligatoire, facettes) s'évaluent aussi sur la copie de travail d'un formulaire (§ 12), avec les valeurs qu'Appliquer écrirait (`validate_object`). Le formulaire montre donc, pour l'objet montré, les problèmes de sa copie pour ces règles, et ceux du document pour les autres (identifiant en double, référence non résolue, sauf si la copie a choisi une autre cible). Un texte en cours de frappe dans un nombre ou une date n'est pas encore une valeur : il ne compte pas. Ce calcul porte sur un objet, une douzaine de propriétés : il est refait à chaque image, sans cache.

**Une résolution à la fin de chaque transaction.** Le Store tient le nombre de ses références non résolues. À la fin d'une transaction qui a changé quelque chose, s'il n'est pas nul, le Document résout de nouveau, hors du journal, comme à l'ouverture (§ 19) : une cible créée, recréée après une suppression qui a gardé les identifiants, ou renommée pour lever une ambiguïté, est désignée sans rouvrir l'application, et le fichier écrit ne change pas. Un lien déjà résolu n'est jamais changé. Pendant l'ouverture, cette résolution est suspendue : `AppContext::open` résout une seule fois, après la dernière source, car une résolution après chaque source désignerait l'objet d'une première source alors qu'une source lue ensuite porte le même identifiant, et l'ambiguïté ne serait plus vue.

**La fin des diagnostics de lecture.** La lecture ne produit plus de diagnostic : un attribut obligatoire absent est gardé tel quel, une référence introuvable ou ambiguë reste non résolue, et la validation les signale, à jour à chaque révision, alors que les diagnostics restaient figés dans la barre des avertissements après leur correction. Les avertissements ne comptent plus que la configuration et les libellés manquants. Le journal de l'ouverture donne le nombre de références non résolues, jamais leurs identifiants.

**Un cache par révision dans la présentation.** `ortelia-presentation` valide le document à l'ouverture, puis après chaque intention si la révision a changé (module `validation`, `ValidationState`) : une révision ne change qu'à Appliquer, à une création, à une suppression ou à une intégration, jamais pendant la frappe. Les problèmes d'un objet sont contigus, ce qui donne leur tranche par objet ; les objets qui ont une erreur sont marqués avec leurs conteneurs jusqu'à la racine, en s'arrêtant au premier déjà marqué. Un changement de langue ne revalide rien. La barre d'état donne le nombre d'erreurs après celui des avertissements ; un clic ouvre la boîte « Erreurs de validation » (objet, propriété et message, cent lignes au plus). Le bandeau d'un formulaire donne le nombre de problèmes de l'objet montré et leur liste ; son icône porte la marque d'erreur quand le document a une erreur sur l'objet. Un champ donne les problèmes de sa propriété et leur sévérité la plus grave ; une ligne de l'arbre dit si son objet ou un descendant, replié ou non, a une erreur. Mesure sur 100 000 personnes : la validation prend environ 7 ms.

**Le dessin.** `ortelia-ui-egui` ne calcule rien : il encadre un champ de la couleur de sa sévérité (`error_fg_color` du thème pour une erreur) et met la liste de ses problèmes en infobulle, qui est aussi sa description pour l'accessibilité ; il peint la marque d'erreur, une icône SVG propre à Ortelia incluse dans l'exécutable, au coin bas gauche de l'icône d'une ligne de l'arbre ou du bandeau, par-dessus les décorations de l'application.

**Décisions**

- **D53.** Les règles de la validation sont dans `ortelia-model` (module `validation`) ; un problème donne son objet, sa propriété, sa position, son genre et sa sévérité, et un message par identifiant et paramètres, sans valeur des données.
- **D54.** La validation d'un document est un parcours en profondeur depuis la racine, qui donne les problèmes dans l'ordre du document, avec un index des identifiants désignables construit une fois.
- **D55.** Les facettes des types de donnée sont gardées par attribut, les motifs compilés une fois par la crate `regex` ; un motif invalide est une erreur du modèle. (Leur fusion le long d'une chaîne de types de donnée a disparu avec D106.)
- **D56.** Les règles propres à un objet s'évaluent aussi sur la copie de travail d'un formulaire ; les règles globales restent calculées sur le document.
- **D57.** Le Document résout de nouveau les références non résolues à la fin de chaque transaction, hors du journal, si le Store en compte ; cette résolution est suspendue pendant l'ouverture, qui résout une fois après la dernière source.
- **D58.** La présentation garde les problèmes de la révision courante, avec leur tranche par objet et les objets marqués avec leurs conteneurs, et ne revalide qu'à une nouvelle révision.
- **D59.** La barre d'état, sa boîte, le bandeau, les champs et l'arbre montrent les problèmes, rendus dans la langue courante à l'affichage.
- **D60.** L'interface encadre un champ en erreur et peint une marque d'erreur propre à Ortelia sur l'icône d'une ligne de l'arbre et du bandeau.
- **D61.** La validation est mesurée par `table-bench` sur 100 000 personnes, sous 200 ms.

## 21. Conditions étendues

*2026-12-07, changement `conditions-etendues`.*

**Les conditions dans le modèle.** Les contraintes des fichiers de modèle (changement `contraintes`) seront des conditions, que la validation (§ 20) évaluera. Les conditions passent donc de `ortelia-config` (définition et vérification) et de `ortelia-presentation` (évaluation) à un module `condition` de `ortelia-model`, en trois parties : les définitions lues par serde (`condition/file.rs`, avec la dérivation `JsonSchema` derrière la feature `json-schema`, comme `metamodel::file`), la vérification contre une classe (`check_condition`) et l'évaluation sur un objet (`holds`). `ortelia-config` réexporte les définitions pour `app.json` et vérifie les conditions des règles d'icône par le modèle ; `ortelia-presentation` évalue l'icône d'un objet par le modèle. `is_ordered` et `parse_storable` passent dans `ortelia-model::value`, à côté de `parse_canonical`. Une crate à part, de couche 0 bis, a été écartée : une couche de plus dans la table de `xtask` pour quelques centaines de lignes qui ont besoin du Store et du métamodèle.

**Des chemins à travers les références.** Le `path` d'un `Compare`, d'un `IsSet`, d'un `CompareAttributes` ou d'un `InstanceOf` peut suivre des références simples, contenantes ou non, séparées par des points (`superClass.abstract`, `type.name`). La vérification résout chaque maillon dans la classe atteinte par le précédent et garde un chemin résolu (`Target` : les références suivies, puis la propriété lue, `Feature` de la validation). Une référence multiple est refusée avant le dernier maillon : aucune contrainte prévue ne demande « un des » ou « tous les ». À l'évaluation, un maillon vide ou non résolu rend le chemin sans valeur, et la condition qui le lit fausse ; une référence contenante simple donne son unique enfant. Un chemin d'un seul maillon se vérifie et s'évalue comme avant.

**Quatre nouvelles conditions.** `CompareAttributes` compare deux attributs de même type (un ordre ne compare que des nombres ou des dates), et est fausse si l'un n'a pas de valeur. `InstanceOf` teste la classe de l'objet, ou de celui que désigne un chemin, sous-classes comprises (le test d'héritage en temps constant du métamodèle). `Unique` est vraie si aucun voisin n'a la même valeur d'un attribut : les voisins sont les autres enfants du conteneur dans les références nommées par `among`, ou dans celle qui contient l'objet. Elle garde des noms et non des identifiants, car les voisins peuvent être de classes sans ancêtre commun (une classe et un énuméré), dont les attributs `name` sont des identifiants différents ; le nom est cherché dans la classe de chaque voisin à l'évaluation. Chaque nom de `among` doit être une référence contenante d'une classe qui peut contenir un objet de la classe de la condition. `Cycle` suit un chemin de référence en référence et est vraie s'il revient à l'objet ; le parcours s'arrête sur un maillon vide ou non résolu, ou sur un objet déjà atteint, et finit donc toujours. La vérification refuse un cycle impossible, dont la classe cible n'est liée à celle de la condition par aucun héritage. `Unique` coûte un parcours des voisins à chaque évaluation : les règles d'icône n'évaluent que les lignes dessinées, et le changement `contraintes` mesurera s'il faut un index pendant la validation du document.

**La copie de travail.** L'évaluation reçoit la copie de travail d'un formulaire (`Edits`, § 20) : seul l'objet de départ est lu à travers elle (une valeur changée, une cible choisie, y compris pour le premier pas d'un chemin) ; les objets atteints par un chemin et les voisins sont lus dans le document. Les règles d'icône passent une copie vide. `Edits` gagne deux méthodes, `value` et `link`, dont `validate_object` se sert aussi.

**Les erreurs, données par le modèle.** La vérification donne des erreurs situées (`ConditionError` : l'endroit dans la condition, `icon.rules[0].when.conditions[1]`, et ce qui est fautif, avec la classe atteinte pour un maillon inconnu). Leur message passe par un identifiant et des paramètres (D38), dans le catalogue `model.ftl`. `ConfigError` remplace ses cinq erreurs de condition par une seule, qui cite la présentation et l'endroit et imbrique le message du modèle ; les contraintes feront de même pour les erreurs d'un fichier de modèle.

**Format 0.15.** Les nouvelles conditions et les chemins changent ce qu'accepte `app.json`, qui passe au format 0.15, sans migration ; les fichiers de modèle ne changent pas encore. L'éditeur de modèles décore une référence dont le type est une classe abstraite (`type.abstract`), par l'icône de la classe abstraite, dans le coin haut droit.

**Décisions**

- **D62.** Les conditions sont définies, vérifiées et évaluées par `ortelia-model` (module `condition`) ; la configuration et la présentation l'appellent.
- **D63.** Une condition vérifiée garde ses chemins résolus en identifiants (références simples suivies, puis attribut ou référence non contenante), sauf `Unique`, qui garde des noms d'attribut et de références.
- **D64.** L'évaluation lit l'objet de départ à travers la copie de travail quand on lui en donne une, et tout autre objet dans le document ; un maillon vide ou non résolu rend un chemin sans valeur.
- **D65.** Les erreurs de vérification sont données par le modèle, situées dans la condition, et reprises par la configuration sous une seule erreur qui cite la présentation.
- **D66.** `app.json` passe au format 0.15, sans migration.
- **D67.** Aucune nouvelle bibliothèque : serde et schemars, déjà employés par les définitions des conditions et du métamodèle.

## 22. Contraintes

*2026-12-08, changement `contraintes`.*

**Des contraintes déclarées dans le modèle.** Une classe d'un fichier de modèle déclare ses contraintes : un nom, une condition contenue (`condition`, § 21), une sévérité (`ERROR` par défaut, `WARNING` ou `INFO`), une clé de message facultative et, jusqu'au format 0.6 (§ 28), une propriété facultative (`feature`) dont le champ montrait le problème. Les fichiers de modèle passent au format 0.4, sans migration : la condition remplace l'ancienne `expression`, qu'aucun code ne lisait. Les objets de tout le modèle sont décrits par le métamodèle, conditions comprises : `Condition` abstraite, une classe par genre, `Among` pour les références de voisinage d'un `Unique`, et l'énuméré `CompareOp`. `among` devient pour cela une liste d'objets (`{ "reference": "classes" }`) plutôt qu'une liste de textes, car le métamodèle n'a pas d'attribut multivalué ; `app.json`, qui l'emploie dans les règles d'icône, passe au format 0.16.

**Compilées une fois, avec le modèle.** Une contrainte se vérifie contre sa classe comme une condition d'icône, mais par le modèle lui-même, dans une dernière passe de la compilation, quand les classes et leurs propriétés sont connues : un chemin inconnu, une propriété `feature` qui n'est pas de la classe, ou deux contraintes de même nom pour une classe (les siennes et celles qu'elle hérite) sont des erreurs du modèle, situées dans le fichier de la classe, qui citent la classe, la contrainte et l'endroit dans la condition. Le modèle garde la liste des contraintes qui s'appliquent à chaque classe, celles de ses ancêtres d'abord, préparée une fois comme une table de méthodes virtuelles en C++ (`Model::constraints_of`). Une contrainte qui contient un `Unique` est dite globale : elle lit les voisins de l'objet.

**Le problème d'une contrainte.** La validation (§ 20) évalue, pour chaque objet, les contraintes de sa classe après les règles intégrées. Un problème a désormais une sévérité, celle de sa contrainte (`ERROR` pour les règles intégrées), et une propriété facultative : sans `feature`, il porte sur l'objet seul et aucun champ ne le montre. Il garde le nom de la contrainte et sa clé de message, pour être rendu sans le modèle. La copie de travail d'un formulaire est validée aussi pour les contraintes non globales ; une contrainte globale (un nom de package en double) n'apparaît qu'après Appliquer, comme un identifiant en double.

**`Unique` compté une fois par conteneur.** Évaluer `Unique` objet par objet parcourrait les voisins à chaque fois : un package de *n* classes coûterait *n²*. La validation passe donc par un évaluateur (`condition::Evaluator`) qui, au premier `Unique` d'un conteneur, compte une fois les valeurs de ses voisins dans une table (un `HashMap<String, Integer>` de comptage en Java), puis répond par une recherche. Une valeur sert de clé par elle-même, un flottant par ses bits, ce qui donne exactement l'égalité du document. L'évaluateur ne vit que le temps d'une validation ; `holds`, pour une icône ou un formulaire, évalue sans table : il parcourt les voisins et s'arrête au premier de même valeur.

**Les contraintes du métamodèle.** Le métamodèle déclare les règles que la compilation imposait déjà aux fichiers, pour que l'éditeur de modèles les signale avant l'ouverture : bornes cohérentes (`bornes`), pas de cycle d'héritage (`cycleHeritage`), nom unique d'un package parmi ses voisins (`packageUnique`), et, en avertissement, un attribut identifiant obligatoire (`identifiantObligatoire`). Le nom en double d'une classe, d'un énuméré ou d'un type de donnée n'a pas de contrainte : ces noms sont des identifiants que désignent des références non contenantes, et la règle intégrée de l'identifiant en double le signale déjà dans tout le document, comme la compilation. Une contrainte qui le redirait donnerait deux problèmes pour une faute. Les conditions ne lisent pas les valeurs par défaut : une borne absente est écrite comme telle dans la condition.

**Messages : des libellés de l'application.** Le message d'une contrainte est une clé des libellés de `app.json`, rendue dans la langue courante : le modèle reste neutre, et l'application qui l'utilise choisit ses mots. La configuration compte ces clés parmi les clés libres ; la présentation les cherche à l'ouverture et à chaque changement de langue, pour qu'un libellé manquant soit signalé tout de suite, et non au premier problème. Sans message, le texte d'Ortelia cite le nom de la contrainte.

**Trois sévérités affichées.** La présentation marque chaque objet et ses conteneurs de la sévérité la plus grave de sa branche, en remontant tant que la sévérité gardée est moins grave. La barre d'état et le bandeau donnent un nombre par sévérité présente (`✖ 1 erreur · ⚠ 2 avertissements`) ; la boîte devient « Problèmes de validation », chaque ligne commence par le symbole de sa sévérité, et le bouton des avertissements de la configuration devient « avertissements de configuration », pour ne pas se confondre avec eux. L'interface peint la marque de la sévérité (erreur, avertissement, information : trois icônes propres à Ortelia), encadre un champ et colore les nombres du bandeau dans la couleur du thème de la plus grave.

**Décisions**

- **D68.** Les contraintes sont compilées et vérifiées par le modèle, dans une dernière passe ; le modèle garde la liste des contraintes de chaque classe, héritées d'abord.
- **D69.** `among` est une liste d'objets décrite par le métamodèle ; `app.json` passe au format 0.16 et les fichiers de modèle au format 0.4.
- **D70.** Un problème a une sévérité et une propriété facultative ; celui d'une contrainte garde son nom, sa clé de message et son caractère global.
- **D71.** La validation évalue les conditions par un évaluateur qui compte les voisins d'un `Unique` une fois par conteneur.
- **D72.** La présentation marque chaque branche de sa sévérité la plus grave et compte les problèmes par sévérité.
- **D73.** Le message d'une contrainte est un libellé de l'application, vérifié à l'ouverture et au changement de langue.
- **D74.** Le bouton des avertissements de la configuration est renommé « avertissements de configuration ».
- **D75.** L'interface peint une marque par sévérité, icônes propres à Ortelia incluses dans l'exécutable.
- **D76.** Le métamodèle décrit les conditions et déclare ses contraintes.
- **D77.** L'éditeur de modèles montre et édite contraintes et conditions, avec un libellé par genre et l'icône `condition`.

## 23. Valeurs par défaut

*2026-12-08, changement `valeurs-par-defaut`.*

**Une valeur initiale, pas une valeur implicite.** La valeur par défaut d'un attribut (`defaultValue`) est la valeur qu'il reçoit quand l'utilisateur crée un objet ; elle est ensuite une valeur comme une autre, que l'utilisateur change ou efface, et que l'enregistrement écrit. Ce n'est pas le sens d'EMF, où un attribut absent vaut sa valeur par défaut : la lecture d'un fichier, la validation et l'écriture n'en tiennent pas compte, un attribut absent d'un fichier lu reste sans valeur, et l'ouverture ne rend aucune source modifiée. Ce sens implicite reste une piste.

**Vérifiée à la compilation du modèle.** La clé existait déjà dans le format 0.4 sans être lue. Une dernière passe de la compilation, après les contraintes, la lit dans la forme des fichiers de données selon le type de l'attribut, par le lecteur des données, et la contrôle contre les facettes de son type de donnée par la fonction de la validation : une valeur par défaut et une valeur saisie suivent les mêmes règles. Une passe à part, parce qu'il faut le modèle compilé pour trouver le littéral d'un énuméré déclaré après la classe. Une valeur refusée est une erreur du modèle, située dans le fichier de la classe, qui cite la classe, l'attribut, la valeur et le type. Le modèle garde les valeurs dans une table par attribut, et non dans chaque copie d'un attribut hérité.

**Posées par le document, à la demande de la création.** `Edit::set_defaults` donne à un objet les valeurs par défaut de sa classe, héritées comprises, par des `Set` de la transaction en cours. L'action `Create` l'appelle juste après la création, dans la même transaction : la révision augmente de un. La création elle-même reste sans valeur, pour que ni le constructeur qui lit un fichier ni le squelette des branches des sources n'en reçoivent ; l'objet de tête d'une source nouvelle (changement `sources`) l'appellera aussi.

**Décisions**

- **D86.** Les valeurs par défaut sont lues et vérifiées par une dernière passe de la compilation, et gardées par le modèle dans une table par attribut.
- **D87.** Une seule erreur du modèle couvre une valeur illisible pour le type, qu'un Store ne garderait pas, ou hors des facettes.
- **D88.** Le contrôle des facettes est partagé entre la validation et la compilation.
- **D89.** Les valeurs sont posées par `Edit::set_defaults`, que l'action `Create` appelle dans la transaction de la création ; la création seule reste sans valeur.
- **D90.** `Model.formatVersion` du métamodèle a pour valeur par défaut la version du format des fichiers de modèle, gardée par un test.

## 24. Boîte de choix de fichier

*2026-12-08, essai `essai-boite-fichier` (`docs/essais/boite-fichier.md`), avant le changement `sources`.*

**La boîte du système, par `rfd`.** Ouvrir, enregistrer sous ou enregistrer une source sans emplacement passera par la boîte de choix de fichier du système : l'Explorateur sous Windows, le portail du bureau sous Linux (GNOME, KDE), par la crate `rfd`. Sans portail, `rfd` lance `zenity` ; sans `zenity` non plus, il rend « rien de choisi », comme une annulation, et l'écrit par la crate `log`, que le journal d'Ortelia relaie. WSLg n'a pas de portail : `zenity` y est installé sur le poste de développement. Une boîte dessinée en egui, prévue en repli, n'est pas nécessaire.

**Dans l'interface, demandée par la présentation.** `rfd` n'entre que dans `ortelia-ui-egui` : la présentation émet une demande (ouvrir ou enregistrer, filtres, dossier et nom de départ) et l'attend comme une boîte ; l'interface ouvre la boîte et répond par une intention, que les tests envoient sans boîte. L'appel est asynchrone : l'appel synchrone s'exécuterait dans `eframe::App::ui`, sur le fil de la boucle d'événements, et aucune image ne serait dessinée tant que la boîte est ouverte.

**Décisions**

- **D92.** La boîte de choix de fichier est celle du système, par `rfd` 0.18 avec ses features par défaut (portail XDG et Wayland) : aucun paquet système à la compilation ; repli `zenity` sous Linux.
- **D93.** `rfd` n'est qu'une dépendance de `ortelia-ui-egui` ; la présentation émet la demande et attend la réponse, que les tests donnent sans boîte.
- **D94.** La boîte est ouverte par l'appel asynchrone, attachée à la fenêtre (`set_parent`), et son résultat revient par un canal lu à chaque image.

## 25. Sources

*2026-12-08, changement `sources`.*

**Une source polymorphe, un état d'exécution.** Une source de `app.json` est un objet marqué par `_type_` ; le seul genre est `File`, dont le fichier `file` devient facultatif et qui reçoit un libellé `label`. Les genres `Rest` et `Plugin` viendront dans la même forme. L'exécution garde l'état de chaque source dans `ortelia-service` : son emplacement courant (le fichier lu, ou écrit par Enregistrer sous ; aucun pour une source neuve), son fichier `file` résolu, chargée ou en échec. Une source sans `file` démarre vide : sa branche reçoit, comme après Nouveau, une liste vide ou un objet de tête neuf avec ses valeurs par défaut (`Edit::reset`, en une transaction, qui se termine par la nouvelle résolution des références). Dans les termes d'EMF, l'emplacement est l'URI d'une `Resource`, que Enregistrer sous change.

**Des actions sur une source.** Les opérations Nouveau, Ouvrir, Recharger, Enregistrer et Enregistrer sous sont des actions de `app.json` (`NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`), citées par les menus comme les autres. Une action qui nomme sa source (`source`) est une action de la fenêtre : elle ne dépend d'aucune sélection, et son raccourci agit partout. Sans `source`, citée par un widget, elle agit sur la source déduite de sa sélection : celle dont la branche contient chaque objet sélectionné, sinon, pour un seul objet, celle dont il porte la référence cible. Son applicabilité ne dépend que de l'état de la source (lecture seule, échec, emplacement, modification) : le même calcul grise une entrée et lance l'action, comme pour les créations et les suppressions.

**Ouvrir et Recharger lisent à part.** Le fichier est lu dans un fragment, puis greffé en une transaction qui remplace la branche ; un échec ne change ni la branche, ni l'emplacement, ni l'état, et ouvre une boîte qui montre les erreurs comme celles d'une source en échec. Les références des autres branches vers les anciens objets deviennent non résolues, puis sont résolues de nouveau, à la fin de la transaction, vers les nouveaux objets de même identifiant : relire les types de base raccroche les attributs du modèle sans rendre la source du modèle modifiée. Nouveau, Ouvrir et Recharger sur une source modifiée demandent d'abord s'il faut l'enregistrer (Enregistrer, Ne pas enregistrer, Annuler). Après un remplacement, les sélections perdent les objets morts, le formulaire abandonne sa copie de travail, et les arbres déplient de nouveau leurs premiers niveaux, pour que le nouvel objet de tête montre son contenu.

**La demande de fichier, de la présentation à l'interface.** La présentation émet une `FileRequest` (ouvrir ou enregistrer, filtre dans la langue courante, dossier et nom de départ, identifiant croissant) et l'attend comme une boîte : ni action, ni raccourci, ni autre boîte. L'interface ouvre une fois la boîte du système pour chaque demande et rend `Intent::FileChosen` ; une réponse périmée est ignorée, et une demande de fermeture abandonne la demande. Dans `ortelia-ui-egui`, la boîte est derrière un trait (`FileChooser`) : `rfd` ouvre la boîte réelle, attachée à la fenêtre, dont le futur est attendu sur un fil à part (`pollster`), qui envoie la réponse par un canal et réveille la fenêtre ; les tests la remplacent par une boîte scriptée, et aucune boîte du système ne s'ouvre dans un test.

**Enregistrer : les sources sans emplacement l'une après l'autre.** `SaveAll` écrit d'abord les sources modifiées qui ont un emplacement, puis demande un fichier pour chacune des autres, dans l'ordre de `sources` ; une annulation arrête les demandes, et les erreurs de toutes les écritures sont montrées ensemble à la fin. La réponse Enregistrer de la boîte de fermeture passe par le même chemin et ne ferme la fenêtre que si tout a été écrit.

**L'état modifié par source.** La présentation garde un drapeau par source, recalculé une fois par révision pour les seules sources non encore modifiées, et remis à faux par Enregistrer, Recharger et Nouveau. L'astérisque du titre vaut pour l'application ; dans l'arbre, `* ` précède le libellé de l'objet qui tient la branche d'une source modifiée (la racine, l'objet de tête d'une référence simple, le parent d'une liste). L'état de session retient l'emplacement d'une source qui diffère de son `file`, en chemin absolu, et le service le lit à l'ouverture suivante ; un fichier disparu donne un avertissement, et la source est lue depuis son `file`.

**Décisions**

- **D95.** Une source est polymorphe, marquée par `_type_` ; le genre `File` a un fichier facultatif et un libellé facultatif ; `app.json` passe au format 0.18.
- **D96.** Les opérations sur une source sont des actions de `app.json` ; une action qui nomme sa source est une action de la fenêtre, une action sans source n'est citée que par un widget.
- **D97.** L'état d'une source (emplacement, fichier de `app.json`, chargée ou en échec, révision enregistrée) et les opérations sur une source sont dans `ortelia-service` ; une lecture se fait à part, et un échec ne change rien.
- **D98.** La branche vide d'une source est faite par le document (`Edit::reset`) : liste vidée, objet de tête neuf avec ses valeurs par défaut si sa classe est concrète.
- **D99.** La source d'une action sans source est déduite de la sélection du widget, par la remontée des conteneurs ; l'applicabilité ne dépend que de l'état de la source.
- **D100.** `AppState` exécute les actions de source, demande d'enregistrer une source modifiée avant de la remplacer, rassemble les erreurs d'un Enregistrer, et garde un drapeau de modification par source.
- **D101.** La présentation demande un fichier par une `FileRequest`, attendue comme une boîte, et reçoit la réponse par une intention ; une réponse périmée est ignorée.
- **D102.** L'interface ouvre la boîte du système derrière un trait : `rfd`, attachée à la fenêtre et attendue sur un fil à part, ou une boîte scriptée dans les tests.
- **D103.** L'état de session retient l'emplacement d'une source qui diffère de son `file` ; un fichier disparu donne un avertissement.
- **D104.** `* ` précède dans l'arbre le libellé de l'objet qui tient la branche d'une source modifiée, commun aux deux langues comme l'astérisque du titre.
- **D105.** L'éditeur de modèles déclare dans son menu « Fichier » Nouveau modèle, Ouvrir un modèle…, Recharger le modèle et Enregistrer sous…, actions de la source `modele`, de libellé « Modèle ».

## 26. Types de donnée

*2026-12-09, changement `types-de-donnee`.*

**Un type de donnée enveloppe un type de base.** Le type de base (`baseType`) d'un type de donnée est l'un des six types de base, jamais un autre type de donnée ni un énuméré, comme dans Ecore, où un type de donnée enveloppe un type primitif. Une chaîne de types de donnée permettait de resserrer les facettes d'un type déjà défini (`NoteHaute` sur `Note`) ; aucun exemple ne s'en servait, et elle cachait le type de base réel au bout d'une chaîne, qu'aucune condition structurée ne sait lire. Avec la règle, le type de base se lit en un saut (`baseType.name`), ce dont la visibilité des champs d'un formulaire a besoin.

**Vérifiée pour chaque type déclaré.** La compilation (`ortelia-model`) vérifie chaque type de donnée déclaré, qu'un attribut l'utilise ou non, et retient son type de base et ses facettes, construites une fois et partagées par les attributs de ce type. L'erreur de cycle de types de donnée et la fusion des facettes le long d'une chaîne disparaissent. Les fichiers de modèle passent au format 0.5 : la syntaxe ne change pas, mais un fichier 0.4 qui chaînait des types n'est plus valide.

**`BaseType` dans le métamodèle.** Le métamodèle déclare la classe `BaseType`, qui hérite de `Type` et ne décrit aucune clé d'un fichier de modèle : comme Ecore définit `EString` ou `EInt` dans son propre package, il décrit les types prédéfinis que les noms désignent. `DataType.baseType` la désigne : la liste de l'éditeur ne propose que les six types de base, et un fichier écrit à la main dont le type de base n'en est pas un s'ouvre avec une référence non résolue.

**Décisions**

- **D106.** Le type de base d'un type de donnée est un type de base ; la compilation le vérifie pour chaque type de donnée déclaré, utilisé ou non, et retient son type de base et ses facettes, sans chaîne ni cache.
- **D107.** `Facets` n'a plus qu'un motif facultatif, puisqu'un type de donnée n'en déclare qu'un.
- **D108.** `BaseType` est une classe du métamodèle, cible de `DataType.baseType` ; `editor.model.json` ne garde que la racine de l'éditeur et le groupe des types de base.
- **D109.** Les fichiers de modèle passent au format 0.5.

## 27. Visibilité des éléments d'un formulaire

*2026-12-09, changement `visibilite-champs`.*

**Une condition par élément.** Un champ, un groupe, un séparateur ou un texte fixe d'un formulaire peut déclarer une condition `visible`, une condition structurée (§ 21). `ortelia-config` la vérifie à l'ouverture contre la classe de la présentation, comme une règle d'icône, et situe une erreur dans le formulaire (`form.elements[2].visible`). Sans condition, l'élément est toujours montré ; sans objet montré, un élément qui en a une est masqué. `app.json` passe au format 0.19.

**Une grille complète, des placements recalculés.** La grille d'un formulaire reste construite une fois par classe, avec toutes ses cellules et la condition de chacune (les deux cellules d'un champ ont la même) : les indices des cellules, que suivent les liens entre un widget et son libellé, les intentions et les problèmes par champ, ne changent jamais. Pour l'objet montré, la présentation place entre elles les seules cellules montrées, par la grille en flux (module `grid`), et descend dans les groupes montrés (`FormLayout`) ; l'interface dessine les cellules placées et saute les autres, sans rien évaluer. Un élément masqué ne prend aucune place.

**Recalculée aux changements.** La visibilité s'évalue sur l'objet montré avec sa copie de travail (§ 12, § 21), par un seul évaluateur pour tout le formulaire : choisir un autre type de base dans un formulaire montre ou masque les champs avant Appliquer. Elle est recalculée quand l'objet montré, la révision du document ou la copie de travail a changé depuis le dernier calcul, ce que la présentation compare après chaque intention et au début de chaque image (une sélection livrée par une table qui a perdu des objets) ; une intention qui ne touche à rien de cela ne recalcule rien. Pas à chaque image : une condition peut contenir un `Unique` ou un `Cycle`. La frappe dans un champ de texte entre aussitôt dans la copie, mais ne compte pour la visibilité qu'au départ du champ : sinon, effacer le dernier caractère d'un motif masquerait le groupe « Chaîne » sous le curseur.

**Les données ne changent pas.** La valeur d'un champ masqué reste dans l'objet, s'écrit et compte pour la validation. Dans l'éditeur de modèles, le formulaire d'un type de donnée montre le groupe `Chaîne` (motif, longueurs) si le type de base est `String`, le groupe `Nombre` (minimum, maximum) s'il est `Int` ou `Float`, et chacun tant qu'une de ses facettes a une valeur : une valeur sans objet ne disparaît pas de la vue. Cinq contraintes `WARNING` du métamodèle la signalent sur sa propriété (`facetteMotif`…) ; la compilation d'un modèle, elle, ne la refuse pas.

**Décisions**

- **D110.** Les quatre éléments d'un formulaire acceptent une condition `visible`, vérifiée par `ortelia-config` contre la classe de la présentation, erreurs reprises par `ConfigError::Condition`.
- **D111.** La grille d'un formulaire garde toutes ses cellules et leur condition ; la présentation place entre elles les cellules montrées (`FormLayout`), groupes compris.
- **D112.** La visibilité est recalculée quand l'objet montré, la révision du document ou la copie de travail a changé ; la frappe dans un champ compte à son départ.
- **D113.** Un seul évaluateur de `ortelia-model` par calcul, avec la copie de travail ; sans objet, un élément qui a une condition est masqué.
- **D114.** L'interface dessine les seules cellules placées ; une cellule masquée n'est ni mesurée ni dessinée, et n'a pas de nœud d'accessibilité.
- **D115.** L'éditeur de modèles déclare le formulaire de `DataType` : nom, type de base, groupes `Chaîne` et `Nombre` visibles selon le type de base ou tant qu'une de leurs facettes a une valeur.
- **D116.** Cinq contraintes `WARNING` de `DataType` dans le métamodèle signalent une facette sans objet pour le type de base ; la compilation n'en tient pas compte.
- **D117.** `app.json` passe au format 0.19.

## 28. Édition d'un contenu dans un formulaire

*2026-12-09, changement `edition-contenu`.*

**Un champ de contenu.** Un champ d'un formulaire peut désigner une référence de contenance (`"path": "condition"`) : il montre alors le contenu de la référence en lignes compactes, en retrait de leur profondeur, et non une valeur. `ortelia-config` en fait un élément vérifié à part (`CheckedElement::Content`), sans widget : un widget déclaré est refusé par une erreur située. `Shown`, que partagent les libellés, les gabarits et les colonnes, ne change pas. `app.json` passe au format 0.20. Le mécanisme est général : il ne connaît pas les conditions, et l'éditeur de modèles s'en sert pour la condition d'une contrainte, que l'arbre ne montre plus.

**Une ligne par objet.** Chaque ligne a la liste des classes de son objet (le type de la référence et ses sous-classes concrètes, avec l'entrée vide pour une référence simple), les champs du formulaire de sa classe à la suite (groupes aplatis, conditions `visible` évaluées sur l'objet de la ligne), puis ses boutons : monter et descendre pour une liste ordonnée, retirer pour une liste. Une liste se termine par un bouton d'ajout, désactivé quand elle est pleine. Les lignes sont calculées par la présentation avec les placements du formulaire (§ 27), sous la même clé de recalcul : la frappe ne fait pas disparaître une ligne sous le curseur. Les formulaires des lignes sont préparés une fois avec ceux de la vue, de proche en proche à travers les contenus.

**L'ordre est une propriété du modèle.** Une référence déclare `ordered` (`true` par défaut, comme dans Ecore), lu par la compilation et décrit par le métamodèle (`Reference.ordered`). Seule la présentation le lit, pour proposer les boutons monter et descendre ; la lecture, l'écriture et la validation l'ignorent. Les fichiers de modèle passent au format 0.6.

**Un brouillon par référence, copié au premier changement.** Tant qu'un contenu n'a pas changé, ses lignes se lisent dans le document. Le premier changement copie la branche dans un `Draft` (module `draft` de `ortelia-model`) : un `Store` à lui, dont la racine tient lieu de l'objet porteur, et une table des identifiants du document vers ceux du brouillon. Les références non contenantes y sont gardées par l'identifiant de leur cible, comme à la lecture d'un fichier ; une ligne retrouve sa cible comme Appliquer la reliera (un seul objet porte l'identifiant), dans une table des objets désignables du document (`Store::designations`) que la vue de formulaire refait une fois par révision tant qu'un brouillon a une cible. Le brouillon modifie son propre `Store`, jamais celui du document (D31). Une ligne nomme son objet par `ContentId::Document` ou `ContentId::Draft` : les deux espaces d'identifiants ne se confondent pas, et la traduction se fait en un seul endroit. La saisie en cours et le calendrier ouvert suivent la copie, et les identifiants des widgets egui ne dépendent pas de l'objet : le focus et le curseur restent.

**Changer de classe sans tout perdre.** Le changement de classe d'un objet garde ce que la nouvelle classe sait porter, lu dans le modèle compilé : valeurs des attributs de même nom et de même type, enfants des contenances de même nom qui conviennent, cibles des références de même nom ; sinon, l'objet est enveloppé dans la première contenance de la nouvelle classe qui l'accepte (`Comparaison` → `Non` met la comparaison sous le `Non`). Aucune table propre aux conditions.

**Les propriétés d'une contrainte se déduisent de sa condition.** La clé `feature` d'une contrainte obligeait à choisir une propriété à la main, alors que la condition en lit souvent plusieurs : `bornes` lit `lowerBound` et `upperBound`, et corriger l'une ou l'autre règle le problème. Elle disparaît du format 0.6 et du métamodèle. La compilation calcule une fois, pour chaque contrainte, le premier maillon de chaque chemin de sa condition, à toute profondeur (`Constraint::features`) : un chemin qui traverse une référence (`baseType.name`) donne la référence, seule propriété que l'utilisateur change pour corriger. Une contrainte non respectée reste un seul problème, pour les compteurs ; ses propriétés sont dans son genre (`ProblemKind::Constraint`), partagées avec le modèle compilé par un `Arc<[Feature]>` (un tableau partagé sans copie, comme un `shared_ptr<const Feature[]>`), et `Problem::features` les donne pour tout problème. Le champ de chacune encadre le problème ; le bandeau et la boîte de validation joignent leurs libellés par `, `. Une condition qui ne lit aucune propriété de l'objet (une `InstanceOf` sans chemin) met le problème sur l'objet seul.

**Un brouillon périmé est abandonné.** Appliquer remplace toute la branche : un objet supprimé ailleurs pendant l'édition reviendrait, un objet ajouté disparaîtrait. La vue retient la révision jusqu'à laquelle ses brouillons sont vérifiés ; quand elle avance, elle lit le journal depuis (`Document::changes_since`), et un changement d'un objet ou d'une liste du contenu copié abandonne ce brouillon, avec la boîte « Contenu modifié ailleurs ». Un changement ailleurs le garde.

**Appliquer remplace la branche.** Appliquer ouvre une seule transaction : les valeurs de l'objet montré, puis, pour chaque brouillon, le remplacement de la branche par son fragment (`Edit::replace`). La résolution de fin de transaction (§ 20) relie les références du contenu intégré et celles d'ailleurs qui le désignaient. Un contenu non modifié n'est pas réécrit. Les objets remplacés prennent de nouvelles identités, ce qui est sans effet dans l'éditeur, où rien ne désigne une condition. Annuler, un autre objet montré ou Appliquer abandonnent les brouillons. Les objets d'un brouillon sont validés comme la copie de travail (§ 20) ; leurs problèmes vont sur le champ de leur ligne ou sur sa liste des classes, et le bandeau les compte avec ceux de l'objet montré.

**Décisions**

- **D118.** Une référence déclare `ordered`, `true` par défaut, lu par la compilation et décrit par le métamodèle ; seule la présentation le lit.
- **D119.** Un champ qui désigne une référence de contenance est un élément vérifié à part (`CheckedContentField`), sans widget ; une clé de libellé peut nommer une référence de contenance.
- **D120.** Le brouillon d'un contenu est un `Draft` de `ortelia-model`, qui possède son `Store` et donne un `Fragment`.
- **D121.** Le contenu est copié au premier changement, un brouillon par référence ; les objets sont nommés par `ContentId`.
- **D122.** Le changement de classe garde valeurs, enfants et cibles compatibles, ou enveloppe l'objet, selon le modèle compilé.
- **D123.** Les lignes et les formulaires des lignes sont calculés par la présentation, avec les placements du formulaire.
- **D124.** Un champ a un propriétaire (`Owner::Shown` ou `Owner::Row`) ; les intentions d'une ligne enveloppent celles d'un champ (`FormIntent::Owned`), et quatre intentions changent la structure d'un contenu.
- **D125.** Appliquer remplace chaque branche copiée par le fragment de son brouillon, dans la transaction des valeurs.
- **D126.** Les objets d'un brouillon sont validés comme la copie de travail ; leurs problèmes vont sur leur ligne et dans le bandeau.
- **D127.** L'interface dessine les lignes avec les widgets du formulaire, des boutons nommés et des identifiants egui indépendants de l'objet.
- **D128.** L'éditeur de modèles arrête l'arbre aux contraintes et déclare le formulaire d'une contrainte, sa condition en champ de contenu.
- **D129.** Les fichiers de modèle passent au format 0.6 et `app.json` au format 0.20.
- **D130.** Une contrainte n'a plus de `feature` : ses propriétés sont les premiers maillons des chemins de sa condition, calculés par la compilation ; son problème, unique, porte sur chacune.
- **D131.** Un brouillon dont le contenu change ailleurs (journal lu depuis sa révision) est abandonné, avec la boîte « Contenu modifié ailleurs ».

## 29. Jeux de présentations et boîte de choix

*2026-12-10, changement `boite-de-choix`.*

**Des jeux de présentations nommés.** À côté des `presentations` de `app.json`, le jeu par défaut, des jeux nommés (`presentationSets`) déclarent leurs propres présentations par classe, et dérivent d'un autre jeu (`extends`), du jeu par défaut sinon. `ortelia-config` range les jeux vérifiés dans une liste indexée par `SetId` (`SetId::DEFAULT` pour le défaut) ; la recherche d'une section (`nearest_section`) parcourt le jeu, puis son parent, jusqu'au défaut, et dans chacun la classe puis ses ancêtres : le jeu passe avant la classe. C'est la chaîne de responsabilité de Java, appliquée deux fois. Un nom en double, un parent inconnu ou un cycle de parents sont refusés (le cycle est cité avec ` -> `, comme un cycle d'héritage), et une erreur dans une présentation d'un jeu nommé cite le jeu. Une table, un arbre ou un formulaire désigne son jeu (`presentations`), que la présentation passe à tout ce qu'elle prépare pour la vue : libellés, icônes, formulaires, descripteurs. Les boîtes de l'application (validation, confirmation d'une suppression) restent dans le jeu par défaut.

**Des enfants d'arbre par chemin.** Un enfant d'arbre désigne ses objets par un chemin (`path`) et non plus par une référence : des références simples, puis une liste. Il peut se dérouler à la place de l'objet atteint (`inline`, pour montrer les propriétés d'une super-classe ou de la cible d'une référence) et n'être suivi que si une condition est vraie (`when`, § 21). L'arbre de la fenêtre garde l'identité de ses lignes par objet (§ 14) : sa vérification refuse un enfant qui a plus d'un maillon, un maillon non contenant, `inline` ou `when`. `app.json` passe au format 0.21 : la clé `reference` d'un enfant devient `path`.

**Des sélecteurs cités par les descripteurs.** Un sélecteur (`choosers`) a un identifiant, le jeu de son arbre, une source (`.` l'objet montré, `..` son conteneur, ou un chemin depuis la racine), les classes qu'on peut y choisir, chacune avec une condition facultative, et la forme de sa réponse : `Path`, les identifiants des lignes traversées joints par des points, pour un attribut texte ; `Objects`, l'objet choisi, pour une référence non contenante simple. Le descripteur d'une propriété le cite (`chooser`), et non l'élément d'un formulaire : un formulaire déduit a son bouton sans être déclaré, et un jeu peut changer de sélecteur pour une même propriété. Les descripteurs sont désormais indexés par propriété (`Feature`), attribut ou référence ; celui d'une référence n'a que `chooser`.

**Un arbre de choix à part.** Le champ d'une propriété qui cite un sélecteur a un bouton `…`, actif avec le champ et quand la source existe. La boîte (module `chooser` de `ortelia-presentation`) a son propre arbre : un même objet peut y paraître plusieurs fois (une classe atteinte par deux chemins), si bien que ses lignes sont identifiées par le chemin des objets depuis la racine (`Vec<ObjectId>`, hachable comme un `List<Long>` de Java), et non par l'objet comme l'arbre de la fenêtre. Les lignes sont recalculées à chaque dépliage ; un héritage cyclique s'arrête, chaque objet n'étant déroulé qu'une fois par ligne. Le document ne change pas tant que la boîte est ouverte : elle est modale, la présentation ignore les intentions des vues, et l'interface ne lit plus les raccourcis de la fenêtre. Les libellés et les icônes sont préparés par classe dans le jeu de chaque sélecteur, à l'ouverture de l'application et au changement de langue, pour les seules classes que son arbre peut montrer (depuis les formulaires qui l'ouvrent, pour une source `.` ou `..`) : comme pour un arbre de la fenêtre, une clé manquante d'une classe jamais montrée n'est pas signalée. Replier une ligne au-dessus de la sélection la reporte sur la ligne repliée, et la boîte s'ouvre en faisant défiler ses lignes jusqu'à la valeur actuelle.

**La valeur actuelle à l'ouverture, la réponse par les intentions du champ.** La boîte s'ouvre sur la valeur que le champ montre, saisie en cours comprise : en `Path`, chaque segment est cherché par identifiant parmi les enfants de la ligne précédente ; en `Objects`, la cible est retrouvée par ses conteneurs depuis la source. Les lignes trouvées sont dépliées, la dernière sélectionnée. « Choisir » ou un double-clic sur une ligne choisissable ferme la boîte, et `AppState` applique les intentions qu'aurait données l'interface : `Type` puis `Commit` pour un chemin, le choix de la cible de la liste pour un objet. Il n'y a donc pas de second chemin d'écriture dans la copie de travail ou le brouillon d'un contenu (§ 12, § 28), et une valeur égale à l'actuelle ne modifie rien. Annuler ou Échap ne change rien. Dans l'éditeur de modèles, un attribut ou une référence est choisi par son nom : le métamodèle déclare `Feature.name` identifiant.

**Le dessin d'une ligne partagé.** L'interface dessine une ligne de la boîte comme une ligne de l'arbre de la fenêtre, par la même fonction, d'après une description (`NodeView` : profondeur, triangle, icône, marque, libellé, sélection) que l'arbre et la boîte savent donner ; l'arbre de la fenêtre garde son focus, ses canaux et son menu. La boîte est un `egui::Modal`.

**Décisions**

- **D132.** Les jeux de présentations vérifiés sont une liste indexée par `SetId` ; une section se cherche dans le jeu, puis dans ses parents jusqu'au défaut, et dans chacun de la classe à ses ancêtres.
- **D133.** Une table, un arbre ou un formulaire désigne son jeu ; les boîtes de l'application restent dans le jeu par défaut.
- **D134.** Un enfant d'arbre désigne ses objets par un chemin, avec `inline` et `when`.
- **D135.** L'arbre de la fenêtre n'accepte que des enfants d'un seul maillon de contenance, sans `inline` ni `when`.
- **D136.** Les sélecteurs sont déclarés dans `app.json` et cités par les descripteurs, indexés par propriété ; un sélecteur `Path` décrit un attribut texte, un sélecteur `Objects` une référence non contenante simple.
- **D137.** L'arbre de choix est calculé par la présentation, ses lignes identifiées par chemin ; la boîte est modale, et le document ne change pas tant qu'elle est ouverte.
- **D138.** La boîte s'ouvre sur la valeur actuelle du champ ; la réponse est écrite par les intentions du champ, un texte par `FormIntent::Chosen`, qui passe aussi dans un champ non modifiable (`editable: false`) dont le descripteur cite un sélecteur : son bouton reste actif.
- **D139.** L'interface dessine le bouton `…` après le widget, la boîte par un `egui::Modal` et ses lignes par le dessin d'une ligne de l'arbre.
- **D140.** Trois textes d'Ortelia (« Choisir », « Annuler », « Choisir… ») ; le titre de la boîte est le libellé du champ.
- **D141.** L'éditeur de modèles déclare trois jeux de choix, six sélecteurs et les descripteurs des chemins des conditions (non modifiables : un chemin se choisit, il ne se saisit pas), de la super-classe et du type d'une référence ; `Feature.name` est un identifiant.
- **D142.** `app.json` passe au format 0.21.

## 30. Le modèle édité compris par Ortelia : compilation tolérante

*2026-12-11, changement `compilation-tolerante` (incrément 15).*

**Un métamodèle intégré à Ortelia.** Le texte de `examples/model-editor/metamodel.model.json` est inclus dans `ortelia-model` à la compilation (`include_str!`, module `metamodel::builtin`, comme une ressource d'un jar Java) ; il garde sa place dans `examples/` jusqu'à l'inclusion de tout l'éditeur dans l'exécutable. Une application le cite dans `model.files` par le nom réservé `ortelia:metamodel` : `ortelia-service` donne le texte inclus sans lire de fichier, et refuse un nom inconnu commençant par `ortelia:`. `Model::load` refuse un modèle intégré cité deux fois, et un package `ortelia` dans un autre fichier. Le modèle compilé sait quelles classes viennent du métamodèle intégré : `Model::metamodel_class(nom)` ne trouve que celles-là, et non une classe d'une application qui porterait le même nom.

**Une compilation qui rend toutes ses erreurs.** `compile` ne s'arrête plus à la première erreur : chaque passe range ses erreurs dans une liste et écarte l'élément fautif (propriété omise, super-classe ignorée, cycle rompu, contrainte omise, valeur par défaut ou motif ignorés…), puis la compilation continue, comme un compilateur Java qui rapporte ses diagnostics et poursuit. Elle rend un modèle partiel et ses erreurs. Les classes ne sont jamais retirées : leur identifiant reste leur indice de déclaration. Une erreur dont la cause est déjà signalée (attribut d'un type de donnée fautif, propriété héritée d'une super-classe ignorée) n'en produit pas d'autre. Chaque erreur porte sa position dans les fichiers (`Site` : chemin des packages et indice de la déclaration, liste et indice d'une propriété, emplacement dans une condition) et la clé en cause : la position plutôt que le nom, car deux déclarations de même nom sont justement une erreur. Une application qui ne compile pas ne s'ouvre toujours pas ; la boîte d'ouverture donne désormais toutes ses erreurs.

**L'analyse des modèles du document.** Le module `analysis` de `ortelia-model` est le seul à connaître la structure du métamodèle (`Package.classes`, `Attribute.type`…). Il reconnaît les modèles d'Ortelia d'un document par leur classe, celle du métamodèle intégré : sans elle, il ne parcourt rien, et l'annuaire ne paie rien ; avec elle, il ne descend que dans les classes qui peuvent contenir un modèle. Chaque modèle est converti directement en `ModelFile`, avec l'objet de chaque déclaration (`Origins`) ; un élément auquel manque une valeur obligatoire du format (attribut sans nom ni type, condition incomplète) est omis sans erreur, la validation le signalant déjà. Un test garde la conversion conforme au format : les trois modèles des exemples, lus comme données puis convertis, donnent le même `ModelFile` que leur lecture directe. L'aller-retour JSON en mémoire a été écarté : serde refuse tout le fichier à la première clé absente, et le texte perd le lien entre une déclaration et son objet.

**Des erreurs de compilation parmi les problèmes.** Chaque erreur rattachée à son objet et à sa propriété devient un problème (`ProblemKind::Compile`, sévérité erreur). Le parcours de la validation (`validate_with`) les ajoute après les problèmes propres de chaque objet, sauf ceux d'une propriété qu'une erreur de la validation désigne déjà : la validation l'emporte (cycle d'héritage, bornes, identifiant en double, référence non résolue) ; un avertissement ne masque pas une erreur de compilation, que l'ouverture d'une application refuserait. L'ordre du document et la contiguïté par objet sont gardés : le cadre d'un champ, les marques de l'arbre, le bandeau, la barre d'état et la boîte des problèmes viennent sans code nouveau. La présentation analyse à chaque révision, avec la validation (`ValidationState::refresh`), garde le modèle partiel (`AppState::analysis_model`), et ne journalise que des nombres : les noms d'un modèle édité sont des données de l'utilisateur.

**Décisions**

- **D143.** Le métamodèle est inclus dans `ortelia-model` par `include_str!` et cité par le nom réservé `ortelia:metamodel` ; le package `ortelia` est réservé hors du métamodèle intégré.
- **D144.** Le modèle compilé garde l'origine de ses classes ; `Model::metamodel_class` ne trouve qu'une classe du métamodèle intégré.
- **D145.** La compilation rend un modèle partiel et toutes ses erreurs, l'élément fautif écarté ; aucune classe n'est retirée.
- **D146.** Une erreur de compilation est située par sa position dans les fichiers et par sa clé.
- **D147.** L'ouverture d'une application rend toutes les erreurs de ses modèles.
- **D148.** Le module `analysis` reconnaît les modèles du document par leur classe, avec un parcours élagué, et les convertit directement en `ModelFile` avec l'objet de chaque déclaration ; un élément incomplet est omis.
- **D149.** Les erreurs de compilation sont des problèmes du parcours de la validation, après ceux de leur objet ; une erreur de la validation l'emporte sur une même propriété, un avertissement jamais.
- **D150.** La présentation analyse le document à chaque révision et garde le modèle partiel ; le journal ne donne que des nombres.

## 31. Comparaisons typées

*2026-12-11, changement `comparaisons-typees` (incrément 15).*

**Des opérateurs selon le type.** La table des opérateurs permis s'écrit une fois, dans `ortelia-model` : `CompareOp::allowed_for(AttrType)` (égalité pour tout type ; différence sauf pour un booléen ; ordre pour un nombre ou une date ; `CONTAINS` et `STARTS_WITH`, nouveaux, pour un texte), et `condition::in_allowed(AttrType)` pour la condition nouvelle `In` (texte, entier, date, énuméré). La vérification d'une condition et l'éditeur la consultent tous deux : ils ne peuvent pas diverger. Le type est celui de l'attribut compilé (`AttrType`), un type de donnée y étant déjà réduit à son type de base ; un type à part, de mêmes variantes, aurait doublé `AttrType`. Une condition qui emploie un opérateur refusé est une erreur (`OperatorNotAllowed`), qui remplace celle de l'ordre sur un type non ordonné. `In` porte une liste d'objets `{ "value": … }`, comme `among`, pour que le format reste décrit par le métamodèle. Fichiers de modèle au format 0.7, `app.json` au format 0.22.

**Un chemin résolu depuis une classe.** `condition::resolve_attribute(model, class, path)` donne les références traversées, l'attribut désigné et son type. Elle passe par le vérificateur des conditions, avec ses propres erreurs : un chemin que la vérification accepte est un chemin que la résolution résout. Le mode design s'en servira pour les colonnes, les conditions `visible` et les règles d'icône.

**La classe de contexte par l'analyse.** L'analyse du document (`compilation-tolerante`) garde la classe compilée de chaque objet `Class` du modèle édité (`Analysis::class_of_object`). La classe de contexte d'une condition est celle du premier conteneur de la contrainte qui en a une : elle est retrouvée par l'objet, et non par le nom, si bien qu'une classe renommée sans appliquer garde ses chemins.

**Les champs de condition typés.** Les cellules d'un formulaire restent construites par classe. Pour l'objet montré et les lignes d'un contenu d'une classe de condition du métamodèle intégré (`Compare`, `CompareAttributes`, `In`, `InValue`, retrouvées par `Model::metamodel_class`, donc jamais une classe homonyme d'une application), le module `form::typing` de la présentation calcule une copie typée des champs `value` et `op` : champ de nombre, de date (avec le calendrier) ou de date et heure, liste des littéraux d'un énuméré, liste `vrai` / `faux` d'un booléen, liste des opérateurs permis. `FormRef::field` la donne avant la cellule de la classe, et `FormRef::shown_field` à l'interface, qui la dessine et la mesure comme tout champ. La valeur reste écrite, dans l'attribut texte, dans la forme des fichiers de données, convertie en un seul point (`Typed::stored`) ; une saisie illisible est abandonnée, comme dans le champ d'un attribut numérique. Quand le chemin d'une comparaison change, un opérateur que le nouveau type refuse, ou absent, redevient `=` dans le même changement du brouillon ; la valeur reste si elle se lit selon le nouveau type, et elle est vidée sinon ; une valeur parmi perd de même ses valeurs qui ne se lisent plus. `=` est aussi la valeur par défaut de l'opérateur dans le métamodèle : une ligne dont le type ne permet que lui (un booléen) ne montre pas la liste. Celle d'une comparaison dont le type permet une valeur parmi finit par l'entrée « parmi… », qui change la ligne en `Valeur parmi` (`Draft::change_class`, chemin gardé, la valeur pour première valeur) : la valeur parmi se trouve là où l'on choisit l'opérateur, bien qu'elle soit une autre classe de condition.

**Les cases des littéraux.** Une ligne `Valeur parmi` dont le chemin désigne un énuméré montre une case par littéral (`RowLine::literals`), à la place des lignes de ses valeurs qui sont des littéraux et de son bouton d'ajout ; une valeur qui n'en est pas un garde sa ligne, que la compilation signale. Cocher ou décocher (`FormIntent::ContentLiteral`) ajoute ou retire une valeur dans le brouillon, dans l'ordre des littéraux. L'interface dessine une `Checkbox` par littéral, dans la ligne, qui passe à la ligne comme les champs.

**Le second chemin d'une comparaison d'attributs.** La boîte de choix de `other` d'une `Comparaison d'attributs` ne rend choisissables que les attributs du type de celui que désigne son `path` (`chooser::PathFilter`, gardé avec la boîte ouverte, qui résout le chemin pointé de chaque ligne) ; sans type pour le `path`, pas de filtre.

**Décisions**

- **D151.** Format : condition `In` (valeurs en objets `{ "value": … }`) et opérateurs `CONTAINS` et `STARTS_WITH` ; fichiers de modèle 0.7, `app.json` 0.22.
- **D152.** Les opérateurs permis par type sont une table de `ortelia-model` sur `AttrType`, consultée par la vérification et par l'éditeur ; `NE` est refusé sur un booléen.
- **D153.** `resolve_attribute` résout un chemin depuis une classe par le vérificateur des conditions.
- **D154.** La classe de contexte d'une condition vient de l'analyse, par l'objet `Class` qui contient la contrainte.
- **D155.** Les champs `value` et `op` d'une condition du métamodèle intégré sont typés par objet, à côté de la cellule de la classe ; la valeur reste un texte de données ; une saisie illisible est abandonnée.
- **D156.** Un changement de chemin remet à `=` un opérateur refusé ou absent, et vide une valeur qui ne se lit plus (ou la retire d'une valeur parmi), dans le même changement du brouillon ; `=` est la valeur par défaut de l'opérateur, et un opérateur seul n'est pas montré ; l'entrée « parmi… » de la liste des opérateurs change une comparaison en valeur parmi.
- **D157.** Les valeurs d'un `In` sur un énuméré se montrent en cases des littéraux, dans la ligne.
- **D158.** La boîte de choix du second chemin d'une comparaison d'attributs est filtrée par le type du premier.

## 32. Vue des problèmes

*2026-12-13, changement `vue-problemes` (incrément 15).*

**Un document dérivé, à part.** Les problèmes de validation de la révision courante sont rangés dans un `Document` propre, tenu par la présentation (`OpenedApp::problems`, module `problems`) à côté du document de l'application. Il n'est ni une source, ni validé, ni enregistré, et aucune action ne s'y applique : il ne compte pas dans les modifications. Une branche du document de l'application a été écartée : la remplir serait une transaction, donc une nouvelle validation ; un problème ne pourrait désigner que des objets à identifiant ; et chaque application devrait prévoir `Problem` dans son modèle. Le document n'est construit que si une vue de la fenêtre le désigne : l'annuaire ne paie rien.

**Un modèle intégré.** Son modèle est un fichier de modèle inclus dans `ortelia-model` (`builtin/problems.model.json`, package `ortelia`), compilé une fois à la première demande (`metamodel::builtin::problems_model`, une `LazyLock`, comme une variable `static` locale de C++) : une racine `Problems`, une liste `problems` de `Problem` aux attributs `severity` (énuméré `Severity` : `ERROR`, `WARNING`, `INFO`), `message`, `object`, `feature` et `location`. Il est distinct du modèle de l'application : une classe `Problem` de l'utilisateur ne le gêne pas. Une application ne peut pas le citer dans `model.files` ; le nom `ortelia:problems` sert seulement à désigner le document.

**Le lien vers l'objet fautif, hors du Store.** Le module `problems` garde à côté du document la liste des `Problem` de `ortelia-model` qui l'ont produit, partagée avec la validation (`Arc`), et la position de chaque objet du document dans cette liste (un vecteur indexé par l'identifiant de l'objet). Le `Problem` structuré donne l'objet fautif, un objet du document de l'application, avec ou sans identifiant ; il sert aussi de clé, comparé par égalité (objet, propriété, position, sévérité, règle et paramètres). C'est une table de correspondance tenue à côté, comme une `Map<Problem, Object>` en Java plutôt qu'une référence du modèle : le Store n'a aucune notion de référence entre documents.

**Une table qui désigne son document.** Le widget `Table` a une clé `document` (`"ortelia:problems"`), et `CheckedTableView` un énuméré `TableDocument { App, Problems }` : ses indices (`data`, `class`) se lisent dans le modèle de ce document. Une table des problèmes refuse `receive`, `toolbar`, `contextMenu` et `presentations`, et accepte `send`. `app.json` passe au format 0.23.

**Des colonnes d'Ortelia.** Sans présentation, la table déduit ses colonnes des attributs de `Problem`, dans l'ordre du modèle. Ses en-têtes et les textes des sévérités viennent des catalogues d'Ortelia (`ui.ftl`), mis sous forme de libellés de l'application (`problems::labels`, clés `Problem.severity`, `Severity.ERROR`…) et lus par un `LabelLookup` sur le modèle intégré, repris au changement de langue. Le texte d'une sévérité porte son symbole (`✖ Erreur`) : le filtre le trouve ; le tri, sur la valeur, suit l'ordre des littéraux, donc la gravité.

**Un document neuf à chaque reconstruction.** Le document est reconstruit à chaque révision validée et à chaque changement de langue. Les textes de chaque problème (message, libellé de l'objet et de son conteneur par les libellés du jeu par défaut, libellés des propriétés) sont rendus avec un cache par message : 100 000 valeurs obligatoires absentes donnent un seul rendu Fluent. La liste est construite par le constructeur de fragments, comme la lecture d'une source, et greffée en une transaction dans un `Document` neuf, qui reprend la révision du précédent (`Document::starting_at`) : le Store ne réutilisant jamais un identifiant, un document dont on remplacerait la liste grossirait pendant toute la session, et une table reconnaît un contenu nouveau à sa révision. Mesuré par `table-bench` : environ 60 ms pour 100 000 problèmes, validation et préparation de la table comprises (WSL2, release).

**Une sélection gardée, une reconstruction silencieuse.** Les identifiants changeant à chaque reconstruction, la présentation retrouve la sélection, la ligne d'ancrage et la ligne courante de chaque table des problèmes par leurs clés dans le nouveau document (`TableView::remap`), puis prépare la table aussitôt. L'événement de cette préparation est jeté : une reconstruction n'envoie jamais rien, seule l'action de l'utilisateur envoie.

**Des objets fautifs envoyés.** L'événement d'une table des problèmes est traduit avant le broker : chaque problème sélectionné est remplacé par son objet fautif, dans l'ordre de la liste, sans doublon. Le broker ne change pas : ses événements ne portent que des objets du document de l'application, et un identifiant du document des problèmes ne sort jamais du module `problems` et de sa table.

**Un arbre qui suit la sélection.** Un arbre qui déclare `followSelection` (avec `receive`) a un bouton de suivi, actif ou inactif (`TreeView::follow`, `TreeIntent::ToggleFollow`, état gardé dans `app.session.json`, clé `trees`). Actif, une sélection reçue remplace chaque objet que l'arbre ne montre pas par son plus proche ancêtre montré (une condition par sa contrainte dans l'éditeur), sans doublon, déplie les nœuds au-dessus de chacun, et avance le compteur `cursor_moves` que l'interface lit déjà pour défiler une fois jusqu'à la ligne courante. Inactif, la réception reste celle d'avant. L'interface dessine le bouton dans un panneau du haut de la vue (`Panel::top`), pour que les lignes reçoivent exactement la hauteur restante : un `Button::selectable` dont l'état est exposé à AccessKit, à l'icône `icons/follow.svg` dessinée pour Ortelia, enregistrée avec les marques de sévérité.

**Un objet montré en ligne, montré par son ancêtre.** Un formulaire qui reçoit un objet montré comme ligne d'un champ de contenu dans le formulaire d'un de ses ancêtres (selon les formulaires de la vue, leurs conditions comprises) montre cet ancêtre, et la règle reprend depuis lui. Rien n'est propre à l'éditeur : c'est la configuration des formulaires qui le dit. Le changement passe par le chemin d'une sélection : la boîte des modifications non appliquées protège une copie de travail.

**Décisions**

- **D159.** Les problèmes sont rangés dans un document dérivé, tenu par la présentation, en lecture seule, construit seulement si une vue le désigne.
- **D160.** Le modèle de ce document est un modèle intégré à `ortelia-model`, compilé une fois, distinct de celui de l'application et non citable dans `model.files`.
- **D161.** Le lien d'un problème vers son objet fautif est tenu hors du Store : le `Problem` structuré de la validation, qui sert aussi de clé.
- **D162.** Une table désigne son document par la clé `document` (`TableDocument`) ; une table des problèmes refuse `receive`, `toolbar`, `contextMenu` et `presentations` ; format 0.23.
- **D163.** Les colonnes de la table des problèmes sont celles du modèle intégré, leurs textes ceux des catalogues d'Ortelia, mis en libellés ; le tri par sévérité suit l'ordre des littéraux.
- **D164.** Le document est reconstruit à chaque révision validée et à chaque changement de langue, neuf, en reprenant la révision du précédent ; les messages sont rendus une fois par message distinct.
- **D165.** La sélection d'une table des problèmes est remappée par clé après une reconstruction, qui n'envoie aucun événement.
- **D166.** L'événement d'une table des problèmes est traduit en objets fautifs, dans l'ordre et sans doublon, avant le broker.
- **D167.** Un arbre qui déclare `followSelection` a un bouton de suivi ; actif, une sélection reçue est ramenée aux ancêtres montrés, dépliée et montrée ; son état est gardé dans l'état de session.
- **D168.** Le bouton de suivi est dessiné dans un panneau du haut de la vue, par un `Button::selectable` à l'icône d'Ortelia.
- **D169.** Un formulaire montre l'ancêtre qui montre en ligne l'objet reçu.
- **D170.** Dans l'éditeur de modèles, la table des problèmes occupe le bas de la fenêtre et envoie sur le canal que l'arbre, qui suit la sélection, et le formulaire reçoivent.

## 33. Noms qualifiés

*2026-12-13, changement `noms-qualifies` (incrément 16).*

**Une seule règle, dans `ortelia-model`.** Le module `naming` porte la règle de nommage, utilisée par la compilation des modèles, par le Store, par la configuration et par la lecture et l'écriture des données. Le **nom complet** d'un objet est fait des identifiants de ses contenants qui en ont un, du plus lointain au plus proche, puis du sien, séparés par `.` (`annuaire.Personne`). Un nom lu se **résout** par l'objet dont c'est exactement le nom complet, sinon par le seul objet dont le nom complet finit par `.` suivi de ce nom (`Personne`, `rh.Personne`). Un nom qui convient à plusieurs objets est **ambigu** : il ne désigne rien et il est signalé, avec les noms complets des candidats, jamais lié au hasard. Deux objets ne sont en **doublon** que s'ils ont le même nom complet. La **forme écrite** d'un objet est le plus court suffixe de son nom complet qui le désigne : son identifiant seul tant qu'il n'a pas d'homonyme. Un index (`NameIndex`) range chaque objet sous son nom complet et sous chacun de ses suffixes ; sa clé est un `Cow<str>`, emprunté pendant la compilation, copié pour un index gardé (comme un `std::string_view` qu'on transforme en `std::string`). Aucun format ne change : les fichiers actuels, aux noms tous uniques, se lisent et se réécrivent à l'identique.

**La compilation.** Deux index : les classes, et les types (types de base sous leur nom, énumérés, types de donnée). La super-classe, le type d'un attribut, d'une référence et le type de base d'un type de donnée s'y résolvent ; un nom ambigu est l'erreur `ModelError::AmbiguousName`, située sur sa clé. Le `Model` garde les index et les noms complets : `find_class` et `find_enum` rendent la classe, ou `NameError::Unknown` ou `NameError::Ambiguous(candidats)` ; `class_name` donne la forme écrite, `full_name` le nom complet, et `designating_class_names` les noms qui désignent une classe, du plus court au nom complet, calculés une fois : les clés sous lesquelles la présentation cherche ses libellés.

**Le Store.** Le parcours des objets désignables (`for_each_designation`) sert à la résolution des références, aux doublons d'identifiant de la validation et aux `Designations` : l'index de chaque classe cible et les noms complets des objets. Le Store les garde (`Store::designations`, un `OnceLock`) depuis leur première demande jusqu'à sa prochaine écriture qui peut changer un nom (création, valeur, suppression, déplacement, greffe) ; un changement de lien ne les oublie pas. Une référence s'écrit par la forme écrite de sa cible (`Store::link_names`) ; un brouillon garde ses cibles par leur nom complet, qui les désigne exactement à Appliquer. Une référence non résolue parce que son nom est ambigu est le problème `ProblemKind::AmbiguousReference`, avec ses candidats (dix au plus).

**Une source modifiée par un nom des autres.** Créer un homonyme, en supprimer un, renommer un contenant identifié change la forme écrite de références qui n'ont pas changé, peut-être dans une autre source. Le service garde, pour chaque source, les noms qu'écrivent ses liens, à la lecture, à l'écriture et au remplacement de la source ; après une transaction qui touche les noms (identifiant changé, objet créé, supprimé ou remplacé), il les recalcule et compare. Une source dont un nom a changé est modifiée ; Enregistrer l'écrit qualifiée. Rien n'est recalculé pour un modèle sans référence non contenante, comme l'annuaire.

**Les données et la configuration.** Le `_type_` d'un objet se lit par `find_class` (erreur `LoadErrorKind::AmbiguousClass`) et s'écrit par sa forme écrite. Dans `app.json`, les noms de classe (racine, présentations, formulaires, actions, sélecteurs, conditions `InstanceOf`) se résolvent de même : un nom ambigu est l'erreur `ConfigError::AmbiguousClass` (`ConditionErrorKind::AmbiguousClass` dans une condition). Une clé de libellé se lit d'abord entière comme un nom de classe, sinon son dernier segment est une propriété ou un littéral et le reste un nom de classe ou d'énuméré (`rh.Personne.nom`) ; une clé ambiguë est l'avertissement `ConfigWarning::AmbiguousLabelKey` et ne libelle rien. La présentation cherche un libellé sous chaque nom qui désigne l'élément ; une référence se montre par la forme écrite de sa cible ; un libellé manquant, par la forme écrite entre `#`.

**Deux garde-fous.** Le nom complet joignant ses segments par `.`, un identifiant qui contient un point se confondrait avec le nom d'un objet dans un contenant (`J.Dupont`) : la validation le signale pour tout objet qu'une référence peut désigner (`ProblemKind::IdentifierSeparator`, document et copie de travail). Un brouillon garde ses cibles par leur nom complet : il retient ceux qui désignaient un objet du document à sa dernière vérification (`Draft::lost_targets`), et il est abandonné, comme en D131, si l'un de ceux qu'il tient encore ne désigne plus rien, son contenant ayant été renommé ailleurs ; une cible choisie dans le brouillon, prise parmi les objets du document, est suivie de même, et un nom remplacé dans le brouillon ne compte plus. Une cible supprimée en gardant les identifiants laisse aux références qui la désignaient sa forme écrite d'avant la suppression (`rh.Personne` quand `Personne` seul convient aussi à un homonyme) : le nom ne se résout jamais vers l'homonyme.

**Mesure.** `table-bench` sur 100 000 personnes : validation (7 ms), écriture (42 ms) et reconstruction des problèmes (62 ms) inchangées (WSL2, release).

**Décisions**

- **D171.** Une seule règle de nommage (nom complet, résolution par le nom complet puis par un suffixe unique, ambiguïté, doublon par le nom complet, forme écrite), dans le module `naming` de `ortelia-model`, pour les modèles, les données et la configuration ; aucun changement de format.
- **D172.** La compilation résout les noms de classe et de type par deux index ; un nom ambigu est l'erreur `AmbiguousName` ; le `Model` garde les index, les noms complets et les noms qui désignent chaque classe et chaque énuméré.
- **D173.** Le Store résout, écrit et compte les doublons par la même règle ; il garde ses `Designations` jusqu'à sa prochaine écriture qui peut changer un nom ; un brouillon garde ses cibles par leur nom complet.
- **D174.** Une référence non résolue parce qu'ambiguë est un problème qui cite ses candidats.
- **D175.** Une transaction qui touche les noms rend modifiée toute source dont un lien écrirait un autre nom.
- **D176.** Le `_type_` se lit par la règle et s'écrit par la forme écrite.
- **D177.** Les noms de classe de `app.json` se résolvent par la règle (erreur `AmbiguousClass`) ; une clé de libellé se lit entière d'abord, puis par son dernier segment ; une clé ambiguë est un avertissement et ne libelle rien.
- **D178.** La présentation montre une référence par la forme écrite de sa cible et cherche un libellé sous chaque nom qui désigne l'élément.
- **D179.** Un identifiant qu'une référence peut désigner ne contient pas `.` : la validation le signale.
- **D180.** Un brouillon dont une cible, gardée par nom complet, ne désigne plus rien est abandonné.

## 34. Imports entre fichiers de modèle

*2026-12-14, changement `imports` (incrément 16).*

**Un modèle racine et ses imports.** Un fichier de modèle (format 0.8) déclare ses imports, une liste d'objets `{ "model": … }` : un chemin relatif à son propre dossier, ou le nom réservé d'un modèle intégré (`ortelia:metamodel`). `app.json` (format 0.24) ne cite plus qu'un fichier, `model.file` ; les autres modèles viennent par ses imports, de proche en proche. Le métamodèle décrit les imports (classe `Import`, référence `Model.imports` avant `packages`).

**Le parcours dans `ortelia-model`, la lecture dans le service.** `Model::load_from(racine, lecteur)` suit les imports en profondeur, imports d'abord, dans l'ordre déclaré, et compile les fichiers dans cet ordre, comme un éditeur de liens qui lit les bibliothèques avant le programme. Le lecteur est une fermeture fournie par le service (`&mut dyn FnMut`, comme une `BiFunction` de Java passée en paramètre) : il reçoit la clé du fichier qui importe et l'import écrit, et rend la clé du fichier lu (son chemin canonique), son nom pour les messages et son texte. Un fichier est chargé une fois par clé : un losange d'imports, le même fichier atteint par deux chemins ou le métamodèle importé deux fois ne compilent qu'un exemplaire. Un import d'une clé en cours de chargement est un cycle (`ImportCycle`, fichiers joints par ` -> `) ; un import introuvable (`ImportNotFound`) ou illisible (`ImportUnreadable`) est situé dans le fichier qui importe ; toutes les erreurs de lecture sont rendues ensemble, et rien n'est compilé tant qu'il y en a. Les noms réservés sont traités par `ortelia-model` : le lecteur ne voit que des chemins. Un fichier racine introuvable reste une erreur du système sur son chemin complet, vérifiée par le service avant le chargement.

**Le périmètre d'un fichier.** Un fichier voit ses propres déclarations et celles des fichiers qu'il importe directement, comme une classe Java voit ce qu'elle importe, pas ce qu'importent ses imports. La compilation reçoit, pour chaque fichier, son nom, s'il est intégré et son périmètre (`FileInfo`) ; elle construit un index des classes et un des types par périmètre distinct, partagé par les fichiers de même périmètre. La super-classe, le type d'une propriété, le type de base d'un type de donnée et la classe d'un `InstanceOf` d'une contrainte (`check_condition_in`, `ClassNames::Scope`) se résolvent dans le périmètre du fichier qui les déclare. Un nom absent du périmètre mais déclaré par un seul fichier chargé est l'erreur `NotImported`, qui nomme ce fichier. Les doublons se cherchent toujours parmi tous les modèles chargés, et `app.json`, le `_type_` des données et les clés de libellé voient tous les modèles chargés.

**L'analyse d'un modèle édité.** Elle convertit les imports du document (un import sans modèle est écarté, la validation signalant la valeur manquante), compile d'abord, une fois, les modèles intégrés qu'ils importent, puis les modèles du document, qui voient les modèles du document et leurs modèles intégrés importés. Elle ne lit aucun fichier : un import d'un fichier n'est pas suivi. Un nom réservé inconnu est un problème posé sur l'objet `Import` (`ModelError::UnknownBuiltin`). Les classes des modèles intégrés, compilées d'abord, n'ont pas d'objet dans le document.

**Décisions**

- **D181.** Le parcours des imports est dans `ortelia-model` (`Model::load_from`), la lecture des fichiers dans `ortelia-service`, par une fermeture qui rend la clé, le nom et le texte d'un fichier.
- **D182.** Parcours en profondeur, imports d'abord, chaque fichier chargé une fois par clé ; cycle, import introuvable ou illisible signalés dans le fichier qui importe ; un modèle intégré importé deux fois n'est chargé qu'une fois.
- **D183.** Un fichier voit ses déclarations et celles de ses imports directs ; index par périmètre dans la compilation ; erreur `NotImported`.
- **D184.** La classe d'un `InstanceOf` d'une contrainte se cherche dans le périmètre de son fichier ; `app.json` voit tous les modèles chargés.
- **D185.** Fichiers de modèle au format 0.8 : `imports`, classe `Import` du métamodèle.
- **D186.** `app.json` au format 0.24 : `model.file`, un seul fichier racine ou nom réservé.
- **D187.** L'analyse compile les modèles intégrés importés par les modèles du document, sans lire de fichier.
- **D188.** L'éditeur de modèles importe le métamodèle intégré, montre les imports avant les packages et en crée par « Nouveau > Nouvel import ».

## 35. Modèles importés dans l'espace de travail

*2026-12-14, changement `modeles-importes` (incrément 16).*

**Une source qui suit les imports d'une autre.** Une source `ModelImports` de `app.json` (format 0.25 : `id`, `of`, `target`, `label`) suit la source `File` nommée par `of`, qui lit un modèle du métamodèle intégré. Elle tient, dans sa cible, une liste de `Model`, un objet par fichier atteint par les imports de ce modèle, de proche en proche, chaque fichier une fois, noms réservés compris : c'est le premier cas des sources dynamiques, dont le nombre de fichiers vient des données. Elle est toujours en lecture seule : ses objets ont des champs désactivés, aucune action ne crée ni ne supprime en eux, Enregistrer ne l'écrit jamais, et son état ne va pas dans `app.session.json`. Les sources `ModelImports` forment une liste à part des sources `File` (`CheckedApp.model_imports`, `AppContext.model_imports`) : les indices des sources des actions, l'état de session et Enregistrer ne changent pas.

**Le même parcours pour la compilation et pour la source.** `ImportGraph::walk(départ, imports, lecteur)` (`ortelia-model`) rend les fichiers atteints, en ordre postfixe, avec ce que donne chaque import (`ImportOutcome` : un fichier, une erreur de chargement, ou rien pour un import sans modèle) ; `Model::load_from` le compile, la source le lit comme données. Le lecteur est celui de l'ouverture : un import relatif au fichier qui importe, au départ l'emplacement de la source suivie ; sans emplacement (Nouveau), seuls les noms réservés se chargent.

**Recalcul par signature.** `AppContext::refresh_model_imports` compare la signature de la source suivie (son emplacement, et les objets `Import` de ses modèles avec leur texte) à la dernière : égale, rien n'est lu ; sinon, le parcours est refait, les fichiers qui entrent sont lus par `read_json` et ajoutés à la fin de la liste par `Edit::append` (changement `Change::Appended`), ceux qui sortent supprimés, dans une transaction ; ceux qui restent gardent leur objet. Le service l'appelle à l'ouverture et à la fin de ses opérations de source (Nouveau, Ouvrir, Recharger, Enregistrer sous), la présentation après chaque intention, avant la validation : un import ajouté et appliqué dans le formulaire charge son modèle aussitôt.

**Les vrais périmètres dans l'analyse.** Le service relie chaque objet `Import` atteint au modèle chargé qu'il désigne, ou à l'erreur de son chargement (`analysis::ImportLinks` : cibles, modèles lus depuis un nom réservé, nom écrit de chaque fichier). Avec ces liens (`analyze_with`), un modèle du document voit lui-même et les modèles que désignent ses imports directs, comme à l'ouverture d'une application : l'éditeur et `Model::load_from` portent le même jugement sur un modèle. Un modèle lu depuis un nom réservé est compilé comme intégré et remplace le modèle intégré (pas de seconde compilation). Un import en échec est un problème `ProblemKind::Import` sur la propriété `model` de l'objet `Import`.

**Cibles visibles.** `Analysis::visible(store, depuis, cible)` remonte au modèle de chacun : vrai si l'un n'est dans aucun modèle (les types de base) ou si le modèle de la cible est visible depuis celui de l'objet. La liste d'une référence ne propose que les cibles visibles, la cible actuelle restant montrée ; la boîte de choix d'un sélecteur de réponse `Objects` montre tout l'arbre mais ne laisse choisir que les objets visibles.

**Le nom écrit dans l'arbre.** Le libellé de l'objet qui tient un modèle importé, dans l'arbre comme dans une boîte de choix, est suivi du nom du fichier tel que l'import l'écrit (`Modèle (ortelia:metamodel)`, `Modèle (rh.model.json)`), commun aux deux langues comme le `* ` d'une source modifiée (`AppContext::imported_entry_name`, `tree::with_entry_name`).

**Décisions**

- **D189.** Le parcours des imports (`ImportGraph`) est séparé de la compilation, pour l'ouverture d'une application et pour la source des modèles importés.
- **D190.** La source `ModelImports` (`app.json` 0.25) suit une source `File` qui lit un `Model`, dans une liste de `Model` ; elle est à part des sources `File`, et une action de source ne la cite pas.
- **D191.** Recalcul par signature des imports, par le service à ses opérations de source et par la présentation après chaque intention ; fichiers qui entrent ajoutés par `Edit::append` dans une transaction, ceux qui restent gardés.
- **D192.** La correspondance des imports (`ImportLinks`) est construite par le service et passée à l'analyse, qui donne à chaque modèle son vrai périmètre ; import en échec en problème sur l'import.
- **D193.** Un modèle intégré chargé comme donnée remplace le modèle intégré dans l'analyse.
- **D194.** Les listes de référence et les boîtes de choix d'objets ne proposent que les cibles visibles depuis le modèle de l'objet édité.
- **D195.** Le nom écrit du fichier suit le libellé d'un modèle importé, dans l'arbre et dans les boîtes de choix.
- **D196.** L'éditeur de modèles : `Workspace.imported` (`ImportedModels`), source `modeles-importes`, nœud « Modèles importés » après les types de base, sélecteur `classe` depuis la racine (modèle édité puis modèles importés).

## 36. Fenêtre de design

*2026-12-14, changement `fenetre-design` (incrément 17).*

**L'éditeur devient une ressource.** L'application de design (l'éditeur de modèles : `app.json`, `editor.model.json`, `base-types.json`, icônes) est incluse dans `ortelia-service` (`crates/ortelia-service/builtin/design/`, `include_bytes!`) et lue en mémoire sous les noms `ortelia:design/…`. Le module `builtin` du service est le seul point de lecture des fichiers : `app.json`, modèles, sources et icônes ; il lit le disque pour tout autre chemin. Un nom relatif cité par un fichier inclus se résout comme un chemin relatif, à partir de `ortelia:design/`. Rien n'est jamais écrit sous un nom inclus. Le métamodèle passe dans `crates/ortelia-model/builtin/`, à côté de `problems.model.json` ; `examples/model-editor/` disparaît.

**Ouverte sur le modèle de l'application.** `AppContext::open_design(modèle)` ouvre `ortelia:design/app.json` avec, pour sa source `modele` (sans `file`), le modèle racine de l'application (`AppContext::model_file`, `None` pour un nom réservé). Sa source `modeles-importes` suit ses imports (incrément 16). Son menu « Fichier » n'a que Recharger, Enregistrer et Quitter : ouvrir un autre fichier la détacherait de l'application.

**Le mode design dans la présentation.** `AppState` tient l'application de design (`DesignSession`, module `design`). Les intentions de la fenêtre de design lui sont passées enveloppées (`Intent::Design`) ; `ToggleDesign` et `CloseDesign` sont traitées par l'application. Sortir du mode design, c'est fermer l'application de design : sa boîte « Modifications non enregistrées » décide si ses modèles sont modifiés. La fermeture de la fenêtre principale demande d'abord pour les modèles, puis pour les données ; l'application de design est gardée jusqu'à la dernière réponse, et Annuler, à l'une ou l'autre, garde les deux fenêtres. L'application de design suit la langue de l'application quand elle l'offre. Les données de l'application restent modifiables.

**Une action de la fenêtre.** `ToggleDesign` (`app.json` 0.26) est une action de la fenêtre comme `SaveAll` et `Quit` ; la barre par défaut l'ajoute dans « Affichage », case « Mode design », Ctrl+Maj+D ; une entrée de menu à bascule a un état coché (`MenuNode::Item::checked`). Elle est grisée quand le modèle racine est un nom réservé. `ortelia --design [chemin]` l'envoie avant la première image.

**Une seconde fenêtre native.** L'interface dessine l'application de design par `show_viewport_immediate`, après la fenêtre principale, par la même fonction que celle-ci (`draw_main_window`), avec ses tuiles à elle. Les identifiants d'egui de ses widgets et les URI de ses icônes sont salés par application (module `scope` de l'interface ; `ui.push_id` pour les identifiants relatifs). Sa taille et sa position (sauf sous Wayland) vont dans l'état de session (clé `design`), jamais le mode lui-même.

**Les tests.** Un éditeur d'essai (`ortelia_service::test_apps`, feature `test-support`), écrit dans un dossier temporaire à partir des fichiers inclus, garde Nouveau, Ouvrir et Enregistrer sous pour les tests des actions de source ; `AppState::open_design_on` ouvre l'application de design seule sur un modèle.

**Décisions**

- **D197.** Les fichiers de l'application de design sont inclus dans l'exécutable et lus en mémoire sous des noms réservés `ortelia:design/…`, par un seul module de lecture du service.
- **D198.** Chaque ressource est dans la crate qui l'inclut : le métamodèle dans `ortelia-model`, l'application de design dans `ortelia-service`.
- **D199.** Un éditeur d'essai, écrit par les tests à partir des fichiers inclus, garde les actions de source que l'éditeur inclus n'a plus.
- **D200.** L'application de design s'ouvre sur le modèle racine de l'application (`open_design`), sans état de session à elle.
- **D201.** La présentation tient l'application de design dans `AppState` ; les intentions de la fenêtre de design sont enveloppées.
- **D202.** `ToggleDesign` est une action de la fenêtre (`app.json` 0.26), case cochée de la barre par défaut, Ctrl+Maj+D.
- **D203.** La fenêtre de design est une seconde fenêtre native, dessinée comme la principale, ses identifiants et ses icônes salés par application.
- **D204.** Sortir du mode design ferme l'application de design, après sa boîte des modifications ; la fermeture de la fenêtre principale demande pour les modèles puis pour les données ; la langue suit celle de l'application.
- **D205.** Taille et position de la fenêtre de design dans l'état de session, pas le mode.
- **D206.** `ortelia --design [chemin]` ouvre directement en mode design.
- **D207.** Deux textes d'Ortelia : `action-toggle-design` et `design-title`.

## 37. Aperçu du modèle

*2026-12-15, changement `apercu-modele` (incrément 17).*

**Le modèle de l'analyse.** En mode design, l'application suit les modèles de la fenêtre de design. Leur analyse les compile déjà à chaque révision : sans erreur, son modèle est complet (`Analysis::whole`) et sert tel quel à l'aperçu. Aucune seconde compilation.

**L'identité des éléments.** L'analyse dit quel objet de l'éditeur déclare chaque classe, attribut, référence, énuméré et littéral (`ModelElements`). `ElementMap` fait correspondre deux modèles par ces objets, puis par les noms pour ce qui reste : un renommage garde les valeurs. Le modèle lu à l'ouverture de l'application, qui n'a pas d'objets, est associé par les noms ; Recharger, qui donne des objets neufs, traduit les anciens.

**Une conversion de document à document.** Un Store est lié à son modèle : changer de modèle demande un nouveau Store. `convert` (`ortelia-model`) recrée les objets dans leur ordre, copie ou relit les valeurs, pose les liens ensuite, et compte ce que le nouveau modèle n'accepte pas. `AppContext::rebuild` (`ortelia-service`) vérifie d'abord `app.json` contre le nouveau modèle, sans rien changer en cas d'erreur, puis convertit et reprend les sources. Une source est modifiée si elle l'était, ou si sa forme écrite n'est plus celle du fichier (comparaison de leurs empreintes).

**L'état de référence.** Une conversion ne part jamais d'un document converti, auquel des valeurs peuvent manquer, mais de la référence : les données de l'entrée en mode design, puis celles de l'application après chaque modification ou écriture. Un type changé puis remis rend donc ses valeurs. Tant que rien n'est converti, la référence est l'application elle-même : pas de second document en mémoire.

**Quand.** `AppState::refresh_preview` finit chaque intention (module `preview`). La reconstruction attend qu'aucune boîte ni saisie non appliquée n'occupe la fenêtre principale. Modèles en erreur, ou `app.json` qui n'est plus valide : l'application garde son dernier état, et la barre d'état des deux fenêtres dit « Aperçu non à jour ».

**Les vues.** Elles sont construites comme à l'ouverture, reçoivent l'état de session, puis la sélection, le pliage et l'objet montré des anciennes, traduits par la table des objets. Les tuiles d'egui ne changent pas : `app.json` est le même.

**Le modèle et les données d'accord.** Toute écriture des données qui suivent un modèle non enregistré passe par une boîte, qui écrit le modèle d'abord. Enregistrer un modèle auquel les fichiers de données ne correspondraient plus propose de les écrire aussi. À la sortie, l'application revient au modèle du fichier par la même conversion ; à la fermeture, une conversion d'essai dit si les données ont d'autres modifications que celles du modèle abandonné.

**Décisions**

- **D208.** Le modèle de l'aperçu est celui de l'analyse, quand aucun problème n'est une erreur.
- **D209.** Les éléments de deux modèles se correspondent par l'objet de l'éditeur qui les déclare, puis par le nom.
- **D210.** Les données sont converties de document à document (`convert`), sans JSON.
- **D211.** `AppContext::rebuild` rend un nouveau contexte sans toucher à l'ancien ; une source est réécrite si la forme écrite de sa branche diffère de celle du fichier.
- **D212.** Chaque conversion part de l'état de référence, que chaque modification ou écriture des données fait avancer.
- **D213.** La reconstruction finit chaque intention, une fois par révision des modèles, et attend une fenêtre principale libre.
- **D214.** Les vues sont construites comme à l'ouverture, puis reprennent leur état ; les tuiles sont gardées.
- **D215.** Le modèle est écrit avant les données qui le suivent ; une boîte le demande, dans la fenêtre qui enregistre.
- **D216.** La sortie revient au modèle du fichier ; la fermeture ne compte pas les modifications dues à un modèle abandonné.
- **D217.** Deux indicateurs dans la barre d'état : aperçu non à jour, et nombre de valeurs absentes.

## 38. Format de la configuration

*2026-12-17, changement `format-configuration` (incrément 18).*

**Pourquoi.** `app.json` sera lu comme les données d'un modèle, `app.model.json` (changement suivant). Le format 0.27 n'a donc plus que des contenances, des noms et des attributs simples : ni dictionnaire, ni liste de valeurs, ni `_type_` porté par deux objets différents.

**Deux genres de libellé.** `labels` est une liste polymorphe. Un `ElementLabel` nomme un élément du modèle (`element`, une classe, un énuméré, une propriété ou un littéral, par la règle des noms qualifiés), et au besoin la classe avec laquelle une propriété est montrée (`class`). Un `TextLabel` porte une clé libre (`key`), que citent les titres, les menus, les actions et les messages des contraintes. Chacun contient ses textes, un par langue.

**Résolus une fois.** La vérification range les noms des éléments du modèle (`ElementNames`, `ortelia-model`), y résout chaque libellé, puis jette cet index. `Labels` a deux tables par langue : les textes par clé, les éléments par `(Element, classe)`. La présentation cherche un élément, jamais un nom qu'elle compose : pour un attribut, de la classe montrée à celle qui le déclare.

**L'application vide.** Un `app.json` peut ne déclarer ni modèle, ni classe racine, ni contenu de fenêtre : il s'ouvre sur une fenêtre réduite à sa barre de menus. Sans `model`, le modèle est vide (`Model::empty`) ; sans racine, le document n'a pas d'objet et n'en aura jamais (`Document::without_root`). Ce qui demande un modèle ou une racine (une source, une vue de données, une création…) est refusé par la vérification, une erreur par déclaration. Le reste du code peut donc continuer d'appeler `Document::root()`. Le contenu absent est traité à un seul endroit de la présentation, `WindowLayout`, dont les méthodes rendent alors « aucune vue » ; l'interface reçoit `MainContent::Nothing`.

**Décisions**

- **D218.** Deux genres de libellé, `ElementLabel` et `TextLabel`, chacun avec ses textes par langue ; pas de point dans une clé.
- **D219.** L'élément d'un libellé est résolu une fois, à la vérification, par la règle des noms qualifiés (`ElementNames`).
- **D220.** Un libellé d'élément qui ne désigne rien, ou un second libellé du même élément, est ignoré avec un avertissement ; une clé de texte en double ou une langue non déclarée, une erreur.
- **D221.** Le poids d'un enfant de split est porté par l'enfant ; sans poids, il reçoit la moyenne des poids déclarés.
- **D222.** Le séparateur d'un menu est un `MenuSeparator` ; `Separator` reste celui d'un formulaire.
- **D223.** Sans modèle, un modèle vide ; sans racine, un document sans objet, et `Document::root()` garde sa signature.
- **D224.** Une déclaration qui demande un modèle ou une racine absents donne une erreur qui la nomme ; sans modèle, ces erreurs sont rendues seules.
- **D225.** Le contenu de la fenêtre est facultatif : la fenêtre n'a alors que ses menus.
- **D226.** Les points des clés libres deviennent des tirets.

## 39. Configuration lue comme des données

*2026-12-18, changement `modele-configuration` (incrément 18).*

**Pourquoi.** Le mode design éditera `app.json` comme il édite un modèle : dans un arbre, des formulaires et des listes, sans écran propre. Il faut donc un modèle du format, et la garantie qu'une configuration lue puis écrite par lui reste la même.

**Un second modèle intégré.** `app.model.json` (`crates/ortelia-model/builtin/`, nom réservé `ortelia:app`, package `ortelia.app`) décrit chaque objet de `app.json`. Il importe `ortelia:metamodel`, dont il prend les conditions et les classes que la configuration désigne. L'analyse compile les modèles intégrés importés par un modèle intégré, chacun une fois. `Model::metamodel_class` ne rend toujours que les classes du métamodèle.

**Des noms aux références.** Une clé qui cite un autre objet (texte, icône, canal, action, source, jeu, sélecteur, langue) est une référence non contenante, comme celle qui cite une classe du modèle de l'application. Renommer une classe dans un document qui tient les deux met donc la configuration à jour. Les chemins (`path`, `data`, `target`) restent des textes jusqu'à l'incrément 19.

**Le nom d'une propriété.** Un libellé désigne une classe, une propriété ou un littéral : ces trois genres ont une super-classe, `ModelElement`. Seule, la règle du plus court suffixe écrirait `nom` pour `Personne.nom`. Une classe du modèle peut déclarer `qualified` : le nom écrit de ses objets garde celui de leur contenant.

**Deux gardes.** `tests/app_schema.rs` (`ortelia-model`) compare le modèle au schéma généré : classes, clés, types, énumérations, genres de chaque famille. Les tests de `ortelia-service` et de `ortelia-presentation` lisent les deux `app.json` du dépôt, les écrivent, et comparent les déclarations, les octets de la seconde écriture et tous les textes montrés.

**Un éditeur d'essai.** `cargo xtask config-editor --out <dossier>` écrit une application construite sans code : l'éditeur de modèles, avec en plus la configuration (`crates/ortelia-service/test-apps/config-editor/`). L'exécutable ne l'inclut pas. Une condition n'y a pas encore de champs typés : son contexte est une présentation et non une contrainte.

**Décisions**

- **D227.** Modèle intégré `ortelia:app`, dans `ortelia-model`, qui importe le métamodèle ; sa version est comparée à celle du format par un test de `ortelia-config`.
- **D228.** Une classe par genre d'objet, du nom de son `_type_`, et une super-classe abstraite par famille ; aucun nom commun avec le métamodèle.
- **D229.** Les noms cités sont des références non contenantes, les chemins des textes.
- **D230.** `qualified` d'une classe, hérité : le nom écrit garde au moins l'identifiant du contenant. La résolution d'un nom ne change pas.
- **D231.** `ModelElement`, super-classe de `Class`, `Feature` et `EnumLiteral` dans le métamodèle.
- **D232.** Une liste vide et une liste absente ont le même sens dans `app.json` ; une section vide (`"tree": {}`) est un objet, qui arrête l'héritage.
- **D233.** Conformité au schéma et aller-retour des deux configurations gardés par des tests.
- **D234.** Éditeur de configuration d'essai bâti sur l'application de design, hors de l'exécutable.

Formats : fichiers de modèle 0.9, `app.json` 0.28.

## 40. Configuration éditée dans la fenêtre de design

*2026-12-23, changement `configuration-design` (incrément 19, premier de quatre).*

**Pourquoi.** `app.json` se lit comme des données depuis la section 39. Il reste à l'éditer là où l'on édite le modèle, et à dire sur l'objet fautif ce que l'ouverture refuserait.

**Une source de plus.** L'application de design a une source `application`, sans fichier déclaré : son emplacement, le `app.json` ouvert, est donné à l'ouverture, comme celui du modèle. Modifications, enregistrement et rechargement sont ceux de toute source.

**Un nœud ou un formulaire.** Un contenu appliqué remplace ses objets : une référence venue d'ailleurs vers l'un d'eux ne se retrouve plus. Ce que d'autres désignent (canal, action, icône, libellé…) a donc un nœud dans l'arbre ; ce qui n'est qu'une partie de son conteneur se montre dans le formulaire de celui-ci. Les colonnes d'une table s'y montrent en table (`ContentTable`).

**Vérifier ce qui serait écrit.** À chaque révision, la branche est écrite en JSON, lue et vérifiée par le code de l'ouverture : ce qui est dit ne diffère jamais de ce que l'ouverture ferait. Sur la plus grande configuration du dépôt, cela prend 2 ms.

**De l'erreur à l'objet.** Une erreur porte sa position dans le fichier (`presentations[2].table.columns[1]`, clé `path`). Le modèle `ortelia:app` nomme ses propriétés comme les clés : suivre la position dans le document mène à l'objet et au champ.

**Décisions**

- **D235.** Source `application`, facultative ; sans configuration, la branche reste vide (aucun objet créé) et l'éditeur édite un modèle seul.
- **D236.** Un nœud pour ce que d'autres désignent, le formulaire du conteneur pour le reste.
- **D237.** Widget de champ `ContentTable`, déclaré et vérifié : une liste d'une seule classe concrète, sans contenu imbriqué.
- **D238.** Une table est une autre façon de dessiner les mêmes lignes : brouillon, intentions et validation ne changent pas.
- **D239.** Les erreurs de la vérification passent par un collecteur qui tient la position courante ; un test échoue pour une erreur sans position testée.
- **D240.** `Model::builtin_class` reconnaît une classe d'un modèle intégré ; la position se suit depuis l'objet `Application`.
- **D241.** Vérification à chaque révision par l'aller-retour JSON, contre le modèle de l'analyse, si les modèles n'ont pas d'erreur ; trois états : non vérifiée, valide, empêche l'ouverture.
- **D242.** `ProblemKind::Configuration` porte un message rendu par les catalogues.
- **D243.** Les erreurs de la configuration éditée ne comptent pas contre les modèles : elles ne figent pas l'aperçu.
- **D244.** Enregistrer une configuration qui empêche l'ouverture se confirme ; une boîte qui propose déjà d'écrire porte la phrase, sans seconde question.
- **D245.** Une action `Create` par référence de contenance de l'arbre et par classe concrète, gardées complètes par un test.
- **D246.** L'éditeur de configuration d'essai (D234) est supprimé.

**Une conséquence.** Un libellé peut désigner une classe, une propriété ou un littéral. Deux propriétés de même nom dans une classe sont donc des identifiants en double, comme deux classes de même nom, et la validation l'emporte sur l'erreur de compilation.

Format : `app.json` 0.29.

## 41. Aperçu de la configuration

*2026-12-23, changement `apercu-configuration` (incrément 19, deuxième de quatre).*

**Pourquoi.** `app.json` s'édite dans la fenêtre de design (section 40), mais ne se voyait qu'à la réouverture ; et l'état de session y remettait les anciennes largeurs, l'ancien ordre et les anciennes parts par-dessus les nouveaux.

**Un couple.** L'application suit le modèle et la configuration de la même révision, ou reste comme elle est. Renommer une classe citée par `app.json` se suit donc aussitôt, les deux changeant ensemble.

**Garder le document.** Un changement de disposition ne touche pas aux données : les vues sont reconstruites sur le même document, sans conversion (45 ms pour 100 000 personnes). Le document n'est converti, ou une source relue, que si les modèles, la racine ou les sources changent.

**Déclaré avant, déclaré après.** Une valeur dont la déclaration change prend la nouvelle ; toute autre garde le réglage de l'utilisateur. La comparaison de deux déclarations suffit : rien ne dit, dans l'état de session, ce que l'utilisateur a réglé lui-même.

**Décisions**

- **D247.** La configuration vérifiée à la révision est celle que l'aperçu suit ; en erreur, elle fige aussi le modèle.
- **D248.** `reconfigure` garde le document ; `rebuild`, qui reçoit la configuration, le convertit.
- **D249.** Sources associées par identifiant, sinon par fichier et branche ; une source changée est lue comme à l'ouverture, et refusée si l'utilisateur l'a modifiée.
- **D250.** Après la lecture d'une source, l'application devient l'état de référence si aucune valeur n'est absente.
- **D251.** `session::merge(utilisateur, déclaré avant, déclaré après)` ; une liste de colonnes changée impose son ordre.
- **D252.** Une vue est reprise si son identifiant et son widget sont les mêmes ; un objet qu'elle ne montre plus quitte sa sélection.
- **D253.** Les données ne dépendent que des fichiers de modèle ; la sortie du mode design revient aux deux fichiers. À la fermeture, l'état de session est ramené aux déclarations du fichier.
- **D254.** Trois raisons d'un aperçu figé : modèles en erreur, configuration en erreur, sources à enregistrer d'abord.
- **D255.** Fichiers d'icônes vérifiés avec la configuration, erreur sur le champ `file` ; un fichier lu n'est relu qu'après la relecture de `app.json`, ou s'il a changé sur le disque (D310).
- **D256.** L'interface reconstruit ses tuiles et ses icônes quand `AppState::generation` et `icons_generation` changent, et demande une fois la taille de `AppState::window_resize`.

## 42. Chemins de la configuration

*2026-12-24, changement `chemins-configuration` (incrément 19, troisième de quatre).*

**Pourquoi.** Les chemins de `app.json` (colonnes, données d'une vue, conditions) se tapaient à la main, sans aide, et renommer un attribut cité figeait l'aperçu.

**D'où part un chemin.** Une colonne part de la classe de sa présentation, une donnée de la classe racine, une condition de l'objet qui la contient. Un sélecteur déclare donc des origines : on remonte les conteneurs de l'objet du champ jusqu'à la première classe citée, puis on suit un chemin. La boîte, le type d'une condition et le suivi d'un renommage partent tous trois de cet objet.

**Décisions**

- **D257.** `origins` d'un sélecteur, liste d'objets `class` et `path` facultatif, exclusive de `source`.
- **D258.** La remontée traverse le brouillon d'un contenu puis le document, et suit la copie de travail : une classe choisie sans appliquer compte aussitôt.
- **D259.** Réponse `DataPath` : `/annuaire/personnes`, ou `/` pour la racine, choisissable.
- **D260.** Dans l'application de design, chaque chemin a un sélecteur qui ne propose que ce que le champ peut désigner ; la saisie reste possible, sauf dans une condition, dont le chemin fixe le type de la valeur.
- **D261.** La classe d'une condition est celle que désigne l'objet source du sélecteur de son chemin, calculée par ligne.
- **D262.** À Appliquer, un identifiant changé est écrit dans les chemins qui passaient par son objet, dans la même transaction, donc sans état intermédiaire en erreur. Seuls les chemins trouvés en entier sont suivis, par la recherche de la boîte. Un sélecteur de source `.` ou `..`, et un objet renommé dans une ligne de contenu, ne sont pas suivis.
- **D263.** `app.json` 0.30 ; les fichiers de modèle restent au format 0.9.

## 43. Application nouvelle ou réparée

*2026-12-24, changement `nouvelle-application` (incrément 19, quatrième de quatre).*

**Pourquoi.** Un dossier vide et une application en panne posaient le même problème : le mode design demandait une application ouverte et un fichier de modèle existant.

**Une application vide, puis l'aperçu.** Dans les deux cas, la fenêtre principale tient une application vide, et la fenêtre de design les fichiers à écrire ou à corriger. L'aperçu fait le reste : dès que le modèle et la configuration n'ont pas d'erreur, il reconstruit l'application, comme après toute modification.

**Décisions**

- **D264.** `AppContext::empty` : une configuration sans modèle, au nom du dossier, sans lire de fichier. L'exécutable la choisit pour un dossier existant sans `app.json` ; un fichier nommé qui n'existe pas reste une erreur.
- **D265.** `DesignFile` : fichier existant, ou à créer avec son contenu de départ. Une source à créer n'est pas modifiée, mais Enregistrer l'écrit ; le modèle seulement si la configuration le cite ou s'il a changé.
- **D266.** La première écriture réserve le nom par `File::create_new` : un fichier apparu entre-temps n'est jamais écrasé.
- **D267.** Tant que le modèle est à créer, son nom suit `model.file`, sauf si ce fichier existe.
- **D268.** Une application est réparable si l'application de design lit vraiment ses deux fichiers, aux versions courantes : l'essai est fait une fois, à l'ouverture en échec.
- **D269.** `Repair` met l'application vide à la place de l'état en échec ; l'état de session est restauré à la première reconstruction, et n'est écrit qu'ensuite. Sortir sans avoir rien pu montrer rouvre l'application depuis ses fichiers. Le code de sortie reste celui du lancement.
- **D270.** `rebuild` reçoit les sources dont le fichier peut manquer : celles que l'`app.json` du début du mode design ne déclare pas. Leurs fichiers sont créés, avec leurs données du moment, quand l'`app.json` enregistré les déclare. Un fichier déclaré qui manque reste une erreur : il a pu être déplacé.

## 44. Libellés dans un formulaire

*2026-12-24, changement `table-libelles` (incrément 20, premier de trois).*

**Pourquoi.** Chaque libellé avait son nœud dans la fenêtre de design : 21 pour l'annuaire, 434 pour l'application de design, sans vue qui montre ensemble les textes de toutes les langues.

**Une table qui sert ailleurs.** Rien n'est propre aux libellés dans le code : `app.json` réunit les langues et les libellés dans un objet, et le formulaire de cet objet les montre par deux mécanismes génériques, un contenu en table de plusieurs classes et une colonne par objet désigné (une par langue ici, une par mois ailleurs).

**Décisions**

- **D271.** `labels` est un objet, `languages` et `items` ; la clé `languages` de l'application disparaît. Format 0.31, sans migration.
- **D272.** `ContentTable` accepte plusieurs classes : ses colonnes sont celles de leurs formulaires, partagées par la même propriété ou la même clé de libellé. Une cellule sans champ pour la classe de sa ligne reste vide.
- **D273.** `ContentColumns` (`by`, `value`) : dans une table, une colonne par objet que la référence `by` peut désigner, pris dans le document, non dans la copie de travail. Un objet que son nom ne désigne pas seul (code vide ou en double) n'a pas de colonne.
- **D274.** Une cellule sans objet se remplit : l'objet est créé dans le brouillon à la première frappe, et retiré quand on quitte la cellule vidée. Les widgets d'une ligne sont nommés par son objet du document (`RowLine::key`), non par sa place : ni la copie ni un filtre ne mêlent les textes.
- **D275.** `Edit::apply_drafts` applique ensemble les brouillons d'un formulaire et refait les liens vers la copie de chaque objet : renommer une langue ou une clé garde ce qui les cite. Un objet retiré, ou dont l'identifiant est effacé, laisse ses références non résolues avec l'identifiant qu'il avait.
- **D276.** Un objet de colonne retiré emporte à Appliquer les objets de sa colonne, dans la même transaction, sauf si un objet ajouté depuis porte le même identifiant.
- **D277.** `filter` d'un `ContentTable` : état de la vue ; une ligne modifiée reste montrée jusqu'au prochain changement du filtre. Le nombre de lignes montrées le suit (`3 / 21`).
- **D278.** Une vraie table (`egui_extras::TableBuilder`, comme celle de la fenêtre), sur toute la largeur du formulaire : elle prend au plus la hauteur visible et défile seule, sous ses en-têtes. Les largeurs des colonnes sont mesurées une fois par objet montré, puis ajustées à la largeur disponible ; celles que l'utilisateur change sont gardées. Une cellule montre son widget sans cadre au repos. Un premier dessin, des champs de formulaire alignés en colonnes, a été refusé au test : on y lisait une liste de champs.
- **D279.** Un objet reçu que le formulaire montre en ligne a sa ligne montrée, une fois ; un filtre qui la cacherait est effacé.
- **D280.** Dans l'application de design, un nœud « Libellés » sans enfant, et un formulaire des langues et des libellés.
- **D281.** Une cible aux noms qualifiés est nommée par le nom que la référence écrit (`Personne.nom`), dans une liste comme dans un en-tête.
- **D282.** Une table a une ligne sélectionnée au plus, et ses boutons au-dessus d'elle (un `+` par classe, Supprimer, et Monter et Descendre pour une liste ordonnée) : les lignes n'ont pas de boutons. Sélection, filtre et tri sont un état de la vue (`TableState`), hors de la copie de travail ; une ligne cachée par le filtre n'est plus sélectionnée.
- **D283.** Un clic sur un en-tête trie une liste sans ordre (`ordered: false`), à l'affichage seulement ; l'ordre est calculé au clic, et une ligne modifiée ensuite ne bouge pas.
- **D284.** Tab va de cellule en cellule, dans l'ordre d'egui : la table défile pour que les lignes voisines soient dessinées, et les boutons `…` et du calendrier d'une cellule modifiable ne prennent pas le focus.

## 45. Création d'un objet depuis un champ

*2026-12-24, changement `creation-texte` (incrément 20, deuxième de trois).*

**Pourquoi.** Donner un libellé à une action demandait de quitter son formulaire, de créer le texte dans « Libellés », puis de revenir le choisir.

**Décisions**

- **D285.** Des créateurs (`creators`), déclarés dans `app.json` et cités par les descripteurs de propriété (`creator`), comme les sélecteurs : une liste (`target`), une classe à identifiant, un titre, un jeu de présentations. Sans descripteur, pas de bouton. Format 0.32, sans migration.
- **D286.** Dans l'application de design, un descripteur par référence vers un `TextLabel`, plus celui de `Constraint.message` ; un test nomme un champ oublié.
- **D287.** La boîte tient un formulaire à elle, dont le seul contenu est la liste du créateur en table, avec un brouillon vide d'une ligne : elle montre les cellules de cette ligne l'une sous l'autre. Tant qu'elle est ouverte, les intentions de formulaire sont les siennes.
- **D288.** « Créer » ajoute l'objet à la fin de la liste dans sa propre transaction (`Edit::append_draft`, `Change::Appended`) : les objets déjà là gardent leur identité, et le champ désigne un objet qui existe. Annuler ensuite le formulaire laisse le texte, signalé comme inutilisé.
- **D289.** « Créer » est actif si la validation ne donne aucune erreur sur l'objet et si son nom est libre dans le document ; les problèmes ne sont montrés qu'après la première saisie.
- **D290.** La réponse passe par les intentions du champ qui a ouvert la boîte : l'objet pour une référence, son identifiant pour un attribut texte. La saisie en cours est gardée.
- **D291.** Une suite de boutons après le widget : `…`, puis `+`. Échap ferme la boîte, un clic à côté non : `ModalResponse::should_close`, vrai pour les deux, ne sert pas.
- **D292.** L'application de design déclare le créateur `nouveau-texte` et le jeu `creation`, et édite les créateurs d'une autre application (nœud entre les sélecteurs et la fenêtre).

## 46. Libellés tenus à jour avec le modèle

*2026-12-25, changement `synchro-libelles` (incrément 20, troisième de trois).*

**Pourquoi.** Un attribut ajouté au modèle n'avait pas de libellé, un attribut supprimé laissait le sien en erreur, et rien ne disait ce qui restait à traduire.

**Décisions**

- **D293.** Les libellés suivent les gestes, non le journal : Appliquer qui donne ou change un nom, et la suppression confirmée, écrivent dans leur transaction ce que le module `label_sync` de la présentation a calculé avant elle.
- **D294.** Le libellé d'une classe, d'un attribut, d'une référence ou d'un littéral naît avec son premier nom, qui en est le texte dans la première langue. Un élément déjà nommé, sans libellé, n'en reçoit pas à son renommage.
- **D295.** Un texte suit un renommage tant qu'il est exactement l'ancien nom ; rien ne marque un texte généré dans le fichier.
- **D296.** Une suppression emporte les libellés des éléments supprimés ; la boîte en dit le nombre, et ne les compte pas parmi les références.
- **D297.** Les écarts entre le modèle et les libellés sont calculés par une fonction, sur les objets : éléments sans libellé, libellés sans élément ou en double, textes que rien ne cite. Une boîte les montre, une case par groupe, et les corrige en une transaction.
- **D298.** Action de la fenêtre `SyncLabels`, déclarée, et bandeau `toolbar` d'un `ContentTable`, qui ne cite que des actions de la fenêtre. L'action attend que le formulaire n'ait pas de modification et que les modèles se compilent. Format 0.33, sans migration.
- **D299.** Un libellé sans texte dans une langue est une information, une par libellé, et le message d'une contrainte sans texte un avertissement : dans la fenêtre de design seulement, sans figer l'aperçu.
- **D300.** Un nom cité entre accolades suit le renommage de sa propriété (`rename_in_template`, à côté de la lecture d'un gabarit), sauf si le gabarit sert aussi à une classe où ce nom désigne une autre propriété.
- **D301.** Boîte `egui::Modal`, qu'Échap ferme et qu'un clic à côté laisse ouverte, comme celle de création.

## 47. Icônes choisies par leur image

*2026-12-25, changement `selecteur-icones` (incrément des icônes, premier de trois).*

**Pourquoi.** Donner une icône à une classe demandait de copier un SVG à la main, de créer un objet « Icône », puis de le retrouver par son nom dans une liste où toutes les icônes avaient la même image.

**Décisions**

- **D302.** Un sélecteur a un genre, polymorphe par `_type_` : `TreeChooser` (celui d'avant) ou `ImageChooser` (`target`, une liste ; `class`, à identifiant ; `file`, son attribut du fichier ; `folder`). Vérifiés, ils sont rangés par genre, et un descripteur en cite un par `CitedChooser`. Format 0.34, sans migration.
- **D303.** `folder` et la valeur de l'attribut du fichier partent du dossier du fichier de la source qui tient l'objet (`AppContext::folder_of`) : `app.json` pour une icône, `personnes.json` pour une photo. Une source sans emplacement n'a pas de dossier, et le bouton est grisé.
- **D304.** La grille montre les objets de la liste, puis les SVG du dossier que rien ne désigne, triés par nom. Un fichier illisible garde sa case, avec la raison, et ne se choisit pas.
- **D305.** Choisir un fichier que rien ne désigne ajoute l'objet qui le désigne, dans sa propre transaction (`Edit::append_draft`, comme D288), puis le choisit dans le champ. Son identifiant est le nom du fichier, un point devenant un tiret.
- **D306.** Une référence reçoit l'objet, un attribut texte reçoit le chemin, par les intentions du champ.
- **D307.** Importer copie tout de suite, après contrôle du SVG, sans jamais remplacer un fichier (`fs::create_with`) : exception voulue à « rien n'est écrit avant Enregistrer », car la grille montre un dossier. La copie seule ne change pas l'application, et Ortelia n'efface jamais une image. Un SVG dont une image est un autre fichier est refusé partout où une image est lue (`ImageError::LinkedFile`) : usvg et egui suivraient ce lien, même vers le réseau.
- **D308.** L'image d'un objet peut se lire dans un de ses attributs : clé `image` de la section `icon`, avant les règles et l'icône par défaut. `ObjectIcon` porte une icône déclarée ou l'image d'un fichier (`IconImage`) : l'arbre, les listes, le bandeau et les boîtes n'ont pas d'autre changement.
- **D309.** Un seul cache d'images par application (`ImageFiles`), rempli à la première image dessinée ; la vérification de la configuration s'en sert aussi. Il est derrière un `RefCell`, l'équivalent d'un membre `mutable` en C++. La lecture reste dans `ortelia-service` (module `images`).
- **D310.** Les images changées sont relues quand une fenêtre d'Ortelia reprend le focus (`Intent::RefreshImages` : date et taille comparées), sans surveiller le dossier ; en mode design, la configuration est revérifiée et la fenêtre principale suit. Un fichier en échec est réessayé à chaque révision, et tous sont relus quand une source est rechargée. `ImageFiles` compte les changements : la validation et l'aperçu en tiennent compte comme d'une révision du document.
- **D311.** « Modifier… » ouvre l'image dans un autre programme, sans l'attendre : la boîte « Ouvrir avec » sous Windows, où le programme par défaut d'un SVG est souvent un navigateur, le programme par défaut sous Linux (crate `open`). La présentation demande (`OpenRequest`), l'interface lance, derrière un trait (`FileOpener`) que les tests remplacent. Seul un fichier d'extension `svg` s'ouvre.
- **D312.** État de la boîte dans la présentation (module `image_chooser`), grille dessinée dans un `egui::Modal`, seules les rangées visibles l'étant ; un clic à côté la ferme, car il n'y a pas de saisie à perdre.
- **D313.** Dans l'application de design, le sélecteur `icone` est cité par chaque champ qui désigne une icône et par le fichier d'une icône ; une icône y est montrée par sa propre image. Un test nomme une référence vers `Icon` qui l'oublierait.

## 48. Bibliothèque d'icônes

*2026-12-25, changement `bibliotheque-icones` (incrément des icônes, deuxième de quatre).*

**Pourquoi.** Le sélecteur d'images ne montre que les fichiers de l'application : donner une icône à une classe demandait encore de la trouver ailleurs, hors d'Ortelia, dans un style et une couleur qui aillent avec les autres.

**Décisions**

- **D314.** La bibliothèque est déclarée par le sélecteur, `"library": "ortelia:icons"`, facultatif : un nom réservé, comme `ortelia:metamodel` pour un modèle (`ImageLibrary`). Format 0.35. Une application qui choisit des photos n'a pas d'onglet de pictogrammes.
- **D315.** 354 pictogrammes en 15 thèmes dans un seul fichier de `ortelia-service` (`builtin/icons/library.json`, module `library`), un tracé par icône, lu à la première ouverture de l'onglet. 285 viennent de Fluent UI System Icons (MIT), 33 de Material Design Icons (Apache 2.0), 36 sont dessinés pour Ortelia (espace, UML). Leur identifiant est celui du jeu d'origine.
- **D316.** Les noms sont des textes d'Ortelia, dans un fichier Fluent à part (`locales/<langue>/icons.ftl`, module `icon_names`), avec des mots-clés en attribut (`.keywords`). Le filtre compare des débuts de mots, les lettres liées étant séparées : `eau` ne trouve ni bateau ni tableau, et `oeil` trouve « œil ». Un test refuse une icône sans nom, deux noms égaux, ou deux noms qui donneraient le même fichier.
- **D317.** L'image écrite est un SVG ordinaire de 16 × 16 (`Library::svg`), que « Modifier… » peut ouvrir. Les mêmes choix donnent les mêmes octets.
- **D318.** Une seule couleur à choisir : celle du pictogramme, ou du fond s'il y en a un ; le pictogramme est alors blanc, ou presque noir si le contraste (WCAG) serait inférieur à 3. Onze couleurs, lisibles sur les deux thèmes, et un champ pour un autre code.
- **D319.** Deux onglets, « Mes images » et « Bibliothèque », de même taille, chacun avec sa sélection, le filtre étant commun. Thème, couleur et fond sont gardés par `AppState` d'une ouverture à l'autre (`LibrarySettings`), jamais dans un fichier.
- **D320.** « Choisir » écrit l'image (`images::add_image`, séparé de l'import : aucun fichier remplacé, une même image reprise), puis suit le chemin d'un fichier du dossier (D305, D306). Le fichier porte le nom de l'icône dans la langue courante : `usine.svg`, puis `usine-2.svg` dans une autre couleur.
- **D321.** Une case montre le SVG qui serait écrit : une `FileImage` dont la version augmente avec la couleur et le fond. Seules les rangées visibles sont construites.
- **D322.** L'interface oublie les images que la boîte a dessinées quand elle se ferme ou quand la fenêtre de design se ferme avec elle (`release_closed`, au début de chaque image) ; celle que l'arbre montre aussi est enregistrée de nouveau quand il se dessine.
- **D323.** La provenance est dite : un commentaire dans chaque SVG écrit, une ligne sous les cases, les notices en infobulle et le texte des licences au clic (egui ferme une infobulle dès que l'on tourne la molette). `NOTICE.txt`, `LICENSE-FLUENT` et `LICENSE-APACHE` sont inclus dans l'exécutable.

## 49. Icônes des colonnes d'une table

*2026-12-26, changement `icones-table` (incrément des icônes, troisième de quatre).*

**Pourquoi.** L'arbre et le bandeau montraient une icône selon des conditions, pas les tables, où l'œil compare pourtant le plus de lignes. Et ces icônes devaient se régler en mode design, dans le formulaire de la table.

**Décisions**

- **D324.** Une colonne a deux clés facultatives : `icon`, de deux genres (`ObjectIcon`, l'icône de l'objet de la ligne ; `ConditionalIcon`, les clés d'une section `icon`), et `hideValue`. Format 0.36. Une colonne qui ne déclare rien n'a pas d'icône.
- **D325.** La vérification est celle d'une section `icon` (`IconTable::check_section`), avec des erreurs situées sous `columns[i].icon`. Deux erreurs nouvelles : une icône qui ne montre rien (`EmptyColumnIcon`), et une valeur masquée sans icône (`HiddenColumn`).
- **D326.** Un évaluateur commun (`object_icon`, `CellIcons`) : l'image, la première règle vraie, le défaut, les décorations. `TableRef::cell` donne une `CellView` (icône, valeur, texte d'une valeur masquée) ; l'interface n'a rien à choisir.
- **D327.** Une icône est calculée quand l'interface demande la cellule, donc pour les lignes visibles. Une condition `Unique`, qui compare un objet à ses voisins, est calculée pour toutes les lignes, une fois par révision (58 ms pour 100 000 personnes, validation et tri compris).
- **D328.** `hideValue` ne change que l'affichage : le tri, le filtre et l'état de session portent toujours sur la valeur, qui devient l'infobulle de la cellule et le nom de l'icône.
- **D329.** L'icône a une place fixe au bord gauche de la cellule, gardée sur une ligne sans icône : les textes restent alignés, et un nombre reste à droite.
- **D330.** Un contenu en table montre sous lui le détail de sa ligne sélectionnée (`FormRef::table_detail`) : ses contenus qui ne sont pas des colonnes, en lignes ordinaires, dans la même copie de travail. Le détail est rangé dans sa ligne (`RowLine::detail`) : une ligne du détail n'est pas une ligne de la table ; ses problèmes sont signalés aussi par la ligne qui la porte. La boîte de création garde son refus.
- **D331.** Une table qui a un détail s'arrête à la moitié de la partie visible du formulaire, trois lignes au moins, ou plus bas si le reste du formulaire laisse de la place libre (D358) : le détail se voit changer quand on sélectionne une autre ligne.
- **D332.** Quand un objet montre plusieurs listes, le bouton d'ajout de chacune porte son libellé (`+ Règles`, `+ Décorations`). Un libellé qui ne s'affiche nulle part n'est pas cherché, donc pas signalé manquant.
- **D333.** L'application de design décrit les deux genres par des libellés et des descripteurs : aucun code propre aux colonnes.

## 50. Un seul nœud pour les icônes

*2026-12-26, changement `noeud-icones` (incrément des icônes, quatrième de quatre).*

**Pourquoi.** Chaque icône déclarée avait son nœud dans l'arbre de la fenêtre de design : une bibliothèque de quelques dizaines d'icônes noyait le reste de l'application, et rien ne les montrait ensemble. Les libellés avaient déjà quitté l'arbre pour une table.

**Décisions**

- **D334.** `icons` devient un objet obligatoire, `{ "items": [ … ] }`, comme `labels` : une application sans icône écrit `"icons": {}`. Format 0.37. Le nœud existe donc toujours, et la boîte d'images trouve toujours la liste où déclarer une icône. Un nœud de regroupement calculé par l'arbre est écarté : sans objet, ni la sélection, ni le formulaire, ni les problèmes ne sauraient le désigner.
- **D335.** La liste est sans ordre (`ordered: false`) : ni « Monter » ni « Descendre », les en-têtes trient.
- **D336.** L'icône d'une ligne est une option du widget `ContentTable` (`objectIcon`, faux par défaut), et non un effet de la présentation de la classe : les tables des colonnes, des langues et des libellés ne changent pas.
- **D337.** `FormRef::row_icons` calcule l'icône d'une ligne dans son Store, document ou brouillon : l'image suit le fichier avant Appliquer. Une même valeur (`RowIcons`) sert à tout un dessin : une condition `Unique` n'y compte les voisins qu'une fois. Un objet d'un brouillon n'est dans aucune source ; ses chemins partent du dossier de la source qui tient la liste (`Images::from`, `AppContext::folder_in`). Une icône qui dépend d'un objet désigné reste celle du document jusqu'à Appliquer, un brouillon ne gardant que le nom de ses cibles ; un chemin en cours de frappe n'est lu sur le disque qu'au départ du champ.
- **D338.** Une colonne à part, la première, de largeur fixe : ni en-tête, ni tri, ni redimensionnement, ni arrêt de Tab ; un clic y sélectionne la ligne, et une ligne sans icône y laisse la place vide.
- **D339.** Quand la boîte d'images donne un fichier à un objet sans identifiant, elle lui donne aussi celui d'une icône déclarée par son choix (D305), dans la même intention (`FormIntent::Chosen`). Les noms pris suivent la règle du document (`Store::is_name_taken`), appliquée aussi aux autres lignes de la copie de travail (`Draft::is_name_taken`), sauf le sien ; un identifiant déjà saisi ne change jamais.
- **D340.** L'application de design : présentation d'`Icons` d'un seul `ContentTable` (filtre, icône des objets), action `nouvelles-icones` à la place de `nouvelle-icone`. La présentation d'`Icon` reste, pour les listes et les boîtes.

## 51. Onglets d'un formulaire, et formulaire d'un contenu

*2026-12-26, changement `onglets` (incrément 21, premier de quatre).*

**Pourquoi.** Les sections d'une présentation avaient chacune leur nœud dans l'arbre de la fenêtre de design : régler comment une classe se montre demandait d'aller de nœud en nœud. Deux briques manquaient pour les réunir dans un seul formulaire : des onglets, et un objet contenu montré par son formulaire complet, et non en lignes compactes. Les deux servent aussi aux formulaires des applications.

- **D341.** Un élément de formulaire `Tabs`, dont chaque `Tab` a un titre (`label`, obligatoire), une grille et des éléments, comme un groupe ; il se place comme un groupe (toute la ligne par défaut), et peut être dans un groupe ou dans un autre onglet. Format 0.38. Des onglets au niveau du formulaire seulement sont écartés : rien ne resterait au-dessus d'eux.
- **D342.** L'onglet courant est un état de `FormView`, gardé par contenu, classe et rang de l'élément (des noms, que la reconstruction de l'aperçu ne change pas) : passer d'une présentation à l'autre garde l'onglet « Table ». En changer lit d'abord la saisie en cours, et ne change ni le document, ni la copie de travail. L'état de session ne le garde pas.
- **D343.** `FormLayout` place les cellules de tous les onglets et tient le rang du courant, seul dessiné et seul dont les lignes des contenus sont calculées. Les autres servent à savoir quels problèmes marquent un titre, et quel onglet montre un objet reçu.
- **D344.** Un contenu est désigné par son chemin (`ContentPath`, des références depuis l'objet montré), et non plus par une référence : une table peut être dans l'objet contenu. Le chemin ne change ni à la copie dans un brouillon, ni à Appliquer.
- **D345.** Le widget `ContentForm` d'une référence de contenance simple montre la grille de la classe de l'objet contenu, déclarée ou déduite du modèle. Ses champs ont pour propriétaire l'objet contenu (`Owner::Row`) : saisie, listes, boutons et validation ne changent pas. Une condition `visible` qui passe par une référence gardée par son nom dans un brouillon continue dans le document (`Evaluator::in_draft`). Une grille est construite une fois par classe : une classe qui se contient ne boucle pas. Dans une ligne ou dans le détail d'une table, le champ se montre en lignes.
- **D346.** Le titre du cadre est une case, qui crée l'objet ou le retire dans la copie de travail ; une liste des classes la remplace quand la référence en accepte plusieurs. La case porte les problèmes de la référence vide, de l'objet entier, et de ses contenus qui n'ont pas de case.
- **D347.** Un objet reçu rend courant, à chaque niveau, l'onglet qui le montre, puis sa ligne est désignée. Un problème de l'objet montré lui-même ne change pas d'onglet : la marque sur le titre y conduit.
- **D348.** La fenêtre de design : `Présentation` montre sa classe, puis trois onglets, « Libellé / Icône / Arbre », « Table » et « Comportement des champs ». Seul le formulaire garde un nœud, avec ses éléments, jusqu'au changement suivant ; les actions qui créaient les quatre autres sections disparaissent, une case les remplace. `Tabs` et `Tab` sont des nœuds, comme un groupe.
- **D349.** Les titres sont dessinés par le module `tabs` de l'interface, partagé avec la boîte d'images : rôle `Tab`, passage à la ligne dans une vue étroite, marque de sévérité après le titre.

## 52. Éléments d'un formulaire en arbre

*2026-12-26, changement `elements-formulaire` (incrément 21, deuxième de quatre).*

- **D350.** Un widget `ContentTree` montre en arbre une liste d'objets contenus, dans un formulaire. Ce qui est sous un nœud vient de la section `tree` de sa classe, dans le jeu de la vue, comme pour un arbre de la fenêtre (un maillon de contenance). Format 0.39.
- **D351.** Les lignes sont lues dans la copie de travail (module `form::tree` de la présentation), recalculées quand elle, la révision ou les nœuds repliés changent. Une ligne est un `NodeView`, que dessine la fonction de l'arbre d'une vue et de la boîte de choix.
- **D352.** L'état d'un arbre (nœuds repliés, nœud sélectionné) est rangé par son chemin. Les nœuds repliés sont gardés, non les dépliés : un objet ajouté est déplié. Appliquer remplace les objets : l'état passe par leurs rangs depuis la racine.
- **D353.** Sous l'arbre, le formulaire complet du nœud sélectionné, sans les contenus que l'arbre montre. Choisir un autre nœud oublie l'état des tables de ce formulaire, dont deux nœuds de même classe partagent le chemin.
- **D354.** Un objet ajouté va dans la première liste qui accepte sa classe : dans le nœud sélectionné, sinon après lui, sinon après chaque ancêtre. Le menu ne montre que les classes qui ont une place.
- **D355.** `Draft::move_to` déplace un objet d'une liste à l'autre avec son contenu, ou refuse sans rien changer. « Entrer » et « Sortir » calculent leur destination comme l'état actif de leur bouton.
- **D356.** Les objets manquants sont déclarés par le widget (`fill` : libellé du bouton, classe, attribut et sélecteur) : un objet par réponse directe du sélecteur que rien ne montre encore, copie de travail comprise.
- **D357.** La fenêtre de design : un onglet « Formulaire » dans le formulaire d'une présentation, ses éléments en arbre et le bouton « Champs manquants ». Une présentation n'a plus rien sous son nœud, et les actions qui créaient ces éléments disparaissent.
- **D358.** L'arbre est dessiné dans une zone qui défile seule, au plus la moitié de la partie visible du formulaire, ou davantage si le reste laisse de la place libre (mesuré à l'image précédente), pour que les réglages restent en vue ; clavier et focus du module `rows`.

## 53. Contenu en arbre rangé à la souris

*2026-12-26, changement `glisser-deposer` (incrément 21, troisième de quatre).*

- **D359.** La présentation donne la place d'un nœud tenu, sa marque et son intention (`ContentTree::drop_place`), d'après les mesures de l'interface : ligne, hauteur dans la ligne, niveau du retrait sous le pointeur. Aucune place : rien n'est montré, et un dépôt ne fait rien.
- **D360.** `TreeAction::Drop` nomme la place par la clé d'un autre nœud (avant, après, dans), non par un rang : la clé survit à la copie du contenu, et la destination est recalculée au dépôt par la fonction qui a donné la marque.
- **D361.** Un nœud qui reçoit le nœud tenu a trois zones (quart haut : avant ; quart bas : après ; milieu : dedans), un autre deux moitiés. Sous un nœud déplié, la place est avant son premier enfant. Sous la dernière ligne de plusieurs niveaux, celui du pointeur est choisi, sinon le plus proche qui accepte le nœud ; la place actuelle du nœud arrête la recherche, pour qu'un petit mouvement ne le déplace pas.
- **D362.** Le nœud tenu est gardé par egui (`DragAndDrop`), avec l'identifiant de son arbre : ni l'autre fenêtre, ni un autre arbre ne le reçoit. Seules les lignes de cet arbre sentent le glissement, et pas une fois qu'un écran tactile a servi : le doigt y fait défiler les lignes.
- **D363.** Un trait au retrait du niveau, ou un cadre autour du nœud qui reçoit ; la ligne tenue est atténuée et ne bouge pas avant le dépôt.
- **D364.** Près d'un bord, l'arbre défile d'autant plus vite que le pointeur en est proche, et s'arrête à la dernière ligne.
- **D365.** Prendre un nœud ne le sélectionne pas ; le dépôt lit la saisie en cours, déplace le nœud, le sélectionne et le montre.
- Le même geste dans un arbre de la fenêtre est écarté : il changerait le document sans Appliquer, et demande un déplacement dans le journal du Document.

## 54. Une ligne par classe pour les présentations

*2026-12-26, changement `table-presentations` (incrément 21, dernier de quatre).*

- **D366.** `presentations` devient un objet obligatoire, `{ "items": [ … ] }`, comme les libellés et les icônes : un seul nœud dans la fenêtre de design. La liste, et celle d'un jeu, sont sans ordre. Format 0.40.
- **D367.** `rowPer` d'un `ContentTable` : une ligne par objet que cette référence peut désigner, dans l'ordre du document, qu'un objet de la liste le désigne ou non. Pas de bouton d'ajout ; « Supprimer » vide la ligne. La liste n'a ni ordre ni borne supérieure. Plus bas que l'objet montré, la table est ordinaire.
- **D368.** Les lignes sans objet sont de vrais objets, dans une copie préparée dès que la table est montrée. Elle ne rend pas le formulaire modifié et n'est jamais écrite ; la première modification en fait une copie ordinaire, sans changer un identifiant. Appliquer retire les objets qui n'ont que leur cible, et la ligne sélectionnée est gardée par sa cible.
- **D369.** Sous la table, le formulaire complet de l'objet de la ligne sélectionnée, comme sous un arbre, sans la référence de `rowPer` ; l'onglet courant reste d'une ligne à l'autre.
- **D370.** Un contenu au widget `ContentForm` y est une colonne de cases, qui créent et retirent son objet.
- **D371.** `prefill` d'un `ContentForm` (`ortelia:presentation`) : la section que coche l'utilisateur est écrite d'avance, copie de celle qui s'applique à la classe (jeu, jeux parents, classes mères), sinon déduite du modèle (module `prefill`).
- **D372.** La place libre va au contenu montré sous la table avant la table elle-même.
- **D373.** La fenêtre de design : le nœud « Présentations », sa table des classes, et la même dans le formulaire d'un jeu ; plus d'action qui crée une présentation.

## 55. Disposition de la fenêtre par un clic droit

*2026-12-26, changement `menu-disposition` (incrément 22, premier de quatre).*

**Pourquoi.** La disposition ne se changeait que dans l'arbre de la fenêtre de design, loin de ce qu'elle décrit. En mode design, un clic droit dans la fenêtre de l'application la change là où on la voit.

- **D374.** `Edit::move_to` et `Change::Moved` : un déplacement dans le journal du Document, qui garde l'identifiant de l'objet, donc la sélection et la saisie de la fenêtre de design.
- **D375.** `Edit::enclose` met à la place d'un objet un objet neuf qui le contient, et `Edit::replace_by_child` fait l'inverse : des opérations entières, une référence simple étant occupée.
- **D376.** Un geste est une intention (`Intent::Arrange`), qui nomme vues et splits par leur identifiant. Le module `layout_editor` de la présentation en fait une transaction du document de configuration ; la fenêtre principale suit par l'aperçu, comme pour tout autre changement.
- **D377.** Le menu montre les niveaux, ou une seule entrée : « Aperçu non à jour » quand l'aperçu est figé, un texte grisé quand une saisie ou une boîte est à terminer.
- **D378.** Ajouter une vue coupe toujours en deux la place du niveau choisi, par un nouveau split, même dans un split de même direction : un seul effet, qui se voit d'avance.
- **D379.** Un split créé prend le poids du niveau qu'il enveloppe, l'enfant qui remplace son split en prend le poids, et « Égaliser » retire les poids. Une séparation relâchée écrit des pourcentages entiers (`Intent::SplitReleased`), même pendant une saisie.
- **D380.** Supprimer une vue demande confirmation ; un split à un seul enfant disparaît ; sources, canaux et actions restent.
- **D381.** « Configurer… » donne un événement de sélection aux vues de l'application de design qui reçoivent un canal, et met sa fenêtre devant.
- **D382.** Les entrées sont des `MenuNode` : texte emprunté ou possédé (`Cow`), et niveau à entourer.
- **D383.** En mode design, la vue entière porte le menu (`Response::container_context_menu`) ; une ligne dit seulement laquelle a été cliquée.
- **D384.** Tant que le sous-menu d'un niveau est ouvert, un cadre entoure sa place dans la fenêtre.
- **D385.** egui_tiles ne signale pas la fin d'un déplacement : l'interface retient le split déplacé et émet `SplitReleased` à la première image sans bouton enfoncé.
- **D386.** Un identifiant donné vient du catalogue (`vue-1`, `view-1`). Une vue vide montre le sien, et une fenêtre sans contenu un bouton, en mode design seulement.

## 56. Configuration d'une vue à sa place

*2026-12-27, changement `nouvelle-vue` (incrément 22, deuxième de quatre).*

**Pourquoi.** Une vue ajoutée était vide, et son widget, sa source et ses canaux se réglaient un par un dans la fenêtre de design. En mode design, une vue se retourne maintenant sur ses réglages essentiels, appliqués ensemble.

- **D387.** La configuration est dessinée à la place de la vue, et non dans une boîte : le même écran sert à une vue ajoutée et à une vue existante, et rien ne bloque l'autre fenêtre.
- **D388.** Un bandeau par vue, en mode design seulement, porte son identifiant et le bouton qui la retourne : un bouton posé sur la vue cacherait un en-tête ou une action.
- **D389.** L'état d'une vue (côté montré, réglages en cours) est tenu par le module `view_config` de la présentation, dans la session de design, sous l'objet `View` du document édité : un renommage ou une reconstruction de l'aperçu ne perd rien.
- **D390.** Seuls les réglages changés sont gardés ; le reste vient de la configuration, ou d'une proposition pour une vue vide. Un réglage devenu impossible est gardé et refusé, avec sa raison. Les choix sont recalculés après chaque intention, pour les seules vues retournées.
- **D391.** `ViewData::all` (`ortelia-config`) donne les chemins de données d'un modèle, ceux que la vérification accepte ; jamais deux fois la même référence, 500 au plus.
- **D392.** `CheckedApp::filled_by` dit si une source remplit des données, par la règle qui signale deux sources en conflit ; un fichier n'est demandé que si une source peut être ajoutée.
- **D393.** Un fichier nouveau est une source dont le fichier manque, créé à l'enregistrement ; un fichier existant est demandé par la boîte du système (`Pending::ViewFile`) et lu après Appliquer. Deux sources sur un même fichier sont refusées.
- **D394.** Une sélection se partage avec des vues, qui la nomment, jamais avec un canal. Des canaux qui ne se décrivent pas ainsi restent sous « Réglage actuel ». Un canal que le geste laisse sans vue est retiré.
- **D395.** Appliquer est une transaction : un widget neuf si le genre change, sinon ses seules clés changées, puis la source et le canal. `Edit::add_link` et `Change::LinkAdded` ajoutent un lien à une liste.
- **D396.** Ce qu'Appliquer retirera (clés du widget remplacé, actions qui ne conviennent plus à d'autres données) est annoncé au-dessus des boutons, sans boîte de confirmation.
- **D397.** Une vue retournée ne donne ni action ni raccourci, et suit toujours la sélection qu'elle reçoit.

## 57. Piles d'onglets de la fenêtre

*2026-12-27, changement `pile-onglets` (incrément 22, troisième de quatre).*

**Pourquoi.** Une fenêtre ne savait montrer ses vues que côte à côte : au-delà de quatre ou cinq, chacune devient trop petite. Une pile d'onglets en met plusieurs à la même place.

- **D398.** `TabStack`, troisième genre de `Content`. `{ "_type_": "TabStack", "id": …, "children": [ … ] }`. `Tabs` et `Tab` nomment déjà les onglets d'un formulaire dans `ortelia:app`, où un nom de classe est unique. Deux enfants au moins, comme un split : un seul onglet n'est qu'une vue avec un titre de trop. *Écarté* : une direction `tabs` d'un split, dont les poids et l'égalisation n'auraient pas de sens.
- **D399.** Le titre est porté par l'enfant, comme le poids : `title`, clé de libellé facultative de tout `Content`, sans effet hors d'une pile. Déplacer une vue ne demande alors ni objet intermédiaire ni conversion. *Écarté* : un objet `{ title, content }`, qui ajouterait un niveau dans l'arbre de la fenêtre de design et dans chaque geste. Par défaut, une vue a pour titre son identifiant, et un conteneur le titre de son premier enfant : `split-1` ne dirait rien.
- **D400.** L'onglet courant est tenu par la présentation (`TabStackNode`, un rang), comme les parts d'un split. Il n'est pas déclaré : c'est le premier à l'ouverture. L'intention `ShowTab { stack, tab }` nomme l'enfant par son identifiant. L'état de session le garde de même : `{ "id": "…", "tabs": { "current": "…" } }` dans `containers`.
- **D401.** Quand la configuration change, l'onglet courant est retrouvé par son identifiant ; s'il n'existe plus (vue renommée ou supprimée), l'onglet de même rang, ou le dernier, prend sa place. Le rang accompagne l'état en mémoire et n'est pas écrit dans le fichier. L'onglet courant n'ayant pas de valeur déclarée, celui de l'utilisateur est toujours gardé.
- **D402.** Le conteneur `Tabs` d'egui_tiles, dont l'onglet actif est remis à celui de la présentation avant chaque image ; après elle, une différence est un clic, traduit en `ShowTab`. Le titre est un `selectable_label` au rôle `Tab`, comme ceux d'un formulaire. Ctrl+Tab et Ctrl+Maj+Tab, qu'egui_tiles lit pour la pile sous le pointeur, passent par la même intention. Les noms d'accessibilité des flèches de défilement d'egui_tiles restent en anglais : la bibliothèque ne permet pas de les changer.
- **D403.** Une vue cachée est préparée et reçoit les événements comme les autres : la montrer ne demande aucun rattrapage, et une sélection partagée reste juste. Elle n'est ni placée ni dessinée. Aucun onglet ne passe devant de lui-même quand sa vue reçoit un objet : le geste de l'utilisateur ne doit pas changer ce qu'il regarde.
- **D404.** Modifications non appliquées : le titre d'un onglet dont un formulaire en a est précédé de `* `, comme le titre de la fenêtre pour des modifications non enregistrées ; la présentation compose le texte.
- **D405.** « Dans un onglet » est une cinquième entrée d'« Ajouter une vue » (`ArrangeIntent::AddTab`). Sur l'enfant d'une pile, la vue vient juste après lui dans cette pile ; sur une pile, à la fin ; ailleurs, une pile neuve prend la place du niveau et le contient avec la vue. Jamais de pile directement dans une pile par ce geste.
- **D406.** Changer de conteneur (`ArrangeIntent::SetLayout`) : split vers pile et pile vers split créent un objet de l'autre classe à la même place, y déplacent les enfants (`Edit::enclose`, `Edit::move_to`), puis suppriment l'ancien. L'identifiant, le poids et le titre passent au nouveau. Les objets des vues ne changent pas : leur configuration en cours et la sélection de la fenêtre de design restent.
- **D407.** Le poids et le titre appartiennent à la place : un split créé autour d'un onglet en prend le poids et le titre ; l'enfant qui remplace un conteneur réduit à lui en prend aussi les deux, mais garde son titre si le conteneur n'en a pas. Un titre sans libellé suit de même (`Edit::move_link`).
- **D408.** Ordre des onglets : `ArrangeIntent::MoveTab { tab, forward }` déplace l'onglet courant, nommé par son enfant, d'un rang ; l'entrée est grisée au bout. « Inverser l'ordre » reste aux splits.
- **D409.** Fenêtre de design : `TabStack` et `Split` héritent, dans `ortelia:app`, d'une classe abstraite `Container` qui porte `children` : une action de création par genre de contenu sous la fenêtre, et une sous un conteneur. La pile n'a pas de formulaire déclaré. Le champ `Titre de l'onglet` d'une vue, d'un split ou d'une pile a le bouton `+` du créateur `nouveau-texte`, par un descripteur sur `Content`, hérité.

## 58. Vues déplacées à la souris

*2026-12-27, changement `deplacer-vues` (incrément 22, dernier de quatre).*

**Pourquoi.** Le menu de la disposition ajoute et supprime des vues, mais n'en déplace aucune : il fallait passer par l'arbre de la fenêtre de design.

- **D410.** Pas le glisser-déposer d'egui_tiles. Il change son propre arbre, avec ses règles de simplification et ses places ; la disposition est celle de la configuration, et le geste une transaction sur elle. egui_tiles ne fait que placer les tuiles, dont l'interface relit les rectangles. *Écarté* : le laisser faire, puis traduire l'arbre obtenu, ce qui perdrait les identifiants des splits.
- **D411.** La place est donnée par la présentation (module `view_moves`, `AppState::drop_content`) : l'interface dit ce qui est tenu, où est le pointeur, le rectangle de ce qu'il survole (`Area`, quatre nombres, sans egui) et celui de la fenêtre ; la réponse est l'aire à teinter et l'intention. Comme `ContentTree::drop_place` (D359).
- **D412.** L'intention nomme une place de la disposition : `MoveContent { content, to }`, où `to` (`ContentPlace`) est « dans tel conteneur, à tel rang, compté sans le contenu » (`Into`) ou « avec tel contenu, dans un nouveau split ou une nouvelle pile » (`Around`). La présentation choisit entre les deux ; l'exécution ne redécide rien. Une place qui ne change rien n'est pas une place : `None`.
- **D413.** S'insérer plutôt qu'imbriquer. À côté d'un enfant d'un split de même direction, le contenu entre dans ce split, au contraire d'« Ajouter une vue », qui coupe toujours la place en deux : un déplacement sert souvent à changer l'ordre, et des splits imbriqués s'accumuleraient à chaque geste. Pour la même raison, si le contenu quitte un split de deux enfants pour se remettre avec l'autre, la place est cherchée autour de ce split, qui va disparaître ; et un split qui prend la place d'un conteneur disparu, dans un split de sa direction, lui donne ses enfants. Un split déplacé, lui, reste entier.
- **D414.** À côté d'un onglet veut dire à côté de sa pile, car c'est ce que l'on voit : la vue montrée occupe la place de la pile. C'est aussi ce qui sort un onglet de sa pile, déposé près de son propre bord. Partager la place d'un onglet reste au menu.
- **D415.** Part moyenne pour un contenu inséré dans un split. *Écarté* : la moitié de son voisin, qui donnerait un dixième de la fenêtre à une vue posée à côté de l'arbre. Les parts viennent de ce que la fenêtre montre, réglages de l'utilisateur compris, et sont écrites comme une séparation relâchée (D379), dans la transaction du déplacement : celles de chaque split dont les enfants changent, avant le geste telles que montrées, après lui en pourcentages entiers.
- **D416.** Le contenu bouge d'abord, le conteneur quitté disparaît ensuite, dans la même transaction. L'objet déplacé reste le même : sélection de la fenêtre de design et réglages en cours d'une vue, rangés par objet (D388), le suivent. Le conteneur réduit à un enfant suit la règle de la suppression d'une vue (D407). Un titre d'onglet suit son contenu.
- **D417.** Le geste d'egui : le bandeau et les titres sentent le clic et le glissement, pour qu'un simple clic ne commence rien ; ce qui est tenu est un payload de `DragAndDrop`, qu'egui oublie à Échap. La marque est peinte après les tuiles ; la vue tenue est atténuée. Un relâchement perdu (hors de la fenêtre) abandonne, comme pour les arbres.

## 59. Un seul nœud pour les actions

*2026-12-27, changement `table-actions` (incrément 23, premier de quatre).*

**Pourquoi.** Chaque action était un nœud de l'arbre de la fenêtre de design, créé par un sous-menu de onze genres ; supprimer une action laissait des entrées de menu qui ne désignaient plus rien.

- **D418.** `actions` est un objet obligatoire, dont la liste `items` est facultative, comme `icons` (D334) et `presentations` (D366). La liste est sans ordre : l'ordre d'un menu est celui de ses entrées.
- **D419.** Un `ContentTable` choisit ses colonnes (`columns`) par des noms, et non par des propriétés : `Create.label` et `Quit.label` sont deux références, et une seule colonne. Les onze genres ont ensemble huit propriétés, dont quatre propres à un ou deux genres : en colonnes, la table serait large et presque vide. La vérification refuse un nom qu'aucun formulaire de ligne ne montre. *Écarté* : marquer les champs « de table » dans le formulaire de chaque classe, onze fois.
- **D420.** Le formulaire sous la table, fait pour `rowPer` (D369), vaut pour toute « table à formulaire » : il laisse de côté les propriétés que la table montre déjà, une seule pour `rowPer`, celles des colonnes ici. La copie préparée des lignes reste propre à `rowPer` : une table aux colonnes choisies n'est copiée qu'au premier changement. L'option ne vaut que dans le formulaire de l'objet montré, et pour une liste qu'il ne montre qu'une fois : colonnes et sélection sont gardées par liste.
- **D421.** Quand la liste accepte plusieurs classes, le formulaire de la ligne a pour titre le libellé de la sienne, qui est aussi l'infobulle de son icône. Sans autre propriété à régler, un texte le dit : un vide passerait pour un oubli.
- **D422.** À Appliquer, les entrées de menu d'une action que le brouillon ne garde plus, et dont aucune action ajoutée ne reprend l'identifiant, sont retirées dans la transaction, avant la branche des actions ; puis les menus vidés, puis les séparateurs restés seuls. C'est le retrait de la configuration d'une vue (D397), partagé (module `menu_entries`). *Écarté* : laisser une erreur par entrée, comme pour une icône citée ; une entrée sans action ne se répare qu'en la supprimant.
- **D423.** Chaque genre d'action a son icône. Seul `Create` a un formulaire déclaré, pour que la classe du contenant vienne avant la référence, qui en dépend.

## 60. Actions d'une vue cochées à sa place

*2026-12-27, changement `actions-vue` (incrément 23, deuxième de quatre).*

**Pourquoi.** Une vue ajoutée à la souris n'avait aucun bouton : il fallait créer une action, son texte, son raccourci et ses entrées dans la fenêtre de design, alors que les actions utiles se déduisent de ses données.

- **D424.** `ortelia-config` donne les actions proposées (`CheckedApp::proposed_actions`), par les règles de la vérification (`widget_accepts`) : une création par classe concrète de chaque liste montrée, puis une suppression. Le contenant d'une création est la plus haute classe dont l'arbre montre la liste, pour que ses sous-classes partagent l'action. Une liste remplie par une source en lecture seule n'en a pas, même loin sous le départ de l'arbre.
- **D425.** Une seule suppression par vue, limitée à la classe de ses listes si elles ont la même. Celle que la vue cite déjà prend cette ligne.
- **D426.** Une case est désignée par ce que fait l'action, en noms complets : les identifiants du modèle changent à chaque aperçu. Une ligne disparue emporte sa case changée, qu'on ne pourrait plus corriger.
- **D427.** Une action qui fait déjà la même chose est citée, jamais copiée ; l'infobulle la nomme.
- **D428.** Le texte créé est `Ajouter : Personne`, sans article à accorder, dans chaque langue de l'application (`label_sync::create_text`). Un texte de même clé que rien ne cite est repris.
- **D429.** Une création cherche un raccourci libre dans toute l'application, une suppression dans la vue seulement : chaque table a la sienne, avec Suppr. Deux actions existantes de même raccourci sont refusées, avec la raison.
- **D430.** Tout s'écrit dans la transaction des réglages (D395). Une entrée cochée va à la fin ; une entrée décochée laisse son action, qu'une autre vue peut reprendre.
- **D431.** Une grille sous l'identifiant, car sa hauteur dépend du modèle ; dans une vue étroite, les noms sont coupés, pas les cases.

## 61. Menus édités en arbre

*2026-12-27, changement `menus-arbre` (incrément 23, troisième de quatre).*

**Pourquoi.** Les menus se réglaient en lignes, où un sous-menu se lit mal et où une entrée ne quitte pas sa liste ; et changer la barre par défaut demandait de la reconstruire entière.

- **D432.** Le widget d'une vue se montre par un `ContentForm` : dans une ligne, un `ContentTree` se montre en lignes. Une table a trois onglets (« Données », « Bandeau », « Menu contextuel »), un arbre deux, pour que chaque menu ait la hauteur du formulaire. *Écarté* : les menus sous des nœuds de l'arbre de design ; ils ne sont qu'une partie de leur vue.
- **D433.** Le bouton « Barre par défaut » est déclaré par l'application de design, par la clé `prefill` d'un `ContentTree`, de valeur réservée `ortelia:menu-bar`, comme les sections d'une présentation (D371). *Écarté* : un genre d'action de plus, que toute application pourrait citer sans qu'il y fasse rien.
- **D434.** La barre cite des actions et des textes, hors du contenu de la fenêtre : un brouillon ne peut pas les créer. Le bouton écrit donc le document tout de suite, en une transaction, comme la synchronisation des libellés (D297), et attend que le formulaire n'ait pas de modification, que l'écriture ferait abandonner. *Écarté* : créer actions et textes, et laisser les menus au brouillon ; Annuler laisserait des actions sans usage.
- **D435.** La copie est faite d'après la description de la barre par défaut elle-même (`menu::default_bar`), pour qu'elles ne divergent pas. Une action déjà déclarée est citée ; sans raccourci, elle reçoit celui de la barre par défaut, qui sinon se perdrait, et un autre raccourci est un choix de l'utilisateur, gardé. Une action créée n'a pas de libellé : celui d'Ortelia vaut dans chaque langue. Un menu n'a pas ce repli : son texte est créé, dans chaque langue de l'application.
- **D436.** « Ajouter » propose les quatre genres d'entrée partout. La vérification signale déjà, sur le nœud fautif, une entrée au premier niveau de la barre ou une action de vue dans la barre.

## 62. Le jalon du mode design

*2026-12-27, changement `jalon-annuaire` (incrément 23, dernier de quatre).*

**Pourquoi.** Chaque geste du mode design avait ses tests, mais rien ne prouvait que leur enchaînement refait une application complète, équivalente à `examples/annuaire`.

- **D437.** Le test du jalon (`preview/tests/milestone.rs` de `ortelia-presentation`) part d'un dossier vide et n'émet que les intentions que donnent les vues, dans l'ordre du pas à pas (`docs/pas-a-pas-annuaire.md`). *Écarté* : un test egui_kittest, où chaque clic dépendrait de la place des widgets.
- **D438.** Les fichiers sont comparés comme des données, relus par la fenêtre de design : le métamodèle dit ce qui ne compte pas, une valeur par défaut et le rang dans une liste sans ordre. *Écartés* : comparer les textes JSON ; comparer les structures compilées, qui n'ont pas d'égalité.
- **D439.** Les écarts admis sont nommés, et le test les exige exactement.
- **D440.** Ce que montrent les deux applications est comparé aussi, dans les deux langues, sur les mêmes personnes.

## 63. Retours sur l'annuaire refait

*2026-12-28, changement `retours-annuaire`.*

**Pourquoi.** Suivi à la main, le pas à pas de l'annuaire montrait sept gestes inutiles, trompeurs ou à refaire.

- **D441.** Les créations sont à plat dans le menu contextuel de l'arbre de design. Le menu, élagué, n'en montre que quelques-unes pour un objet donné ; deux libellés disent alors seuls ce qu'ils créent (« Nouvelle source de fichier », « Nouvelle source de modèles importés »). C'est une affaire de configuration : les sous-menus restent permis, et sont testés sur une application d'essai.
- **D442.** Le focus est demandé par la présentation, par une demande numérotée du formulaire (`FormRef::focus_request`), attachée à l'objet qu'une action vient de créer. L'interface donne le focus au premier champ, non à ses boutons, une fois par numéro ; la demande est oubliée quand le formulaire montre un autre objet ou que l'on y agit. *Écarté* : donner le focus à chaque changement d'objet, qui le retirerait à la table pendant qu'on la parcourt aux flèches. Conséquence : un second Ctrl+N demande de revenir dans la table ou l'arbre.
- **D443.** `columns` d'un `ContentTable` accepte une liste d'objets contenus que la ligne montre par `ContentColumns`, et les propriétés citées de même clé de libellé partagent leur colonne, comme sans `columns`. Une propriété non citée n'a jamais de cellule. *Écarté* : une clé `details` de plus, pour nommer les propriétés sans colonne.
- **D444.** Le libellé créé avec un élément a son nom pour texte dans chaque langue ; un renommage les suit tous. Le texte d'une autre langue que la première, égal au nom, est signalé à traduire, en information. *Limite* : un nom anglais qui est aussi le bon texte anglais (`Name`) est signalé, car rien ne le distingue d'un texte jamais relu.
- **D445.** Cocher une section garde le chemin du contenu créé, et la mise en place suivante montre les onglets qui y mènent, comme pour un objet reçu (D343).
- **D446.** Le widget d'une date est écrit par le préremplissage, et non changé dans le widget par défaut, qui montre déjà un calendrier : le réglage du format est alors sous les yeux.
- **D447.** Une vue formulaire sans classe et sans objet montre un texte d'invite au lieu de rien : vide, elle paraissait en panne. En mode design, la classe d'un widget `Form` n'est montrée que si elle est déclarée ; la clé reste dans le format.
