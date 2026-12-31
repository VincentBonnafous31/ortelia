## ADDED Requirements

### Requirement: Bornes citées dans l'unité affichée
Le message d'un problème de facette `min` ou `max` SHALL citer la borne dans l'unité affichée de l'attribut, comme sa valeur ; arrondie, la borne citée SHALL être acceptée quand on la saisit. Le message d'une contrainte du modèle SHALL rester celui que le modèle déclare.

#### Scenario: Minimum en kelvins
- **WHEN** le type `Temperature`, en `degC`, a le minimum -50, qu'une valeur est de -60, et que les températures s'affichent en `K`
- **THEN** le message cite 223,15, dans le bandeau du formulaire comme dans la vue des problèmes

#### Scenario: Borne citée puis saisie
- **WHEN** un type en `deg` a le maximum 90, que les angles s'affichent en `rad`, et que l'utilisateur saisit la borne que cite le message, 1,57079
- **THEN** la valeur est acceptée
