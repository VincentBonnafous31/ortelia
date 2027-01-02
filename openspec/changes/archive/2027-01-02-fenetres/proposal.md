# Fenêtres

## Why

Une application Ortelia tient dans une seule fenêtre : avec deux écrans, le second ne sert à rien, et une courbe ou, plus tard, un globe doit partager la place des tables. C'est l'étape « Plusieurs fenêtres » de l'application 4 de la feuille de route, en deux changements ; celui-ci apporte les fenêtres elles-mêmes, le suivant (`fenetres-design`) les crée et les dispose en mode design.

## What Changes

- **Des fenêtres secondaires déclarées** : `app.json` a une liste facultative `windows`, à côté de `window`, qui reste la fenêtre principale. Chacune a un identifiant (`id`), un titre (`title`), une taille (`width`, `height`), un contenu (`content`, comme celui de la fenêtre principale) et `openAtStart`, faux par défaut.
- **Une action `OpenWindow`**, à citer dans un menu ou un bandeau : elle ouvre une fenêtre, ou la met au premier plan si elle est déjà ouverte. Une fenêtre qu'aucune entrée n'ouvre donne un avertissement : une fois fermée, on ne pourrait plus la retrouver.
- **Une sélection commune** : les canaux relient les vues de toutes les fenêtres, comme celles d'une seule.
- **Fermer** : une fenêtre secondaire fermée se comporte comme un onglet caché ; ses vues gardent leur état et leurs saisies. Fermer la fenêtre principale ferme tout.
- **Menus et raccourcis** : la barre de menus et la barre d'état restent dans la fenêtre principale ; les raccourcis de l'application, comme Ctrl+S, agissent dans toutes.
- **Boîtes** : une boîte s'ouvre dans la fenêtre où l'on a agi, et les autres attendent la réponse.
- **État de session** : chaque fenêtre retrouve sa taille, sa position et son état ouvert ou fermé. Sous Wayland, la position n'est pas connue.
- **Mode design** : les fenêtres secondaires restent ouvertes et `windows` est gardé à l'enregistrement, mais leur disposition ne se change pas encore. L'action `OpenWindow` s'ajoute et se règle dans la table des actions, comme les autres genres.
- L'exemple « Réseau de stations météo » montre ses mesures et leur courbe dans une seconde fenêtre.
- **BREAKING** : `app.json` passe au format 0.73.

**Fini quand** : dans « Réseau de stations météo », les mesures et la courbe sont dans une seconde fenêtre ; cliquer un capteur dans l'arbre les y montre ; fermée, elle se rouvre par « Affichage > Mesures » ; l'application rouverte la retrouve à sa place.

**Hors périmètre** : créer, disposer et supprimer une fenêtre secondaire en mode design (changement suivant) ; détacher une vue pendant l'exécution ; une barre de menus ou une barre d'état par fenêtre ; plusieurs exemplaires d'une même fenêtre ; retenir qu'une fenêtre est maximisée ; la position de la fenêtre principale.

## Capabilities

### New Capabilities

- `secondary-windows` : les fenêtres secondaires d'une application, leur ouverture, leur fermeture, la sélection commune, les raccourcis et les boîtes.

### Modified Capabilities

- `app-config` : liste `windows`, action `OpenWindow`, identifiants uniques dans toutes les fenêtres, version du format.
- `config-schemas`, `configuration-model` : les mêmes, dans le schéma et le modèle `ortelia:app`.
- `session-state` : taille, position et ouverture de chaque fenêtre secondaire.
- `action-editor` : action `OpenWindow` dans la table des actions.
- `layout-editor` : un identifiant donné est libre dans toutes les fenêtres.

## Impact

- `ortelia-config` : `SecondaryWindowDef`, `OpenWindow`, vérification, erreurs, avertissement, format 0.73 ; schémas ; `app.model.json` (`ortelia-model`).
- `ortelia-service` : textes, icône et formulaire de l'action dans l'application de design.
- `ortelia-presentation` : la disposition tient toutes les fenêtres ; ouverture, fermeture, fenêtre des boîtes, état de session, aperçu.
- `ortelia-ui-egui` : dessin d'une fenêtre secondaire, partagé avec celui de la fenêtre de design.
- **Aucune bibliothèque nouvelle** : egui et eframe 0.37 ouvrent déjà la fenêtre de design.
- `examples/reseau-meteo`, `test-data` (version du format), guide, architecture, conventions egui, feuille de route, historique.
