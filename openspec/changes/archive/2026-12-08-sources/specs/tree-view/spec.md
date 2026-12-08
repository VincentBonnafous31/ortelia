## ADDED Requirements

### Requirement: Astérisque d'une source modifiée
Le libellé d'une ligne de l'arbre SHALL être précédé de `* ` quand son objet tient la branche d'une source modifiée : la racine pour la cible `/`, l'objet de tête pour une référence simple, l'objet qui porte la référence pour une liste. L'astérisque SHALL disparaître quand la source n'est plus modifiée (enregistrée, rechargée ou remise à vide).

#### Scenario: Annuaire modifié
- **WHEN** dans l'annuaire, le prénom de `Dupont` est modifié et appliqué
- **THEN** la ligne de l'objet `Annuaire` a pour libellé `* Annuaire`, et les lignes des personnes n'ont pas d'astérisque

#### Scenario: Modèle de l'éditeur modifié puis enregistré
- **WHEN** dans une copie de l'éditeur, le nom d'une classe est modifié et appliqué, puis le modèle est enregistré
- **THEN** la ligne du modèle commence par `* ` après la modification, et plus après l'enregistrement

#### Scenario: Source en lecture seule
- **WHEN** l'éditeur est ouvert
- **THEN** la ligne des types de base n'a jamais d'astérisque
