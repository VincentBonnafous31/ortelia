## ADDED Requirements

### Requirement: Texte du détail sans ligne sélectionnée
Le texte montré à la place du détail d'un contenu en table sans ligne sélectionnée (voir `form-contents`) SHALL être `Sélectionnez une ligne pour voir : {champs}` (`Select a row to see: {champs}`), `{champs}` étant les libellés des champs du détail, séparés par `, `.

#### Scenario: Table des colonnes en français
- **WHEN** l'on sélectionne la table de `Personne` dans l'annuaire en mode design, sans sélectionner de colonne
- **THEN** le texte est `Sélectionnez une ligne pour voir : Icône`

#### Scenario: Table des colonnes en anglais
- **WHEN** la langue courante passe ensuite à `en`
- **THEN** le texte est `Select a row to see: Icon`

## MODIFIED Requirements

### Requirement: Textes des lignes d'un contenu
Les boutons et la liste des classes d'une ligne d'un contenu (voir `form-contents`), dessinés par des symboles, SHALL avoir un nom pour l'accessibilité, aussi montré en infobulle, dans la langue courante : liste `Classe` (`Class`), boutons `Ajouter` (`Add`), `Retirer` (`Remove`), `Monter` (`Move up`) et `Descendre` (`Move down`). Le bouton d'ajout qui porte le libellé de sa liste SHALL avoir pour texte et pour nom `+ {liste}`, dans les deux langues.

#### Scenario: Boutons d'une ligne en français
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `bornes`
- **THEN** la ligne `Comparaison` a les boutons `Monter`, `Descendre` et `Retirer`, et le contenu du `Ou` se termine par le bouton `Ajouter`

#### Scenario: Boutons d'une ligne en anglais
- **WHEN** la langue courante passe ensuite à `en`
- **THEN** la même ligne a les boutons `Move up`, `Move down` et `Remove`, et le contenu du `Or` se termine par le bouton `Add`
