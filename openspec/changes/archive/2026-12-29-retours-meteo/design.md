# Conception : premiers retours du réseau météo

## Context

- `Evaluator::holds` (`ortelia-model`) évalue une condition en vrai ou faux. Une comparaison sur une valeur absente est fausse, et `Not` l'inverse : `fin > debut` est donc fausse sans `fin`, et `Non (fin <= debut)` est vraie.
- La même évaluation sert aux contraintes, à la visibilité des champs, aux icônes et aux boîtes de choix.
- `message` est un attribut texte de `Constraint` : le modèle ne connaît pas `app.json`, il ne peut donc pas tenir une référence vers un texte. Son champ a déjà un créateur (`nouveau-texte`).
- Un `TreeChooser` de réponse `Path` écrit dans un attribut texte les identifiants des lignes, de la racine à la ligne choisie.
- Les textes et les libellés d'éléments sont dans la même liste, `labels.items`.

## Goals / Non-Goals

**Goals :**
- Écrire une contrainte comme on la dit.
- Ne plus taper une clé qui existe.

**Non-Goals :**
- Changer les conditions d'affichage.

## Decisions

### Trois réponses pour une contrainte, deux ailleurs

Une contrainte s'évalue en trois valeurs, comme en SQL : vrai, faux, ou sans réponse (`Option<bool>`, l'équivalent d'un `Boolean` nul en Java). Une comparaison dont une valeur manque est sans réponse ; `Not` la garde ; `And` est faux dès qu'un terme est faux, `Or` vrai dès qu'un terme est vrai, et sinon un terme sans réponse l'emporte. La contrainte n'est violée que si la réponse est faux.

Il n'y a qu'un parcours de la condition. Il reçoit la réponse d'une comparaison sans valeur : `Some(false)` pour `holds`, inchangé, et `None` pour la nouvelle `is_violated`. Deux parcours séparés divergeraient au premier genre de condition ajouté.

*Alternatives écartées :*
- la même règle partout : un champ montré quand `etat = panne` apparaîtrait aussi sans état ;
- une option par contrainte : une case de plus à comprendre, pour un besoin que la borne inférieure couvre.

`IsSet` répond toujours : c'est par elle qu'une contrainte parle d'une valeur absente. `Unique` et `Cycle` aussi, qui traitent déjà ce cas.

### Contraintes du métamodèle

`identifiantObligatoire` comptait sur « absent = faux » : elle le dit maintenant par `IsSet`. `bornes` garde sa forme, mais n'a plus de réponse sans borne supérieure ; une seconde contrainte, `borneSuperieureAbsente`, de même message, refuse alors une borne inférieure de plus de 1. Les mêmes modèles sont signalés qu'avant. Les contraintes des facettes ne changent pas ; un type de donnée sans type de base n'a plus que l'erreur de sa référence obligatoire, sans l'avertissement en double de sa facette.

### Le message est un chemin d'un segment

```json
{ "_type_": "TreeChooser", "id": "texte", "presentations": "choix-texte", "source": "/application/labels",
  "selectable": [ { "class": "TextLabel" } ], "result": "Path" }
```

La racine est l'objet `labels`, ses enfants les textes : la réponse est la clé. Une clé qui contient un point n'est pas proposée, comme tout identifiant dans une réponse `Path`.

*Alternative écartée :* une réponse `Identifier` de plus. Elle n'apporterait que les clés avec un point, que rien n'emploie.

### `class` sur un enfant d'arbre

La condition `when` porte sur l'objet de la ligne, pas sur ses enfants : elle ne peut pas trier une liste. Cacher les lignes non choisissables serait une règle implicite, et ferait disparaître des références que l'on montre exprès. `class` ne garde que les objets d'une classe et de ses sous-classes ; elle MUST être la classe cible du dernier maillon ou une de ses sous-classes. Comme `inline` et `when`, elle est réservée aux boîtes de choix.

Le format 0.47 sert aussi aux deux changements suivants, livrés ensemble.

### Identifiant d'abord

Seul l'ordre du dessin change, dans `ortelia-ui-egui`. L'identifiant suit toujours le choix des données tant qu'il n'a pas été tapé.

## Risks / Trade-offs

- **Une contrainte déjà écrite devient plus tolérante** : elle ne signalait une valeur absente que par accident. Le guide le dit.
- **Beaucoup de textes** : la boîte n'a pas de recherche. Elle défile, et la valeur actuelle est sélectionnée à l'ouverture.
