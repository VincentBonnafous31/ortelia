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
Un texte qui porte un nombre SHALL suivre la règle du pluriel de sa langue : en français, le singulier pour 0 et 1 ; en anglais, le singulier pour 1 seulement. La barre d'état SHALL donner, pour les avertissements de la configuration, `⚠ n avertissement(s) de configuration` ou `⚠ n configuration warning(s)`, et la suite d'une liste trop longue `… et n autre(s)` ou `… and n more`.

#### Scenario: Un avertissement
- **WHEN** l'annuaire a un seul avertissement de configuration
- **THEN** la barre d'état indique `⚠ 1 avertissement de configuration` en français, et `⚠ 1 configuration warning` en anglais

#### Scenario: Plusieurs avertissements
- **WHEN** l'annuaire a trois avertissements de configuration
- **THEN** la barre d'état indique `⚠ 3 avertissements de configuration` en français, et `⚠ 3 configuration warnings` en anglais

#### Scenario: Suite d'une liste
- **WHEN** l'ouverture échoue avec 21 erreurs, puis avec 25
- **THEN** la boîte indique `… et 1 autre`, puis `… et 5 autres` en français, et `… and 1 more`, puis `… and 5 more` en anglais

### Requirement: Cadres des avertissements et des erreurs traduits
Le texte qu'Ortelia ajoute autour d'un avertissement ou d'une erreur SHALL être traduit : le libellé manquant, le nom de la source en tête de ses erreurs, et le nombre des erreurs d'une source qui ne sont pas listées. Le détail de l'erreur, rédigé à partir de sa forme structurée, SHALL être traduit lui aussi, selon la capacité `error-messages`.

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
Le menu « Fichier » de la barre par défaut et ses entrées SHALL avoir pour textes ceux du tableau. Les textes des entrées SHALL aussi être les libellés par défaut des actions `SaveAll` et `Quit` qui ne déclarent pas `label`, dans toute barre ou tout menu.

| Texte | Français | Anglais |
|---|---|---|
| Menu | `Fichier` | `File` |
| Entrées | `Enregistrer`, `Quitter` | `Save`, `Quit` |

#### Scenario: Menu en anglais
- **WHEN** l'annuaire est ouvert, puis passe à `en`
- **THEN** la présentation fournit les menus `File` puis `View`, et le menu `File` a les entrées `Save` et `Quit`

#### Scenario: Action Quitter sans libellé
- **WHEN** une application déclare l'action `{ "_type_": "Quit", "id": "quitter" }`, citée dans un menu de sa barre, et passe à `en`
- **THEN** l'entrée de l'action a pour texte `Quit`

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

### Requirement: Titre et boutons de la confirmation d'une suppression
La boîte de confirmation d'une suppression SHALL avoir pour titre `Supprimer` (`Delete` en anglais). Sans référence qui désigne un objet supprimé, ou si toutes sont portées par des objets de sources en lecture seule, elle SHALL avoir pour boutons `Supprimer` et `Annuler` (`Delete` et `Cancel`) ; sinon, `Supprimer et vider les références`, `Supprimer et garder les identifiants` et `Annuler` (`Delete and clear references`, `Delete and keep identifiers` et `Cancel`).

#### Scenario: Une personne en français
- **WHEN** `Dupont` est seul sélectionné dans la table, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte a pour titre `Supprimer`, pour texte `Supprimer « Dupont » ?`, et pour boutons `Supprimer` et `Annuler`

#### Scenario: Classe utilisée en français
- **WHEN** dans l'éditeur de modèles, on déclenche la suppression de la classe `Personne`
- **THEN** la boîte a pour titre `Supprimer`, et pour boutons `Supprimer et vider les références`, `Supprimer et garder les identifiants` et `Annuler`

#### Scenario: Classe utilisée en anglais
- **WHEN** l'éditeur de modèles est en anglais, et qu'on déclenche la suppression de la classe `Personne`
- **THEN** la boîte a pour titre `Delete`, et pour boutons `Delete and clear references`, `Delete and keep identifiers` et `Cancel`

