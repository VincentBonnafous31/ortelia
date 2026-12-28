## MODIFIED Requirements

### Requirement: Création d'un modèle depuis un fichier dans le schéma
Le schéma de `app.json` SHALL décrire l'action `ImportModel`, et le modèle `ortelia:app` SHALL la décrire de même.

#### Scenario: Application de design conforme
- **WHEN** on valide `ortelia:design/app.json`, dont le menu contextuel de l'arbre cite une action `ImportModel`, contre le schéma
- **THEN** elle est conforme

#### Scenario: Schéma et modèle d'accord
- **WHEN** on compare le modèle `ortelia:app` au schéma
- **THEN** ils ont les mêmes clés pour `ImportModel`
