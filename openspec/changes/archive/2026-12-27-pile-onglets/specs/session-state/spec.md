## ADDED Requirements

### Requirement: Onglet courant enregistré
L'état de session SHALL contenir, pour chaque pile d'onglets, désignée par son identifiant, l'identifiant de l'onglet courant. À l'ouverture, un onglet enregistré que la pile a encore SHALL être montré ; sinon, le premier l'est, sans avertissement à l'écran.

#### Scenario: Onglet rendu
- **WHEN** l'onglet `proprietes` de la pile `fiches` est montré, que l'application est fermée puis rouverte avec état de session
- **THEN** l'onglet courant de `fiches` est `proprietes`

#### Scenario: Onglet disparu
- **WHEN** l'état enregistré donne l'onglet `carte` à la pile `fiches`, qui n'a pas cet enfant
- **THEN** l'onglet courant est le premier

#### Scenario: Split devenu pile
- **WHEN** l'état enregistré donne des parts à `principal`, qui est maintenant une pile
- **THEN** ces parts sont ignorées, et l'onglet courant est le premier
