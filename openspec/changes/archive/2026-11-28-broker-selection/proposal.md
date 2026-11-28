# Proposition : broker-selection

## Why

La vue de droite de l'annuaire montre le formulaire de `Personne`, mais il reste vide : rien ne lui dit quelle personne montrer. Il manque deux choses :
- la sélection dans la table ;
- un moyen de la faire connaître aux autres widgets sans les lier entre eux.

Ce moyen est un **broker d'événements à canaux nommés**. Un widget envoie ses événements sur un canal, et les widgets qui écoutent ce canal les reçoivent. Aucun widget ne connaît les autres : `app.json` ne déclare que des canaux et, pour chaque widget, le canal sur lequel il envoie et ceux dont il reçoit. Deux couples maître-détail sur deux canaux ne se gênent pas. Le même mécanisme servira plus tard aux autres événements, comme « centrer sur » ou « zoomer sur » avec la carte.

**C'est le widget qui envoie et reçoit, et non la vue** : la vue n'est que le conteneur de son widget. Une table placée un jour dans un formulaire pourra ainsi envoyer et recevoir des sélections, comme celle d'une vue. Pour la même raison, le chemin des données (`data`) passe de la vue dans son widget.

C'est le dernier des trois changements de l'**incrément 3** de `docs/feuille-de-route-annuaire.md` (« Split et panneau de propriétés en lecture seule ») :
1. `conteneur-split` (fait) : essai S3 et container `Split` ;
2. `formulaire` (fait) : description du formulaire dans `app.json`, modèle dans la présentation, dessin en lecture seule ;
3. `broker-selection` (celui-ci) : la sélection dans la table, et la vue des propriétés qui écoute la sélection et montre l'objet sélectionné.

Il remplit le critère « Fini quand » restant de l'incrément : **la sélection d'une personne l'affiche dans le formulaire, avec un widget par type d'attribut**. Les deux autres critères (choix de S3 tranché, disposition retrouvée au redémarrage, séparation comprise) sont remplis depuis `conteneur-split`. L'incrément 3 est alors terminé.

## What Changes

- **`app.json` au format 0.7** (**BREAKING** : le format 0.6 est refusé, sans migration, comme à chaque version) :
  - **une vue n'a plus que son identifiant et son widget**. Le widget porte ses clés : `data` passe de la vue dans le widget `Table` ;
  - `channels` (optionnel) : la liste des canaux de l'application, chacun avec son identifiant (`id`) ;
  - sur un widget, deux clés facultatives :
    - `send` : le canal sur lequel le widget envoie ses événements ;
    - `receive` : la liste des canaux dont il reçoit les événements des autres widgets ;
  - **selon le widget** :
    - `Table` a `data` (obligatoire), `send` et `receive` ;
    - `Form` a seulement `receive` ;
    - `Empty` n'a aucune de ces clés.

    Une clé qu'un widget n'accepte pas, ou posée sur la vue, est refusée à la lecture, comme toute clé inconnue ;
  - la classe (`class`) du widget `Form` devient facultative : sans elle, la vue montre le formulaire de la classe de l'objet reçu ;
  - erreurs de vérification : canal déclaré deux fois, canal inconnu, canal reçu deux fois par un widget ;
  - avertissements : canal écouté que personne n'envoie, canal déclaré que personne n'utilise.
- **Broker d'événements** (`ortelia-presentation`) :
  - **un événement générique** : un type, et la liste des objets concernés, désignés par leur identifiant interne. Le seul type est `Select` : il porte toute la sélection du widget qui l'envoie, et une liste vide l'efface ;
  - **la livraison** : l'événement est livré pendant le traitement de l'intention, à chaque widget qui reçoit le canal, sauf à l'émetteur. Il n'y a ni observateurs ni rappels ;
  - **pas de renvoi** : un widget qui applique un événement reçu n'en envoie pas.
- **Sélection dans la table** :
  - **à la souris et au clavier** :
    - clic : la ligne seule ;
    - Ctrl+clic : ajoute ou retire la ligne ;
    - Maj+clic : la plage depuis la ligne d'ancrage, dans l'ordre affiché ;
    - flèches haut et bas, quand la table a le focus : ligne précédente ou suivante, avec défilement jusqu'à elle ;
  - **gardée par objet**, ce qui lui permet de suivre le tri :
    - un objet caché par le filtre reste sélectionné, sans être surligné, et redevient visible quand le filtre le montre de nouveau ;
    - un objet retiré du document sort de la sélection ;
  - **les lignes sélectionnées sont surlignées** ;
  - **envoi et réception** :
    - à chaque changement de sa sélection, la table l'envoie sur son canal ;
    - une table qui reçoit une sélection la remplace par les objets reçus qui sont dans sa liste, sans défiler et sans rien renvoyer.
- **Formulaire** :
  - il montre l'objet du dernier `Select` reçu s'il n'en porte qu'un, et reste vide sinon ;
  - sans classe déclarée :
    - les formulaires de toutes les classes concrètes sont construits à l'ouverture, ce qui fait signaler leurs libellés manquants au lancement ;
    - rien n'est montré tant qu'aucun objet n'est reçu ;
  - le point d'entrée provisoire `AppState::set_form_object` disparaît : le broker le remplace.
