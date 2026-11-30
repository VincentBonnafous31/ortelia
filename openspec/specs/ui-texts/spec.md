# ui-texts Specification

## Purpose

Traduire les textes propres à Ortelia, ceux que l'interface affiche d'elle-même hors des libellés de `app.json`, dans des catalogues français et anglais complets, choisis selon la langue courante.

## Requirements

### Requirement: Textes propres à Ortelia traduits
Chaque texte que la présentation affiche d'elle-même SHALL être tiré d'un catalogue français ou d'un catalogue anglais, et non écrit dans le code. Cela comprend les titres et les boutons des boîtes, l'indication et le bouton du filtre, la barre d'état, la suite d'une liste trop longue, le menu de la langue, et les cadres des avertissements et des erreurs.

#### Scenario: Textes de l'annuaire en français
- **WHEN** l'annuaire est ouvert en français
- **THEN** le champ du filtre a pour indication `Filtrer`, et le bouton qui l'efface a pour bulle d'aide `Effacer le filtre`

#### Scenario: Textes de l'annuaire en anglais
- **WHEN** l'annuaire est ouvert en anglais
- **THEN** le champ du filtre a pour indication `Filter`, le bouton qui l'efface a pour bulle d'aide `Clear the filter`, et le menu est `View`, avec le sous-menu `Language`

#### Scenario: Boîtes en anglais
- **WHEN** l'annuaire est ouvert en anglais avec un `personnes.json` qui n'est pas du JSON valide
- **THEN** la boîte a pour titre `Some data could not be loaded`, et pour bouton `Continue`

### Requirement: Catalogue selon la langue courante
Les textes d'Ortelia SHALL être ceux du catalogue français si la langue courante est française, c'est-à-dire si la partie qui précède son premier `-` ou `_` est `fr`, quelle que soit la casse. Ils SHALL être ceux du catalogue anglais pour toute autre langue.

#### Scenario: Variante régionale
- **WHEN** la langue courante d'une application est `fr-CA`
- **THEN** le bouton de la boîte d'erreur d'une source est `Continuer`

#### Scenario: Langue sans catalogue
- **WHEN** la langue courante d'une application est `de`, et que ses libellés allemands sont tous présents
- **THEN** les en-têtes de la table sont en allemand, et le champ du filtre a pour indication `Filter`

### Requirement: Textes des boîtes et de la barre d'état
Les titres et les boutons des boîtes, et la barre d'état, SHALL être :

| Texte | Français | Anglais |
|---|---|---|
| Ouverture impossible | `Impossible d'ouvrir l'application` | `Cannot open the application` |
| Source en échec | `Certaines données n'ont pas pu être chargées` | `Some data could not be loaded` |
| Liste des avertissements | `Avertissements` | `Warnings` |
| Boutons | `Quitter`, `Continuer`, `Fermer` | `Quit`, `Continue`, `Close` |

#### Scenario: Boîte des avertissements en anglais
- **WHEN** l'annuaire, avec deux libellés anglais manquants, est ouvert en anglais, et qu'on clique sur la barre d'état
- **THEN** la boîte a pour titre `Warnings` et pour bouton `Close`

### Requirement: Pluriels selon la langue
Un texte qui porte un nombre SHALL suivre la règle du pluriel de sa langue : en français, le singulier pour 0 et 1 ; en anglais, le singulier pour 1 seulement. La barre d'état SHALL donner `⚠ n avertissement(s)` ou `⚠ n warning(s)`, et la suite d'une liste trop longue `… et n autre(s)` ou `… and n more`.

#### Scenario: Un avertissement
- **WHEN** l'annuaire a un seul avertissement
- **THEN** la barre d'état indique `⚠ 1 avertissement` en français, et `⚠ 1 warning` en anglais

#### Scenario: Plusieurs avertissements
- **WHEN** l'annuaire a trois avertissements
- **THEN** la barre d'état indique `⚠ 3 avertissements` en français, et `⚠ 3 warnings` en anglais

