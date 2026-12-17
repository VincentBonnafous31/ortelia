# Spec Delta

## MODIFIED Requirements

### Requirement: Forme d'une contrainte
Une contrainte d'une classe (`constraints`) SHALL avoir un nom (`name`, obligatoire), une condition (`condition`, obligatoire, une condition structurée polymorphe par `_type_`), une sévérité (`severity` : `ERROR`, `WARNING` ou `INFO` ; `ERROR` sans la clé) et une clé de message (`message`, facultative). La condition dit ce que doit respecter un objet valide. Une contrainte ne désigne pas de propriété : celles qu'elle concerne se déduisent de sa condition (voir « Propriétés d'une contrainte »).

#### Scenario: Contrainte lue
- **WHEN** la classe `Feature` d'un fichier de modèle déclare la contrainte `{ "name": "bornes", "message": "contrainte-bornes", "condition": { "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" } }`
- **THEN** le modèle compilé donne à `Feature` la contrainte `bornes`, de sévérité `ERROR`, de message `contrainte-bornes`

#### Scenario: Ancienne clé `expression`
- **WHEN** une contrainte d'un fichier de modèle a une clé `expression`
- **THEN** la lecture échoue avec une erreur qui cite `expression`

#### Scenario: Ancienne clé `feature`
- **WHEN** une contrainte d'un fichier de modèle a une clé `feature`
- **THEN** la lecture échoue avec une erreur qui cite `feature`

#### Scenario: Contrainte sans condition
- **WHEN** une contrainte d'un fichier de modèle n'a pas de clé `condition`
- **THEN** la lecture échoue avec une erreur qui cite `condition`

### Requirement: Message d'une contrainte
Le message d'un problème de contrainte SHALL être le libellé de sa clé `message` dans la langue courante. Cette clé désigne un texte de `app.json` (voir `labels`), jamais un élément du modèle. S'il n'y a pas de libellé, le message est `#clé#`. Une contrainte sans `message` SHALL avoir pour message un texte d'Ortelia qui dit que la contrainte, citée par son nom, n'est pas respectée.

#### Scenario: Message traduit
- **WHEN** la contrainte `bornes` a pour message `contrainte-bornes`, de libellé `La borne inférieure dépasse la borne supérieure.` en français et `The lower bound exceeds the upper bound.` en anglais, et qu'elle n'est pas respectée
- **THEN** le problème est rendu avec le premier texte en français, puis avec le second après le passage à `en`, sans nouvelle validation

#### Scenario: Sans message
- **WHEN** une contrainte `bornes` sans `message` n'est pas respectée, en français
- **THEN** le message du problème cite `bornes`
