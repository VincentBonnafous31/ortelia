# Proposition : vue des problèmes

## Why

Les problèmes de validation ne se voient aujourd'hui qu'objet par objet : la marque d'un nœud de l'arbre, le cadre d'un champ, le bandeau du formulaire, et une boîte qui en donne la liste sans permettre d'y aller. Dans un modèle de quelques dizaines de classes, l'utilisateur de l'éditeur doit déplier l'arbre en suivant les marques pour trouver un problème. Le mode design aura le même besoin, en bas de sa fenêtre, pour les erreurs du modèle et de la configuration.

C'est le troisième et dernier changement de l'incrément 15 de l'application 3 (`docs/feuille-de-route-annuaire-design.md`, « Le modèle compris pendant l'édition »). Il pose aussi des notions qui resserviront au mode design : un document calculé par Ortelia, à côté du document de l'application, et une vue qui montre ce document et désigne les objets de l'autre.

## What Changes

- **Document des problèmes** : un document dérivé, propre à Ortelia, à part du document de l'application, en lecture seule. Son modèle est intégré à Ortelia (`ortelia:problems` : une racine `Problems` et sa liste de `Problem`). Il a un objet par problème de validation de la révision courante, dans l'ordre des problèmes. Il est reconstruit à chaque révision et à chaque changement de langue. Il n'est ni une source, ni enregistré, ni validé, ni compté dans les modifications.
- **Une table montre ce document** : clé `"document": "ortelia:problems"` du widget `Table`, avec `"data": "/problems"`. Ses cinq colonnes, Sévérité, Message, Objet, Propriété et Emplacement, et leurs textes sont définis par Ortelia, en français et en anglais. Le tri, le filtre, l'ordre et la largeur des colonnes et l'état de session sont ceux de toute table, et le tri par sévérité suit la gravité. Cette table n'accepte ni `receive`, ni actions, ni jeu de présentations.
- **La sélection d'un problème désigne l'objet fautif** : la table envoie sur son canal les objets fautifs des problèmes sélectionnés, jamais les problèmes. Une reconstruction n'envoie rien. Un problème qui existe encore après la reconstruction reste sélectionné, reconnu par son objet, sa règle, ses propriétés et sa position. Un problème corrigé quitte la sélection sans rien envoyer.
- **Suivre la sélection dans un arbre** : clé facultative `"followSelection"` du widget `Tree`. L'arbre a alors en haut un bouton à bascule, « Suivre la sélection », dont la clé donne l'état initial. L'état choisi est gardé dans l'état de session. Quand le bouton est actif, l'arbre qui reçoit une sélection déplie les parents de chaque objet reçu, le sélectionne et défile jusqu'à lui. Un objet qu'il ne peut pas montrer est remplacé par son plus proche ancêtre montré. Quand le bouton est inactif, ou sans la clé, l'arbre se comporte comme aujourd'hui.
- **Formulaire, objet montré en ligne** : un formulaire qui reçoit un objet montré comme ligne d'un champ de contenu dans le formulaire de l'un de ses ancêtres montre cet ancêtre. Par exemple, une condition est montrée par sa contrainte, dont la ligne fautive est encadrée.
- **BREAKING** Format : `app.json` passe au format 0.23. Les exemples et les fichiers des tests suivent.
- **Éditeur de modèles** : la table des problèmes `problemes` occupe le bas de la fenêtre, sous l'arbre et le formulaire. L'arbre reçoit le canal `selection` et déclare `followSelection` actif.
- **Mesure** : le programme de mesure de la table donne le temps de la reconstruction du document des problèmes pour 100 000 problèmes.

## Capabilities

### New Capabilities

- `problems-view` : le document des problèmes (son modèle intégré, son contenu, sa reconstruction) et la table qui le montre (colonnes, textes, tri, envoi des objets fautifs, sélection gardée par identité, reconstruction silencieuse, performances).

### Modified Capabilities

