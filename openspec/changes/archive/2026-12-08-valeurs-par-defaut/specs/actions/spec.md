# Spec Delta

## MODIFIED Requirements

### Requirement: Objet créé
Une action `Create` SHALL créer, en une seule transaction du document, un objet de la classe `class` de l'action dans la référence visée, avec les seules valeurs par défaut de sa classe (voir `default-values`). Dans une table, il SHALL être placé juste après le dernier objet sélectionné dans l'ordre de la liste, ou à la fin sans sélection. Dans un arbre, il SHALL être placé à la fin de la référence.

#### Scenario: Après la personne sélectionnée
- **WHEN** `Martin` est seul sélectionné dans la table, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la liste de l'annuaire a onze personnes, la troisième est la nouvelle, sans aucune valeur, et la révision du document a augmenté de un

#### Scenario: Sans sélection
- **WHEN** rien n'est sélectionné dans la table, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la nouvelle personne est la onzième de la liste

#### Scenario: Depuis l'arbre
- **WHEN** `Annuaire` est seul sélectionné dans l'arbre, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la nouvelle personne est la onzième de la liste

#### Scenario: Valeurs par défaut dans la même transaction
- **WHEN** l'attribut `contact_autorise` de `Personne` déclare `"defaultValue": "true"`, et qu'on déclenche l'action `ajouter-personne`
- **THEN** la révision du document a augmenté de un, et la dernière transaction du journal contient la création de la personne et la valeur de `contact_autorise`
