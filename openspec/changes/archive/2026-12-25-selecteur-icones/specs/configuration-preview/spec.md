# Spec Delta

## ADDED Requirements

### Requirement: Image modifiée suivie
En mode design, quand le fichier d'une icône de la configuration suivie change sur le disque et qu'une fenêtre d'Ortelia reprend le focus, la fenêtre principale SHALL dessiner la nouvelle image, sans modification du document. Si le fichier n'est plus un SVG valide, l'aperçu SHALL être figé, comme pour toute erreur de la configuration.

#### Scenario: Icône redessinée
- **WHEN** l'annuaire est en mode design, que `icons/personne.svg` est remplacé par un autre SVG valide, puis que la fenêtre principale reprend le focus
- **THEN** l'arbre de la fenêtre principale dessine la nouvelle image pour chaque personne, et ni le modèle ni la configuration ne sont modifiés

#### Scenario: Icône devenue illisible
- **WHEN** `icons/personne.svg` est remplacé par `pas du svg`, puis que la fenêtre de design reprend le focus
- **THEN** la fenêtre principale garde l'ancienne image, et la barre d'état dit « Aperçu non à jour »

#### Scenario: Image corrigée avant la modification suivante
- **WHEN** `icons/personne.svg` est illisible au retour du focus, est remplacé par un SVG valide, qu'une modification du modèle est ensuite appliquée, puis que l'on quitte le mode design sans enregistrer
- **THEN** la fenêtre principale garde la nouvelle image
