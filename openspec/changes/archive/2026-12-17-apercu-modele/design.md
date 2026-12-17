# Conception : aperçu du modèle

## Context

- `AppState` tient l'application de design dans `DesignSession` (D201). À chaque révision de son document, `ValidationState` compile déjà les modèles édités par `analyze_with` : modèle partiel, problèmes situés, et classe compilée de chaque objet `Class` (`Analysis::class_of_object`).
- Un `Store` est lié à un `Arc<Model>` : classes, attributs et références y sont des indices. Changer de modèle demande donc un nouveau `Store`.
- `AppContext::open_with` lit `app.json`, charge le modèle, vérifie (`AppFile::check`), crée le squelette et lit les sources. L'`AppFile` n'est pas gardé.
- `AppState::opened` construit les vues depuis un `AppContext` ; `session()` et `restore()` savent déjà reprendre les tables, les splits et le suivi par leurs noms.
- Recharger le modèle donne des objets neufs dans l'éditeur (`Edit::replace`) : les identités d'avant ne valent plus.

## Goals / Non-Goals

**Goals:**
- Une conversion de document à document, sans JSON, testable dans `ortelia-model`.
- Un seul chemin de construction des vues : celui de l'ouverture.

**Non-Goals:**
- Reconstruire seulement ce qui change : la reconstruction est complète.
- Garder l'identifiant (`ObjectId`) des objets de l'application d'une reconstruction à l'autre.

## Decisions

### D208. Le modèle de l'aperçu est celui de l'analyse

L'aperçu prend `Analysis::model` quand le document de design n'a aucun problème de sévérité erreur. Sans erreur, aucun élément n'a été écarté de l'analyse : le modèle partiel est complet, racine et imports, avec les vrais périmètres. Un avertissement ne fige pas l'aperçu.

*Écarté :* recompiler par `Model::load_from` avec un lecteur en mémoire. Ce serait une seconde compilation par modification, sans lien avec les objets de l'éditeur.

### D209. Identité des éléments (`ortelia-model`, module `analysis`)

L'analyse donne, à côté du modèle, `ModelElements` : pour chaque classe, attribut, référence, énuméré et littéral compilé, l'`ObjectId` de sa déclaration. Les `Origins` de la conversion les ont déjà, aux mêmes positions que les déclarations. Un modèle intégré hors du document n'a pas d'objet.

`ElementMap` associe les éléments d'un ancien modèle à ceux du nouveau :
1. par le même `ObjectId`, si les deux côtés en ont un ;
2. pour ceux qui restent des deux côtés, par le nom : nom complet d'une classe ou d'un énuméré, nom d'une propriété parmi celles de la classe correspondante (héritées comprises), nom d'un littéral dans son énuméré.

Le modèle lu à l'ouverture de l'application n'a pas d'objets de l'éditeur : à l'entrée en mode design, il est associé par les noms à l'analyse de l'éditeur, qui vient de lire le même fichier.

Après un rechargement, les anciens objets ont disparu. La correspondance est alors composée : de l'état de référence au modèle du fichier par identité (avec les objets d'avant le rechargement), puis de celui-ci au modèle rechargé par les noms. Un attribut renommé, non enregistré, puis défait par Recharger garde ainsi ses valeurs.

### D210. Conversion de document à document (`ortelia-model`, module `convert`)

`convert(&Document, &Arc<Model>, &ElementMap, revision) -> Converted { document, objects, lost }` :
- parcourt l'ancien document dans son ordre, crée chaque objet, copie les valeurs de même type et convertit les autres par leur texte canonique et `parse_canonical` ;
- pose les liens dans une seconde passe, par la table `objects` (ancien `ObjectId` vers nouveau), une cible pouvant venir après l'objet qui la désigne ; un lien non résolu garde son identifiant ;
- compte dans `lost` les valeurs, objets et liens absents.

Le document commence à une révision supérieure à la précédente (`Document::starting_at`) : tout ce qui se souvient d'une révision voit un contenu neuf. Son journal est vide.

*Écarté :* l'aller-retour JSON de la feuille de route. Il suit les noms, donc perd les valeurs d'un élément renommé, et coûte une écriture et une lecture.

### D211. Reconstruction du contexte (`ortelia-service`)

`AppContext` garde son `AppFile`. `AppContext::rebuild(&self, modèle, carte) -> Result<Rebuilt, Vec<ConfigError>>`, appelée sur l'état de référence, vérifie l'`AppFile` contre le nouveau modèle, convertit, complète le squelette et reprend les sources (emplacement, état, lecture seule) avec leurs cibles dans le nouveau document. Elle prend `&self` : en cas d'erreur, rien n'a changé. Les icônes sont partagées (`Arc`) et `app.json` n'est pas relu.

`SourceStatus::Loaded` gagne deux drapeaux, car le journal neuf ne dit plus rien du passé :
- `edited` : la source était modifiée par l'utilisateur avant la conversion ;
- `rewritten` : ce qui serait écrit diffère de ce que contient le fichier. La reconstruction compare l'empreinte de la forme écrite de la branche à celle du fichier, calculée une fois et gardée d'une conversion à l'autre. La conversion n'a donc pas à savoir ce qui change l'écriture (nom d'une propriété, `_type_`, nom écrit d'une cible), et un renommage défait rend la source non modifiée sans cas particulier. « Le modèle seul » n'en demande pas non plus : le fichier diffère toujours.

`is_source_modified` les compte en plus des transactions ; l'enregistrement et la lecture les remettent à faux.

*Écarté :* une liste des objets réécrits, donnée par `convert`. Elle refaisait les règles de l'écriture, et demandait de changer `rewritten` en `edited` après « Le modèle seul ».

