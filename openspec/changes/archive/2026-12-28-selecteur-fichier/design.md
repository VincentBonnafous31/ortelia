# Conception : choisir le fichier d'un champ

## Context

- Un descripteur de propriété cite un sélecteur par la clé `chooser`. Il y en a deux genres : `TreeChooser` (un arbre d'objets) et `ImageChooser` (les images d'un dossier). Une fois vérifiés, ils sont rangés par genre dans `Choosers`, et désignés par l'enum `CitedChooser`.
- La boîte de fichier du système existe : la présentation pose une `FileRequest`, avec un `Pending` qui dit à qui va la réponse, et l'interface l'ouvre par rfd 0.18.
- `written_path` (`view_config`) écrit déjà un chemin relatif à un dossier, ou absolu. `AppContext::folder_of` donne le dossier du fichier de la source qui tient un objet.
- Les réponses des deux boîtes de choix passent par `FormRef::answer_intents`, qui écrit dans la copie de travail du formulaire comme l'utilisateur.

## Goals / Non-Goals

**Goals :**
- Ne plus taper le chemin d'un fichier qui existe.
- Une brique déclarée, utilisable par toute application.

**Non-Goals :**
- Créer, copier ou lire le fichier choisi.
- Choisir un dossier ou plusieurs fichiers.

## Decisions

### Un troisième genre de sélecteur

```json
{ "_type_": "FileChooser", "id": "fichier-json", "extension": "json" }
```

Un descripteur le cite comme les autres : `{ "path": "file", "chooser": "fichier-json" }`. `ChooserDef`, `CitedChooser`, `FieldChooser` et `OpenField` gagnent chacun une variante ; le compilateur signale chaque `match` à compléter, comme une méthode abstraite ajoutée à une classe mère en Java.

*Alternative écartée :* un widget de champ (`FileField`). Il faudrait le répéter dans chaque formulaire, et un champ déduit du modèle ne l'aurait pas ; un descripteur vaut partout.

### Une seule extension, facultative

Le métamodèle n'a pas d'attribut à plusieurs valeurs : une liste d'extensions demanderait une classe de plus dans `app.model.json`, pour un besoin que rien ne montre encore. Sans extension, tous les fichiers se proposent. L'extension s'écrit sans point, comme dans `FileRequest`, et le nom du filtre en est déduit : pas de libellé à déclarer.

### Un attribut texte, jamais un identifiant

Un chemin contient un point, qu'un identifiant refuse. La vérification le dit à l'ouverture plutôt qu'au premier choix. Une référence est refusée aussi : contrairement à `ImageChooser`, ce sélecteur ne déclare aucun objet.

### Le dossier est celui de la source de l'objet

Les chemins de `app.json` partent de son dossier, ceux d'un fichier de données du sien : la règle est déjà celle des images. Pour un objet du document, c'est `folder_of` ; pour une ligne pas encore appliquée, le dossier de la branche qui la recevra (`folder_in`). Sans emplacement, un chemin relatif n'aurait pas de sens : le bouton est grisé.

La boîte s'ouvre dans le dossier du fichier déjà désigné, s'il existe, pour corriger un choix sans tout reparcourir.

### La réponse revient au champ, pas au document

`Pending::FieldFile` garde le dossier et le champ (`Opener`, celui des autres boîtes : vue, propriétaire, propriété et objet montré). À la réponse, si le formulaire montre encore cet objet, le chemin passe par `answer_field`, commune à toutes les boîtes : il entre dans la copie de travail, se voit dans le champ, et s'applique avec le reste. Le fichier n'est pas lu : la vérification de la configuration et l'aperçu le feront après Appliquer, avec leurs messages.

`written_path` quitte `view_config` pour `sources`, à côté des demandes de fichier : elle sert à présent à la configuration d'une vue, à l'import d'un modèle et aux champs.

### Le champ du modèle n'a pas de bouton

Dans la fenêtre de design, `model.file` désigne le modèle édité. Un autre fichier y est une erreur, et, tant que le modèle n'est pas créé, un fichier existant aussi. La boîte du système ne propose que des fichiers existants : chaque choix utile y serait refusé.

## Risks / Trade-offs

- **Fichier choisi hors du dossier de l'application** : son chemin absolu ne vaut que sur ce poste. C'est déjà le cas dans la configuration d'une vue ; le champ montre le chemin entier, donc cela se voit avant Appliquer.
- **Fichier déjà lu par une autre source** : la boîte ne le refuse pas, mais la vérification le signale après Appliquer, comme pour un chemin saisi.
- **Format 0.46 sans migration** : les exemples, les données de test et l'application de design sont convertis dans le même changement.
