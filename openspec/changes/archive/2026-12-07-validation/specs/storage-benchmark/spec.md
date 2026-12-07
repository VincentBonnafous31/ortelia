# Spec Delta

## MODIFIED Requirements

### Requirement: Générateur de l'annuaire
La commande `cargo xtask gen-data --model annuaire --count <n> --out <dossier>` SHALL écrire dans le dossier une application de l'annuaire complète : `app.json`, `annuaire.model.json` et les fichiers du dossier `icons/`, recopiés de `examples/annuaire`, et un `personnes.json` de `n` personnes conformes au modèle, avec des valeurs absentes pour les attributs facultatifs. Les mêmes paramètres MUST produire des fichiers identiques. Sans `--model`, le générateur reste celui du modèle d'essai.

#### Scenario: Application ouverte
- **WHEN** on génère une application de 1 000 personnes, puis qu'on l'ouvre
- **THEN** l'ouverture réussit sans erreur, la validation ne donne aucun problème, et l'annuaire contient 1 000 personnes

#### Scenario: Icônes recopiées
- **WHEN** on génère une application de 10 personnes
- **THEN** le dossier écrit contient `icons/annuaire.svg` et `icons/personne.svg`, identiques à ceux de `examples/annuaire`

#### Scenario: Même graine, mêmes fichiers
- **WHEN** on génère deux applications de 500 personnes avec la même graine
- **THEN** leurs fichiers `personnes.json` sont identiques

#### Scenario: Noms variés
- **WHEN** on génère une application de 1 000 personnes
- **THEN** des noms comportent des accents ou des majuscules à l'intérieur (`Émile`, `de La Tour`…), et des personnes n'ont pas de situation
