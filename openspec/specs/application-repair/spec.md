# application-repair Specification

## Purpose

Permettre de corriger, dans la fenêtre de design, le modèle ou la configuration d'une application que ses erreurs empêchent de s'ouvrir.

## Requirements

### Requirement: Application réparable
Une application qui ne s'ouvre pas SHALL être réparable quand son `app.json` et son fichier de modèle racine se lisent comme des données de l'application de design, et que ses erreurs sont de celles que la fenêtre de design signale : modèle qui ne compile pas, import introuvable, configuration qui ne va pas avec le modèle, valeur obligatoire absente, icône absente ou invalide. Elle MUST NOT l'être si l'un de ces deux fichiers manque ou ne se lit pas, si l'un est d'une autre version du format, ou si le modèle racine est un nom réservé.

#### Scenario: Classe racine renommée
- **WHEN** dans une copie de l'annuaire, la classe `Racine` est renommée `Base` dans `annuaire.model.json`, puis que l'annuaire est ouvert
- **THEN** l'ouverture échoue, et l'application est réparable

#### Scenario: JSON mal formé
- **WHEN** il manque une accolade à `app.json`
- **THEN** l'application n'est pas réparable

#### Scenario: Ancien format
- **WHEN** `app.json` déclare le format `0.29`
- **THEN** l'application n'est pas réparable

#### Scenario: Modèle introuvable
- **WHEN** le fichier de `model.file` n'existe pas
- **THEN** l'application n'est pas réparable

### Requirement: Réparation en mode design
L'intention d'ouvrir une application réparable en mode design SHALL fermer la boîte d'erreur, vider la fenêtre principale et ouvrir la fenêtre de design sur les fichiers de l'application, ses erreurs étant montrées comme les autres problèmes. La barre d'état SHALL montrer « Aperçu non à jour ». Dès que le modèle et la configuration n'ont plus d'erreur, la fenêtre principale SHALL montrer l'application, ses sources lues comme à l'ouverture, avant même d'enregistrer.

#### Scenario: Fenêtre de design ouverte
- **WHEN** l'annuaire à la racine renommée est ouvert en mode design depuis la boîte d'erreur
- **THEN** la table des problèmes montre une erreur sur la racine du modèle dans la configuration, et la fenêtre principale est vide, avec « Aperçu non à jour »

#### Scenario: Erreur corrigée
- **WHEN** ensuite on choisit `Base` comme classe racine, on corrige de même la classe de la présentation, et on applique
- **THEN** la fenêtre principale montre les dix personnes, et « Aperçu non à jour » disparaît

#### Scenario: Réparation enregistrée
- **WHEN** ensuite on enregistre, puis on rouvre l'annuaire
- **THEN** il s'ouvre sans erreur

### Requirement: Sortie sans réparation
Quand on sort du mode design alors que l'application n'a jamais pu être montrée, elle SHALL être ouverte de nouveau depuis ses fichiers : elle s'affiche si elle s'ouvre, sinon la boîte d'erreur donne les erreurs du moment.

#### Scenario: Rien de corrigé
- **WHEN** l'annuaire à la racine renommée est ouvert en mode design, puis que l'on en sort sans rien changer
- **THEN** la boîte « Impossible d'ouvrir l'application » est de nouveau affichée, avec le bouton « Ouvrir en mode design »

#### Scenario: Correction abandonnée
- **WHEN** l'on corrige une erreur sur deux, puis que l'on sort en répondant Ne pas enregistrer
- **THEN** la boîte d'erreur donne les deux erreurs, et aucun fichier n'est écrit
