# problems-view Specification

## Purpose

Montrer dans une table tous les problèmes de validation de l'application, rangés dans un document dérivé que tient Ortelia, et aller d'un clic à l'objet fautif dans les autres vues.

## Requirements

### Requirement: Modèle du document des problèmes
Ortelia SHALL intégrer le modèle du document des problèmes, désigné par le nom réservé `ortelia:problems`. Ce modèle a une classe racine `Problems` et une liste de contenance `problems` d'objets `Problem`. Un `Problem` a cinq attributs : `severity`, d'un énuméré `Severity` aux littéraux `ERROR`, `WARNING` et `INFO` dans cet ordre, puis les textes `message`, `object`, `feature` et `location`. Ce modèle est distinct de celui de l'application.

#### Scenario: Modèle intégré compilé
- **WHEN** Ortelia compile le modèle `ortelia:problems`
- **THEN** la compilation réussit, la racine est `Problems`, et la classe `Problem` a les attributs `severity`, `message`, `object`, `feature` et `location`, dans cet ordre

#### Scenario: Classe de même nom dans l'application
- **WHEN** une application d'essai, dont le modèle a une classe `Problem`, place une table du document des problèmes
- **THEN** l'application s'ouvre sans erreur, et sa classe `Problem` reste distincte de celle du document des problèmes

### Requirement: Contenu du document des problèmes
Le document des problèmes SHALL avoir un `Problem` par problème de validation de la révision courante, dans l'ordre des problèmes (voir `validation`). Chaque `Problem` donne sa sévérité et son message, rendu dans la langue courante. Il donne aussi le libellé de l'objet fautif, les libellés de ses propriétés séparés par `, `, et le libellé du conteneur de l'objet fautif. Un problème sans propriété n'a pas de `feature`, et un objet sans conteneur n'a pas de `location`.

#### Scenario: Nom invalide dans l'éditeur
- **WHEN** dans l'éditeur, on renomme l'attribut `prenom` de `Personne` en `pré nom` et applique
- **THEN** le document des problèmes a un seul `Problem`, de sévérité `ERROR`, d'objet `Attribut pré nom : String`, de propriété `Nom` et d'emplacement `Classe : Personne`

#### Scenario: Ordre des problèmes
- **WHEN** dans une copie de l'annuaire, la troisième puis la première personne n'ont pas de `nom`
- **THEN** le premier `Problem` du document est celui de la première personne

#### Scenario: Problème sans propriété
- **WHEN** la validation donne un problème sur un objet sans propriété
- **THEN** son `Problem` n'a pas de valeur pour `feature`

### Requirement: Reconstruction du document des problèmes
Le document des problèmes SHALL être reconstruit chaque fois que la révision du document de l'application a changé, et chaque fois que la langue courante change. Il MUST NOT être reconstruit autrement. Il n'est construit que si une vue de la fenêtre le désigne.

#### Scenario: Problème corrigé
- **WHEN** l'éditeur a un nom d'attribut invalide, qu'on le corrige et applique
- **THEN** le document des problèmes n'a plus aucun `Problem`

#### Scenario: Sans nouvelle révision
- **WHEN** la présentation lit le document des problèmes deux fois sans transaction ni changement de langue entre les deux
- **THEN** il n'est construit qu'une fois

#### Scenario: Changement de langue
- **WHEN** l'éditeur a un nom d'attribut invalide, et que la langue courante passe de `fr` à `en`
- **THEN** le document des problèmes est reconstruit, et le `Problem` de l'attribut a l'objet `Attribute pré nom: String` et l'emplacement `Class: Personne`

#### Scenario: Application sans vue des problèmes
- **WHEN** l'annuaire, dont aucune vue ne désigne le document des problèmes, est ouvert
- **THEN** le document des problèmes n'est pas construit

### Requirement: Document des problèmes en lecture seule
Le document des problèmes MUST NOT être une source. Il n'est jamais écrit ni validé, il ne compte pas dans les modifications de l'application, et aucune action ne s'y applique. Les nombres de problèmes de la barre d'état et du bandeau restent ceux du document de l'application.

#### Scenario: Problèmes sans modification
- **WHEN** l'éditeur est ouvert sur une copie dont le modèle a un nom d'attribut invalide, sans aucune transaction
- **THEN** la table des problèmes a une ligne, le titre de la fenêtre n'a pas d'astérisque, et la barre d'état indique `✖ 1 erreur`

