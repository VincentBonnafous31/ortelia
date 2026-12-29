## MODIFIED Requirements

### Requirement: Bornes cohérentes dans les données
Les contraintes `bornes` et, sans borne supérieure, `borneSuperieureAbsente` du métamodèle (classe `Feature`, sévérité `ERROR`, même message) SHALL signaler une borne inférieure qui dépasse une borne supérieure limitée, une borne absente valant sa valeur par défaut (0 pour la borne inférieure, 1 pour la borne supérieure).

#### Scenario: Bornes absentes
- **WHEN** un attribut n'a ni `lowerBound` ni `upperBound`, ou seulement une borne inférieure de 1
- **THEN** la contrainte `bornes` ne donne aucun problème pour lui

#### Scenario: Borne inférieure au-delà de la borne supérieure par défaut
- **WHEN** une référence a une borne inférieure de 2 et pas de `upperBound`
- **THEN** la contrainte `borneSuperieureAbsente` donne un problème sur cette référence

#### Scenario: Borne supérieure illimitée
- **WHEN** une référence a une borne inférieure de 5 et une borne supérieure de -1
- **THEN** la contrainte `bornes` ne donne aucun problème pour elle
