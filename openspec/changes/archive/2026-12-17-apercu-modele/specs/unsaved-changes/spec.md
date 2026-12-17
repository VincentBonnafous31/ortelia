# Spec Delta

## MODIFIED Requirements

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
