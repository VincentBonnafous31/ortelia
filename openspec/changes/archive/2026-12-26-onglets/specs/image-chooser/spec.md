# Spec Delta

## MODIFIED Requirements

### Requirement: Ouverture de la boîte d'images
Le bouton de choix d'un champ dont le descripteur cite un sélecteur `ImageChooser` SHALL ouvrir la boîte d'images de ce sélecteur. Elle a pour titre le libellé du champ. La case de la valeur actuelle du champ, dans la copie de travail, SHALL être sélectionnée et montrée ; sans valeur, ou si aucune case ne lui correspond, aucune case n'est sélectionnée. Tant que la boîte est ouverte, le reste de la fenêtre ne reçoit aucune interaction.

#### Scenario: Icône par défaut
- **WHEN** l'annuaire est en mode design, que l'on montre la section icône de la présentation de `Personne`, puis que l'on clique sur le bouton de choix du champ `Icône par défaut`
- **THEN** la boîte d'images s'ouvre, de titre `Icône par défaut`, avec les cases `annuaire` et `personne`, et `personne` est sélectionnée

#### Scenario: Champ sans valeur
- **WHEN** l'on ouvre la boîte du champ `Icône` d'une décoration neuve
- **THEN** aucune case n'est sélectionnée, et « Choisir » est grisé
