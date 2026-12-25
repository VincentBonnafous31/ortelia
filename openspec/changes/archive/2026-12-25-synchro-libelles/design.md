# Conception : libellés tenus à jour avec le modèle

## Context

- Le `element` d'un `ElementLabel` est, dans le document de la fenêtre de design, une référence non contenante vers l'objet qui déclare l'élément : un renommage est déjà suivi, sans rien écrire.
- Appliquer sait déjà reconnaître un changement d'identifiant (`FormView::renaming`) et écrire dans la même transaction les chemins qui passaient par l'objet (`FollowedPath`, D262). Un premier nom est un changement d'identifiant comme un autre, sans ancien nom.
- La suppression passe par une seule transaction, `Edit::delete_many_clearing`, après une boîte qui a déjà cherché les références (`PendingDeletion`).
- L'analyse donne le modèle compilé, et l'objet du document qui déclare chaque élément (`ModelElements`).
- La fenêtre de design ajoute déjà des problèmes propres à la configuration (`ProblemKind::Configuration`).

## Goals / Non-Goals

**Goals:** des libellés justes pendant l'édition, sans geste ; une remise d'accord explicite pour l'existant ; aucune écriture cachée hors des transactions de l'utilisateur.

**Non-Goals:** réagir à un fichier de modèle modifié ailleurs ; un mécanisme générique « objet créé avec un autre ». Un seul cas le demande, et la configuration est déjà connue de la présentation (module `configuration`).

## Decisions

### D293. La synchronisation suit les gestes, pas le journal

Les libellés changent dans la transaction du geste : Appliquer qui donne ou change un nom, et la suppression confirmée. Module neuf `label_sync` de `ortelia-presentation`, qui calcule les écritures à faire avant la transaction, comme `renames`.

*Alternative écartée* : observer le journal après chaque transaction et en faire une seconde. L'aperçu verrait un état intermédiaire, et un modèle relu depuis son fichier ferait écrire la configuration sans que l'utilisateur ait rien demandé.

### D294. Le libellé naît avec le premier nom, pas avec l'objet

L'action `Create` fait un objet sans nom : un libellé créé là n'aurait pas de texte, et resterait si l'on abandonnait. Il est créé quand l'identifiant passe d'absent à un texte. Un élément déjà nommé, sans libellé, n'en reçoit pas à son renommage : l'utilisateur a pu le retirer exprès, et le bouton sert à cela.

Sont concernées les classes `Class`, `Attribute`, `Reference` et `EnumLiteral` du métamodèle, sous le modèle édité : celles que `ElementNames` sait nommer.

### D295. Un texte suit tant qu'il est l'ancien nom

Le texte est comparé, langue par langue, à l'ancien nom exact. Pas de marque « généré » dans le fichier : elle changerait le format pour une information que la comparaison donne. Le cas ambigu, un texte écrit par l'utilisateur et égal au nom, se comporte comme un texte généré, ce qui est sans gravité.

### D296. Les libellés partent avec l'élément

`PendingDeletion` sépare, parmi les références trouvées, celles des `ElementLabel` : ces objets rejoignent la liste à supprimer, et la boîte les annonce par leur nombre. S'il ne reste pas d'autre référence, la boîte n'a que `Supprimer` et `Annuler`. Une source en lecture seule n'est pas touchée : ses libellés restent des références ordinaires.

### D297. Écarts calculés par une seule fonction

`label_sync::gaps` compare les éléments du modèle analysé aux libellés du document, par les objets et non par les noms : éléments sans libellé, libellés sans cible ou en double, textes que rien ne cite. Les textes inutilisés sont ceux qu'aucun objet ne désigne et qu'aucune contrainte n'a pour message : la règle de l'avertissement existant (`ConfigWarning::UnusedText`), relue sur les objets, car une configuration en erreur ne donne pas ses avertissements. Un libellé au nom ambigu n'est pas en trop : il a ses textes, et la validation le signale. La création d'un libellé, à un premier nom ou par la boîte, est la même fonction.

La boîte coche par groupe et non par ligne : pour un cas particulier, la table des libellés suffit.

### D298. Une action déclarée, citée par un bandeau du contenu en table

Rien n'est déduit hors de `app.json` : le bouton est une action de la fenêtre, `SyncLabels`, que l'application de design déclare et cite dans le `toolbar` du widget `ContentTable` de ses libellés. Le bandeau reprend `check_entries` et le dessin des menus (`Place::Toolbar`). Il n'accepte que des actions de la fenêtre : une ligne de contenu n'est pas la sélection d'une vue. Format 0.33.

*Alternative écartée* : un bouton d'office sur la liste des libellés, une règle cachée.

L'action est désactivée tant que le formulaire a une copie de travail : la transaction ferait abandonner le brouillon de la liste, comme pour un créateur (D290).

### D299. Textes à traduire en information

Le problème vient de la présentation, dans la vérification de la configuration : à l'ouverture d'une application ordinaire, un libellé manquant n'est signalé que s'il est montré, et cela ne change pas. La sévérité information ne fige pas l'aperçu et garde les erreurs en tête de la table des problèmes. Une ligne par libellé, qui cite toutes ses langues manquantes : une langue ajoutée n'en donne pas plusieurs par libellé.

Le message d'une contrainte sans texte est un avertissement, sur la contrainte, car c'est là qu'il se corrige, par le bouton `+`.

### D300. Gabarits suivis par leur lecteur

`ortelia-config` expose le renommage d'un nom dans un gabarit, à côté de sa lecture (`template::parse`) : les accolades doublées sont ainsi respectées, ce qu'un remplacement de texte ne ferait pas. La présentation cherche les sections de libellé qui citent un texte, et leur classe par l'analyse. Un texte partagé par une classe où le nom désigne une autre propriété n'est pas touché : le changer réparerait un usage et casserait l'autre, alors que l'erreur signalée laisse choisir. Les écritures sont des `FollowedPath`, dans la transaction du renommage.

### D301. Dessin

Boîte `egui::Modal`, comme les autres : cases, lignes dans une zone de défilement de hauteur bornée, boutons. API déjà employée par les boîtes existantes (egui 0.37), sans élément nouveau.

## Risks / Trade-offs

- [Le format change encore : les copies au format 0.32 ne s'ouvrent plus] → Règle du projet, sans migration avant la première version ; annoncé avec le changement.
- [Ajouter une langue donne une information par libellé] → Informations en dernier dans la table des problèmes, et utiles : c'est la liste de ce qui reste à traduire.
- [Supprimer un élément perd ses traductions] → Annoncé dans la boîte ; rien n'est écrit sur le disque avant Enregistrer.
- [Un modèle modifié pendant que « Libellés » a une saisie en cours] → Impossible par le formulaire, qui n'en montre qu'un à la fois ; une suppression depuis l'arbre suit la règle existante du contenu modifié ailleurs (D131).
