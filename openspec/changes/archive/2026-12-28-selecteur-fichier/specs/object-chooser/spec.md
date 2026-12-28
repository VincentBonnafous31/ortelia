## MODIFIED Requirements

### Requirement: Ouverture de la boîte de choix
Le bouton de choix d'un champ (voir `form-view`) SHALL ouvrir la boîte de choix de son sélecteur, si celui-ci est un `TreeChooser` (voir `image-chooser` et `file-chooser` pour les autres genres). Elle a pour titre le libellé du champ, et elle montre un arbre dont la racine est l'objet source du sélecteur, dépliée. Tant que la boîte est ouverte, le reste de la fenêtre ne reçoit aucune interaction.

#### Scenario: Chemin d'une comparaison
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, que l'on sélectionne la contrainte `facetteMotif` de `DataType`, puis que l'on clique sur le bouton de choix du champ `Chemin` de la ligne `Comparaison`
- **THEN** la boîte de choix s'ouvre, de titre `Chemin`, et la racine de son arbre est la classe `DataType`, dépliée
