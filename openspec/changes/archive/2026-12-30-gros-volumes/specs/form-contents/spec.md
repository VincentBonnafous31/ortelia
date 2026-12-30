## ADDED Requirements

### Requirement: Voisins comptés une fois par modification
Dans un contenu montré en table ou en arbre, une condition d'icône ou de style qui compare un objet à ses voisins (`Unique`, voir `conditions`) SHALL compter leurs valeurs une seule fois entre deux modifications du document ou de la copie de travail, quel que soit le nombre d'images dessinées. Après une modification, la première image SHALL montrer le résultat des valeurs nouvelles. Le programme de mesure de la table SHALL donner le temps des styles d'une page de lignes d'un tel contenu, pour une image qui suit la première.

#### Scenario: Images sans modification
- **WHEN** un contenu en table dont une règle de style est la négation de `Unique` sur `nom` est dessiné plusieurs fois, puis filtré, sans modification
- **THEN** les valeurs des voisins ne sont comptées qu'une fois

#### Scenario: Nom rendu double puis annulé
- **WHEN** on tape dans une cellule le nom d'une autre ligne, puis qu'on annule la copie
- **THEN** les deux lignes ont le style après la saisie, et aucune après l'annulation

#### Scenario: Document modifié ailleurs
- **WHEN** une autre vue donne à un objet du contenu le nom d'un autre
- **THEN** les deux lignes ont le style à l'image suivante
