# Proposition : validation intégrée

## Why

Rien ne signale aujourd'hui une donnée invalide en cours de session. Dans l'annuaire, Ctrl+N crée une personne sans `nom`, attribut obligatoire, sans qu'aucun signe n'apparaisse. Dans l'éditeur de modèles, un nom de classe qui ne respecte pas le motif `Identifier`, une référence obligatoire vidée par une suppression, ou deux types de même nom passent inaperçus. On ne découvre le problème qu'en ouvrant l'application qui utilise le modèle, et l'ouverture échoue. Les seuls diagnostics existants (attribut obligatoire absent, référence introuvable ou ambiguë) sont calculés à la lecture puis figés dans la barre des avertissements : ils y restent après leur correction, et ceux qui apparaissent en session n'y entrent jamais.

Ce changement est le premier des deux de l'**incrément 11** de `docs/feuille-de-route-editeur-modeles.md` (« Validation et contraintes »). Le second, `contraintes`, ajoutera les contraintes déclarées dans le modèle, écrites avec les conditions structurées étendues, évaluées et montrées par le mécanisme posé ici. Critère « Fini quand » de l'incrément : *dans l'éditeur, un nom invalide, une référence obligatoire vidée par une suppression, une classe super-classe d'elle-même et une borne inférieure supérieure à la borne supérieure s'affichent sur l'objet fautif, avec leur sévérité*. Ce changement en remplit les deux premiers points ; les deux derniers sont des contraintes du métamodèle, qui viendront avec `contraintes`.

## What Changes

- **Règles intégrées**, déduites du modèle et valables pour toute application, de sévérité `ERROR` :
  - valeur obligatoire absente : un attribut de borne inférieure 1 sans valeur, une référence (contenante ou non) qui a moins d'éléments que sa borne inférieure ;
  - valeur hors des limites de son type de donnée : motif (`pattern`), `min`, `max`, `minLength`, `maxLength`, ceux du type de l'attribut et des types dont il dérive ;
  - identifiant en double : la même valeur d'attribut identifiant portée par plusieurs objets qu'une même référence non contenante peut désigner (les candidats de la résolution) ;
  - référence non contenante non résolue.
