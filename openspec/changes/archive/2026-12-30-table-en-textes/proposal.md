# Une table avec fiche montre des textes

## Why

Dans un formulaire, les cellules d'une table sont toujours des champs de saisie. Quand la table a une fiche, un clic sur une ligne ouvre donc une liste de choix ou commence une saisie, alors que l'on voulait seulement voir la fiche. Le défaut est le plus gênant quand la table n'a qu'une colonne, comme les règles d'un style : il ne reste presque aucun endroit où cliquer. C'est le premier sujet du thème « Ergonomie » de la feuille de route.

## What Changes

- **Une table avec fiche est en textes** : ses cellules montrent les valeurs comme une vue table, avec l'alignement, l'icône et la valeur masquée de leur colonne. Un clic sélectionne la ligne, et rien ne s'ouvre.
- **Tout se modifie dans la fiche**, qui montre alors le formulaire complet de l'objet, et non plus seulement ce que la table ne montre pas.
- **Clavier** : la table prend le focus en un seul arrêt, les flèches changent de ligne, et Tab mène à la fiche. Une ligne ajoutée donne le focus au premier champ de sa fiche.
- **Option `editInTable`** du widget `ContentWithForm`, `false` par défaut : les cellules restent modifiables sur place, comme aujourd'hui.
- **Une table sans fiche ne change pas** : elle se modifie sur place.
- **BREAKING** `app.json` au format 0.58, sans migration : une table avec fiche passe en textes, sauf si elle déclare `editInTable`.
- **Fenêtre de design** :
  - les actions, les colonnes d'une table, les filtres préparés, les règles d'un style et le comportement des champs passent en textes ;
  - les libellés et les présentations gardent leurs cellules modifiables ;
  - la fiche d'une règle de style se place à droite de la table ;
  - dans la section icône, « Attribut de l'image » devient « Image lue dans l'attribut » et passe en dernier.

Fini quand : en mode design, on clique une règle de style après l'autre et chaque fiche se montre à droite sans qu'aucune liste ne s'ouvre ; on change le style dans la fiche et la table le montre aussitôt ; les libellés se tapent toujours dans leur table.

Hors périmètre :

- déplacer, filtrer ou choisir les colonnes d'une table de formulaire ;
- ouvrir un champ de la fiche par un double-clic dans une cellule ;
- une table sans fiche en lecture seule ;
- le premier clic sur une liste de choix d'une table sans fiche, qui l'ouvre toujours.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `form-contents` : table en textes, clavier, ligne ajoutée, fiche complète.
- `app-config` : clé `editInTable`, version du format.
- `config-schemas` : clé `editInTable`.
- `action-editor` : une action se règle dans sa fiche.
- `configuration-editor` : fiche complète d'une colonne.
- `presentation-editor` : fiche des règles de style à droite, case « Table modifiable sur place », section icône, tables en textes ou modifiables.
- `label-editor` : table des libellés déclarée modifiable sur place.

## Impact

`ortelia-config` (clé, version, schéma, modèle de la configuration), `ortelia-service` (application de design), `ortelia-presentation` (valeur d'une cellule, fiche complète, ligne ajoutée), `ortelia-ui-egui` (dessin des textes, clavier). Fichiers `app.json` des exemples et des essais au format 0.58. Captures d'image des formulaires à mettre à jour. Guide, architecture, conventions egui, historique et feuille de route. Aucune bibliothèque de plus.
