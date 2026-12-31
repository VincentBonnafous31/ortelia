## ADDED Requirements

### Requirement: Unité des bornes enregistrée
Les bornes du filtre d'une colonne dont l'unité est lue sur un conteneur SHALL être enregistrées avec le nom de leur unité. À l'ouverture, elles SHALL garder les mêmes lignes, quelle que soit l'unité affichée ; si le catalogue ne connaît plus cette unité, elles SHALL s'appliquer aux seules valeurs qui la portent.

#### Scenario: Bornes gardées d'une session à l'autre
- **WHEN** la table des mesures garde les températures d'au moins 10 °C, et que l'on ferme puis rouvre l'application
- **THEN** la table garde les mêmes lignes, sans aucune vitesse
