# Proposition : premiers retours du réseau météo

## Why

L'essai du pas à pas du réseau météo a montré trois gênes dans la fenêtre de design. Une contrainte aussi simple que `fin > debut` signale une erreur sur chaque zone d'alerte sans date de fin : il faut l'écrire à l'envers, avec un `Non`, pour l'éviter. Le message d'une contrainte se tape de mémoire, alors que son texte existe souvent déjà. Et l'identifiant d'une vue, qui la nomme, vient presque en dernier dans sa configuration. Ce changement appartient à l'étape en cours de `docs/feuille-de-route.md`, la première version du réseau de stations météo.

## What Changes

- **Valeur absente dans une contrainte** : une contrainte qui ne peut pas être évaluée, faute d'une valeur, est respectée. C'est la règle de `CHECK` en SQL. Pour exiger une valeur, on donne la borne inférieure 1 à la propriété, ou l'on écrit une condition « Renseigné ». Les autres conditions (visibilité d'un champ, icônes, choix proposés) ne changent pas.
- **Message choisi** : le champ `Message` d'une contrainte a un bouton `…` qui montre les textes de l'application, à côté du bouton `+` qui en crée un.
- **Classe d'un enfant d'arbre** : dans l'arbre d'une boîte de choix, un enfant peut ne montrer que les objets d'une classe (`class`). La boîte des textes écarte ainsi les libellés des éléments du modèle, qui sont dans la même liste.
- **Identifiant d'abord** : la configuration d'une vue commence par son identifiant.
- **BREAKING** `app.json` au format 0.47, sans migration : `class` s'ajoute aux enfants d'arbre.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `conditions` : condition sans réponse, faute de valeur.
- `model-constraints` : contrainte sans réponse respectée.
- `metamodel` : bornes vérifiées par deux contraintes.
- `app-config` : format 0.47, classe d'un enfant d'arbre vérifiée.
- `config-schemas` : `class` d'un enfant d'arbre.
- `object-chooser` : enfants limités à une classe.
- `configuration-editor` : message choisi.
- `view-configuration` : ordre des réglages.

## Impact

- `ortelia-model` : évaluation des conditions, validation, contraintes du métamodèle, `app.model.json`.
- `ortelia-config` : clé `class` et sa vérification, schéma.
- `ortelia-service` : application de design.
- `ortelia-presentation` : arbre des boîtes de choix.
- `ortelia-ui-egui` : ordre des réglages d'une vue. Aucune dépendance nouvelle.

## Fini quand

Dans le réseau météo, les contraintes `fin > debut` et `plage_max > plage_min` s'écrivent telles quelles, la zone sans date de fin n'a pas d'erreur, et leur message se choisit dans une liste.

## Hors périmètre

- Changer le sens d'une valeur absente hors des contraintes.
- Une option par contrainte pour refuser une valeur absente : la borne inférieure le dit déjà.
- Chercher dans la boîte de choix.
- Suivre dans les messages le renommage d'une clé : les textes se modifient dans une table, dont les renommages ne sont suivis nulle part. L'avertissement « texte absent » le signale.
- Limiter à une classe les enfants d'un arbre de la fenêtre.
