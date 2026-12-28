# design-milestone Specification

## Purpose

Garantir que le mode design suffit à construire une application complète : l'annuaire de `test-data/annuaire` se refait depuis un dossier vide, sans éditer de JSON.

## Requirements

### Requirement: Annuaire refait depuis un dossier vide
En partant d'un dossier vide, les gestes du mode design SHALL suffire à obtenir un `app.json` et un modèle équivalents à ceux de `test-data/annuaire`, et une application qui montre la même chose. Seuls écarts admis : le fichier d'une icône choisie dans la bibliothèque, les libellés créés avec les références du modèle, le widget écrit d'avance pour un attribut date avec heure, et la classe du formulaire, que l'exemple déclare sans nécessité.

#### Scenario: Mêmes modèle et configuration
- **WHEN** l'annuaire est refait par les gestes du mode design, enregistré, puis relu avec `test-data/annuaire`
- **THEN** les deux modèles sont équivalents, et les deux configurations aussi, au fichier de l'icône `annuaire` aux libellés de `Racine.annuaire` et de `Annuaire.personnes`, au widget de `inscription` et à la classe de la vue `proprietes` près
- **AND** ni la configuration ni le modèle n'ont de problème

#### Scenario: Même comportement
- **WHEN** l'annuaire refait et `test-data/annuaire` sont ouverts sur les mêmes personnes, et `Dupont` est sélectionné, en français puis en anglais
- **THEN** le titre, la disposition, les menus, l'arbre, la table et le formulaire montrent la même chose

#### Scenario: Première personne
- **WHEN** l'annuaire refait n'est pas encore enregistré, une personne `Martin` y est ajoutée par le bandeau de la table, et tout est enregistré
- **THEN** le dossier contient `app.json`, `annuaire.model.json`, `personnes.json` et `icons`, et `personnes.json` contient `Martin`

### Requirement: Configurations équivalentes
Deux configurations, ou deux modèles, SHALL être tenus pour équivalents quand, lus comme des données, ils ont les mêmes objets et les mêmes valeurs. Une valeur égale à la valeur par défaut de son attribut vaut une valeur absente, et le rang d'un objet ne compte que dans une liste ordonnée.

#### Scenario: Valeur par défaut et ordre
- **WHEN** l'annuaire refait écrit `"upperBound": 1` et range ses libellés dans un autre ordre que `test-data/annuaire`
- **THEN** ni l'un ni l'autre n'est un écart
