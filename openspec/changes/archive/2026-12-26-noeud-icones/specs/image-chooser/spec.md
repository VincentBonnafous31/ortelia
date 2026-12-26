## ADDED Requirements

### Requirement: Identifiant donné avec le fichier
Quand la boîte d'images donne son chemin à l'attribut du fichier d'un objet de la classe du sélecteur, et que l'identifiant de cet objet est vide dans la copie de travail, elle SHALL lui donner aussi un identifiant, formé comme celui d'une image déclarée par son choix. Un nom porté par une autre ligne de la copie de travail SHALL compter comme pris, mais non celui que l'objet a encore dans le document. Un identifiant déjà saisi MUST NOT changer.

#### Scenario: Ligne neuve
- **WHEN** l'on ajoute une ligne à la table des icônes, puis que l'on choisit `usine` dans la bibliothèque pour son fichier
- **THEN** la ligne a l'identifiant `usine` et le fichier `icons/usine.svg`, et la configuration n'a pas changé

#### Scenario: Identifiant déjà saisi
- **WHEN** l'on choisit un autre fichier pour l'icône `personne`
- **THEN** son identifiant reste `personne`

#### Scenario: Identifiant effacé
- **WHEN** l'on efface l'identifiant de l'icône `personne`, puis que l'on choisit de nouveau `icons/personne.svg` pour son fichier, sans appliquer entre les deux
- **THEN** son identifiant est de nouveau `personne`

#### Scenario: Nom pris par une ligne non appliquée
- **WHEN** deux lignes ajoutées reçoivent tour à tour le fichier `icons/usine.svg`
- **THEN** la première a l'identifiant `usine`, la seconde `usine-2`