### Requirement: Texte de la confirmation pour un objet
Pour un seul objet, le texte de la boîte SHALL nommer l'objet par son libellé (voir `object-labels`), et dire qu'il est supprimé avec son contenu s'il a au moins un enfant :

| Texte | Français | Anglais |
|---|---|---|
| Sans contenu | `Supprimer « {libellé} » ?` | `Delete "{libellé}"?` |
| Avec contenu | `Supprimer « {libellé} » et tout son contenu ?` | `Delete "{libellé}" and all its content?` |

#### Scenario: Personne en anglais
- **WHEN** l'annuaire est en anglais, `Dupont` est seul sélectionné, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte a pour texte `Delete "Dupont"?`

#### Scenario: Objet avec contenu
- **WHEN** un arbre propose une action `Delete` sans `class`, `Annuaire` est seul sélectionné, et qu'on déclenche l'action
- **THEN** la boîte a pour texte `Supprimer « Annuaire » et tout son contenu ?`

### Requirement: Texte de la confirmation pour plusieurs objets
Pour plusieurs objets, le texte de la boîte SHALL donner leur nombre `{n}`, et dire qu'ils sont supprimés avec leur contenu si l'un d'eux a au moins un enfant :

| Texte | Français | Anglais |
|---|---|---|
| Sans contenu | `Supprimer les {n} objets sélectionnés ?` | `Delete the {n} selected objects?` |
| Avec contenu | `Supprimer les {n} objets sélectionnés et tout leur contenu ?` | `Delete the {n} selected objects and all their content?` |

#### Scenario: Plusieurs personnes en anglais
- **WHEN** l'annuaire est en anglais, `Dupont`, `Martin` et `Petit` sont sélectionnés, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte a pour texte `Delete the 3 selected objects?`

#### Scenario: Plusieurs personnes en français
- **WHEN** `Dupont` et `Martin` sont sélectionnés, et qu'on déclenche l'action `supprimer-personne`
- **THEN** la boîte a pour texte `Supprimer les 2 objets sélectionnés ?`

### Requirement: Noms des touches d'un raccourci
Le raccourci d'une action SHALL être montré avec les noms des modificateurs et des touches de la langue courante : `Ctrl`, `Maj`, `Alt`, `Suppr` et `Inser` en français, `Ctrl`, `Shift`, `Alt`, `Delete` et `Insert` en anglais ; les lettres, les chiffres et `F1` à `F12` sont écrits tels quels.

#### Scenario: Raccourcis en français
- **WHEN** les actions ont pour raccourcis `Delete` et `Ctrl+Shift+N`, et que la langue courante est `fr`
- **THEN** ils sont montrés `Suppr` et `Ctrl+Maj+N`

#### Scenario: Raccourcis en anglais
- **WHEN** les mêmes raccourcis, et que la langue courante est `en`
- **THEN** ils sont montrés `Delete` et `Ctrl+Shift+N`

### Requirement: Texte des références qui désignent les objets supprimés
Quand des références désignent un objet supprimé (voir `actions`), la question SHALL être suivie d'une annonce, d'une ligne par référence (au plus 10, dans leur ordre), puis du nombre `{n}` des autres. Une référence est nommée par le libellé de l'objet qui la porte (voir `object-labels`) et celui de la propriété, comme dans le formulaire (voir `labels`).

#### Scenario: Classe utilisée en français
- **WHEN** dans l'éditeur de modèles, on déclenche la suppression de la classe `Personne`
- **THEN** la boîte a pour texte les lignes `Supprimer « Classe : Personne » et tout son contenu ?`, `Références qui désignent les objets supprimés :` et `« Référence personnes : Personne » (Type)`