- `app-config` : format 0.23 ; clé `document` du widget `Table` et ses restrictions ; clé `followSelection` du widget `Tree`.
- `config-schemas` : les clés `document` et `followSelection` dans le schéma de `app.json`.
- `tree-view` : bouton de suivi de la sélection ; réception d'une sélection qui déplie, sélectionne l'ancêtre montré et défile quand le suivi est actif ; défilement jusqu'à la ligne révélée.
- `table-view` : envoi de la sélection d'une table du document des problèmes (les objets fautifs, rien lors d'une reconstruction).
- `form-view` : objet reçu montré par l'ancêtre qui le montre en ligne d'un champ de contenu.
- `session-state` : état du suivi de la sélection d'un arbre enregistré et restauré.
- `model-editor` : disposition de l'éditeur avec la table des problèmes ; aller à l'objet fautif d'un clic.
- `ui-texts` : en-têtes des colonnes, textes des sévérités de la table des problèmes, nom du bouton de suivi.
- `ui-snapshots` : capture de l'éditeur avec la vue des problèmes.

## Impact

- `ortelia-model` : modèle intégré du document des problèmes (fichier inclus dans la crate, compilé une fois), à côté du métamodèle intégré.
- `ortelia-config` : clés `document` et `followSelection`, leurs vérifications, version `0.23` ; schéma (`cargo xtask gen-schemas`).
- `ortelia-presentation` : nouveau module du document des problèmes (construction, identité, reconstruction) ; table lue dans le document qu'elle désigne ; réception de l'arbre (suivi, dépliage, ancêtre montré, défilement) ; objet montré par le formulaire ; état de session des arbres ; textes de `ui.ftl` ; mesure dans `table-bench`.
- `ortelia-ui-egui` : bouton à bascule en haut de l'arbre et son icône, un SVG dessiné pour Ortelia ; la table des problèmes est dessinée par la table existante.
- Exemples : `examples/model-editor/app.json` (format 0.23, vue `problemes`, split vertical, `followSelection`) ; `examples/annuaire/app.json` (version seulement) ; `schemas/` régénérés ; captures de l'éditeur à refaire, puisque la fenêtre change.
- Documentation : `CLAUDE.md`, `docs/feuille-de-route-annuaire-design.md`, `docs/feuille-de-route.md` (la piste « Vue des problèmes » devient réalisée), `docs/architecture-couches.md`.

## Hors périmètre

- Colonnes et libellés de la table des problèmes configurés dans `app.json` : ils viendront avec l'incrément 18, quand les noms qualifiés (`ortelia.Problem`) existeront et que `app.json` sera décrit par un modèle. La présentation d'Ortelia deviendra alors un défaut remplaçable.
- Une icône de sévérité dans une cellule de table : la sévérité est un texte précédé de son symbole.
- Une table des problèmes qui reçoit une sélection, par exemple pour montrer les problèmes de l'objet sélectionné dans l'arbre.
- Le focus mis sur le champ fautif dans le formulaire.
- Les problèmes de la copie de travail non appliquée : la vue montre ceux de la révision courante, comme la barre d'état.
- Les avertissements de la configuration dans la vue.
- Le regroupement par sévérité.
- La vue dans l'annuaire, qui ne change pas.
- Plusieurs documents déclarés dans `app.json` : ils viendront avec la vue des sources ou l'incrément 18.
- La boîte « Problèmes de validation » et le bouton de la barre d'état restent tels quels.

## Fini quand

Les critères de l'incrément 15 sont servis par `compilation-tolerante` et `comparaisons-typees`. Pour ce changement, dans l'éditeur de modèles :
- un clic sur le problème d'un attribut d'une classe repliée dans l'arbre la déplie et sélectionne l'attribut, et le formulaire le montre, son champ encadré ;
- un problème d'une condition sélectionne sa contrainte dans l'arbre comme dans le formulaire, et sa ligne y est encadrée ;
- corriger le problème et appliquer le fait disparaître de la table, sans vider le formulaire ni l'arbre ;
- changer de langue traduit les messages et garde la sélection ;
- le bouton « Suivre la sélection » inactif, l'arbre ne déplie plus rien ;
- la table se trie et se filtre, et sa disposition est gardée dans `app.session.json`.
