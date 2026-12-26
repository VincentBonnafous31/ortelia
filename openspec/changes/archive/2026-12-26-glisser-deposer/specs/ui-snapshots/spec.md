## ADDED Requirements

### Requirement: Capture d'un déplacement à la souris
Une capture SHALL montrer l'arbre des éléments d'un formulaire pendant un geste : la ligne glissée atténuée et le trait de la place.

#### Scenario: Trait dans un groupe
- **WHEN** le test de capture tient un champ entre deux champs d'un groupe
- **THEN** l'image est comparée à sa référence, le trait commençant au retrait des champs du groupe
