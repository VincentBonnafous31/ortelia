## ADDED Requirements

### Requirement: Unité du conteneur dans l'éditeur
Le formulaire d'un attribut SHALL permettre de déclarer `unitFrom` : sa classe et son attribut se choisissent chacun dans une boîte, qui ne propose, pour l'attribut, que ceux de la classe choisie. Renommer la classe ou l'attribut cité SHALL mettre à jour `unitFrom`.

#### Scenario: Unité lue sur le capteur
- **WHEN** dans le formulaire de l'attribut `valeur`, on déclare une unité lue sur un conteneur, choisit la classe `Capteur` puis l'attribut `unite`, et applique
- **THEN** le modèle enregistré donne à `valeur` `"unitFrom": { "of": "Capteur", "path": "unite" }`

#### Scenario: Attribut renommé
- **WHEN** on renomme `unite` en `unite_mesure`
- **THEN** le modèle n'a pas d'erreur, et `unitFrom` cite `unite_mesure`
