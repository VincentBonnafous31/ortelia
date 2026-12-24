# Conception : l'application suit la configuration éditée

## Context

`preview` reconstruit l'application après chaque changement des modèles : `AppContext::rebuild` vérifie le `app.json` de l'ouverture contre le nouveau modèle, puis convertit tout le document depuis l'état de référence. `ValidationState` écrit et relit déjà la configuration éditée à chaque révision, mais jette l'`AppFile` obtenu. L'interface construit ses tuiles et enregistre ses icônes une seule fois. `TableView::session` donne toutes les largeurs, même celles que l'utilisateur n'a pas touchées.

## Goals / Non-Goals

**Goals:**

- Une modification appliquée de `app.json` se voit aussitôt, sans perdre de données ni de réglage.
- Un changement de disposition coûte la préparation des vues, jamais une conversion.

**Non-Goals:**

- Suivre un attribut renommé dans les chemins.
- Changer ce que l'état de session enregistre hors du mode design.

## Decisions

### D247. La configuration vérifiée est celle que l'on suit

`Checked` garde, quand l'état est `Valid`, une `Configuration { file: Arc<AppFile>, icons: Arc<[LoadedIcon]> }` (`ortelia-service`). L'aperçu prend ce résultat : ce qui est montré est ce qui a été vérifié, donc ce qui serait écrit. `AppFile` est comparable (`PartialEq`) : une configuration égale à celle suivie ne fait rien.

L'aperçu suit un couple, modèle et configuration de la même révision. Sans configuration dans l'éditeur (application de design ouverte sur un modèle seul), le couple garde le `app.json` de l'application.

*Alternative écartée* : suivre le modèle avec la dernière configuration valide quand la nouvelle est en erreur. La fenêtre montrerait un mélange des deux, difficile à expliquer.

### D248. Deux chemins : garder le document, ou le convertir

`ortelia-service` a deux opérations :

- `AppContext::reconfigure(&mut self, configuration)`, quand ni les modèles, ni la classe racine, ni les sources ne changent : `CheckedApp`, `AppFile` et icônes sont remplacés, le document reste. Les `ObjectId` restent valables : l'image d'un objet est lui-même. La vérification précède toute écriture, donc un échec ne change rien.
- `AppContext::rebuild`, sinon, qui reçoit la configuration en paramètre au lieu de lire `self.file`. L'état de référence peut ainsi garder l'ancienne.

La présentation essaie `reconfigure` quand les fichiers de modèle sont ceux qu'elle suit ; il répond `false`, sans rien changer, quand la classe racine ou une source diffère, et elle passe alors par `rebuild`.

### D249. Sources associées

Une source de la nouvelle configuration correspond à l'ancienne de même identifiant, sinon à celle, sans correspondance, de même fichier et de même branche. Elle est *gardée* si fichier, format, branche et mode lecture seule sont égaux ; la branche se compare par ses références, traduites par l'`ElementMap`, car une référence de contenance peut avoir été renommée. Elle garde alors son `SourceState`.

Dans `rebuild`, après la conversion : les branches des sources non gardées sont vidées, puis les nouvelles sources lues par `load_source`, comme à l'ouverture. Une autre classe racine ne garde aucune source ; le document est neuf, au lieu d'une conversion qui compterait tout comme absent.

Une source non gardée et modifiée par l'utilisateur donne l'erreur `RebuildError::ModifiedSources`, avant toute lecture ; une source que seule une conversion fait réécrire ne bloque pas. `RebuildError::Config` porte les erreurs de la vérification.

**Le modèle seul, quand une source bloque.** L'aperçu reste figé, mais les données à enregistrer doivent prendre la forme du modèle écrit. À l'enregistrement (de l'une ou l'autre fenêtre) et à la fermeture, l'application est donc convertie à ce modèle avec ses propres sources : avec la configuration suivie, sinon, si elle cite un nom disparu, avec la nouvelle où les sources restent les anciennes (`Preview::converted_keeping_sources`). Hors du mode design, le retour aux fichiers attend de même l'enregistrement, et la barre d'état le dit.

**Emplacements.** Un fichier que l'utilisateur a ouvert pour une source est retenu avec la configuration du fichier (`Preview::locations`) : une source relue au retour reprend cet emplacement, et l'état de session le garde.

### D250. État de référence et sources lues

Après la lecture d'une source, l'application devient l'état de référence si rien n'est absent de l'aperçu. Sinon, la référence reste, et la source est relue à chaque conversion jusqu'à la prochaine modification ou au prochain enregistrement des données : lent, mais aucune valeur absente n'est perdue.

### D251. Réglages de l'utilisateur : comparer deux déclarations

