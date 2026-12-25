## MODIFIED Requirements

### Requirement: Icônes choisies par leur image
Dans la fenêtre de design, chaque champ de la configuration qui désigne une icône (icône par défaut, icône d'une règle, icône d'une décoration), et le fichier d'une icône, SHALL avoir un bouton de choix qui ouvre la boîte d'images du dossier `icons` de l'application, avec la bibliothèque d'icônes d'Ortelia (voir `image-chooser`). Une icône SHALL être montrée par sa propre image dans l'arbre, les listes et le bandeau.

#### Scenario: Icônes de l'annuaire refaites sans JSON
- **WHEN** dans une copie de l'annuaire sans icône ni section icône, on crée la section icône de `Personne`, importe un SVG dans la boîte de son icône par défaut, le choisit, applique et enregistre, puis que l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, et l'arbre dessine cette image devant chaque personne

#### Scenario: Icône d'une règle
- **WHEN** l'on ajoute une règle à une section icône
- **THEN** le champ `Icône` de sa ligne a une liste et un bouton de choix, qui ouvre la boîte d'images

#### Scenario: Bandeau d'une icône
- **WHEN** l'on sélectionne l'icône `personne` dans l'arbre
- **THEN** le bandeau du formulaire montre l'image de `icons/personne.svg`

#### Scenario: Icônes de l'annuaire refaites avec la bibliothèque
- **WHEN** dans une copie de l'annuaire sans dossier `icons`, sans icône ni section icône, on crée les sections icône d'`Annuaire` et de `Personne`, choisit dans la bibliothèque `livre` pour la première et `personne` pour la seconde, applique et enregistre, puis que l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, son dossier `icons` a les fichiers `livre.svg` et `personne.svg`, et l'arbre dessine ces images
