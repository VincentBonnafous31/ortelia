# Conception : créer un texte depuis le champ qui le choisit

## Context

Trois mécanismes existent déjà et servent ici :

- Un **sélecteur** (`choosers`, D132 à D142) est déclaré dans `app.json`, cité par un descripteur de propriété, et donne un bouton `…` après le champ. Sa boîte écrit sa réponse par les intentions du champ : le document ne change qu'à Appliquer.
- Un **contenu en table** (D272 à D274) sait montrer un libellé : la clé, puis une cellule par langue, dont l'objet `LabelText` est créé à la première frappe.
- Un **brouillon** (`Draft`) garde ses cibles par nom, et n'est abandonné que si une transaction change son propre contenu ou fait disparaître une de ses cibles (D131).

Dix-huit références non contenantes de `ortelia:app` désignent un `TextLabel`. Le message d'une contrainte, lui, est un attribut texte du métamodèle : la clé d'un texte d'une autre branche du document.

## Goals / Non-Goals

**Goals:**

- Un mécanisme générique, déclaré dans la configuration de l'application de design, sans code propre aux textes.
- Garder tout ce qui est saisi dans le formulaire en cours.

**Non-Goals:**

- Ouvrir une boîte depuis une autre.
- Créer un objet dans une liste choisie selon l'objet en cours : la liste d'un créateur est fixe.
- Annuler une création : l'objet se supprime comme un autre.

## Decisions

### D285. Des créateurs, déclarés et cités comme les sélecteurs

```json
"creators": [
  { "id": "nouveau-texte", "label": "titre-nouveau-texte", "presentations": "creation",
    "target": "/application/labels/items", "class": "TextLabel" }
]
```

Un descripteur de propriété le cite : `{ "path": "label", "creator": "nouveau-texte" }`. Rien n'est déduit : sans descripteur, pas de bouton. Une propriété peut citer un sélecteur et un créateur. `ortelia-config` vérifie `target` par la fonction des données d'une table, et exige un identifiant : sans lui, rien ne pourrait désigner l'objet créé. La clé nouvelle fait passer `app.json` au format 0.32.

*Alternatives écartées* : citer une action `Create`, qui déduit son conteneur de la sélection, alors qu'ici le conteneur est ailleurs dans le document ; donner le bouton d'office à toute référence vers une classe, ce qui serait une règle cachée.

### D286. Un descripteur par champ, gardé par un test

Chaque classe déclare sa propre référence `label` : l'application de design a donc un descripteur par référence vers un `TextLabel`, plus celui de `Constraint.message`. Un test parcourt les références non contenantes de `ortelia:app` vers `TextLabel` et nomme celles qui n'ont pas de créateur : une classe ajoutée plus tard ne sera pas oubliée.

### D287. La boîte est le formulaire d'une ligne

La boîte tient une `FormView` à elle, dont le seul contenu est la liste du créateur, montrée en table, avec un brouillon **vide** d'une seule ligne, de la classe à créer. Elle montre les cellules de cette ligne l'une sous l'autre, dans l'ordre du formulaire de cette seule classe. La saisie, les widgets, les valeurs par défaut et la création d'un `LabelText` à la première frappe sont donc ceux des tables, sans second chemin de saisie. C'est de la composition, comme un dialogue SWT qui réutiliserait l'éditeur de ligne d'une table.

`Draft` gagne pour cela un constructeur sans copie des objets de la liste : les 434 libellés de l'application de design n'ont pas à être copiés.

Le jeu de présentations du créateur donne le formulaire. Ce formulaire ne montre aucun contenu en lignes ni en table : la boîte n'aurait pas de champ pour lui, et le créateur est refusé à la vérification, par la règle des lignes d'une table. Il en faut un ici : dans la table des libellés, la clé a pour en-tête « Libellé », colonne partagée avec les éléments du modèle ; dans la boîte, elle s'appelle « Clé ».

Tant que la boîte est ouverte, la fenêtre ne reçoit rien (même garde que la boîte de choix) : les intentions de formulaire qui arrivent sont celles de la boîte.

### D288. L'objet est ajouté tout de suite, sans toucher aux autres

