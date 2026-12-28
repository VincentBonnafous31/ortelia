# Retours sur l'annuaire refait en mode design

## Why

Le pas à pas de l'annuaire (incrément 23, `docs/pas-a-pas-annuaire.md`) a été suivi à la main en entier. Il aboutit, mais sept gestes y sont inutiles, trompeurs ou à refaire. Ce changement les corrige avant de clore l'application 3.

## What Changes

- Le clic droit dans l'arbre de la fenêtre de design propose directement les créations possibles, puis « Supprimer », sans sous-menu « Nouveau » ni « Nouvelle source ».
- Après une création, le premier champ du formulaire de l'objet créé prend le focus, en mode design comme dans l'application.
- La table des libellés n'a plus de colonne « Classe » : ce réglage rare passe sous la table, pour la ligne sélectionnée. Pour cela, `columns` d'un `ContentTable` peut citer un contenu en colonnes.
- Le libellé créé avec un élément du modèle a son nom pour texte dans toutes les langues. Dans une autre langue que la première, un texte encore égal au nom reste signalé à traduire.
- Cocher une section d'une classe montre son onglet.
- Un formulaire prérempli donne aux dates le widget « Date » ou « Date et heure ».
- Le pas à pas et le test du jalon suivent ; choisir une classe pour la vue formulaire n'y est plus demandé.

## Impact

- Crates : `ortelia-config` (`columns`), `ortelia-presentation` (libellés, sections, onglets, focus), `ortelia-ui-egui` (focus), application de design de `ortelia-service`.
- `app.json` reste au format 0.43 : aucune clé ne change, `columns` accepte un genre de propriété de plus.
- Application 3, après l'incrément 23 (`docs/feuille-de-route-annuaire-design.md`).

**Fini quand** le pas à pas corrigé se suit sans aucun des sept gestes signalés, et que son test passe.

## Hors périmètre

- Le bouton « Champs manquants » n'écrit pas le widget des dates.
- Le nettoyage du dépôt et les grandeurs physiques.
