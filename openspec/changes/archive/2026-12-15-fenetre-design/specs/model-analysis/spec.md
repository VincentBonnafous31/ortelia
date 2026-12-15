## MODIFIED Requirements

### Requirement: Modèle reconnu par sa classe
Un objet du document SHALL être un modèle d'Ortelia si et seulement si sa classe est la classe `Model` du métamodèle intégré (voir `metamodel`, « Métamodèle intégré à Ortelia »), ou une de ses sous-classes. Une classe d'une application qui s'appelle `Model` sans venir du métamodèle intégré n'en fait pas un modèle. Une application sans modèle d'Ortelia dans son document n'est pas analysée.

#### Scenario: Modèle de l'éditeur reconnu
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** l'objet de la branche `/model` est reconnu comme un modèle d'Ortelia, et c'est le seul

#### Scenario: Annuaire sans modèle
- **WHEN** on ouvre `examples/annuaire`
- **THEN** aucun objet n'est reconnu comme un modèle d'Ortelia, et aucune compilation n'a lieu

#### Scenario: Classe homonyme d'une application
- **WHEN** une application, dont le modèle ne cite pas `ortelia:metamodel`, déclare une classe `Model` et en a un objet dans son document
- **THEN** cet objet n'est pas reconnu comme un modèle d'Ortelia
