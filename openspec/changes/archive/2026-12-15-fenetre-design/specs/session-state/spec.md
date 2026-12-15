## ADDED Requirements

### Requirement: Fenêtre de design enregistrée
L'état de session SHALL garder, sous la clé `design`, la taille de la fenêtre de design, en points, et sa position quand le système la donne, telles qu'elles étaient à sa dernière fermeture ou à la fermeture de l'application. À l'entrée suivante en mode design, la fenêtre de design SHALL s'ouvrir à cette taille et, si elle est connue, à cette position. Le mode design lui-même SHALL NOT être enregistré : l'application se rouvre hors du mode design, sauf avec `--design`. Une taille qui n'est pas un nombre positif MUST être ignorée, comme celle de la fenêtre principale.

#### Scenario: Taille de la fenêtre de design gardée
- **WHEN** l'annuaire entre en mode design, que la fenêtre de design mesure 700 × 500 points, puis que l'application est fermée
- **THEN** l'état de session donne, sous `design`, la taille 700 × 500 points, et ne dit pas que le mode design était actif

#### Scenario: Taille restaurée
- **WHEN** l'annuaire est rouvert avec cet état de session, puis entre en mode design
- **THEN** la fenêtre de design est demandée à 700 × 500 points
