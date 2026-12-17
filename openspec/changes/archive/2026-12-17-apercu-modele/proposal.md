# Proposition : aperçu du modèle

## Why

En mode design, un modèle modifié ne se voit pas dans l'application : il faut l'enregistrer, fermer Ortelia et rouvrir. L'incrément 17 (`docs/feuille-de-route-annuaire-design.md`) demande que l'application serve d'aperçu : une classe ou un attribut créé dans la fenêtre de design se voit aussitôt, et les données modifiées et non enregistrées survivent au changement de modèle. La fenêtre de design existe (`fenetre-design`) ; ce changement relie les deux.

## What Changes

- **Aperçu reconstruit** à chaque modification appliquée dans la fenêtre de design, jamais pendant la frappe. L'application est vérifiée contre le modèle en cours d'édition, ses données sont converties en mémoire et ses vues reconstruites. Une saisie non appliquée ou une boîte ouverte dans la fenêtre principale retarde la reconstruction.
- **Aperçu figé** quand le modèle a des erreurs, ou quand `app.json` cite un nom que le modèle n'a plus : l'application garde son dernier état valide. La barre d'état des deux fenêtres montre « Aperçu non à jour », et un clic en montre les raisons. `app.json` n'est jamais modifié.
- **Données converties par identité de l'élément** : un attribut renommé garde ses valeurs. Après un rechargement du modèle, la correspondance se fait par le nom. Ceci remplace l'aller-retour JSON proposé par la feuille de route, qui perdrait les valeurs d'un élément renommé.
- **État de référence** : chaque conversion repart du dernier document complet, non de l'aperçu précédent. Un type changé puis remis rend ses valeurs. L'état de référence avance quand les données sont modifiées ou enregistrées ; la barre d'état donne le nombre de valeurs absentes de l'aperçu.
- **Modèle abandonné** : quitter le mode design sans enregistrer le modèle ramène l'application au modèle du fichier, avec les modifications des données.
- **Enregistrement cohérent** : une boîte propose d'enregistrer le modèle et les données ensemble quand n'en enregistrer qu'un les mettrait en désaccord.
- **Vues conservées** : langue, taille de la fenêtre, colonnes, tri, filtre, parts des splits, sélection et nœuds dépliés.
- **Mesure** : `table-bench` mesure la reconstruction de l'aperçu de l'annuaire généré.

## Capabilities

### New Capabilities

- `model-preview` : reconstruction de l'application d'après le modèle édité, conversion des données, état de référence, aperçu figé, enregistrement cohérent du modèle et des données.

### Modified Capabilities

- `design-mode` : l'application suit le modèle sans être rouverte ; abandonner le modèle la ramène à celui du fichier.
- `unsaved-changes` : fermeture de la fenêtre principale quand les données suivent un modèle abandonné.
- `ui-texts` : textes de l'aperçu et de ses boîtes.
- `ui-snapshots` : capture d'un aperçu figé.

## Impact

- `ortelia-model` : identité des éléments compilés dans l'analyse, module de conversion d'un document d'un modèle vers un autre.
- `ortelia-service` : reconstruction d'un `AppContext` avec un nouveau modèle ; source modifiée par une conversion.
- `ortelia-presentation` : module `design` (aperçu, état de référence, boîtes), reprise de l'état des vues, textes Fluent.
- `ortelia-ui-egui` : indicateurs de la barre d'état, tuiles gardées.
- Aucune dépendance nouvelle, aucun changement de format de fichier.
- Documents : `CLAUDE.md`, `docs/architecture-couches.md`, `docs/feuille-de-route-annuaire-design.md`.

**Effet à connaître** : un attribut ajouté à `Personne` ne se voit pas dans l'annuaire, dont la table et le formulaire sont déclarés dans `app.json` ; seul un formulaire déduit du modèle le montre.

**Hors périmètre** :
- modifier `app.json`, y compris pour suivre un renommage : incrément 19 ;
- l'ouverture d'un dossier vide : `nouvelle-application`, qui achèvera le « Fini quand » de l'incrément ;
- annuler une modification du modèle (undo) ;
- rendre les valeurs absentes une fois que les données ont été modifiées ou enregistrées.
