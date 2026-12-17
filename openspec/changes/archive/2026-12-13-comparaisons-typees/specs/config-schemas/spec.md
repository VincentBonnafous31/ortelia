# Spec Delta

## MODIFIED Requirements

### Requirement: Métamodèle conforme au schéma des fichiers de modèle
Le métamodèle (`examples/model-editor/metamodel.model.json`) et le schéma des fichiers de modèle (`schemas/model.schema.json`) SHALL décrire les mêmes clés. Pour chaque sorte d'objet d'un fichier de modèle, la classe du métamodèle, attributs et références hérités compris, MUST avoir exactement les clés du schéma ; une clé obligatoire dans le schéma correspond à une borne inférieure de 1, une liste à une borne supérieure de -1. Une référence, contenante ou non, est obligatoire selon sa borne inférieure, comme un attribut : une liste de borne inférieure 0 peut être absente, comme une liste vide, mais pas la condition d'une contrainte. La clé `_type_` d'une condition désigne sa classe, et n'est pas comparée. Les classes propres à l'éditeur (`editor.model.json`) ne décrivent aucune clé du format et ne sont pas comparées. Un test le vérifie.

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

#### Scenario: Conditions décrites par le métamodèle
- **WHEN** le test compare le métamodèle et le schéma pour les conditions d'une contrainte
- **THEN** chaque genre de condition du schéma (valeur de `_type_`) a la classe de même nom dans le métamodèle, sous-classe de `Condition`, avec exactement ses clés, l'objet d'une liste `among` a la classe `Among`, et l'objet d'une liste `values` la classe `InValue`
