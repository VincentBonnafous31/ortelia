## ADDED Requirements

### Requirement: Bandeau du formulaire
Une vue formulaire dont le widget ne déclare pas `"banner": false` SHALL avoir un bandeau, au-dessus du formulaire : l'icône et le libellé de l'objet montré, calculés comme dans l'arbre (voir `icons` et `object-labels`) avec les valeurs de la révision courante du document, et non celles de la copie de travail. Sans objet montré, le bandeau SHALL être vide. Le bandeau SHALL suivre la langue courante.

#### Scenario: Personne montrée
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** son bandeau a l'icône `personne` et le libellé `Dupont`

#### Scenario: Copie de travail modifiée
- **WHEN** la vue `proprietes` de l'annuaire montre la personne `Dupont`, et que la copie de travail a `Durand` pour `nom`, sans être appliquée
- **THEN** le bandeau a toujours le libellé `Dupont` ; après Appliquer, il a le libellé `Durand`

#### Scenario: Sans objet
- **WHEN** la vue `proprietes` de l'annuaire ne montre aucun objet
- **THEN** son bandeau est vide : ni icône, ni libellé

#### Scenario: Bandeau retiré
- **WHEN** le widget de la vue `proprietes` déclare `"banner": false`, et qu'elle montre la personne `Dupont`
- **THEN** la vue n'a pas de bandeau

#### Scenario: Changement de langue
- **WHEN** dans l'éditeur de modèles, la vue `proprietes` montre la classe `Personne`, puis la langue courante passe à `en`
- **THEN** le libellé du bandeau passe de `Classe : Personne` à `Class: Personne`

### Requirement: Affichage du bandeau
L'interface SHALL dessiner le bandeau en haut de la vue formulaire, hors de la zone de défilement du formulaire : l'icône et ses décorations, puis le libellé, en texte plus gras que les libellés des champs. Elle SHALL NOT calculer l'icône ni le libellé. Le libellé SHALL être trouvable dans un nœud d'accessibilité propre au bandeau.

#### Scenario: Bandeau de Dupont affiché
- **WHEN** dans un test sans écran, la vue `proprietes` de l'annuaire montre la personne `Dupont`
- **THEN** le bandeau de la vue contient une image, puis le libellé `Dupont`, au-dessus du titre `Identité`

#### Scenario: Bandeau vide affiché
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine sa première image
- **THEN** le bandeau de la vue `proprietes` ne contient ni image ni libellé
