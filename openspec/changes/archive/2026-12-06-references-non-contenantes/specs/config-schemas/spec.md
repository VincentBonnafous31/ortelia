## ADDED Requirements

### Requirement: Lecture seule et contenance dans les schémas
Le schéma de `app.json` SHALL décrire la clé facultative `readOnly` d'une source, un booléen. Le schéma des fichiers de modèle SHALL décrire la clé facultative `containment` d'une référence, un booléen, et MUST NOT décrire de clé `refersTo` pour un attribut.

#### Scenario: Clé `readOnly`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** une source y a la clé facultative `readOnly`, un booléen, en plus des clés obligatoires `id`, `format`, `file` et `target`

#### Scenario: Clé `containment`
- **WHEN** on lit `schemas/model.schema.json`
- **THEN** une référence y a la clé facultative `containment`, un booléen, et un attribut n'y a pas de clé `refersTo`

## MODIFIED Requirements

### Requirement: Métamodèle conforme au schéma des fichiers de modèle
Le métamodèle (`examples/model-editor/metamodel.model.json`) et le schéma des fichiers de modèle (`schemas/model.schema.json`) SHALL décrire les mêmes clés. Pour chaque sorte d'objet d'un fichier de modèle, la classe du métamodèle, attributs et références hérités compris, MUST avoir exactement les clés du schéma ; une clé obligatoire dans le schéma correspond à une borne inférieure de 1, une liste à une borne supérieure de -1. Une référence de contenance n'est jamais obligatoire (une liste absente vaut une liste vide) ; une référence non contenante l'est selon sa borne inférieure, comme un attribut. Les classes propres à l'éditeur (`editor.model.json`) ne décrivent aucune clé du format et ne sont pas comparées. Un test le vérifie.

#### Scenario: Métamodèle et schéma en accord
- **WHEN** le test compare le métamodèle et `schemas/model.schema.json` du dépôt
- **THEN** il réussit

#### Scenario: Clé ajoutée au format sans le métamodèle
- **WHEN** le schéma des fichiers de modèle décrit, pour une classe, une clé `description` que la classe `Class` du métamodèle n'a pas
- **THEN** la comparaison échoue en citant `description` et `Class`

#### Scenario: Clé obligatoire facultative dans le métamodèle
- **WHEN** le schéma déclare obligatoire la clé `name` d'un package, et que l'attribut `name` de `Package` a une borne inférieure de 0
- **THEN** la comparaison échoue en citant `name` et `Package`

#### Scenario: Référence non contenante obligatoire
- **WHEN** le schéma déclare obligatoire la clé `type` d'un attribut, et que la référence non contenante `type` de `Attribute` a une borne inférieure de 0
- **THEN** la comparaison échoue en citant `type` et `Attribute`
