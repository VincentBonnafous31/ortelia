## MODIFIED Requirements

### Requirement: Styles calculés pour les lignes montrées
Les conditions des styles SHALL n'être évaluées que pour les lignes demandées par l'interface, sauf celles qui comparent un objet à ses voisins (`Unique`, voir `conditions`) : elles SHALL l'être pour toutes les lignes une seule fois par révision. Dans la table d'un formulaire, dont les valeurs changent à chaque saisie, les voisins SHALL être comptés une seule fois par modification (voir `form-contents`).

#### Scenario: Défilement d'une grande table
- **WHEN** l'interface demande les lignes 120 à 160 d'une table de 50 000 personnes dont la classe a deux règles de style sans `Unique`
- **THEN** les conditions ne sont évaluées que pour ces 41 lignes

#### Scenario: Nom en double
- **WHEN** une règle de style est la négation de `Unique` sur `nom`, et que la table est montrée plusieurs fois sans changement de révision
- **THEN** les lignes des personnes de même nom ont ce style, et les valeurs n'ont été comptées qu'une fois
