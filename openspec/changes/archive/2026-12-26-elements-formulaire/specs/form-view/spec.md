# Delta : form-view

## ADDED Requirements

### Requirement: Objet reçu montré dans un contenu en arbre
Quand l'objet reçu est un nœud d'un contenu en arbre, ou se montre dans les réglages d'un nœud, ce nœud SHALL être sélectionné, ses ancêtres dépliés, l'onglet qui tient l'arbre courant, et la ligne de l'objet montrée dans ces réglages s'il en a une.

#### Scenario: Problème d'un champ
- **WHEN** dans l'annuaire en mode design, l'onglet « Table » de `Présentation : Personne` est montré, le groupe `Identité` replié, et que l'on clique sur le problème d'un champ de ce groupe dans la table des problèmes
- **THEN** l'onglet « Formulaire » est montré, le groupe déplié et ce champ sélectionné

#### Scenario: Problème d'une condition
- **WHEN** l'on clique sur le problème de la condition `visible` d'un champ
- **THEN** le nœud de ce champ est sélectionné, et sa condition se voit dans ses réglages

## MODIFIED Requirements

### Requirement: Objet reçu montré en ligne d'un contenu
Un objet reçu par un formulaire, montré comme ligne d'un champ de contenu, comme nœud d'un contenu en arbre, ou par le formulaire d'un contenu, dans le formulaire de l'un de ses ancêtres (voir `form-contents`), quel que soit l'onglet courant, SHALL être remplacé par le plus proche de ces ancêtres, puis la même règle s'applique à cet ancêtre. Le formulaire de l'ancêtre est celui que la vue montrerait pour lui. Un objet qui n'est montré en ligne par aucun ancêtre est montré lui-même.

#### Scenario: Condition montrée par sa contrainte
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et que la vue `proprietes` reçoit un événement `Select` d'une `Comparaison` de la condition de la contrainte `bornes`, à la profondeur 1
- **THEN** le formulaire montre la contrainte `bornes`, et son champ `Condition` a la ligne de cette `Comparaison`

#### Scenario: Objet qui n'est pas montré en ligne
- **WHEN** dans l'éditeur, la vue `proprietes` reçoit un événement `Select` de l'attribut `nom` de `Personne`
- **THEN** le formulaire montre l'attribut `nom`

#### Scenario: Colonne montrée par sa présentation
- **WHEN** l'annuaire est en mode design, et que la vue `proprietes` reçoit un événement `Select` de la troisième colonne de la table de `Personne`
- **THEN** le formulaire montre la présentation de `Personne`, et la troisième ligne de ses colonnes est sélectionnée
