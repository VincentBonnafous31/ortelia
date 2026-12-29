## MODIFIED Requirements

### Requirement: Éléments disparus ignorés
`app.json` a pu changer depuis l'enregistrement : une vue, un split, une colonne ou un critère de tri enregistrés qui ne désignent aucune vue table de l'application, aucun split, ou aucune colonne de sa table, SHALL être ignorés, de même qu'une vue, un split, une colonne ou un critère en double (le premier compte). Il en est de même du filtre enregistré pour une table qui n'a plus de filtre, et du tri et de l'ordre des colonnes enregistrés pour une table qui n'a plus d'en-tête (voir `table-view`). Le reste de l'état SHALL être restauré, sans erreur ni avertissement à l'écran.

#### Scenario: Colonne disparue
- **WHEN** l'état enregistré de la vue `personnes` cite une colonne `surnom`, que la présentation n'a pas
- **THEN** la table s'ouvre sans colonne `surnom`, les autres colonnes enregistrées gardent leur ordre et leur largeur

#### Scenario: Tri sur une colonne disparue
- **WHEN** l'état enregistré trie par `surnom` croissant puis `nom` décroissant
- **THEN** la table est triée par `nom` décroissant seulement

#### Scenario: Vue inconnue
- **WHEN** l'état enregistré décrit une vue `contacts`, que l'application n'a pas, et la vue `personnes`
- **THEN** la vue `personnes` est restaurée, et la vue `contacts` est ignorée

#### Scenario: Colonne en double
- **WHEN** l'état enregistré cite la colonne `nom` deux fois, à 180 puis à 300 points
- **THEN** la table n'a qu'une colonne `nom`, de 180 points

#### Scenario: Split inconnu
- **WHEN** l'état enregistré donne des parts à un split `lateral`, que l'application n'a pas, et les parts 0,7 et 0,3 au split `principal`
- **THEN** les parts du split `principal` valent 0,7 et 0,3, et le split `lateral` est ignoré

#### Scenario: Split devenu une vue
- **WHEN** l'état enregistré donne des parts à `personnes`, qui est une vue et non un split
- **THEN** ces parts sont ignorées, et la vue `personnes` est restaurée par ailleurs

#### Scenario: Filtre retiré
- **WHEN** l'état de session enregistre le filtre `dup` pour la vue `personnes`, et que la section table de `Personne` ne déclare plus `filter`
- **THEN** la table montre les dix personnes

#### Scenario: En-tête retiré
- **WHEN** l'état de session enregistre le tri `nom` décroissant et `prenom` en première colonne, et que la section table de `Personne` déclare `"header": false`
- **THEN** la table a le tri et l'ordre des colonnes de la section, avec les largeurs enregistrées