- **Annuaire** : `examples/annuaire/app.json` passe au format 0.7, avec le canal `personne`. La table de la vue `personnes` y envoie, et le formulaire de la vue `proprietes` le reçoit : un clic sur une personne l'affiche dans le formulaire.
- **Schémas** : `schemas/app.schema.json` régénéré.
- **Captures** : `form` renouvelée. `Dupont` y est sélectionné par un clic dans la table : sa ligne est surlignée, et le formulaire le montre.
- **Feuille de route** :
  - l'incrément 3 est terminé ;
  - deux réglages de la table sont notés pour plus tard : le défilement jusqu'à une sélection reçue, et l'affichage ou le masquage des colonnes.

### Hors périmètre

- **Les autres types d'événements** (centrer sur, zoomer sur) : ils viendront avec la carte. Le type d'événement leur est réservé.
- **Le dernier événement gardé par chaque canal**, qui servira aux actions (« supprimer la sélection ») et aux vues ouvertes en cours de session. Dans ce changement, toutes les vues existent dès l'ouverture, et il n'y a pas d'actions.
- **Le défilement d'une table jusqu'à une sélection reçue** : un réglage de la table, plus tard. Une table qui reçoit une sélection ne défile pas.
- **L'enregistrement de la sélection dans l'état de session** : les identifiants internes ne survivent pas à la session, et l'identifiant métier est facultatif.
- **D'autres gestes de sélection** : Ctrl+A, Maj+flèches, Page précédente et suivante, Début et Fin, et l'ajout d'une plage par Ctrl+Maj+clic.
- **Plusieurs objets dans un formulaire** : les propriétés communes de plusieurs objets ne sont pas montrées, le formulaire reste vide.
- **D'autres façons de recevoir** : la réception de tous les canaux à la fois, et le filtrage des événements par classe dans la configuration.
- **Des données et des canaux pour les widgets d'un champ** : dans ce changement, seul le widget d'une vue a des données, envoie ou reçoit.
- **Des formulaires propres à une vue** : un formulaire reste déclaré par classe, dans `presentations`, et toutes les vues qui le montrent le partagent.
- **L'édition** : incrément 5.

## Capabilities

### New Capabilities
- `event-broker` : les événements entre widgets. Il couvre :
  - l'événement générique (type et objets) ;
  - la livraison par canal, à tous les widgets qui reçoivent ce canal sauf l'émetteur ;
  - l'absence de renvoi, et les widgets sans canal ;
  - le maître-détail de l'annuaire.

### Modified Capabilities
- `table-view` : sélection au clic, au Ctrl+clic, au Maj+clic et aux flèches ; sélection gardée par objet, à travers le tri, le filtre et les retraits ; surlignage ; envoi et réception de la sélection ; nouvelles intentions de l'interface.
- `form-view` : objet montré, celui du dernier `Select` reçu s'il en porte un seul ; formulaire sans classe déclarée, qui suit la classe de l'objet ; libellés de ses formulaires signalés au lancement.
- `app-config` : format 0.7 ; vue réduite à son identifiant et à son widget, qui porte ses données ; canaux déclarés ; `send` et `receive` d'un widget, selon son type ; avertissements des canaux inutilisés ; classe facultative du widget `Form`.
- `config-schemas` : le schéma de `app.json` décrit `channels`, et les clés de chaque widget (`data`, `send`, `receive`, `class`).
- `session-state` : la sélection n'est pas enregistrée.
- `ui-snapshots` : la capture du formulaire montre la sélection de `Dupont` dans la table.

## Impact

- `ortelia-config` :
  - `ChannelDef` et `AppFile::channels` ;
  - dans les widgets : `TableWidget::data`, `send` et `receive`, `FormWidget::receive`, et `FormWidget::class` facultative ;
  - `ViewDef::data` disparaît, avec les erreurs `MissingData` et `UnexpectedData` : serde refuse ces cas à la lecture ;
  - table de routage des canaux dans l'application vérifiée ;
  - nouvelles erreurs et nouveaux avertissements ;
  - `APP_FORMAT_VERSION` passe à `0.7`.
- `ortelia-presentation` :
  - nouveau module `broker` : `Event`, `EventKind`, et le routage des canaux vers leurs widgets ;
  - sélection de `TableView`, nouvelles intentions de `TableIntent`, et `TableRef::is_selected` ;
  - réception par `FormView`, et formulaires par classe ;
  - routage dans `AppState::dispatch` et `AppState::prepare` ;
  - suppression de `AppState::set_form_object`.
- `ortelia-ui-egui` :
  - table : lignes cliquables et surlignées, focus et flèches, défilement jusqu'à la ligne courante ;
  - formulaire sans classe dessiné vide tant qu'aucun objet n'est montré.

  Aucune nouvelle dépendance.
- Tests :
  - présentation : sélection, broker, formulaire sans classe ;
  - configuration : un test par erreur et par avertissement ;
  - egui_kittest : intentions des clics et des touches, et maître-détail de l'annuaire ;
  - capture `form` ;
  - tous les textes `app.json` des tests passent au format 0.7, avec `data` dans le widget.
- Fichiers : `examples/annuaire/app.json`, `schemas/app.schema.json`, `crates/ortelia-ui-egui/tests/snapshots/form.png`.
- Documents :
  - `CLAUDE.md` : état du projet, format 0.7 ;
  - `docs/feuille-de-route-annuaire.md` : incrément 3 terminé, réglages de la table notés pour plus tard ;
  - `docs/architecture-couches.md` : le broker et ses canaux, et la vue conteneur de son widget.
