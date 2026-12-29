## MODIFIED Requirements

### Requirement: Objet créé depuis une table
Après une création depuis une table, la table SHALL effacer ses filtres, ceux de ses colonnes et le filtre préparé compris, sélectionner seul l'objet créé, défiler jusqu'à sa ligne, et envoyer sa sélection sur son canal d'envoi. L'objet créé SHALL être placé dans la table selon son tri.

#### Scenario: Personne créée dans l'annuaire
- **WHEN** l'annuaire est trié par `nom`, `Martin` est sélectionné, et qu'on déclenche l'action `ajouter-personne` dans la table
- **THEN** la nouvelle personne est seule sélectionnée, sa ligne est la dernière (valeur absente en dernier) et visible, le formulaire la montre avec un champ `Nom` vide, et l'arbre la sélectionne

#### Scenario: Filtre effacé
- **WHEN** la table est filtrée sur `dup`, et qu'on déclenche l'action `ajouter-personne`
- **THEN** le filtre est vide, le compteur indique `11 / 11`, et la ligne de la nouvelle personne est surlignée

#### Scenario: Filtre d'une colonne effacé
- **WHEN** la table ne garde que `MARIE` pour `situation`, et qu'on déclenche l'action `ajouter-personne`
- **THEN** `situation` n'est plus filtrée, et la ligne de la nouvelle personne est montrée

#### Scenario: Filtre préparé enlevé
- **WHEN** le filtre préparé `maries` est choisi, et qu'on déclenche l'action `ajouter-personne`
- **THEN** « Toutes les lignes » est choisi, et la ligne de la nouvelle personne est montrée
