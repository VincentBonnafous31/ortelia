# Spec Delta

## MODIFIED Requirements

### Requirement: Valeur montrée par un texte
Une valeur stockée que le descripteur de son attribut cite dans `values` SHALL être montrée par le texte de sa clé dans la langue courante, à la place de sa mise en forme : dans une cellule de table, dans un champ du formulaire et dans un libellé d'objet. Les autres valeurs SHALL être mises en forme selon `value-formats`. Le tri d'une table SHALL ordonner les valeurs stockées.

#### Scenario: Cellule de table
- **WHEN** dans une copie de l'annuaire, la présentation de `Personne` décrit `nombre_enfants` avec la valeur `0` montrée par la clé `enfants-aucun`, de texte `Aucun` en français, que `Martin` a 0 enfant et `Dupont` 2, et que la langue courante est `fr`
- **THEN** la cellule `nombre_enfants` de `Martin` affiche `Aucun`, et celle de `Dupont` affiche `2`

#### Scenario: Champ du formulaire
- **WHEN** dans cette copie, la vue `proprietes` montre `Martin`
- **THEN** le champ `nombre_enfants` affiche `Aucun`

#### Scenario: Libellé d'un objet
- **WHEN** dans cette copie, le libellé de `Personne` est le gabarit `{nom} ({nombre_enfants})`
- **THEN** le libellé de `Martin` est `Martin (Aucun)`

#### Scenario: Tri sur la valeur stockée
- **WHEN** dans cette copie, la table est triée par `nombre_enfants` croissant
- **THEN** les personnes de 0 enfant, montrées `Aucun`, viennent avant celles de 1 enfant

#### Scenario: Filtre sur le texte montré
- **WHEN** dans cette copie, le filtre de la table vaut `aucun`
- **THEN** la table montre les personnes de 0 enfant

#### Scenario: Texte dans la langue courante
- **WHEN** dans cette copie, la clé `enfants-aucun` a pour texte `None` en anglais, et que la langue courante passe de `fr` à `en`
- **THEN** la cellule `nombre_enfants` de `Martin` affiche `None`