### D212. État de référence (`ortelia-presentation`, module `preview`)

`AppState` tient un `Preview`, à côté de `DesignSession` et non dedans : à la sortie du mode design, la dernière conversion peut devoir attendre la fin d'une saisie dans la fenêtre principale. Il a :
- `reference` : le contexte d'où part chaque conversion, avec ses éléments ; `None` tant que c'est celui de l'application, donc aucun second document avant la première conversion ;
- `saved` : le modèle du fichier et ses éléments, pris à l'entrée, puis à chaque enregistrement et rechargement du modèle ;
- `elements` et `files` : les éléments et les déclarations du modèle que suit l'application ;
- la révision des données à la dernière conversion.

Avant de convertir, si la révision des données a changé depuis la dernière conversion, l'application courante devient la référence. Un enregistrement des données fait de même : leur fichier n'a plus les valeurs absentes. Le contexte est déplacé (`std::mem::replace`), jamais copié ; en Java, on garderait de même une référence vers l'ancien objet au lieu de le laisser au ramasse-miettes.

### D213. Quand reconstruire

`AppState::dispatch` finit par `refresh_preview()` : rien à faire si la révision du document de design est celle du dernier essai. Sinon, si la fenêtre principale est occupée (boîte, demande de fichier ou copie de formulaire modifiée), l'aperçu reste en attente ; l'intention qui la libère passe par le même point. Un essai raté est retenu avec ses raisons (`Stale::Model(nombre)` ou `Stale::App(Vec<ConfigError>)`) et n'est pas refait pour la même révision.

### D214. Vues reconstruites

La reconstruction passe par `AppState::opened`, puis par `restore` de l'état de session courant, comme à l'ouverture. La sélection, le pliage et l'objet montré par un formulaire, qui ne sont pas dans l'état de session, sont repris par la table `objects`. Les autres champs d'`AppState` (session de design, taille de la fenêtre, fichier de session) sont gardés. Les tuiles d'egui ne sont pas reconstruites : `app.json` ne change pas, donc la disposition non plus.

### D215. Enregistrement cohérent

« L'application suit le modèle du fichier » se décide en comparant les déclarations (`ModelFile`) des deux modèles, non leurs révisions : un changement défait ne demande rien.
- Enregistrer de la fenêtre de design : boîte si une source est `rewritten` et que l'aperçu n'est pas figé. Figé, les données ne suivent pas le modèle écrit : il est écrit sans question, l'indicateur disant déjà le désaccord.
- Toute écriture des données par la fenêtre principale (Enregistrer, les actions Enregistrer et Enregistrer sous d'une source, la réponse Enregistrer avant d'ouvrir un autre fichier) : boîte si l'application ne suit pas le modèle du fichier ; refus si l'aperçu est figé de plus, ou si une saisie non appliquée retarde la reconstruction : l'écriture donnerait des données d'un modèle ni enregistré, ni montré dans l'éditeur. La boîte demande alors d'appliquer ou d'annuler la saisie. L'écriture retenue (`SaveStep`) reprend après la réponse.
- « Les deux » écrit le modèle, puis les sources ; un échec du modèle arrête la suite.

Les boîtes sont de nouveaux `DialogKind`, dans l'état de la fenêtre qui enregistre. La décision est prise par l'application, qui voit les deux états : elle examine `Intent::Design(Save)` avant de la passer.

### D216. Sortie et fermeture

- **Sortie, modèle abandonné :** dernière conversion, de l'état de référence vers `saved`, puis libération de l'aperçu. `app.json` était valide contre ce modèle à l'entrée ; s'il ne l'est plus, parce qu'un modèle qu'il ne suit pas a été enregistré entre-temps, l'application garde son dernier état valide, et un avertissement le dit.
- **Fermeture, modèle abandonné :** la question des données ne compte pas ce qui vient du seul modèle abandonné. Pour le savoir, une conversion d'essai vers `saved` est faite à part, et ses sources modifiées sont celles qui comptent. Elle ne remplace l'application qu'à la réponse Enregistrer : Annuler doit rendre les deux fenêtres telles quelles (D204).

### D217. Indicateurs et textes

La barre d'état reçoit un bouton « Aperçu non à jour » dans les deux fenêtres, et le nombre de valeurs absentes dans la principale. La présentation les donne (`AppState::preview_stale()`, `AppState::preview_lost()`) ; l'interface les dessine comme les boutons existants. Les erreurs d'`app.json` ont déjà leurs messages (`config.ftl`) ; les nouveaux textes vont dans `ui.ftl`.

## Risks / Trade-offs

- [Mémoire doublée en mode design sur un gros fichier] → second document créé seulement à la première conversion, libéré à la sortie.
- [Reconstruction sensible sur 100 000 objets] → mesurée par `table-bench` ; si le seuil de 500 ms n'est pas tenu, l'écart est rapporté avant tout changement de méthode.
- [Un `ObjectId` de l'ancien document gardé après une reconstruction désignerait un autre objet] → toutes les vues viennent de `opened`, et la reconstruction attend la fin des boîtes ; un test reconstruit avec chaque genre de vue et de sélection.
- [Valeurs définitivement absentes en mémoire si l'on modifie les données après une suppression] → leur nombre est affiché avant ; le fichier les garde tant que les données ne sont pas enregistrées.
- [Renommer un élément cité par `app.json` fige l'aperçu] → raison affichée ; le suivi du renommage est l'objet de l'incrément 19.
- [Enregistrer un modèle qu'`app.json` ne suit plus rend l'application impossible à rouvrir] → l'indicateur le montre avant l'enregistrement, qui n'est pas empêché : `app.json` se corrige encore à la main.
