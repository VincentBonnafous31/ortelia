# unsaved-changes Specification

## Purpose

Montrer qu'une application ouverte a des modifications que ses fichiers ne contiennent pas encore, et ne pas les perdre sans prévenir quand on ferme la fenêtre.

## Requirements

### Requirement: Modifications non enregistrées
Une application ouverte SHALL avoir des modifications non enregistrées tant que la branche d'au moins une source chargée a changé depuis sa lecture ou son dernier enregistrement. Une modification ramenée à sa valeur d'origine SHALL compter encore : le document ne compare pas les valeurs au fichier. La copie non appliquée d'un formulaire SHALL NOT compter : elle n'est pas dans le document.

#### Scenario: Annuaire ouvert
- **WHEN** l'annuaire vient d'être ouvert
- **THEN** il n'a pas de modification non enregistrée

#### Scenario: Prénom appliqué
- **WHEN** le prénom de `Dupont` devient `Anne` et est appliqué
- **THEN** l'annuaire a des modifications non enregistrées

#### Scenario: Copie non appliquée
- **WHEN** le prénom de `Dupont` devient `Anne` dans la copie du formulaire, sans Appliquer
- **THEN** l'annuaire n'a pas de modification non enregistrée

#### Scenario: Après l'enregistrement
- **WHEN** l'annuaire, ouvert depuis une copie, est modifié puis enregistré
- **THEN** il n'a plus de modification non enregistrée

### Requirement: Astérisque du titre de la fenêtre
Tant que l'application a des modifications non enregistrées, le titre de la fenêtre fourni par la présentation SHALL être son titre précédé d'un astérisque, sans espace. Le titre SHALL redevenir le titre seul après l'enregistrement. L'astérisque SHALL suivre aussi un changement de langue.

#### Scenario: Titre modifié
- **WHEN** l'annuaire est ouvert en français, puis le prénom de `Dupont` est modifié et appliqué
- **THEN** le titre de la fenêtre est `*Annuaire`

#### Scenario: Titre en anglais
- **WHEN** l'annuaire modifié passe à `en`
- **THEN** le titre de la fenêtre est `*Directory`

#### Scenario: Titre après l'enregistrement
- **WHEN** l'annuaire, ouvert depuis une copie et modifié, est enregistré
- **THEN** le titre de la fenêtre est `Annuaire`

### Requirement: Boîte des modifications non enregistrées
Une demande de fermeture (bouton de fermeture de la fenêtre, ou « Fichier > Quitter ») d'une application qui a des modifications non enregistrées SHALL NOT fermer la fenêtre : elle SHALL ouvrir la boîte « Modifications non enregistrées », avec les boutons **Enregistrer**, **Ne pas enregistrer** et **Annuler**.

#### Scenario: Fermeture avec modification
- **WHEN** l'annuaire, avec le prénom de `Dupont` appliqué, reçoit une demande de fermeture
- **THEN** la boîte « Modifications non enregistrées » est ouverte, et la présentation ne demande pas de quitter

### Requirement: Fermeture sans modification
Sans modification non enregistrée, une demande de fermeture SHALL fermer la fenêtre sans question. Dans tous les cas où la fenêtre se ferme, l'état de session SHALL être enregistré comme avant.

#### Scenario: Fermeture sans modification
- **WHEN** l'annuaire, sans modification, reçoit une demande de fermeture
- **THEN** la présentation demande de quitter, et aucune boîte n'est ouverte

#### Scenario: Copie non appliquée à la fermeture
- **WHEN** l'annuaire, sans modification enregistrable, a une copie de `Dupont` modifiée dans le formulaire, et reçoit une demande de fermeture
- **THEN** la présentation demande de quitter, sans boîte

### Requirement: Réponses à la boîte des modifications non enregistrées
Dans la boîte des modifications non enregistrées :
- Enregistrer SHALL enregistrer comme l'intention Enregistrer, demandes de fichier comprises pour les sources sans emplacement, puis fermer la fenêtre si toutes les écritures ont réussi ; après un échec ou une demande annulée, la fenêtre SHALL rester ouverte ;
- Ne pas enregistrer SHALL fermer la fenêtre sans rien écrire ;
- Annuler, Échap et un clic hors de la boîte SHALL fermer la boîte et laisser la fenêtre ouverte.

