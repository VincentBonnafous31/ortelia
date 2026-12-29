# Colonnes au choix de l'utilisateur

## Why

Une table montre les colonnes que le concepteur a choisies, et rien d'autre : pour voir la latitude d'une station, il faut passer en mode design. À l'inverse, rien ne permet au concepteur d'interdire un geste, comme le tri d'une liste qui n'a de sens que dans son ordre. Thème « Table » de la feuille de route, premier sujet.

## What Changes

- Un clic droit sur un en-tête d'une vue table ouvre la liste de ses colonnes, chacune avec une case, puis « Rétablir les colonnes ». Y sont les colonnes de la section table, puis les autres propriétés des classes de la liste.
- Une colonne peut être masquée au départ (`hidden`) : elle a sa largeur et son format, et l'utilisateur la montre s'il en a besoin. Une colonne masquée ne compte pas dans le filtre.
- La section table a cinq options de plus : `sortable`, `resizable`, `movable` et `keepSettings`, vraies par défaut, et `columnChoice`, fausse par défaut. Ce qu'une table ne permet pas n'est pas repris de l'état de session.
- L'état de session garde les colonnes montrées et masquées. `app.json` n'est pas modifié.
- Une table de formulaire suit `sortable`, `resizable` et `hidden` ; une propriété masquée y passe dans la fiche de la ligne.
- En mode design, la section table montre ses neuf cases sur trois lignes, et la table des colonnes une case « Masquée ».
- **BREAKING** : le format d'`app.json` devient 0.54, sans migration ; changer `formatVersion` suffit.

Fini quand : dans l'exemple `reseau-meteo`, un utilisateur montre la latitude des stations sans le mode design, et la retrouve à l'ouverture suivante.

Hors périmètre : choisir, déplacer et garder les colonnes d'une table de formulaire, dont les colonnes sont des champs de saisie ; une colonne lue sur le parent (sujet « Listes rassemblées ») ; l'aspect des lignes (sujet « Styles »).

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : options et colonne masquée de la section table, version du format.
- `config-schemas` : les mêmes clés dans le schéma et dans le modèle de la configuration.
- `table-view` : choix des colonnes, colonnes masquées, gestes permis.
- `layout-editor` : en mode design, l'en-tête d'une table garde le menu de ses colonnes.
- `form-contents` : tri et largeurs permis, colonnes masquées.
- `session-state` : colonnes montrées, réglages non gardés.
- `configuration-preview` : colonnes montrées parmi les réglages de l'utilisateur.
- `configuration-editor` : case « Masquée » d'une colonne.
- `presentation-editor` : cases des nouvelles options.

## Impact

`ortelia-model` (modèle `ortelia:app`), `ortelia-config` (section table, vérification, schéma), `ortelia-service` (application de design), `ortelia-presentation` (vue table, état de session, contenu en table, textes), `ortelia-ui-egui` (menu des colonnes, gestes), exemples, données de test, guide.
