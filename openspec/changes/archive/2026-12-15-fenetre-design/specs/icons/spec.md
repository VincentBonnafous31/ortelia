## MODIFIED Requirements

### Requirement: Dessin d'une icône
L'interface SHALL dessiner une icône à la taille d'une ligne de texte (16 points), et chaque décoration plus petite, dans son coin de l'icône, par-dessus elle et dans l'ordre de la présentation. Le SVG SHALL être tramé à la résolution de l'écran, pour rester net à toute échelle. Une icône SHALL être dessinée dès la première image où elle paraît. L'interface MUST NOT calculer quelle icône montrer : elle dessine celles que donne la présentation.

#### Scenario: Icône dans la première image
- **WHEN** dans un test sans écran, l'application de `examples/annuaire` dessine sa première image
- **THEN** la ligne `Dupont` de l'arbre contient une image, à gauche de son libellé

#### Scenario: Icône nette à l'échelle 2
- **WHEN** l'éditeur de modèles est rendue à l'échelle 2
- **THEN** l'icône est tramée à 32 pixels de côté