#### Scenario: Enregistrer puis fermer
- **WHEN** dans cette boîte, pour l'annuaire ouvert depuis une copie, on choisit Enregistrer
- **THEN** `personnes.json` contient la modification, et la présentation demande de quitter

#### Scenario: Ne pas enregistrer
- **WHEN** dans cette boîte, on choisit Ne pas enregistrer
- **THEN** `personnes.json` est inchangé, et la présentation demande de quitter

#### Scenario: Annuler
- **WHEN** dans cette boîte, on choisit Annuler
- **THEN** la boîte est fermée, la présentation ne demande pas de quitter, et l'annuaire a toujours des modifications non enregistrées

#### Scenario: Nouveau modèle à la fermeture
- **WHEN** dans l'éditeur d'essai, après Nouveau modèle et une modification appliquée, la fenêtre reçoit une demande de fermeture, qu'on choisit Enregistrer et que la boîte de choix est annulée
- **THEN** rien n'est écrit, et la présentation ne demande pas de quitter

#### Scenario: Nouveau modèle enregistré à la fermeture
- **WHEN** même situation, mais la boîte de choix rend un fichier d'un dossier temporaire
- **THEN** ce fichier contient le modèle, et la présentation demande de quitter

### Requirement: Fermeture de la fenêtre interceptée
Quand le système demande la fermeture de la fenêtre (bouton de fermeture) et que l'application a des modifications non enregistrées, l'interface SHALL annuler cette fermeture et émettre la demande de fermeture vers la présentation. Quand la présentation demande de quitter, l'interface SHALL fermer la fenêtre sans annuler cette fermeture.

#### Scenario: Bouton de fermeture avec modification
- **WHEN** dans un test sans écran de l'application egui complète de l'annuaire modifié, le système demande la fermeture de la fenêtre
- **THEN** l'interface annule la fermeture, émet la demande de fermeture, et la boîte « Modifications non enregistrées » est affichée à l'image suivante

#### Scenario: Bouton de fermeture sans modification
- **WHEN** dans le même test, sans modification, le système demande la fermeture de la fenêtre
- **THEN** l'interface n'annule pas la fermeture

### Requirement: Fermeture interceptée en mode design
En mode design, la demande de fermeture de la fenêtre principale SHALL être interceptée si l'application ou l'application de design a des modifications non enregistrées. La boîte des modifications non enregistrées SHALL porter d'abord sur les modèles de l'application de design : Enregistrer les écrit, Ne pas enregistrer les abandonne, Annuler arrête la fermeture. Elle porte ensuite, s'il y a lieu, sur les données de l'application, comme hors du mode design ; si les modèles ont été abandonnés, les modifications dues à leur seul aperçu (voir `model-preview`) SHALL NOT compter, et Enregistrer écrit les données dans la forme du modèle du fichier. Les deux fenêtres ne se ferment qu'une fois les deux réponses données.

#### Scenario: Modèle modifié seul
- **WHEN** en mode design, une classe est renommée et appliquée dans la fenêtre de design, sans autre modification, puis que la fermeture de la fenêtre principale est demandée et qu'on répond Enregistrer
- **THEN** le modèle est écrit, et l'application se ferme sans seconde boîte

#### Scenario: Annuler aux modèles
- **WHEN** la même situation, et qu'on répond Annuler
- **THEN** les deux fenêtres restent ouvertes, et le modèle garde son nom non enregistré

#### Scenario: Renommage abandonné
- **WHEN** un attribut qui a des valeurs est renommé sans autre modification, puis que la fermeture est demandée et qu'on répond Ne pas enregistrer pour les modèles
- **THEN** l'application se ferme sans seconde boîte, et aucun fichier n'est écrit

#### Scenario: Modèle abandonné et données enregistrées
- **WHEN** un attribut qui a des valeurs est renommé et une autre valeur modifiée, puis que la fermeture est demandée, qu'on répond Ne pas enregistrer pour les modèles et Enregistrer pour les données
- **THEN** le fichier de données contient la modification, avec l'ancien nom de l'attribut
