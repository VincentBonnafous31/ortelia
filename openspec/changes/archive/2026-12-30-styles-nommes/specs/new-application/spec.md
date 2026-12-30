## MODIFIED Requirements

### Requirement: Contenu de départ
En mode design, la fenêtre de design d'une telle application SHALL montrer une configuration minimale et un modèle vide, sans problème de validation : `id` et `name` sont le nom du dossier, `labels` a une langue, la première du système réduite à sa langue seule (`fr` pour `fr-FR`), sinon `en`, `icons`, `styles`, `actions` et `presentations` sont vides, `window` est sans contenu, et `model.file` vaut `<nom du dossier>.model.json`. Si un fichier de ce nom existe déjà dans le dossier, il SHALL être lu à la place du modèle vide.

#### Scenario: Configuration et modèle de départ
- **WHEN** le dossier vide `stock` est ouvert avec la langue du système `fr-FR`, puis entre en mode design
- **THEN** la configuration a pour nom `stock`, la seule langue `fr` et le fichier de modèle `stock.model.json`, le modèle n'a aucun package, et la table des problèmes est vide

#### Scenario: Modèle déjà présent
- **WHEN** le dossier `stock` contient un `stock.model.json` valide et pas de `app.json`, puis entre en mode design
- **THEN** la fenêtre de design montre les classes de ce fichier
