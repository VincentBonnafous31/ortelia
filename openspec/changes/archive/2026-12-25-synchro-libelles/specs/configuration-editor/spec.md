# Spec Delta

## MODIFIED Requirements

### Requirement: Suppression d'une classe citée par la configuration
Supprimer un élément du modèle que la configuration désigne SHALL ouvrir la boîte à trois choix (voir `actions`), qui nomme aussi les références de la configuration, sauf celles des libellés, supprimés avec l'élément (voir `label-sync`). Les garder laisse des références non résolues ; les vider laisse des valeurs absentes. Dans les deux cas, la validation SHALL signaler les objets concernés, et Ortelia SHALL NOT les supprimer.

#### Scenario: Attribut qui a un libellé
- **WHEN** dans l'annuaire en mode design, on supprime l'attribut `notes` de `Personne`
- **THEN** la boîte ne nomme pas le libellé qui le désigne : elle annonce sa suppression

#### Scenario: Classe qui a une présentation
- **WHEN** dans l'annuaire en mode design, on supprime la classe `Personne`
- **THEN** la boîte nomme la présentation qui la désigne, et ne nomme aucun libellé

#### Scenario: Références vidées
- **WHEN** l'on supprime la classe `Personne`, en répondant « Supprimer et vider les références »
- **THEN** la présentation reste, et son champ `Classe` a un problème de valeur obligatoire

### Requirement: Renommage suivi par la configuration
Renommer une classe, une propriété ou un littéral du modèle édité SHALL changer ce que la configuration écrit pour le désigner, chemins compris (voir `object-chooser`), et rendre la source `application` modifiée si ce nom y est écrit. Les noms cités entre accolades dans les gabarits suivent leur propre règle (voir « Nom suivi dans un gabarit »).

#### Scenario: Classe renommée
- **WHEN** dans une copie de l'annuaire en mode design, on renomme la classe `Personne` en `Individu`, applique, puis enregistre dans la fenêtre de design
- **THEN** l'annuaire rouvert depuis cette copie s'ouvre sans erreur, et sa table montre les dix personnes

#### Scenario: Attribut cité par une colonne
- **WHEN** l'on renomme l'attribut `prenom` en `prenoms` et applique
- **THEN** la colonne, le critère de tri et le champ de formulaire de chemin `prenom` ont le chemin `prenoms`, et aucune erreur n'est signalée

#### Scenario: Référence citée par des données
- **WHEN** l'on renomme la référence `personnes` de `Annuaire` en `membres` et applique
- **THEN** la source `personnes` a pour cible `/annuaire/membres`, et la vue `personnes` les mêmes données

#### Scenario: Modèle et configuration enregistrés
- **WHEN** après avoir renommé `prenom` en `prenoms` dans une copie, on enregistre dans la fenêtre de design puis dans la fenêtre principale, et l'on rouvre l'application
- **THEN** elle s'ouvre sans erreur, et sa table montre les prénoms

## ADDED Requirements

### Requirement: Nom suivi dans un gabarit
Renommer un attribut ou une référence SHALL changer son nom entre accolades, dans toutes les langues, dans chaque texte cité comme gabarit de libellé par la présentation d'une classe qui a cette propriété, dans la même transaction. Un texte SHALL rester inchangé s'il est aussi cité comme gabarit pour une classe où ce nom désigne une autre propriété, ou s'il est illisible.

#### Scenario: Gabarit de l'annuaire
- **WHEN** le libellé de `Personne` est un gabarit de textes `{prenom} {nom}` en français et `{nom}, {prenom}` en anglais, et que l'on renomme `prenom` en `prenoms`
- **THEN** les textes sont `{prenoms} {nom}` et `{nom}, {prenoms}`, et l'aperçu n'est pas figé

#### Scenario: Accolades doublées
- **WHEN** le gabarit est `{{prenom}} {prenom}`, et que l'on renomme `prenom` en `prenoms`
- **THEN** il devient `{{prenom}} {prenoms}`

#### Scenario: Gabarit partagé par deux classes
- **WHEN** le gabarit `{nom}` sert à `Personne` et à `Societe`, qui déclarent chacune `nom`, et que l'on renomme celui de `Personne`
- **THEN** le gabarit ne change pas, et une erreur est signalée sur la présentation de `Personne`

### Requirement: Message d'une contrainte vérifié
Dans la fenêtre de design, une contrainte du modèle édité dont le message est une clé qu'aucun texte de la configuration ne porte SHALL avoir un avertissement sur son champ « Message », qui cite la clé.

#### Scenario: Texte absent
- **WHEN** une contrainte de `Personne` a pour message `age-positif`, qu'aucun texte ne porte
- **THEN** elle a un avertissement qui cite `age-positif`, et son champ « Message » est encadré

#### Scenario: Texte créé
- **WHEN** l'on crée le texte `age-positif`
- **THEN** la contrainte n'a plus cet avertissement
