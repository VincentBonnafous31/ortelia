## ADDED Requirements

### Requirement: Fermeture interceptée en mode design
En mode design, la demande de fermeture de la fenêtre principale SHALL être interceptée si l'application ou l'application de design a des modifications non enregistrées. La boîte des modifications non enregistrées SHALL porter d'abord sur les modèles de l'application de design : Enregistrer les écrit, Ne pas enregistrer les abandonne, Annuler arrête la fermeture. Elle porte ensuite, s'il y a lieu, sur les données de l'application, comme hors du mode design. Les deux fenêtres ne se ferment qu'une fois les deux réponses données.

#### Scenario: Modèle modifié seul
- **WHEN** en mode design, une classe est renommée et appliquée dans la fenêtre de design, sans autre modification, puis que la fermeture de la fenêtre principale est demandée et qu'on répond Enregistrer
- **THEN** le modèle est écrit, et l'application se ferme sans seconde boîte

#### Scenario: Annuler aux modèles
- **WHEN** la même situation, et qu'on répond Annuler
- **THEN** les deux fenêtres restent ouvertes, et le modèle garde son nom non enregistré

## MODIFIED Requirements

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
