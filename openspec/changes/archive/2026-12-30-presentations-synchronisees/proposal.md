# Présentations synchronisées avec le modèle

## Why

Dans la fenêtre de design, seule une classe qui a une présentation a un nœud sous « Présentations ». Une classe nouvelle n'y paraît donc pas : il faut penser à la table des classes, y cocher une case, puis appliquer. Dans l'exemple du réseau de stations météo, plusieurs classes n'ont ainsi aucun nœud. C'est un sujet du thème « Ergonomie » de la feuille de route.

## What Changes

- **Les présentations par défaut suivent le modèle** : une présentation par classe, toujours, donc un nœud par classe. Elle est créée avec le premier nom de la classe, ou avec l'import d'un modèle, suit son renommage, et est supprimée avec elle, comme les libellés.
- **Une présentation vide est écrite** dans `app.json` : `{ "class": "Point" }`. Décocher toutes ses sections la garde, et « Supprimer » n'est plus proposé pour elle.
- **Un jeu de présentations nommé reste libre** : il ne contient que les classes qu'il surcharge. Ses présentations s'ajoutent et se retirent comme aujourd'hui.
- **Bouton « Synchroniser les présentations… »** au-dessus de la table des classes, pour les applications qui existent déjà : une boîte montre les présentations manquantes et celles qui sont en trop, et les corrige en une transaction. Rien n'est changé à l'ouverture.
- **Action `SyncPresentations`**, que ce bouton cite, à côté de `SyncLabels`.
- **Clé `removable` d'un descripteur de propriété**, pour toute application : `false` sur une liste contenante, et ses objets ne se suppriment plus un à un, ni par une action, ni dans un formulaire.
- **BREAKING** `app.json` au format 0.61, sans migration ; rien à changer dans une application, sauf le numéro.

Fini quand : en mode design, une classe que l'on vient de nommer a son nœud sous « Présentations » sans passer par la table ; la supprimer retire ce nœud ; et l'exemple du réseau de stations météo, une fois synchronisé, a un nœud par classe.

Hors périmètre :

- ranger les nœuds dans l'ordre du modèle : l'arbre suit `app.json`, et une présentation créée vient à la fin ;
- supprimer d'office, avec une classe, ses présentations dans les jeux nommés : la boîte de suppression continue de les nommer ;
- synchroniser un jeu nommé.

## Capabilities

### New Capabilities

- `presentation-sync` : présentations par défaut créées et supprimées avec leur classe, et boîte « Synchroniser les présentations ».

### Modified Capabilities

- `presentation-editor` : un nœud par classe, présentation vidée gardée, bouton de la table des classes.
- `configuration-editor` : « Supprimer » d'une présentation, suppression d'une classe.
- `actions` : suppression d'un objet d'une liste dont les objets ne se suppriment pas.
- `form-contents` : boutons et lignes vides d'une telle liste.
- `app-config` : action `SyncPresentations`, clé `removable`, version du format.
- `config-schemas` : cette action et cette clé dans le schéma.
- `model-from-file` : présentations des classes importées.

## Impact

`ortelia-config` (clé, action, version, schéma), `ortelia-model` (modèle de la configuration), `ortelia-presentation` (création, suppression, boîte, listes), `ortelia-ui-egui` (boîte partagée avec les libellés), `ortelia-service` (application de design). Fichiers `app.json` des exemples et des essais au format 0.61 ; l'exemple du réseau de stations météo reçoit ses présentations manquantes. Captures d'image de la fenêtre de design. Guide, architecture, historique et feuille de route. Aucune bibliothèque de plus.
