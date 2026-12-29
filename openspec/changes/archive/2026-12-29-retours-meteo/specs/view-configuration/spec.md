## MODIFIED Requirements

### Requirement: Affichage de la configuration d'une vue
L'interface SHALL dessiner le bandeau et la configuration tels que les donne la présentation, dans la langue courante de la fenêtre principale, et émettre une intention par interaction. L'identifiant SHALL venir en premier, avant le genre, les données, le fichier, la sélection et les actions. La configuration SHALL défiler quand la vue est trop petite. Le menu de la disposition SHALL s'ouvrir aussi par un clic droit sur le bandeau ou sur la configuration.

#### Scenario: Genre choisi
- **WHEN** dans un test sans écran, on clique sur le genre `Arbre`
- **THEN** l'interface émet la seule intention de choisir ce genre pour cette vue

#### Scenario: Configuration en anglais
- **WHEN** l'annuaire est en anglais, et que `personnes` montre sa configuration
- **THEN** ses genres sont `Table`, `Tree`, `Form` et `Empty`, et ses boutons `Apply`, `Cancel` et `Configure all…`

#### Scenario: Identifiant en premier
- **WHEN** dans un test sans écran, une table montre sa configuration
- **THEN** le champ de l'identifiant est au-dessus des genres
