# Spec Delta

## MODIFIED Requirements

### Requirement: Action ajoutée
La table SHALL permettre d'ajouter une action de chaque genre ; la ligne ajoutée est sélectionnée. Rien ne change dans la configuration avant Appliquer.

#### Scenario: Genres proposés
- **WHEN** l'on ouvre le menu du bouton d'ajout
- **THEN** il propose tous les genres d'action, `Ouvrir une fenêtre` compris

#### Scenario: Suppression ajoutée
- **WHEN** dans une copie de l'annuaire, on ajoute une action « Supprimer », saisit l'identifiant `effacer`, choisit un libellé et saisit le raccourci `Ctrl+E`, puis applique et enregistre
- **THEN** `app.json` a dans `actions.items` une troisième action, de genre `Delete`, avec ces trois valeurs, et l'annuaire se rouvre sans erreur

#### Scenario: Réglage obligatoire absent
- **WHEN** l'on ajoute une action « Créer » et lui donne un identifiant et un libellé, sans autre réglage
- **THEN** sa ligne signale les valeurs obligatoires absentes, même quand une autre ligne est sélectionnée

#### Scenario: Ouverture d'une fenêtre ajoutée
- **WHEN** dans une copie de l'annuaire qui a une fenêtre secondaire `fiches`, on ajoute une action « Ouvrir une fenêtre », saisit l'identifiant `ouvrir-fiches`, choisit la fenêtre `fiches`, puis applique et enregistre
- **THEN** `app.json` a une action de genre `OpenWindow`, de fenêtre `fiches`, et l'annuaire se rouvre sans erreur
