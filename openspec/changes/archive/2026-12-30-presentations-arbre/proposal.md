# Présentations dans l'arbre de design

## Why

Le nœud « Présentations » de la fenêtre de design empile la table des classes, la fiche de la ligne sélectionnée et ses quatre onglets, dont certains ont eux-mêmes une liste et une fiche. Il reste peu de hauteur pour chacun, et c'est le formulaire le plus utilisé du mode design. C'est le sujet en cours du thème « Ergonomie » de la feuille de route.

## What Changes

- **Un nœud par présentation déclarée**, sous « Présentations » et sous chaque jeu de présentations. Son formulaire montre les quatre onglets d'aujourd'hui, sur toute la hauteur de la vue. Une classe sans présentation n'a pas de nœud.
- **La table des classes reste seule dans son formulaire** : une ligne par classe, une case par section, sans fiche. On coche plusieurs cases, pour plusieurs classes, puis on applique une fois ; les nœuds paraissent alors dans l'arbre, et on reste sur la table.
- **Un double-clic sur une ligne ouvre sa présentation** : son nœud est sélectionné, et son formulaire montré. S'il reste des modifications à appliquer, la boîte habituelle le demande d'abord.
- **Clé `send` d'une vue formulaire**, facultative, pour toute application : le canal sur lequel elle envoie l'objet d'une ligne ouverte. La spécification l'interdisait sans raison : un formulaire peut envoyer sur un canal comme une table ou un arbre.
- **Clé `openRows` d'une table de contenu**, facultative : ses lignes s'ouvrent par un double-clic, et un objet de la liste sélectionné ailleurs, dans l'arbre par exemple, se montre dans son propre formulaire au lieu d'être montré par la table.
- **Section préremplie depuis le nœud** : cocher une section dans le formulaire d'une présentation la remplit comme dans la table, avec ce que la classe tient de sa classe mère ou du jeu parent.
- **BREAKING** `app.json` au format 0.60, sans migration ; rien à changer dans une application, sauf le numéro.

Fini quand : en mode design, on coche les sections de trois classes dans la table, on applique une fois, on ouvre l'une d'elles d'un double-clic, et ses colonnes ou ses éléments se règlent dans un formulaire qui a toute la hauteur de la vue.

Hors périmètre :

- voir un nœud dans l'arbre avant Appliquer : l'arbre montre le document, et la table une copie de travail ;
- ranger les présentations dans l'ordre du modèle : l'arbre suit `app.json` ;
- ouvrir une ligne au clavier, ou depuis un contenu en arbre, où le double-clic plie et déplie ;
- créer une présentation par le menu contextuel : la table le fait.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `presentation-editor` : nœuds des présentations, table sans fiche, ouverture d'une ligne, sections préremplies depuis un nœud.
- `form-contents` : objet d'une ligne ouvert, onglet de la case cochée.
- `form-view` : objet reçu qui est une ligne d'une telle table.
- `app-config` : clé `send` d'un widget `Form`, clé `openRows` d'un widget `ContentTable`, version du format.
- `config-schemas` : ces clés dans le schéma.
- `configuration-editor` : arbre de la configuration, menu contextuel, canal d'envoi d'une vue formulaire, option d'ouverture des lignes.
- `session-state` : tailles des listes de la fenêtre de design (scénarios : la table des classes n'a plus de fiche).
- `view-configuration` : canal d'envoi d'un formulaire gardé par la configuration de sa vue.
- `model-editor` : deux niveaux dépliés à l'ouverture au lieu de trois.
- `ui-snapshots` : capture de la table des classes.

## Impact

`ortelia-config` (clé, version, schéma), `ortelia-model` (modèle de la configuration), `ortelia-presentation` (ligne ouverte, section préremplie), `ortelia-ui-egui` (double-clic), `ortelia-service` (application de design). Fichiers `app.json` des exemples et des essais au format 0.60. Captures d'image de la fenêtre de design. Guide, architecture, historique et feuille de route. Aucune bibliothèque de plus.
