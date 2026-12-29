# object-labels

## ADDED Requirements

### Requirement: Partie en italique d'un gabarit
Une partie d'un gabarit écrite entre `<i>` et `</i>` SHALL être montrée en italique, sans ses balises, dans le nœud d'un arbre : celui d'une vue, d'une boîte de choix, d'un contenu de formulaire. Partout ailleurs, le libellé SHALL être le même texte, sans balise ni italique. Une partie qui cite au moins un attribut, et dont aucun n'a de valeur, SHALL disparaître avec ses textes. Un `<` qui n'ouvre ni ne ferme une telle partie est un caractère ordinaire.

#### Scenario: Partie montrée
- **WHEN** le libellé de `Personne` est le gabarit `{nom} <i><- {prenom}</i>`, et que `Dupont` a pour prénom `Marie`
- **THEN** le texte de son libellé est `Dupont <- Marie`, dont `<- Marie` en italique

#### Scenario: Partie sans valeur
- **WHEN** avec le même gabarit, une personne de nom `Leroy` n'a pas de prénom
- **THEN** son libellé est `Leroy`, sans italique ni espace à la fin

#### Scenario: Partie en tête
- **WHEN** le gabarit est ` <i>{prenom}</i> {nom}`, et que `Dupont` a pour prénom `Marie`
- **THEN** le texte de son libellé est `Marie Dupont`, dont `Marie` en italique

#### Scenario: Partie sans attribut
- **WHEN** le gabarit est `{nom} <i>(contact)</i>`, et qu'une personne a pour nom `Leroy`
- **THEN** le texte de son libellé est `Leroy (contact)`, dont `(contact)` en italique

#### Scenario: Aucune valeur
- **WHEN** le gabarit est `{prenom} <i>(contact)</i>`, et qu'une personne n'a pas de prénom
- **THEN** son libellé est celui de la classe `Personne`, sans italique

#### Scenario: Nœud d'une source modifiée
- **WHEN** le libellé de l'objet qui porte la branche d'une source modifiée a une partie en italique
- **THEN** l'arbre montre `* ` devant ce libellé, et la même partie en italique

#### Scenario: Filtre d'un arbre
- **WHEN** l'arbre de l'annuaire, dont le libellé de `Personne` est `{nom} <i><- {prenom}</i>`, est filtré sur `marie`
- **THEN** il montre `Dupont <- Marie`
