# Fenêtres en mode design

## Why

Une application peut montrer ses vues dans plusieurs fenêtres, mais il faut écrire ces fenêtres à la main dans `app.json` : le mode design ne sait ni les créer, ni les disposer. C'est la dernière partie de l'étape « Plusieurs fenêtres » de l'application 4 de la feuille de route.

## What Changes

- **Les mêmes gestes dans chaque fenêtre** : bandeau et configuration d'une vue, menu de la disposition, séparations, vues prises à la souris, et bouton « Ajouter une vue » d'une fenêtre vide.
- **Un sous-menu « Fenêtres »** dans le menu de la disposition : il ouvre une fenêtre secondaire, ou la met devant, et en ajoute une. Sans lui, une fenêtre qu'aucune entrée n'ouvre encore serait perdue une fois fermée.
- **« Déplacer vers »**, sur une vue, un split ou une pile : une autre fenêtre, ou une nouvelle. Le contenu se met à droite de ce qu'elle montre, ou la remplit si elle est vide.
- **Glisser d'une fenêtre à l'autre** : une vue prise par son bandeau, ou un onglet par son titre, se dépose dans une autre fenêtre ouverte, avec les mêmes places et la même teinte que dans la sienne. Sous Wayland, qui ne dit pas où sont les fenêtres, seul le menu le permet.
- **Dans la fenêtre de design** : les fenêtres secondaires ont leur nœud dans l'arbre, leur formulaire, leur création et leur suppression.
- **Une fenêtre ajoutée s'ouvre aussitôt**, et une fenêtre renommée reste ouverte ou fermée, à sa taille.
- La sélection partagée d'une vue propose les vues de toutes les fenêtres.
- Le pas à pas de « Réseau de stations météo » crée sa seconde fenêtre sans toucher au JSON.

Créer une fenêtre n'ajoute ni action ni entrée de menu : l'avertissement existant (« aucune entrée ne l'ouvre ») le rappelle.

**Fini quand** : l'exemple « Réseau de stations météo » se refait entièrement en mode design, seconde fenêtre comprise, et une vue y passe d'une fenêtre à l'autre par le menu et à la souris.

**Hors périmètre** : détacher une vue hors du mode design ; créer une fenêtre en relâchant une vue hors de toute fenêtre ; supprimer une fenêtre depuis le menu de la disposition ; écrire la position d'une fenêtre dans la configuration.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `layout-editor` : gestes dans toutes les fenêtres, sous-menu « Fenêtres », fenêtre ajoutée, « Déplacer vers », glissement d'une fenêtre à l'autre.
- `secondary-windows` : disposition en mode design, fenêtre nouvelle ou renommée dans la configuration.
- `view-configuration` : bandeau et sélection partagée dans toutes les fenêtres.
- `configuration-editor` : fenêtres secondaires dans l'arbre, leur formulaire, leur création.

## Impact

- `ortelia-presentation` : éditeur de disposition, déplacements, configuration d'une vue, aperçu.
- `ortelia-service` : application de design (arbre, formulaire, créations).
- `ortelia-ui-egui` : fenêtre secondaire vide, glissement entre fenêtres.
- Guide, architecture, conventions egui, feuille de route, historique.
- **Format inchangé** (0.73), aucune bibliothèque nouvelle.
