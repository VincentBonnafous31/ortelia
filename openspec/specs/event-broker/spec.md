# event-broker Specification

## Purpose

Faire circuler des événements entre les widgets d'une application, par des canaux nommés déclarés dans `app.json`, sans qu'aucun widget connaisse les autres : la sélection d'une table montrée par un formulaire, puis, plus tard, d'autres événements. La vue n'est que le conteneur de son widget : c'est le widget qui envoie et qui reçoit.

## Requirements

### Requirement: Événement générique
Un événement SHALL avoir un type et une liste d'objets, désignés par leur identifiant interne, sans doublon. Le seul type est `Select` : il porte toute la sélection du widget qui l'envoie, et une liste vide signifie que ce widget n'a plus rien de sélectionné.

#### Scenario: Personne sélectionnée
- **WHEN** dans l'annuaire, on clique sur la ligne de `Dupont` dans la table `personnes`
- **THEN** la table envoie sur le canal `personne` un événement `Select` qui porte le seul objet `Dupont`

#### Scenario: Sélection effacée
- **WHEN** dans l'annuaire, `Dupont` est seul sélectionné dans la table `personnes`, puis on fait Ctrl+clic sur sa ligne
- **THEN** la table envoie sur le canal `personne` un événement `Select` sans objet

### Requirement: Livraison par canal
Un événement envoyé sur un canal SHALL être livré à chaque widget qui reçoit ce canal, dans l'ordre des widgets dans la fenêtre, sauf au widget qui l'a envoyé. Un widget qui ne reçoit pas ce canal MUST NOT le recevoir.

#### Scenario: Deux couples maître-détail indépendants
- **WHEN** une application montre les personnes de l'annuaire dans deux tables, `a` qui envoie sur le canal `c1` et `b` qui envoie sur `c2`, avec deux formulaires de `Personne`, `fa` qui reçoit `c1` et `fb` qui reçoit `c2`, et qu'on sélectionne `Dupont` dans `a`, puis `Martin` dans `b`
- **THEN** `fa` montre `Dupont`, et `fb` montre `Martin`

#### Scenario: Émetteur exclu
- **WHEN** deux tables des personnes, `a` et `b`, envoient sur le canal `c` et le reçoivent toutes deux, et qu'on sélectionne `Dupont` dans `a`
- **THEN** `b` reçoit un événement, et `a` n'en reçoit aucun

### Requirement: Réception de plusieurs canaux
Un widget qui reçoit plusieurs canaux SHALL recevoir les événements de chacun, dans l'ordre où ils sont envoyés.

#### Scenario: Formulaire de deux tables
- **WHEN** un formulaire de `Personne` reçoit les canaux `c1` et `c2`, qu'une table `a` envoie sur `c1` et une table `b` sur `c2`, et qu'on sélectionne `Dupont` dans `a`, puis `Martin` dans `b`
- **THEN** le formulaire montre `Martin`

### Requirement: Pas de renvoi
Un widget qui applique un événement reçu MUST NOT envoyer d'événement, que ce soit sur le canal dont il vient ou sur un autre.

#### Scenario: Deux tables synchronisées
- **WHEN** deux tables des personnes, `a` et `b`, envoient sur le canal `c` et le reçoivent toutes deux, avec un formulaire qui reçoit `c`, et qu'on sélectionne `Dupont` dans `a`
- **THEN** `b` a pour sélection `Dupont`, et le formulaire n'a reçu qu'un événement

#### Scenario: Pas de relais entre canaux
- **WHEN** une table `a` envoie sur le canal `c1`, une table `b` reçoit `c1` et envoie sur `c2`, un formulaire reçoit `c2`, et qu'on sélectionne `Dupont` dans `a`
- **THEN** `b` a pour sélection `Dupont`, et le formulaire reste vide

### Requirement: Livraison immédiate
Un événement SHALL être livré pendant le traitement de l'intention ou de la révision du document qui l'a produit, avant toute autre intention, sans observateur ni rappel vers l'interface.

#### Scenario: Personne montrée sans attendre une image
- **WHEN** dans l'annuaire, sans interface, la présentation applique l'intention de clic sur la ligne de `Dupont` de la table `personnes`
- **THEN** juste après, sans nouvelle préparation, la vue `proprietes` montre `Dupont`

### Requirement: Widget sans canal
Un widget sans canal d'envoi MUST NOT envoyer d'événement : sa sélection ne concerne que lui. Un widget sans canal de réception MUST NOT recevoir d'événement.

#### Scenario: Table sans canal d'envoi
- **WHEN** le widget de la table `personnes` de l'annuaire n'a pas de canal d'envoi, et qu'on y sélectionne `Dupont`
- **THEN** la table a pour sélection `Dupont`, et la vue `proprietes` reste vide

### Requirement: Maître-détail de l'annuaire
Dans l'annuaire, la sélection d'une seule personne dans la table `personnes` SHALL l'afficher dans le formulaire de la vue `proprietes`, et la sélection de plusieurs personnes, ou d'aucune, SHALL laisser ce formulaire vide.

#### Scenario: Clic sur une personne
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` est affichée, et l'on clique sur la cellule `Dupont`
- **THEN** à l'image suivante, le champ de texte de libellé `Nom` vaut `Dupont`, et celui de libellé `Prénom` vaut `Marie`

#### Scenario: Deux personnes sélectionnées
- **WHEN** dans un test sans écran, on clique sur la cellule `Dupont`, puis on fait Ctrl+clic sur la cellule `Martin`
- **THEN** à l'image suivante, le champ de texte de libellé `Nom` est vide