`OpenedApp` garde `declared`, l'état de session de l'application telle que `app.json` la déclare, pris juste après la construction des vues et avant toute restauration. À une reconstruction :

    garde(utilisateur, ancien declare, nouveau declare) =
        si nouveau declare == ancien declare : utilisateur
        sinon                                : nouveau declare

La règle s'applique à chaque valeur : liste ordonnée des chemins, largeur de chaque colonne, tri, parts d'un split, suivi d'un arbre, largeur et hauteur de la fenêtre. Fonction pure du module `session`, `merge(user, before, after) -> SessionFile`, testée seule ; son résultat passe par `restore_views`, qui existe. Le filtre et la langue viennent de l'utilisateur.

Quand la liste des colonnes change, l'ordre déclaré l'emporte en entier : placer une colonne nouvelle dans un ordre réarrangé à la main n'a pas de bonne réponse.

*Alternative écartée* : n'enregistrer dans l'état de session que ce qui diffère de `app.json`. Cela réglerait aussi un `app.json` modifié hors d'Ortelia, mais ne dit pas quoi montrer quand une largeur réglée à la souris est ensuite déclarée autrement.

### D252. Vues reprises

`carry_views` ne reprend une vue que si l'identifiant et le genre de widget sont les mêmes. L'image d'un objet est refusée quand la vue ne le montre plus : hors de la liste d'une table, hors des enfants d'un arbre (`can_show`), d'une classe que le formulaire n'accepte pas. Une langue courante qui n'est plus dans `languages` cède la place à la première ; elle reste la langue voulue, reprise si elle revient et gardée par l'état de session.

### D253. Fichiers enregistrés

`Preview` compare deux choses distinctes : `data_follow_file` (les modèles seuls), pour les boîtes d'enregistrement des données et les actions Ouvrir et Recharger, et `follows_files` (modèles et configuration), pour la sortie et la fermeture. Une largeur changée ne demande donc rien à l'enregistrement d'une personne.

La configuration du fichier est notée comme le modèle : à la lecture et à l'écriture de la source `application`. À la sortie, l'application suit le couple des fichiers. À la fermeture, rien n'est reconstruit : l'état de session écrit est `merge(état, déclaré suivi, déclaré enregistré)`, donc sans les valeurs d'une configuration abandonnée.

### D254. Raisons de l'aperçu figé

`Stale` a trois formes : erreurs des modèles (nombre), erreurs de la configuration (messages des problèmes de sévérité erreur de sa branche), sources modifiées (identifiants). Les messages restent des `UserMessage`, rendus dans la langue courante.

### D255. Icônes vérifiées

`ortelia_service::icons::load_icon` lit et vérifie une icône. `configuration::check` l'appelle après la vérification, et place chaque erreur sur `icons[i]`, clé `file`. `ValidationState` garde les icônes lues avec succès, par chemin, tant que la source `application` n'est pas relue : une modification sans rapport ne relit aucun fichier, et un fichier absent est cherché de nouveau à chaque révision.

### D256. Interface

La présentation donne `AppState::generation()`, un compteur augmenté à chaque application installée, et `AppState::icons_generation()`, augmenté quand les icônes changent. `ortelia-ui-egui` les compare à ceux qu'elle a dessinés :

- `LayoutTiles::of` est reconstruit, ce qui n'émet pas de `SplitResized` : seul un geste de l'utilisateur en émet ;
- les icônes sont oubliées (`Context::forget_image`) puis enregistrées de nouveau (`include_bytes`), car leur URI vient de leur rang ;
- une taille déclarée changée donne `AppState::window_resize()`, envoyée une fois par `ViewportCommand::InnerSize`, divisée par le zoom comme celle de la fenêtre de design.

egui 0.37, API vérifiée dans Context7 et dans les sources de la crate. Le titre et la barre de menus sont déjà relus à chaque image.

## Risks / Trade-offs

- [Une vue renommée est une autre vue : elle perd sa sélection et ses réglages] → accepté ; la suivre par l'objet de l'éditeur demanderait une identité que l'état de session n'a pas.
- [Une fenêtre maximisée ignore la taille demandée] → la taille est enregistrée pour la prochaine ouverture.
- [Le couple n'est suivi que si les deux sont valides : un modèle en cours de modification fige aussi la disposition] → c'est déjà la règle du modèle, et les raisons sont dites.
- [Relire un gros fichier de données bloque l'interface] → comme à l'ouverture ; seulement quand sa source change.
- [L'état de session reçoit des valeurs d'une configuration non enregistrée si l'application se ferme en mode design] → les valeurs déclarées sont ramenées à celles du fichier (D253) ; un test le vérifie.