#### Scenario: Référence en lecture seule
- **WHEN** dans l'application d'essai des références, dont les articles sont lus d'une source en lecture seule et où la propriété `uses` d'un article a pour libellé `Utilise`, on déclenche la suppression du type `Texte`, désigné par la référence `uses` de l'article `a`
- **THEN** la boîte a pour ligne `« a » (Utilise), en lecture seule`

#### Scenario: Plus de dix références
- **WHEN** dans l'application d'essai des références, douze articles désignent le type `Texte`, et qu'on déclenche sa suppression
- **THEN** la boîte a la ligne d'annonce, dix lignes de références, puis `… et 2 autres`

### Requirement: Textes des lignes des références
Les lignes qui suivent la question SHALL avoir ces textes, en français et en anglais :

| Ligne | Français | Anglais |
|---|---|---|
| Annonce | `Références qui désignent les objets supprimés :` | `References to the deleted objects:` |
| Référence | `« {objet} » ({propriété})` | `"{objet}" ({propriété})` |
| Référence en lecture seule | `« {objet} » ({propriété}), en lecture seule` | `"{objet}" ({propriété}), read-only` |
| Autres | `… et {n} autres` (`… et 1 autre`) | `… and {n} more` |

#### Scenario: Énuméré utilisé en anglais
- **WHEN** l'éditeur de modèles est en anglais, et qu'on déclenche la suppression de l'énuméré `SituationFamiliale`
- **THEN** la boîte a pour texte les lignes `Delete "Enum: SituationFamiliale" and all its content?`, `References to the deleted objects:` et `"Attribute situation: SituationFamiliale" (Type)`

