# Spec Delta

## MODIFIED Requirements

### Requirement: Objet montré
Le widget `Form` d'une vue, quand il reçoit un événement `Select`, SHALL montrer son objet s'il en porte exactement un, ou l'ancêtre qui le montre en ligne (voir « Objet reçu montré en ligne d'un contenu »), et ne montrer aucun objet s'il n'en porte aucun ou plusieurs. Un formulaire qui déclare sa classe SHALL rester vide pour un objet qui n'est ni de cette classe ni d'une de ses sous-classes. Un objet retiré du document SHALL NOT être montré : le formulaire redevient vide.

#### Scenario: Changement d'objet
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire reçoit un événement `Select` de la personne `Dupont`, puis un autre de la personne `Martin`
- **THEN** le champ `nom` vaut `Martin`, et le champ `prenom` `Lucas`

#### Scenario: Plusieurs objets
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire reçoit un événement `Select` des personnes `Dupont` et `Martin`
- **THEN** il ne montre aucun objet, et le champ `nom` est vide

#### Scenario: Sélection effacée
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire montre la personne `Dupont`, puis reçoit un événement `Select` sans objet
- **THEN** il ne montre aucun objet, et le champ `nom` est vide

#### Scenario: Objet d'une autre classe
- **WHEN** le formulaire de la vue `proprietes` de l'annuaire reçoit un événement `Select` de l'objet `Annuaire`
- **THEN** le formulaire est vide

#### Scenario: Objet retiré
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`, puis la branche `/annuaire/personnes` est remplacée par une autre liste
- **THEN** le formulaire est vide

## ADDED Requirements

### Requirement: Objet reçu montré en ligne d'un contenu
Un objet reçu par un formulaire, montré comme ligne d'un champ de contenu dans le formulaire de l'un de ses ancêtres (voir `form-contents`), SHALL être remplacé par le plus proche de ces ancêtres, puis la même règle s'applique à cet ancêtre. Le formulaire de l'ancêtre est celui que la vue montrerait pour lui. Un objet qui n'est montré en ligne par aucun ancêtre est montré lui-même.

#### Scenario: Condition montrée par sa contrainte
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et que la vue `proprietes` reçoit un événement `Select` d'une `Comparaison` de la condition de la contrainte `bornes`, à la profondeur 1
- **THEN** le formulaire montre la contrainte `bornes`, et son champ `Condition` a la ligne de cette `Comparaison`

#### Scenario: Objet qui n'est pas montré en ligne
- **WHEN** dans l'éditeur, la vue `proprietes` reçoit un événement `Select` de l'attribut `nom` de `Personne`
- **THEN** le formulaire montre l'attribut `nom`
