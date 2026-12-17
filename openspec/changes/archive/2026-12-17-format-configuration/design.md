# Conception : format de la configuration

## Context

- `AppFile` (`ortelia-config`, `app.rs`) est lu par serde, puis vérifié contre le modèle par `AppFile::check`, qui rend un `CheckedApp` ou toutes les erreurs. La version est lue d'abord : un fichier 0.26 est refusé pour sa version, pas pour une clé.
- Les libellés sont une table de textes : `Labels` (langue, puis clé). `LabelLookup` (`ortelia-presentation`) fabrique des clés (`format!("{classe}.{attribut}")`), sous chaque nom qui désigne la classe, et remonte les classes mères.
- `CheckedApp::root` est un `ClassId`, lu à trois endroits hors de la vérification : création du document, conversion de l'aperçu, boîte de choix. `Document` crée toujours une racine, mais le `Store`, la validation et l'analyse acceptent déjà de ne pas en avoir.
- `AppContext::model_file()` est `None` pour un modèle racine réservé : le mode design est alors grisé.
- L'état de référence du mode design repasse par `AppFile::check` à chaque modification du modèle : la résolution des libellés y est refaite.
- Le métamodèle a les dix classes de condition en commun avec `app.json`, qui les partagera avec lui. Parmi les autres `_type_` du format, `Separator` est le seul nom porté par deux objets.

## Goals / Non-Goals

**Goals:**
- Un format dont chaque partie est une contenance, une référence par nom ou un attribut simple, sans autre changement de sens.
- Des noms résolus une fois, à la vérification.

**Non-Goals:**
- Préparer la lecture de `app.json` comme données : `modele-configuration`.
- Garder un chemin de lecture de l'ancien format.

## Decisions

### D218. Deux genres de libellé (`ortelia-config`, `app.rs`)

`labels` est une liste de `LabelItem`, énumération serde étiquetée par `_type_`, comme `Content` :

```json
"labels": [
  { "_type_": "ElementLabel", "element": "Personne.nom",
    "texts": [ { "lang": "fr", "text": "Nom" }, { "lang": "en", "text": "Last name" } ] },
  { "_type_": "TextLabel", "key": "action-ajouter-personne",
    "texts": [ { "lang": "fr", "text": "Ajouter une personne" }, { "lang": "en", "text": "Add a person" } ] }
]
```

Dans `app.model.json`, `element` sera une référence vers un élément du modèle, et chaque clé citée (`title`, `label`, `text`) une référence vers un `TextLabel`. Un identifiant désigné par une référence ne peut pas contenir de point (`qualified-names`), d'où le refus du point dans `key`.

*Écarté :*
- *un seul genre à clé libre* : la clé `Personne.nom` contient un point, et rien ne relie le libellé à l'attribut ;
- *les libellés dans les fichiers de modèle* : un modèle sert à plusieurs applications, qui nomment ses éléments autrement et n'ont pas les mêmes langues.

### D219. Un élément est résolu une fois, à la vérification

`ElementNames::new(modèle)` (`ortelia-model`, module `elements`) range les classes, les propriétés qu'elles déclarent et les littéraux dans un `NameIndex`, et `ElementNames::find(nom)` y applique la règle des noms qualifiés. La vérification le construit, puis le jette : le modèle ne garde pas un index de plus. L'énumération `Element` du module `elements`, privée aujourd'hui, devient publique.

`Labels` a deux tables par langue : `HashMap<String, String>` pour les textes, et `HashMap<(Element, Option<ClassId>), String>` pour les éléments. `LabelLookup` cherche un attribut montré avec une classe en remontant de cette classe à celle qui le déclare, dont la clé a `None`. Il ne compose plus de nom, donc un modèle qui a des classes homonymes ne demande plus d'essayer chaque nom : `designating_class_names` et `designating_enum_names`, qui ne servaient qu'à cela, sont retirées. Deux noms du même élément deviennent un doublon signalé.

La règle accepte `nom` seul s'il n'y a qu'une propriété de ce nom. C'est voulu : `app.model.json` résoudra `element` par cette même règle, et les deux lectures doivent s'accorder.

*Écarté :* exiger `Classe.propriété`. Ce serait une seconde règle de nommage.

### D220. Un libellé d'élément faux est un avertissement, un texte faux une erreur

Un `ElementLabel` qui ne désigne rien n'empêche pas l'ouverture, comme aujourd'hui : renommer une classe en mode design ne doit pas figer l'aperçu pour un libellé. Un second libellé du même élément est ignoré de même : supprimer une classe homonyme peut suffire à le faire naître. Une clé de texte en double, une langue non déclarée ou un point dans une clé restent des erreurs : elles ne dépendent pas du modèle.

Un avertissement par libellé remplace un avertissement par clé et par langue. Une langue non déclarée est signalée une fois, sinon retirer une langue donnerait une erreur par libellé.

### D221. Le poids est porté par l'enfant

`ViewDef` et `SplitDef` ont `weight: Option<f64>`. La vérification rend comme avant une liste complète dans `CheckedSplit::weights` : la présentation et l'interface ne changent pas.