### Requirement: Textes de la validation
Les textes de la validation SHALL suivre la règle du pluriel de leur langue. Les nombres de problèmes (barre d'état, bandeau) sont donnés par sévérité présente, séparés par ` · ` : `✖ n erreur(s)`, `⚠ n avertissement(s)`, `ℹ n information(s)` (`error(s)`, `warning(s)`, `notice(s)`). Le titre de la boîte est `Problèmes de validation` (`Validation problems`) ; une ligne du bandeau `{propriété} : {message}`, ou `{message}` ; la suite d'une liste `… et n autre(s)` (`… and n more`).

#### Scenario: Barre d'état en français et en anglais
- **WHEN** l'annuaire a deux erreurs de validation et aucun avertissement
- **THEN** la barre d'état indique `✖ 2 erreurs` en français, et `✖ 2 errors` en anglais

#### Scenario: Une erreur
- **WHEN** l'annuaire a une seule erreur de validation
- **THEN** la barre d'état indique `✖ 1 erreur` en français, et `✖ 1 error` en anglais

#### Scenario: Plusieurs sévérités
- **WHEN** l'éditeur a une erreur, deux avertissements et une information de validation
- **THEN** la barre d'état indique `✖ 1 erreur · ⚠ 2 avertissements · ℹ 1 information` en français, et `✖ 1 error · ⚠ 2 warnings · ℹ 1 notice` en anglais

#### Scenario: Avertissements seuls
- **WHEN** l'éditeur a un avertissement de validation et aucune erreur
- **THEN** la barre d'état indique `⚠ 1 avertissement` en français

#### Scenario: Ligne d'un problème
- **WHEN** dans une copie de l'annuaire dont le modèle donne à `nombre_enfants` un type de donnée de `max` 10, la personne `Dupont` a 12 enfants, en français
- **THEN** la ligne de la boîte commence par `✖ Dupont — Enfants : `

#### Scenario: Titre de la boîte en anglais
- **WHEN** l'annuaire, avec une erreur de validation, est en anglais, et qu'on ouvre la boîte des problèmes de validation
- **THEN** la boîte a pour titre `Validation problems` et pour bouton `Close`

#### Scenario: Ligne du bandeau en anglais
- **WHEN** l'annuaire est en anglais, et que la vue `proprietes` montre une personne créée par `ajouter-personne`
- **THEN** la ligne de son problème dans le bandeau commence par `Last name: `

### Requirement: Lignes de la boîte de validation
Une ligne de la boîte des problèmes de validation SHALL commencer par le symbole de la sévérité (`✖`, `⚠` ou `ℹ`), suivi de `{objet} — {propriétés} : {message}`, les libellés des propriétés séparés par `, `, ou de `{objet} : {message}` pour un problème sans propriété (en anglais, sans espace avant les deux-points).

#### Scenario: Ligne d'un problème sans propriété
- **WHEN** une contrainte `WARNING` de `Personne` dont la condition est une `InstanceOf` sans chemin, de message `contrainte-prenom-conseille`, n'est pas respectée par `Dupont`, en anglais
- **THEN** la ligne de la boîte commence par `⚠ Dupont: `

#### Scenario: Ligne d'un problème sur deux propriétés
- **WHEN** dans l'éditeur, un attribut `taille` a une borne inférieure de 3 et une borne supérieure de 2, en français
- **THEN** la ligne de son problème `bornes` commence par `✖ Attribut taille : Float — Borne inférieure, Borne supérieure : `

### Requirement: Message d'une contrainte sans message
Le problème d'une contrainte sans clé `message` SHALL avoir pour message ``Contrainte `{nom}` non respectée.`` en français et ``Constraint `{nom}` not satisfied.`` en anglais.

#### Scenario: Contrainte sans message
- **WHEN** une contrainte `bornes` sans `message` n'est pas respectée
- **THEN** le message de son problème est ``Contrainte `bornes` non respectée.`` en français, et ``Constraint `bornes` not satisfied.`` en anglais

### Requirement: Libellés par défaut des actions de source
Une action de source qui ne déclare pas `label` SHALL avoir pour texte, dans la langue courante :

| Action | Français | Anglais |
|---|---|---|
| `NewSource` | `Nouveau` | `New` |
| `OpenSource` | `Ouvrir…` | `Open…` |
| `ReloadSource` | `Recharger` | `Reload` |
| `SaveSource` | `Enregistrer` | `Save` |
| `SaveSourceAs` | `Enregistrer sous…` | `Save as…` |

#### Scenario: Enregistrer sous sans libellé
- **WHEN** une application déclare `{ "_type_": "SaveSourceAs", "id": "sous", "source": "personnes" }`, citée dans un menu de sa barre, et passe à `en`
- **THEN** l'entrée de l'action a pour texte `Save as…`

### Requirement: Textes de la demande d'enregistrement d'une source
La boîte de la demande d'enregistrement d'une source SHALL avoir pour titre `Enregistrer les modifications ?` (`Save the changes?`), pour texte `La source « {source} » a des modifications non enregistrées.` (`The source “{source}” has unsaved changes.`), où `{source}` est le libellé de la source dans la langue courante, sinon son identifiant, et pour boutons `Enregistrer`, `Ne pas enregistrer`, `Annuler` (`Save`, `Don't save`, `Cancel`).

#### Scenario: Boîte de l'éditeur en français
- **WHEN** dans l'éditeur d'essai modifié, on choisit Nouveau modèle
- **THEN** la boîte a pour titre `Enregistrer les modifications ?`, pour texte `La source « Modèle » a des modifications non enregistrées.`, et pour boutons `Enregistrer`, `Ne pas enregistrer` et `Annuler`

#### Scenario: Source sans libellé en anglais
- **WHEN** l'annuaire, en anglais, avec une action `NewSource` de la source `personnes`, sans libellé de source, est modifié, et qu'on choisit cette action
- **THEN** la boîte a pour texte `The source “personnes” has unsaved changes.`

### Requirement: Textes de l'échec de l'ouverture d'un fichier
La boîte de l'échec d'Ouvrir ou de Recharger SHALL avoir pour titre `Ouverture du fichier impossible` (`Cannot open the file`), les erreurs dans la langue courante, et pour bouton `Fermer` (`Close`).

#### Scenario: Boîte de l'échec en français
- **WHEN** dans l'éditeur d'essai, Ouvrir un modèle… rend un fichier qui n'existe pas
- **THEN** la boîte a pour titre `Ouverture du fichier impossible` et pour bouton `Fermer`

### Requirement: Nom du filtre de la boîte de choix
Le filtre de la boîte de choix d'une source au format `json` SHALL avoir pour nom `Fichiers JSON` (`JSON files`).

#### Scenario: Filtre en anglais
- **WHEN** l'éditeur d'essai, en anglais, demande un fichier par Ouvrir un modèle…
- **THEN** le filtre de la demande a pour nom `JSON files`

### Requirement: Texte de l'avertissement d'un fichier disparu
L'avertissement d'un fichier retenu par l'état de session qui n'existe plus SHALL avoir pour texte `Le fichier {file} retenu pour la source {source} n'existe plus.` (`The file {file} kept for the source {source} no longer exists.`), où `{source}` est l'identifiant de la source.

#### Scenario: Avertissement en français
- **WHEN** l'éditeur est ouvert avec un état de session dont le fichier de la source `modele` a disparu
- **THEN** la boîte des avertissements contient `Le fichier`, le chemin du fichier, `retenu pour la source modele n'existe plus.`

### Requirement: Textes des lignes d'un contenu
Les boutons et la liste des classes d'une ligne d'un contenu (voir `form-contents`), dessinés par des symboles, SHALL avoir un nom pour l'accessibilité, aussi montré en infobulle, dans la langue courante : liste `Classe` (`Class`), boutons `Ajouter` (`Add`), `Retirer` (`Remove`), `Monter` (`Move up`) et `Descendre` (`Move down`). Le bouton d'ajout qui porte le libellé de sa liste SHALL avoir pour texte et pour nom `+ {liste}`, dans les deux langues.

#### Scenario: Boutons d'une ligne en français
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, et que l'on sélectionne la contrainte `bornes`
- **THEN** la ligne `Comparaison` a les boutons `Monter`, `Descendre` et `Retirer`, et le contenu du `Ou` se termine par le bouton `Ajouter`

#### Scenario: Boutons d'une ligne en anglais
- **WHEN** la langue courante passe ensuite à `en`
- **THEN** la même ligne a les boutons `Move up`, `Move down` et `Remove`, et le contenu du `Or` se termine par le bouton `Add`

### Requirement: Textes de la boîte de choix
La boîte de choix (voir `object-chooser`) SHALL avoir, dans la langue courante, les boutons `Choisir` (`Choose`) et `Annuler` (`Cancel`), et le bouton de choix d'un champ (voir `form-view`) SHALL être nommé `Choisir…` (`Choose…`) pour l'accessibilité et en infobulle. Le titre de la boîte est le libellé du champ.

#### Scenario: Boîte en français
- **WHEN** l'éditeur est ouvert sur une copie de `test-data` dont la source `modele` lit `metamodel.model.json`, que l'on sélectionne la contrainte `facetteMotif`, et que l'on ouvre la boîte du champ `Chemin` de la ligne `Comparaison`
- **THEN** la boîte a pour titre `Chemin` et pour boutons `Choisir` et `Annuler`, et le bouton qui l'a ouverte s'appelle `Choisir…`

#### Scenario: Boîte en anglais
- **WHEN** la langue courante est `en`, et que l'on ouvre la même boîte
- **THEN** la boîte a pour titre `Path` et pour boutons `Choose` et `Cancel`, et le bouton qui l'a ouverte s'appelle `Choose…`

### Requirement: Textes d'une valeur booléenne choisie dans une liste
Une valeur booléenne choisie dans une liste (voir `typed-comparisons`) SHALL être nommée par un texte d'Ortelia dans la langue courante : `vrai` et `faux` en français, `true` et `false` en anglais.

#### Scenario: Liste d'un booléen
- **WHEN** dans l'éditeur, la ligne `Comparaison` d'une contrainte de `Personne` a le chemin `contact_autorise`, et que l'on ouvre sa liste `Valeur`, puis que la langue courante passe à `en`
- **THEN** la liste propose `vrai` et `faux`, puis `true` et `false`

### Requirement: Entrée « parmi » des opérateurs
Le catalogue des textes d'Ortelia SHALL contenir `operator-among`, l'entrée de la liste des opérateurs d'une comparaison qui la change en valeur parmi : `parmi…` en français, `among…` en anglais.

#### Scenario: Entrée « parmi » en anglais
- **WHEN** la langue courante est l'anglais et que l'on ouvre la liste `Operator` d'une ligne `Comparison` de chemin `nom`
- **THEN** sa dernière entrée est `among…`

### Requirement: En-têtes de la table des problèmes
Les en-têtes des colonnes d'une table du document des problèmes SHALL être, dans l'ordre, `Sévérité`, `Message`, `Objet`, `Propriété` et `Emplacement` en français, et `Severity`, `Message`, `Object`, `Property` et `Location` en anglais.

#### Scenario: En-têtes en français
- **WHEN** l'éditeur est ouvert en français
- **THEN** la table `problemes` a pour en-têtes `Sévérité`, `Message`, `Objet`, `Propriété` et `Emplacement`

#### Scenario: En-têtes en anglais
- **WHEN** l'éditeur est ouvert, puis passe à `en`
- **THEN** la table `problemes` a pour en-têtes `Severity`, `Message`, `Object`, `Property` et `Location`

### Requirement: Textes des sévérités de la table des problèmes
La cellule de la sévérité d'une table du document des problèmes SHALL donner le symbole de la sévérité suivi de son nom : `✖ Erreur`, `⚠ Avertissement` et `ℹ Information` en français, `✖ Error`, `⚠ Warning` et `ℹ Notice` en anglais. Le filtre de la table SHALL trouver une ligne par ce texte.

#### Scenario: Erreur en anglais
- **WHEN** l'éditeur a un nom d'attribut invalide, en anglais
- **THEN** la cellule de la sévérité de sa ligne vaut `✖ Error`

#### Scenario: Filtre sur la sévérité
- **WHEN** l'éditeur, en français, a une erreur et un avertissement, et que le filtre de la table des problèmes est `avertissement`
- **THEN** la table n'a plus que la ligne de l'avertissement

### Requirement: Nom du bouton de suivi de la sélection
Le bouton de suivi de la sélection d'un arbre SHALL avoir pour nom d'accessibilité et pour infobulle `Suivre la sélection` en français, et `Follow selection` en anglais.

#### Scenario: Bouton en anglais
- **WHEN** l'éditeur est ouvert, puis passe à `en`
- **THEN** le bouton de suivi de l'arbre a pour nom `Follow selection`

### Requirement: Textes du mode design
Les textes d'Ortelia du mode design SHALL être, en français et en anglais : le libellé par défaut de l'action `ToggleDesign` (`Mode design` ; `Design mode`) et le suffixe du titre de la fenêtre de design (`— Design` ; `— Design`), joint au titre de l'application par une espace.

#### Scenario: Entrée en anglais
- **WHEN** l'annuaire, en anglais, est ouvert sans interface
- **THEN** le menu `View` a l'entrée `Design mode`

### Requirement: Textes de l'aperçu
Les textes de l'aperçu SHALL être, en français et en anglais : « Aperçu non à jour » (`Preview not up to date`), qui est aussi le titre de la boîte de ses raisons, le nombre d'erreurs des modèles, la phrase qui demande d'enregistrer d'abord une source, l'avertissement d'une application qui ne suit pas les fichiers enregistrés, le nombre de valeurs absentes de l'aperçu, accordé, et les textes et boutons des boîtes d'enregistrement du modèle et des données.

#### Scenario: Pluriel des valeurs absentes
- **WHEN** une valeur, puis neuf, sont absentes de l'aperçu, en français
- **THEN** les textes sont `1 valeur absente de l'aperçu` et `9 valeurs absentes de l'aperçu`

#### Scenario: Aperçu figé en anglais
- **WHEN** l'annuaire, en anglais, a un aperçu figé
- **THEN** la barre d'état montre `Preview not up to date`

#### Scenario: Source à enregistrer en anglais
- **WHEN** l'annuaire, en anglais, a un aperçu figé par la source modifiée `personnes`
- **THEN** la boîte des raisons donne une phrase en anglais, qui nomme cette source

### Requirement: Textes d'une configuration en erreur
Les textes d'Ortelia de l'enregistrement d'une configuration en erreur SHALL être, en français et en anglais : le titre de la boîte (`Configuration en erreur` ; `Configuration in error`), son texte (`L'application ne s'ouvrira plus avec cette configuration.` ; `The application will no longer open with this configuration.`) et son bouton (`Enregistrer quand même` ; `Save anyway`). Le même texte sert dans les boîtes qui proposent d'enregistrer.

#### Scenario: Boîte en anglais
- **WHEN** l'annuaire, en anglais et en mode design, a une colonne au chemin inconnu, et que l'on enregistre dans la fenêtre de design
- **THEN** la boîte a pour titre `Configuration in error`, et pour boutons `Save anyway` et `Cancel`

### Requirement: Bouton de réparation
Le bouton de la boîte d'erreur d'une application réparable SHALL avoir pour texte `Ouvrir en mode design` en français et `Open in design mode` en anglais.

#### Scenario: Bouton en anglais
- **WHEN** une application réparable ne s'ouvre pas, avec la langue du système `en-US`
- **THEN** la boîte a les boutons `Open in design mode` et `Quit`

### Requirement: Textes de la boîte de création
La boîte de création (voir `object-creator`) SHALL avoir, dans la langue courante, les boutons `Créer` (`Create`) et `Annuler` (`Cancel`). Son titre et le nom du bouton qui l'ouvre viennent de `app.json`.

#### Scenario: Boîte en français
- **WHEN** l'on ouvre la boîte de création d'un texte en français
- **THEN** la boîte a pour titre `Nouveau texte` et pour boutons `Créer` et `Annuler`

#### Scenario: Boîte en anglais
- **WHEN** la langue courante est `en`, et que l'on ouvre la même boîte
- **THEN** la boîte a pour titre `New text` et pour boutons `Create` et `Cancel`

### Requirement: Textes de la synchronisation des libellés
Le titre, les groupes, les boutons de la boîte de synchronisation, l'annonce des libellés supprimés avec un élément et les messages d'un texte à traduire ou d'un message de contrainte sans texte SHALL être des textes d'Ortelia, en français et en anglais, dans la langue courante, avec leurs pluriels.

#### Scenario: Boîte en français
- **WHEN** la langue courante est `fr`, et que deux éléments n'ont pas de libellé
- **THEN** la case du premier groupe a pour texte `Créer 2 libellés manquants`

#### Scenario: Un seul libellé
- **WHEN** la langue courante est `en`, et qu'un seul élément n'a pas de libellé
- **THEN** la case du premier groupe a pour texte `Create 1 missing label`

### Requirement: Textes de la boîte d'images
La boîte d'images (voir `image-chooser`) SHALL avoir, dans la langue courante, les boutons `Importer un fichier…` (`Import a file…`), `Modifier…` (`Edit…`), `Choisir` (`Choose`) et `Annuler` (`Cancel`), le texte `Aucune image dans ce dossier.` (`No image in this folder.`) quand elle n'a aucune case, et le filtre de la demande de fichier `Images SVG` (`SVG images`). Les messages d'un import refusé et d'un lancement impossible SHALL citer le nom du fichier. Son titre est le libellé du champ.

#### Scenario: Boîte en français
- **WHEN** l'on ouvre la boîte d'images du champ `Icône par défaut` en français
- **THEN** elle a pour titre `Icône par défaut` et pour boutons `Importer un fichier…`, `Modifier…`, `Choisir` et `Annuler`

#### Scenario: Boîte en anglais
- **WHEN** la langue courante est `en`, et que l'on ouvre la même boîte
- **THEN** elle a pour titre `Default icon` et pour boutons `Import a file…`, `Edit…`, `Choose` et `Cancel`

#### Scenario: Dossier vide
- **WHEN** l'on ouvre en français la boîte d'images d'une application sans dossier `icons`, puis que l'on montre « Mes images »
- **THEN** la boîte montre `Aucune image dans ce dossier.`

### Requirement: Textes de la bibliothèque d'icônes
La boîte d'images d'un sélecteur qui a une bibliothèque SHALL avoir, dans la langue courante, les onglets `Mes images` (`My images`) et `Bibliothèque` (`Library`), la liste `Thème` (`Theme`) et son entrée `Tous les thèmes` (`All themes`), les réglages `Couleur` (`Color`) et `Fond` (`Background`), ce dernier de choix `Aucun` (`None`), `Carré` (`Square`) et `Disque` (`Disc`), le texte `Aucune icône ne correspond.` (`No icon matches.`) quand le filtre et le thème cachent toutes les cases, et la ligne `Icônes : Fluent UI System Icons (MIT), Material Design Icons (Apache 2.0) et Ortelia` (`Icons: Fluent UI System Icons (MIT), Material Design Icons (Apache 2.0) and Ortelia`). Les noms des icônes, de leurs thèmes et des couleurs SHALL être ceux de la langue courante.

#### Scenario: Bibliothèque en français
- **WHEN** l'on montre en français l'onglet « Bibliothèque »
- **THEN** la liste des thèmes a pour premières entrées `Tous les thèmes`, `Personnes` et `Lieux et bâtiments`

#### Scenario: Bibliothèque en anglais
- **WHEN** la langue courante est `en`, et que l'on montre le même onglet
- **THEN** la liste des thèmes a pour premières entrées `All themes`, `People` et `Places and buildings`, et la première case est `person`

### Requirement: Texte du détail sans ligne sélectionnée
Le texte montré à la place du détail d'un contenu en table sans ligne sélectionnée (voir `form-contents`) SHALL être `Sélectionnez une ligne pour voir : {champs}` (`Select a row to see: {champs}`), `{champs}` étant les libellés des champs du détail, séparés par `, `.

#### Scenario: Table des colonnes en français
- **WHEN** l'on sélectionne la table de `Personne` dans l'annuaire en mode design, sans sélectionner de colonne
- **THEN** le texte est `Sélectionnez une ligne pour voir : Icône`

#### Scenario: Table des colonnes en anglais
- **WHEN** la langue courante passe ensuite à `en`
- **THEN** le texte est `Select a row to see: Icon`

### Requirement: Nom du filtre d'une demande de fichier
Le filtre d'une demande de fichier d'un champ SHALL être nommé, dans la langue courante, d'après l'extension en majuscules : `Fichiers JSON` (`JSON files`) pour `json`, `Fichiers PDF` (`PDF files`) pour `pdf`.

#### Scenario: Extension quelconque
- **WHEN** Ortelia est en anglais, et qu'un champ dont le sélecteur a l'extension `pdf` demande un fichier
- **THEN** le filtre de la demande est `PDF files`, d'extension `pdf`

### Requirement: Noms des boutons de dépliage
Les boutons d'un arbre qui déplient et replient tout SHALL avoir pour nom d'accessibilité et pour infobulle `Tout déplier` et `Tout replier` en français, `Expand all` et `Collapse all` en anglais.

#### Scenario: Boutons en anglais
- **WHEN** l'arbre de l'annuaire déclare `expandAll` et `collapseAll`, et que la langue est l'anglais
- **THEN** ses boutons se nomment `Expand all` et `Collapse all`