### Requirement: Colonnes de la table des problèmes
Une table du document des problèmes SHALL avoir cinq colonnes, définies par Ortelia, dans cet ordre : la sévérité, le message, l'objet, la propriété et l'emplacement. Leurs en-têtes et les textes des sévérités sont donnés dans la langue courante (voir `ui-texts`). Sans état de session, ses lignes sont dans l'ordre du document des problèmes, sans tri.

#### Scenario: Ligne d'un nom invalide
- **WHEN** l'éditeur, en français, a pour seul problème le nom invalide de l'attribut `pré nom` de `Personne`
- **THEN** la table `problemes` a une ligne, de cellules `✖ Erreur`, le message du motif, `Attribut pré nom : String`, `Nom` et `Classe : Personne`

### Requirement: Tri par sévérité
Le tri d'une table du document des problèmes sur la colonne de la sévérité SHALL suivre la gravité : les erreurs, puis les avertissements, puis les informations en ordre croissant, et l'inverse en ordre décroissant. À sévérité égale, l'ordre du document des problèmes est gardé.

#### Scenario: Erreurs d'abord
- **WHEN** l'éditeur a un avertissement `identifiantObligatoire`, puis, plus loin dans le document, une erreur de nom invalide, et qu'on trie la table sur la sévérité en ordre croissant
- **THEN** la ligne de l'erreur vient avant celle de l'avertissement

### Requirement: Envoi des objets fautifs
Une table du document des problèmes qui a un canal d'envoi SHALL y envoyer, à chaque changement de sa sélection par l'utilisateur, un événement `Select` qui porte les objets fautifs des problèmes sélectionnés, objets du document de l'application, sans doublon, dans l'ordre des problèmes. Elle MUST NOT envoyer d'objet du document des problèmes.

#### Scenario: Clic sur un problème
- **WHEN** dans l'éditeur, on clique sur la ligne du problème de l'attribut `pré nom`
- **THEN** la table envoie sur le canal `selection` un événement `Select` qui porte le seul attribut `pré nom`

#### Scenario: Deux problèmes d'un même objet
- **WHEN** un attribut a deux problèmes, et qu'on sélectionne leurs deux lignes dans la table des problèmes
- **THEN** l'événement envoyé porte cet attribut une seule fois

### Requirement: Reconstruction sans envoi
Une reconstruction du document des problèmes MUST NOT faire envoyer d'événement à une table qui le montre, même si sa sélection en change. Seul un changement de la sélection par l'utilisateur (clic, flèche, Ctrl+clic, Maj+clic) envoie un événement.

#### Scenario: Problème sélectionné corrigé
- **WHEN** dans l'éditeur, on clique sur le problème de l'attribut `pré nom`, puis on corrige son nom dans le formulaire et applique
- **THEN** la table des problèmes n'a plus de ligne ni de sélection, n'a envoyé aucun événement depuis le clic, et le formulaire montre toujours l'attribut

### Requirement: Sélection gardée par identité
Après une reconstruction, un problème sélectionné qui existe encore SHALL rester sélectionné, ainsi que la ligne courante et la ligne d'ancrage. Il est reconnu par son objet fautif, sa règle, ses propriétés et sa position dans une liste. Un problème sélectionné qui n'existe plus quitte la sélection.

#### Scenario: Un problème corrigé sur deux
- **WHEN** dans l'éditeur, deux attributs ont un nom invalide, qu'on sélectionne leurs deux lignes dans la table des problèmes, puis qu'on corrige le premier et applique
- **THEN** seule la ligne du second reste sélectionnée

#### Scenario: Sélection gardée au changement de langue
- **WHEN** la ligne du problème de l'attribut `pré nom` est sélectionnée, puis la langue courante passe à `en`
- **THEN** la même ligne est sélectionnée, son message est en anglais, et la table n'a envoyé aucun événement

### Requirement: Performances de la reconstruction
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, dont chaque personne a un problème, la reconstruction du document des problèmes SHALL prendre moins de 200 ms en compilation optimisée. Le programme de mesure de la table SHALL donner cette mesure, après avoir vidé le nom de chaque personne par une transaction.

#### Scenario: Mesure sur 100 000 problèmes
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** son rapport donne le temps de la reconstruction du document des problèmes pour 100 000 problèmes, qui est de moins de 200 ms
