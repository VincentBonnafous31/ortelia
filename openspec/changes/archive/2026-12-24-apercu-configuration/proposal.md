# Proposition : l'application suit la configuration éditée

## Why

Depuis `configuration-design`, la fenêtre de design édite `app.json`, mais l'effet ne se voit qu'à la réouverture. Il ne se voit même pas toujours : l'état de session, écrit à la fermeture, garde les largeurs, l'ordre des colonnes, le tri et les parts des splits d'avant, et les remet par-dessus les nouvelles valeurs. Renommer une classe citée par `app.json` fige de plus l'aperçu du modèle. Ce changement est le deuxième des quatre de l'incrément 19 (`docs/feuille-de-route-annuaire-design.md`).

## What Changes

- **Aperçu de la configuration** : chaque modification appliquée dans la fenêtre de design se voit dans la fenêtre principale : vues, présentations, libellés, icônes, actions, menus, titre.
- **Modèle et configuration suivis ensemble** : renommer une classe citée ne fige plus l'aperçu.
- **Données gardées** : un changement de la seule configuration ne convertit ni ne relit les données.
- **Réglages de l'utilisateur** : une valeur déclarée qui change l'emporte ; les autres réglages faits à la souris restent. L'état de session enregistre donc les bonnes valeurs.
- **Sources** : une source ajoutée ou changée est lue comme à l'ouverture. Si elle a des modifications non enregistrées, l'aperçu se fige et demande de les enregistrer d'abord.
- **Configuration en erreur** : elle fige tout l'aperçu, modèle compris, avec ses raisons.
- **Icônes vérifiées** : un fichier d'icône absent ou invalide est une erreur sur son champ, et compte parmi celles qui empêchent l'ouverture.
- **Sortie du mode design sans enregistrer** : retour au modèle et à la configuration des fichiers.

Les formats ne changent pas.

## Capabilities

### New Capabilities

- `configuration-preview` : l'application suit la configuration éditée (données gardées, réglages de l'utilisateur, vues reprises, sources changées, fenêtre redessinée).

### Modified Capabilities

- `model-preview` : l'aperçu suit aussi la configuration éditée, qui le fige quand elle empêcherait l'ouverture ; mesure d'un changement de configuration.
- `configuration-editor` : fichiers d'icônes vérifiés.
- `design-mode` : sortie sans enregistrer, retour à la configuration du fichier.
- `ui-texts` : raison d'une source à enregistrer d'abord, avertissement d'une application qui ne suit pas ses fichiers.

## Impact

- `ortelia-service` : reconstruction d'une application avec une autre configuration, avec ou sans conversion ; lecture des icônes ouverte à la présentation.
- `ortelia-presentation` : modules `preview`, `configuration`, `validation` et `session` ; reprise des vues ; demande de taille de la fenêtre.
- `ortelia-ui-egui` : tuiles et icônes reconstruites, taille de la fenêtre demandée au système.
- `table-bench` : une ligne de plus.
- Aucune dépendance nouvelle.

## Fini quand

- Dans l'annuaire en mode design, changer l'ordre d'une colonne, le gabarit du libellé d'une personne ou la disposition des vues se voit dans la fenêtre principale dès Appliquer, sans perdre la sélection ni les données modifiées.
- Une fois la configuration enregistrée, l'application rouverte avec son état de session montre les nouvelles valeurs.
- Renommer la classe `Personne` ne fige pas l'aperçu.

## Hors périmètre

- **Chemins** : renommer un attribut cité par un chemin fige encore l'aperçu, jusqu'à `chemins-configuration`.
- **Départ de rien, ajout ou retrait d'un modèle, réparation d'une application qui ne s'ouvre pas** (`nouvelle-application`). Un autre fichier de modèle reste une erreur.
- **`app.json` modifié hors d'Ortelia** : l'état de session l'emporte toujours, comme aujourd'hui.
- **Import d'une icône** par la boîte de fichier (incrément 20).
