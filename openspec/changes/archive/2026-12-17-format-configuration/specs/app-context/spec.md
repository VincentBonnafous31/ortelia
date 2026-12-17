# Spec Delta

## MODIFIED Requirements

### Requirement: Racine et squelette créés à l'ouverture
Quand `model.root` est déclaré, l'ouverture SHALL, avant toute lecture de données, créer la racine, de cette classe, puis, pour chaque cible, les objets intermédiaires de son chemin, chacun du type déclaré de sa référence. Cette création forme la première transaction du Document.

#### Scenario: Squelette de l'annuaire
- **WHEN** on ouvre une application dont l'unique source a pour cible `/annuaire/personnes`
- **THEN** la première transaction du journal crée un `Annuaire` dans la référence `annuaire` de la racine, avant l'intégration des personnes

#### Scenario: Objet intermédiaire commun à deux cibles
- **WHEN** deux sources ont pour cibles `/a/b` et `/a/c`, où `a` est une référence simple
- **THEN** l'ouverture ne crée qu'un objet dans `a`, et les deux sources alimentent ses références `b` et `c`

### Requirement: Avertissements de la configuration
L'ouverture SHALL rapporter, avec l'application ouverte, les avertissements de la vérification de `app.json` contre le modèle, comme les libellés qui ne désignent rien. Ces avertissements MUST NOT empêcher l'ouverture.

#### Scenario: Ouverture avec avertissement
- **WHEN** on ouvre une application dont un libellé désigne l'élément `Personne.nmo`
- **THEN** l'ouverture réussit, les sources sont chargées, et l'application ouverte porte un avertissement qui cite `Personne.nmo`

#### Scenario: Annuaire sans avertissement de configuration
- **WHEN** on ouvre `examples/annuaire/app.json`
- **THEN** l'application ouverte ne porte aucun avertissement de configuration

## ADDED Requirements

### Requirement: Ouverture sans modèle ou sans racine
Une application qui ne déclare pas `model` SHALL s'ouvrir avec un modèle vide ; une application qui déclare un modèle sans `model.root` SHALL s'ouvrir avec ce modèle, compilé comme les autres. Dans les deux cas, elle n'a aucun objet, aucune source, aucun problème de validation et rien à enregistrer.

#### Scenario: Application vide
- **WHEN** on ouvre un `app.json` qui ne déclare que `formatVersion`, `id`, `name`, `languages` et `"window": {}`
- **THEN** l'ouverture réussit, sans objet, sans source et sans avertissement

#### Scenario: Modèle sans racine
- **WHEN** on ouvre un `app.json` qui déclare le modèle de l'annuaire sans `model.root`, et ni source, ni contenu de fenêtre
- **THEN** l'ouverture réussit, le modèle a la classe `Personne`, et l'application n'a aucun objet

#### Scenario: Modèle sans racine qui ne compile pas
- **WHEN** ce modèle déclare un attribut de type inconnu
- **THEN** l'ouverture échoue avec une erreur qui cite le fichier de modèle, la classe et l'attribut
