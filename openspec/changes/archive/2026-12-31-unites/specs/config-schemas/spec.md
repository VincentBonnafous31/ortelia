## ADDED Requirements

### Requirement: Unités dans les schémas
Le schéma de `app.json` et le modèle `ortelia:app` SHALL décrire de même la clé facultative `units`, l'entrée de menu `UnitMenus` et la réponse `Identifier` d'un `TreeChooser`. Le schéma des fichiers de modèle et `ortelia:metamodel` SHALL décrire la clé facultative `unit` d'un type de donnée.

#### Scenario: Exemple conforme
- **WHEN** on valide `examples/reseau-meteo/app.json`, qui a une entrée `UnitMenus`, contre le schéma
- **THEN** il est conforme

#### Scenario: Schéma et modèle d'accord
- **WHEN** on compare le modèle `ortelia:app` au schéma
- **THEN** ils ont les mêmes clés pour `units`, ses grandeurs et ses unités
