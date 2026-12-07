# Spec Delta

## MODIFIED Requirements

### Requirement: Attribut obligatoire absent
Quand un objet n'a pas de valeur pour un attribut obligatoire, le chargement SHALL le garder, sans refuser le fichier et sans produire de diagnostic : l'attribut absent est signalé par la validation (voir `validation`).

#### Scenario: Personne sans nom
- **WHEN** la deuxième personne d'un fichier de personnes n'a pas de clé `nom`, et une autre a `"nom": null`
- **THEN** le chargement réussit, le fragment contient toutes les personnes, et aucun diagnostic n'est rendu

#### Scenario: Diagnostic et erreur dans le même fichier
- **WHEN** un fichier a une personne sans `nom` et une autre avec une clé inconnue
- **THEN** le chargement est refusé à cause de la clé inconnue, avec cette seule erreur
