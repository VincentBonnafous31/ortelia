# Spec Delta

## MODIFIED Requirements

### Requirement: Application qui ne s'ouvre pas
Si l'application ne peut pas s'ouvrir (fichier introuvable, `app.json` ou modèle fautif), la fenêtre SHALL afficher une boîte modale « Impossible d'ouvrir l'application » qui liste les erreurs, toutes celles du modèle comprises (erreurs de lecture de chaque fichier, ou toutes les erreurs de compilation), vingt au plus, suivies du nombre des autres, avec un bouton « Quitter » qui ferme la fenêtre. Les erreurs SHALL aussi être écrites sur la sortie d'erreur et journalisées au niveau `ERROR`, et le processus MUST se terminer avec le code 1, quelle que soit la façon dont la fenêtre est fermée.

#### Scenario: Dossier sans `app.json`
- **WHEN** on lance `ortelia` sur un dossier qui ne contient pas de `app.json`
- **THEN** la boîte d'erreur d'ouverture cite le fichier `app.json` attendu

#### Scenario: Bouton Quitter
- **WHEN** dans un test sans écran, on clique sur « Quitter » dans la boîte d'erreur d'ouverture
- **THEN** l'interface émet l'intention de quitter, et demande la fermeture de la fenêtre

#### Scenario: Erreurs nombreuses
- **WHEN** l'ouverture échoue avec 25 erreurs
- **THEN** la boîte en liste 20, puis indique qu'il y en a 5 autres

#### Scenario: Code de sortie
- **WHEN** on lance `ortelia` sous Linux sans affichage, sur un dossier qui ne contient pas de `app.json`
- **THEN** la sortie d'erreur cite le fichier `app.json` attendu, et le code de sortie est 1

#### Scenario: Modèle à plusieurs erreurs
- **WHEN** on ouvre une application dont le fichier de modèle déclare deux attributs de types inconnus, `Entier` et `Reel`, dans deux classes
- **THEN** la boîte d'erreur d'ouverture cite les deux erreurs, l'une avec `Entier`, l'autre avec `Reel`, et chacune cite le fichier de modèle