#### Scenario: Suite d'une liste
- **WHEN** l'ouverture échoue avec 21 erreurs, puis avec 25
- **THEN** la boîte indique `… et 1 autre`, puis `… et 5 autres` en français, et `… and 1 more`, puis `… and 5 more` en anglais

### Requirement: Cadres des avertissements et des erreurs traduits
Le texte qu'Ortelia ajoute autour d'un avertissement ou d'une erreur SHALL être traduit : le libellé manquant, le nom de la source en tête de ses erreurs et diagnostics, et le nombre des erreurs ou diagnostics d'une source qui ne sont pas listés. Le détail de l'erreur ou du diagnostic, rédigé à partir de sa forme structurée, SHALL être traduit lui aussi, selon la capacité `error-messages`.

#### Scenario: Libellé manquant
- **WHEN** la clé `Personne.prenom` manque dans les libellés de la langue courante
- **THEN** l'avertissement est ``libellé manquant : `Personne.prenom` (fr)`` en français, et ``missing label: `Personne.prenom` (en)`` en anglais

#### Scenario: Erreurs nombreuses d'une source
- **WHEN** la source `personnes` est refusée avec 105 erreurs, dont les 100 premières sont gardées
- **THEN** la dernière ligne de la liste des erreurs des sources est ``source `personnes` : 5 autres erreurs`` en français, et ``source `personnes`: 5 more errors`` en anglais

#### Scenario: Détail traduit
- **WHEN** la source `personnes` est refusée parce que son fichier n'est pas du JSON valide, et l'annuaire est ouvert en français
- **THEN** la ligne de son erreur commence par ``source `personnes` : ``, et la suite est en français

### Requirement: Catalogues complets
Les catalogues français et anglais SHALL contenir les mêmes messages, chacun avec les mêmes paramètres, et chaque message employé par Ortelia SHALL se rendre sans erreur dans les deux langues, y compris les messages des erreurs, avertissements et diagnostics des couches basses. Les textes rendus SHALL NOT contenir de marques de direction invisibles (U+2068, U+2069), que les polices de l'interface n'ont pas.

#### Scenario: Message absent d'un catalogue
- **WHEN** un message est ajouté au catalogue français seulement
- **THEN** un test du dépôt échoue, en citant le message et le catalogue anglais

#### Scenario: Paramètre rendu
- **WHEN** la barre d'état indique trois avertissements en français
- **THEN** son texte est exactement `⚠ 3 avertissements`, sans aucun autre caractère

### Requirement: Journal et sortie d'erreur en anglais
Les lignes du journal, les messages de la sortie d'erreur et ceux de la ligne de commande SHALL rester en anglais, quelle que soit la langue courante.

#### Scenario: Libellé manquant journalisé
- **WHEN** l'annuaire est ouvert en français avec la clé `Personne.prenom` manquante, au niveau de journalisation `warn`
- **THEN** le journal contient une ligne `WARN` en anglais, `missing label`, qui cite `Personne.prenom` et `fr`

#### Scenario: Ouverture impossible en français
- **WHEN** on lance `ortelia` sous Linux sans affichage, avec `LANG=fr_FR.UTF-8`, sur un dossier qui ne contient pas de `app.json`
- **THEN** la sortie d'erreur ne contient aucun texte du catalogue français, et cite le fichier `app.json` attendu

### Requirement: Textes de la boîte des modifications non appliquées
La boîte des modifications non appliquées SHALL avoir pour textes :

| Texte | Français | Anglais |
|---|---|---|
| Titre | `Modifications non appliquées` | `Unapplied changes` |
| Texte | `Les modifications du formulaire n'ont pas été appliquées.` | `The changes in the form have not been applied.` |
| Boutons | `Appliquer`, `Abandonner` | `Apply`, `Discard` |

#### Scenario: Boîte des modifications non appliquées en français
- **WHEN** l'annuaire est ouvert en français, que la copie de `Dupont` est modifiée, puis que l'on sélectionne `Martin`
- **THEN** la boîte a pour titre `Modifications non appliquées`, pour texte `Les modifications du formulaire n'ont pas été appliquées.`, et pour boutons `Appliquer` et `Abandonner`

