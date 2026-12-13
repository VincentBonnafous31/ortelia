# Spec Delta

## MODIFIED Requirements

### Requirement: Branche vide d'une source
Une branche vidée (source sans `file`, ou Nouveau) SHALL ne contenir aucun objet si sa cible est une liste. Si sa cible est la racine ou une référence simple, elle SHALL contenir un objet de tête neuf, de la classe de la cible, qui reçoit les valeurs par défaut de ses attributs (voir `default-values`).

#### Scenario: Modèle vide de l'éditeur
- **WHEN** une copie de l'éditeur de modèles dont la source `modele` n'a pas de `file` est ouverte
- **THEN** la branche `/model` contient un objet `Model` de `formatVersion` `0.7`, sans package

### Requirement: Nouvelle source
`NewSource` SHALL remplacer, en une transaction, le contenu de la branche de la source par une branche vide (voir « Branche vide d'une source »). La source SHALL ensuite n'avoir aucun emplacement, être chargée, et ne pas être modifiée.

#### Scenario: Nouveau modèle
- **WHEN** dans l'éditeur de modèles, on choisit Nouveau modèle
- **THEN** l'arbre montre sous l'espace de travail un modèle vide, de `formatVersion` `0.7`, la source `modele` n'a pas d'emplacement, et l'éditeur n'a pas de modification non enregistrée
