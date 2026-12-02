## MODIFIED Requirements

### Requirement: Colonnes de la présentation
Les colonnes SHALL être celles de la table de la classe la plus proche, la classe affichée elle-même puis ses classes mères, qui déclare une table (voir `class-presentations`), dans leur ordre. Quand l'état de session de la vue est restauré, l'ordre des colonnes SHALL être celui qu'il enregistre (voir `session-state`).

#### Scenario: Colonnes configurées
- **WHEN** la présentation de `Personne` déclare les colonnes `nom`, `prenom` et `date_naissance`
- **THEN** la table a ces trois colonnes, dans cet ordre

#### Scenario: Présentation héritée
- **WHEN** la classe affichée n'a pas de présentation et que sa classe mère en a une, qui déclare une table
- **THEN** la table a les colonnes de la présentation de la classe mère

#### Scenario: Table héritée malgré une présentation sans table
- **WHEN** la classe affichée a une présentation qui ne déclare qu'un formulaire, et que sa classe mère déclare une table
- **THEN** la table a les colonnes de la table de la classe mère

### Requirement: Colonnes déduites du modèle
Si ni la classe affichée ni aucune de ses classes mères ne déclare de table, les colonnes SHALL être les attributs monovalués de la classe affichée, hérités compris, dans l'ordre du modèle (attributs des classes mères d'abord), avec la largeur, l'alignement et le format par défaut de leur type.

#### Scenario: Annuaire sans présentation
- **WHEN** `app.json` ne déclare aucune présentation pour `Personne`
- **THEN** la table a neuf colonnes : `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription` et `notes`

#### Scenario: Présentation sans table
- **WHEN** la présentation de `Personne` ne déclare qu'un libellé, et que `Personne` n'a pas de classe mère
- **THEN** la table a les neuf colonnes déduites du modèle
