# Spec Delta

## MODIFIED Requirements

### Requirement: Version du format d'un modèle neuf
L'attribut `formatVersion` de la classe `Model` du métamodèle SHALL avoir pour valeur par défaut la version du format des fichiers de modèle qu'Ortelia lit. Un modèle créé dans l'éditeur SHALL donc recevoir cette version.

#### Scenario: Valeur par défaut égale à la version lue
- **WHEN** on compile `crates/ortelia-model/builtin/metamodel.model.json`
- **THEN** l'attribut `formatVersion` de `Model` a pour valeur par défaut `0.9`, la version du format des fichiers de modèle qu'Ortelia lit
