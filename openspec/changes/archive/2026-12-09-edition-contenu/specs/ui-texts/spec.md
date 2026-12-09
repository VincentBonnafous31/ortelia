## ADDED Requirements

### Requirement: Textes des lignes d'un contenu
Les boutons et la liste des classes d'une ligne d'un contenu (voir `form-contents`), dessinés par des symboles, SHALL avoir un nom pour l'accessibilité, aussi montré en infobulle, dans la langue courante : liste `Classe` (`Class`), boutons `Ajouter` (`Add`), `Retirer` (`Remove`), `Monter` (`Move up`) et `Descendre` (`Move down`).

#### Scenario: Boutons d'une ligne en français
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `bornes`
- **THEN** la ligne `Comparaison` a les boutons `Monter`, `Descendre` et `Retirer`, et le contenu du `Ou` se termine par le bouton `Ajouter`

#### Scenario: Boutons d'une ligne en anglais
- **WHEN** la langue courante passe ensuite à `en`
- **THEN** la même ligne a les boutons `Move up`, `Move down` et `Remove`, et le contenu du `Or` se termine par le bouton `Add`

## MODIFIED Requirements

### Requirement: Lignes de la boîte de validation
Une ligne de la boîte des problèmes de validation SHALL commencer par le symbole de la sévérité (`✖`, `⚠` ou `ℹ`), suivi de `{objet} — {propriétés} : {message}`, les libellés des propriétés séparés par `, `, ou de `{objet} : {message}` pour un problème sans propriété (en anglais, sans espace avant les deux-points).

#### Scenario: Ligne d'un problème sans propriété
- **WHEN** une contrainte `WARNING` de `Personne` dont la condition est une `InstanceOf` sans chemin, de message `contrainte.prenom-conseille`, n'est pas respectée par `Dupont`, en anglais
- **THEN** la ligne de la boîte commence par `⚠ Dupont: `

#### Scenario: Ligne d'un problème sur deux propriétés
- **WHEN** dans l'éditeur, un attribut `taille` a une borne inférieure de 3 et une borne supérieure de 2, en français
- **THEN** la ligne de son problème `bornes` commence par `✖ Attribut taille : Float — Borne inférieure, Borne supérieure : `