### Requirement: Textes du formulaire et du calendrier
Les boutons de la vue d'un formulaire et les libellés des boutons du calendrier SHALL être :

| Texte | Français | Anglais |
|---|---|---|
| Boutons du formulaire | `Appliquer`, `Annuler` | `Apply`, `Cancel` |
| Bouton qui ouvre le calendrier | `Calendrier` | `Calendar` |
| Boutons du calendrier | `Mois précédent`, `Mois suivant` | `Previous month`, `Next month` |

#### Scenario: Boutons du formulaire en anglais
- **WHEN** l'annuaire est ouvert, puis passe à `en`
- **THEN** les boutons de la vue `proprietes` sont `Apply` et `Cancel`, et le bouton du calendrier de `date_naissance` a pour libellé `Calendar`

### Requirement: Noms des listes pour l'accessibilité
La liste des mois et celle des années du calendrier, et l'entrée vide d'une `ComboBox`, SHALL avoir un nom pour l'accessibilité, dans la langue courante : `Mois`, `Année` et `Aucune valeur` en français, `Month`, `Year` et `No value` en anglais.

#### Scenario: Listes du calendrier en français
- **WHEN** l'annuaire est ouvert en français, que la vue `proprietes` montre `Dupont`, et que le calendrier de `date_naissance` est ouvert
- **THEN** la liste de nom `Mois` montre `mars`, et celle de nom `Année` montre `1985`

### Requirement: Textes du menu « Fichier »
Le menu « Fichier » et ses entrées SHALL avoir pour textes :

| Texte | Français | Anglais |
|---|---|---|
| Menu | `Fichier` | `File` |
| Entrées | `Enregistrer`, `Quitter` | `Save`, `Quit` |

#### Scenario: Menu en anglais
- **WHEN** l'annuaire est ouvert, puis passe à `en`
- **THEN** la présentation fournit les menus `File` puis `View`, et le menu `File` a les entrées `Save` et `Quit`

### Requirement: Textes de la fermeture avec des modifications
La boîte des modifications non enregistrées SHALL avoir pour textes :

| Texte | Français | Anglais |
|---|---|---|
| Titre | `Modifications non enregistrées` | `Unsaved changes` |
| Texte | `Les modifications n'ont pas été enregistrées.` | `The changes have not been saved.` |
| Boutons | `Enregistrer`, `Ne pas enregistrer`, `Annuler` | `Save`, `Don't save`, `Cancel` |

#### Scenario: Boîte de la fermeture en français
- **WHEN** l'annuaire, modifié, reçoit une demande de fermeture
- **THEN** la boîte a pour titre `Modifications non enregistrées`, pour texte `Les modifications n'ont pas été enregistrées.`, et pour boutons `Enregistrer`, `Ne pas enregistrer` et `Annuler`

### Requirement: Textes de l'échec de l'enregistrement
La boîte de l'échec de l'écriture SHALL avoir pour titre `Enregistrement impossible` (`Cannot save`) et pour bouton `Fermer` (`Close`).

#### Scenario: Boîte de l'échec en français
- **WHEN** sous Linux, l'annuaire, ouvert depuis une copie dans un dossier passé en lecture seule, est modifié puis enregistré
- **THEN** la boîte a pour titre `Enregistrement impossible` et pour bouton `Fermer`

### Requirement: Noms des triangles de l'arbre
Le triangle d'un nœud dépliable de l'arbre SHALL avoir un nom pour l'accessibilité, dans la langue courante : `Replier` pour un nœud déplié et `Déplier` pour un nœud replié en français, `Collapse` et `Expand` en anglais.

#### Scenario: Triangles en français
- **WHEN** l'annuaire est ouvert en français, la racine et l'annuaire dépliés, puis qu'on replie l'annuaire
- **THEN** le triangle de la racine a pour nom `Replier`, et celui de l'annuaire `Déplier`

#### Scenario: Triangles en anglais
- **WHEN** l'annuaire est ouvert, puis passe à `en`
- **THEN** les triangles de la racine et de l'annuaire, dépliés, ont pour nom `Collapse`