- **Facettes des types de donnée compilées** : aujourd'hui lues puis perdues (un attribut de type `Identifier` est compilé comme un `String`), elles sont gardées par attribut, et le motif est compilé une fois. Un motif invalide est une erreur du modèle. Le stockage ne change pas : un attribut de type dérivé reste stocké comme son type de base.
- **Problème** : un objet, une propriété, une position dans une liste (pour une référence multiple), le genre de règle, sa sévérité (l'énuméré `Severity` du métamodèle : `ERROR`, `WARNING`, `INFO`), et un message par identifiant et paramètres, rendu dans la langue courante. Les problèmes sont rangés dans l'ordre du document. Cette forme est choisie pour la vue des problèmes à venir.
- **Validation à chaque révision** : la présentation valide le document à l'ouverture, puis chaque fois que sa révision change (Appliquer, création, suppression, intégration). Les règles propres à un objet (valeur obligatoire, facettes) passent aussi sur la **copie de travail** du formulaire, telle qu'Appliquer l'écrirait : le cadre d'un champ dit ce que l'utilisateur vient de saisir.
- **Une seule source des problèmes** : la lecture ne produit plus de diagnostic pour un attribut obligatoire absent, ni la résolution pour une référence introuvable ou ambiguë. Ces cas sont des problèmes de validation, à jour après leur correction. Une référence ambiguë est signalée par l'identifiant en double, sur les objets qui le portent, et par la référence non résolue.
- **Nouvelle résolution des références** : à la fin de chaque transaction qui laisse des références non résolues, le Document les résout de nouveau, hors du journal, comme à l'ouverture. Une cible créée, recréée ou renommée est ainsi désignée sans rouvrir l'application. Rien n'est fait quand il n'en reste aucune.
- **Affichage** :
  - **barre d'état** : le nombre d'erreurs de validation, à côté du nombre d'avertissements de la configuration ; un clic ouvre la boîte « Erreurs de validation », qui liste les problèmes : libellé de l'objet (celui de sa classe s'il est vide), libellé de la propriété, message. Au plus 100 lignes, puis le nombre des autres ;
  - **bandeau du formulaire** : une ligne donne le nombre de problèmes de l'objet montré, leur liste en infobulle ; l'icône du bandeau porte une marque d'erreur ;
  - **champ en erreur** : encadré de la couleur de sa sévérité (rouge pour une erreur), son problème en infobulle ;
  - **arbre** : une marque d'erreur, icône propre à Ortelia peinte dans le coin bas gauche de l'icône de l'objet, signale l'objet fautif et remonte à ses ancêtres, nœuds repliés compris : l'arbre guide jusqu'à l'objet.
- **Jamais bloquant** : Appliquer et Enregistrer restent permis avec des problèmes, sans boîte de confirmation. Un texte illisible dans un champ (lettres dans un nombre) reste abandonné au départ du champ, comme aujourd'hui.
- **Mesure** : le programme de mesure de la table donne le temps de la validation de 100 000 personnes.
- **Textes** : messages des règles (catalogue `data.ftl`), compteur de la barre, titre de la boîte, ligne du bandeau, en français et en anglais ; les messages des trois anciens diagnostics sont retirés.
- **Captures** : nouvelle capture `model_editor_validation`, l'éditeur avec une classe au nom invalide (marque dans l'arbre jusqu'à la racine, bandeau, champ encadré).
- **Documents** : `CLAUDE.md`, `docs/architecture-couches.md` (validation, nouvelle résolution), `docs/feuille-de-route-editeur-modeles.md` (avancement de l'incrément 11).

### Hors périmètre

- **Contraintes déclarées dans le modèle** et conditions étendues (comparaison de deux attributs, chemins, unicité dans une liste, cycle) : changement `contraintes`. Une classe super-classe d'elle-même et une borne inférieure supérieure à la borne supérieure ne sont donc pas encore signalées.
- **Vue des problèmes** (une table des problèmes) et **sélection de l'objet fautif** depuis la boîte : piste de `docs/feuille-de-route.md`, qui demande plusieurs documents et des références entre documents.
- **Marque d'avertissement et d'information** : aucune règle intégrée n'a ces sévérités ; leurs icônes viendront avec les contraintes.
- **Marque dans la table** : la table n'a pas de colonne d'icône.
- **Validation incrémentale** : tout le document est validé à chaque révision ; la mesure dira si c'est nécessaire.
- **Valeurs par défaut** d'un objet créé (`defaultValue`) : incrément 12. Une classe créée dans l'éditeur est donc en erreur jusqu'à ce qu'on la nomme.
- **Unicité d'un nom dans son conteneur** (littéraux d'un énuméré, classes d'un package) : contrainte du métamodèle, changement `contraintes`. L'identifiant en double ne porte que sur les candidats d'une référence non contenante.

## Capabilities

### New Capabilities

- `validation` : règles intégrées, forme d'un problème, validation du document à chaque révision et de la copie de travail, jamais bloquante, performances.

### Modified Capabilities

- `metamodel` : facettes des types de donnée gardées par attribut, motif invalide refusé à la compilation.
- `data-loading` : un attribut obligatoire absent ne donne plus de diagnostic à la lecture.
- `object-references` : la résolution ne donne plus de diagnostic ; nouvelle résolution à la fin de chaque transaction ; identifiants absents du journal.
- `app-context` : une source chargée n'a plus de diagnostics.
- `data-saving` : une source aux données invalides est écrite telle quelle, ses problèmes restent signalés par la validation.
- `app-launch` : barre d'état avec le nombre d'erreurs de validation et leur boîte.
- `form-view` : ligne des problèmes et marque dans le bandeau, champ en erreur encadré.
- `tree-view` : marque d'erreur d'un nœud, remontée aux ancêtres.
- `ui-texts` : textes de la barre, de la boîte, du bandeau.
- `error-messages` : messages des règles de validation, à la place des diagnostics de lecture.
- `storage-benchmark` : application générée ouverte sans problème de validation.
- `model-editor` : nom invalide et référence obligatoire vidée signalés dans l'éditeur.
- `ui-snapshots` : capture de l'éditeur avec un problème de validation.

## Impact

- `ortelia-model` : facettes compilées (dépendance `regex`), module `validation` (règles, `Problem`, validation d'un document et d'un objet), compteur des références non résolues et nouvelle résolution à la fin d'une transaction, diagnostics de lecture et de résolution retirés.
- `ortelia-service` : plus de diagnostics dans l'état d'une source, ni de journalisation des références non résolues comme diagnostics (compteurs gardés).
- `ortelia-presentation` : cache de validation par révision, problèmes de la copie de travail, view-models de la barre, du bandeau, des champs et de l'arbre, messages Fluent, mesure dans `table-bench`.
- `ortelia-ui-egui` : compteur et boîte de la barre, ligne du bandeau, cadre d'un champ, marque d'erreur peinte sur une icône, icône d'erreur incluse dans l'exécutable, capture.
- Aucun changement de format : `app.json` reste au format 0.14, les fichiers de modèle au format 0.3.
