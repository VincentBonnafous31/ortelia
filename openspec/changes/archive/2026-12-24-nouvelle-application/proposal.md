# Proposition : partir d'un dossier vide, réparer une application qui ne s'ouvre pas

## Why

Le mode design demande une application déjà ouverte, avec un fichier de modèle. On ne peut donc ni commencer une application sans écrire de JSON, ni réparer dans Ortelia celle dont le modèle ou `app.json` a une erreur : une classe racine renommée hors d'Ortelia suffit à empêcher l'ouverture. Ce changement est le dernier des quatre de l'incrément 19 (`docs/feuille-de-route-annuaire-design.md`).

## What Changes

- **Départ de rien** : `ortelia <dossier>`, sur un dossier sans `app.json`, ouvre une fenêtre vide avec la barre de menus par défaut, sans erreur et sans rien écrire. Le mode design y montre une configuration minimale et un modèle vide, déjà reliés ; Enregistrer crée les deux fichiers.
- **Mode design sans modèle** : une application qui ne déclare pas de modèle peut entrer en mode design, sur un modèle à créer.
- **Réparation** : la boîte « Impossible d'ouvrir l'application » a un bouton « Ouvrir en mode design » quand les fichiers se lisent mais ont des erreurs, et `--design` y va directement. L'application apparaît dès que l'erreur est corrigée.
- **Fichier de données à créer** : en mode design, une source ajoutée ou modifiée dont le fichier n'existe pas commence vide, et son fichier est créé par Enregistrer. Hors du mode design, un fichier absent reste une erreur.
- Aucun changement de format.

## Capabilities

### New Capabilities

- `new-application` : application d'un dossier sans `app.json`, contenu de départ, fichiers à créer.
- `application-repair` : application qui ne s'ouvre pas, réparée dans la fenêtre de design.

### Modified Capabilities

- `app-launch` : dossier sans `app.json`, bouton de la boîte d'erreur, option `--design`.
- `design-mode` : entrée en mode design sans modèle.
- `configuration-editor` : fichiers à créer écrits par Enregistrer, nom du modèle à créer.
- `configuration-preview` : fichier de données à créer.
- `session-state` : application nouvelle ou réparée.
- `ui-texts` : bouton « Ouvrir en mode design ».
- `ui-snapshots` : capture de la boîte d'erreur avec ce bouton.

## Impact

- `ortelia-service` : contexte d'une application vide, ouverture de l'application de design avec des fichiers à créer, source à créer.
- `ortelia-presentation` : modules `design`, `preview` et `session`, ouverture (`AppState`), boîte d'erreur ; messages dans les deux langues.
- `ortelia-ui-egui` : un bouton dans la boîte d'erreur.
- `ortelia` : choix entre ouvrir et commencer une application, `--design`.
- Aucune dépendance nouvelle.

## Fini quand

- Depuis un dossier vide, on obtient en mode design, sans JSON, un modèle, une source et une table ; on ajoute un objet, on enregistre, et tout se rouvre.
- Une classe racine renommée hors d'Ortelia se répare en mode design, et l'application apparaît sans être relancée.

## Hors périmètre

- **Nouveau fichier de modèle importé, édition des modèles importés** : la fenêtre de design n'écrit que le modèle racine. « Nouvel import » et « Supprimer » suffisent pour ajouter ou retirer un modèle existant ; une boîte de fichier pour ce champ viendrait avec l'import des icônes (incrément 20).
- **Fichiers qu'Ortelia ne peut pas lire** : JSON mal formé, clé inconnue, autre version du format, fichier de modèle introuvable. La boîte d'erreur reste celle d'aujourd'hui, sans le nouveau bouton.
- **Création d'un dossier** : un dossier qui n'existe pas reste une erreur.
- **Présentations et libellés générés** (incréments 20 et 21).
