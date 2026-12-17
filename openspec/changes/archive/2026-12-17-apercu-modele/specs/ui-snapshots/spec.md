# Spec Delta

## ADDED Requirements

### Requirement: Capture d'un aperçu figé
Une capture SHALL montrer la fenêtre principale de l'annuaire dont l'aperçu est figé, avec le texte « Aperçu non à jour » dans la barre d'état et la boîte de ses raisons.

#### Scenario: Capture comparée
- **WHEN** le test de capture s'exécute sous Linux, `prenom` étant renommé dans la fenêtre de design et la boîte des raisons ouverte
- **THEN** le rendu est identique à l'image de référence, dans les tolérances