« Créer » fait une transaction, `Edit::append_draft` (`ortelia-model`) : les objets du brouillon vont à la fin de la liste, avec leurs liens résolus, et le journal reçoit un `Change::Appended`. Les objets déjà là gardent leur identité. C'est nécessaire : le formulaire en cours peut avoir choisi un autre texte, par son objet, et ce choix serait perdu si toute la liste était remplacée, comme le fait `apply_drafts`.

Écrire tout de suite, et non à Appliquer du formulaire en cours, permet à une référence de désigner un objet qui existe vraiment : ni cible en attente, ni ordre entre deux brouillons. Le prix : annuler le formulaire laisse un texte que rien ne cite. Il est déjà signalé parmi les problèmes, et se supprime dans « Libellés ».

*Alternative écartée* : garder l'objet créé dans la copie de travail jusqu'à Appliquer. Le message d'une contrainte et le texte sont dans deux sources, et la liste des cibles, la validation et l'aperçu devraient tous connaître un objet qui n'est pas dans le document.

### D289. Refus par la validation

« Créer » est actif si `validate_object` ne donne aucune erreur sur l'objet du brouillon et si son nom est libre. Le brouillon ne contient que l'objet neuf : le nom se cherche donc dans le document, par les `Designations` du Store et la règle de `naming`, celle du problème « identifiant en double ». Les messages existent déjà dans les deux langues.

Un brouillon garde ses cibles par leur nom : une contrainte qui lit une cible à travers une référence y serait toujours fausse, et « Créer » resterait grisé. Elle n'est donc pas évaluée dans la boîte dès que l'objet a une référence choisie ; la validation du document la signale après la création.

À l'ouverture, la clé est vide et « Créer » grisé, mais rien n'est encadré : un champ que l'on n'a pas encore pu remplir n'est pas une faute. La première saisie dans la boîte montre les problèmes.

### D290. La réponse passe par le champ

Après la transaction, la présentation écrit la réponse par les intentions du champ qui a ouvert la boîte, comme la boîte de choix : l'objet créé pour une référence, son identifiant pour un attribut texte. Une ligne de contenu, un champ non modifiable et la copie de travail sont ainsi déjà traités. L'ajout ne touche pas le contenu en cours de saisie : ses brouillons restent. Seule exception, un formulaire qui modifie déjà la liste du créateur : l'ajout ferait abandonner ce brouillon, et le bouton est désactivé jusqu'à Appliquer.

### D291. Dessin

Module `creator` de `ortelia-ui-egui`, sur `egui::Modal` (0.37, API vérifiée dans Context7 et les sources). `ModalResponse::should_close` répond oui aussi à un clic hors de la boîte : elle ne sert donc pas ici, car un clic à côté perdrait la saisie. La fermeture par Échap est lue à part, si la boîte est la première et qu'aucune liste n'est ouverte (`is_top_modal`, `any_popup_open`).

Le dessin du bouton `…` devient celui d'une suite de boutons après le widget : `…`, puis `+`. La place réservée, la largeur minimale d'une cellule et celle d'un champ de ligne comptent les deux. Dans une cellule de table, `+` ne prend pas le focus de Tab, comme `…`.

### D292. Application de design

Un créateur `nouveau-texte`, un jeu `creation` avec le formulaire de `TextLabel` (clé, textes en colonnes), et les descripteurs. Elle édite aussi les créateurs d'une autre application : classe `Creator` de `ortelia:app`, nœud entre les sélecteurs et la fenêtre, création dans « Nouveau », `target` choisi par le sélecteur des données d'une table.

## Risks / Trade-offs

- [Le format change encore : les copies au format 0.31 ne s'ouvrent plus] → Règle du projet, sans migration avant la première version ; annoncé avec le changement.
- [Un texte créé puis abandonné reste] → Signalé parmi les problèmes, et le bouton « Synchroniser » du changement suivant listera les textes en trop.
- [Un bouton de plus par champ rétrécit les listes] → Largeur d'un bouton du calendrier ; captures regardées, dont la ligne d'un menu, le cas le plus étroit.
- [Deux boîtes à garder exclusives : choix et création] → Une seule fonction dit si une boîte est ouverte, pour les intentions comme pour les raccourcis ; test pour chacune.