Un enfant sans poids reçoit la moyenne des poids déclarés. Une vue ajoutée à un split `20 / 80` en mode design a ainsi une part visible. Avec un poids de 1 par défaut, elle en aurait un centième ; avec une erreur, l'aperçu serait figé jusqu'à ce que le poids soit donné. Le poids du contenu de la fenêtre est sans effet, et non refusé : une vue déplacée garde le sien.

### D222. `MenuSeparator` dans les menus

`_type_` se résout parmi toutes les classes d'un modèle, sans tenir compte du type déclaré de la référence. Renommer l'un des deux suffit : celui d'un formulaire garde son nom.

*Écarté :* restreindre la résolution de `_type_` aux sous-classes du type attendu. Cela changerait la règle des données pour un seul cas.

### D223. Sans modèle : un modèle vide et un document sans racine

- `AppFile::model` est `Option<ModelSection>`, `ModelSection::root` `Option<String>`, `CheckedApp::root` `Option<ClassId>`.
- Sans `model`, le service compile un modèle sans fichier (`Model::empty()`), et `model_file()` est `None` : le mode design est grisé par la règle qui existe.
- `Document::without_root(modèle)` crée un document sans objet. `Document::root()` garde sa signature : une source, une vue de données ou une action de création l'appelle, et la vérification les refuse sans racine. Les appels qui n'ont pas cette garantie passent par `store().root()`, déjà facultatif.
- `convert`, appelé par `AppContext::rebuild`, reçoit cette racine facultative : sans elle, il rend un document sans objet, à la révision demandée.

*Écarté :*
- *un modèle intégré avec une classe racine vide* : une application au modèle sans racine aurait un document d'un autre modèle que le sien ;
- *`Document::root() -> Option<ObjectId>`* : chaque appelant traiterait un cas que la vérification exclut.

### D224. Une erreur par déclaration qui demande un modèle ou une racine

Avant la vérification, une passe sur l'`AppFile` relève les déclarations qui ont besoin d'un modèle ou d'une racine absents : `ConfigError::NoModel` et `ConfigError::NoRoot`, avec le genre de la déclaration (source, présentation, sélecteur, action, vue) et son nom. Sans modèle, la vérification rend ces erreurs seules : chaque nom de classe en donnerait une autre, qui ne dirait pas la cause. Sans racine, elle continue, les cibles et les chemins étant déjà sautés quand la racine est inconnue.

### D225. Fenêtre sans contenu

`WindowDef::content` et `CheckedWindow::content` sont facultatifs. `AppState::content()` rend `MainContent::Nothing`, qui existe pour une application qui ne s'ouvre pas et ne dessine rien ; la barre de menus, la barre d'état et les raccourcis de la fenêtre ne dépendent pas de lui. La disposition de `OpenedApp` est une `WindowLayout`, qui tient l'arbre ou rien et donne ses vues par des méthodes (`views()`, `view(id)`…), pour que ses appelants ne traitent pas l'absence un à un.

*Écarté :* remplacer un contenu absent par une vue `Empty` cachée. Elle aurait un identifiant que `app.json` ne déclare pas.

### D226. Clés renommées

Chaque point d'une clé libre devient un tiret (`menu.fichier`, `menu-fichier`), et `Personne.identite` devient `personne-identite`. Les messages des contraintes du métamodèle changent de même. Le format des modèles ne change pas : un modèle peut citer une clé à point, qui n'aura simplement pas de texte.

Les deux `app.json` sont convertis par un script jetable, hors du dépôt, puis relus ; l'ordre de leurs libellés est gardé.

## Risks / Trade-offs

- **Beaucoup de configurations dans les tests** : environ 210 clés et 25 fichiers → chaque partie du format est changée à part, tests au vert à chaque étape ; un test compare avant et après les textes montrés par les deux applications.
- **Textes montrés changés sans qu'un test le voie** → les captures d'images ne doivent pas bouger, et un test vérifie que les deux applications s'ouvrent sans avertissement ni libellé manquant, dans les deux langues.
- **`Document::root()` appelé sans racine** → il panique avec un message clair ; un test ouvre une application vide, sélectionne une langue, passe en mode design et revient, enregistre son état de session et ferme.
- **Forme écrite d'un `element`** : la règle des noms écrit le plus court suffixe qui désigne l'élément, donc `nom` plutôt que `Personne.nom` quand il n'y en a qu'un. Rien n'écrit `app.json` dans ce changement ; `modele-configuration` tranchera, avant le premier enregistrement.
- **Un `app.json` écrit par un utilisateur ne s'ouvre plus** → l'erreur cite la version lue et la version attendue, comme aux changements de format précédents ; la conversion à la main est décrite ci-dessous.

## Migration Plan

Les deux `app.json` versionnés et le métamodèle sont convertis dans le même changement que le code. Pour un `app.json` hors du dépôt, à la main : `languages` en objets, un libellé par clé avec ses textes, tirets dans les clés libres et leurs citations, `weights` réparti sur les enfants, `Separator` des menus renommé, version `0.27`.
