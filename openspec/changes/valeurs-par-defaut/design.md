# Conception : valeurs par défaut

## Context

- `ortelia-model` (couche 0) lit déjà la clé `defaultValue` d'un attribut (`metamodel::file::AttributeDef::default_value: Option<String>`), mais la compilation l'ignore : rien ne la vérifie, rien ne l'utilise. Le format des fichiers de modèle (0.4) et son JSON Schema n'ont donc pas à changer.
- La forme canonique des valeurs, celle des fichiers de données, est déjà lue par `value::parse_storable(model, attr_type, text)`. Cette fonction refuse aussi ce que le Store ne garderait pas : un nombre non fini, un instant plus fin que la microseconde. Elle a besoin du `Model` compilé pour trouver un littéral d'énuméré.
- Les facettes d'un type de donnée sont fusionnées par attribut à la compilation (`Facets`), et contrôlées par la validation (`validation::facet_problems`, privée).
- Un attribut hérité est recopié dans la mise en page de chaque sous-classe (`Class::attributes()`, hérités d'abord), avec le même `AttrId`.
- Les contraintes sont déjà compilées par une passe qui suit la mise en page des classes (`compile_constraints`), et rangées dans des tables du `Model` (`constraints_of`).
- Trois chemins créent des objets :
  - `Edit::create_child`, appelé par l'action `Create` (`AppState::run_action`, `ortelia-presentation`) et par le squelette des branches des sources à l'ouverture (`ortelia-service`, `app.rs`) ;
  - `Store::create_child`, appelé par le constructeur qui lit un fichier (`builder.rs`).
- `OwnedValue`, la valeur possédée du journal, est définie dans le module `document`.

## Goals / Non-Goals

**Goals :**
- Une valeur par défaut vérifiée à la compilation du modèle (type, facettes), avec une erreur traduite.
- Les valeurs par défaut posées sur l'objet créé par une action `Create`, dans la transaction de la création, donc dans le journal et à l'enregistrement.
- Une méthode du document réutilisable par le changement `sources` pour l'objet de tête d'une source nouvelle.
- `Model.formatVersion` du métamodèle par défaut à la version du format, gardée par un test.

**Non-Goals :**
- La valeur par défaut au sens d'EMF : valeur implicite d'un attribut absent, non écrite quand elle lui est égale.
- Une valeur par défaut d'une référence, ou calculée (date du jour, compteur).
- Une contrainte du métamodèle qui vérifierait, dans l'éditeur, qu'une `defaultValue` saisie est lisible pour son type.
- Un changement du format de `app.json` ou des fichiers de modèle.

## Decisions

### D86. Valeurs par défaut compilées par une passe après la mise en page

Dans `ortelia-model` (`metamodel::compile`), une fonction `compile_defaults(&mut model, &decls)` suit `compile_constraints`. Elle parcourt les attributs déclarés par chaque classe, dans l'ordre des classes, et, pour une `defaultValue` :
1. la lit par `value::parse_storable(&model, attribute.attr_type(), text)` ;
2. la contrôle contre les facettes de l'attribut, par la fonction de la validation (D88) ;
3. la range dans une table du `Model`.

Une passe à part, plutôt que dans `lay_out`, parce qu'il faut le `Model` compilé : un énuméré peut être déclaré après la classe qui l'utilise, et `parse_storable` cherche ses littéraux dans le modèle. Les contraintes suivent déjà ce schéma.

La table est un `HashMap<AttrId, OwnedValue>` du `Model`, et non un champ de `Attribute`. L'attribut hérité est recopié dans chaque sous-classe ; une table par identifiant évite de mettre à jour toutes les copies. Comme une `HashMap<Integer, Object>` en Java, on y cherche par la clé ; elle reste petite (une entrée par valeur par défaut déclarée). Deux accesseurs :
- `Model::default_value(attr: AttrId) -> Option<&OwnedValue>` ;
- `Model::defaults_of(class: ClassId)`, les couples `(AttrId, &OwnedValue)` des attributs de la classe, hérités d'abord, dans l'ordre de `Class::attributes()`.

`OwnedValue` passe du module `document` au module `value` : le métamodèle n'a pas à dépendre du document. `document` la réexporte (`pub use crate::value::OwnedValue`), pour ne rien changer chez ses utilisateurs.

*Alternative écartée* : garder le texte de la valeur et le lire à chaque création. Une valeur fausse ne serait découverte qu'à la première création, loin de sa cause.

### D87. Une seule erreur du modèle

`ModelError::InvalidDefaultValue { class, attribute, value, type_name }` couvre les trois cas : valeur illisible pour le type, valeur que le Store ne garderait pas, facette non respectée. `type_name` est le nom du type de l'attribut tel que le fichier l'écrit (`Int`, `SituationFamiliale`, un type de donnée), qui porte ses facettes. L'erreur est située dans le fichier de la classe (`Located::at`), comme les autres erreurs d'une classe.

Son `Display` anglais, qui va au journal, cite la valeur : c'est un texte du modèle, non une donnée de l'utilisateur. Message `model-invalid-default-value` dans `locales/fr/model.ftl` et `locales/en/model.ftl`, bras dans `user_message()`, exemple dans `message::samples()`.

*Alternative écartée* : une erreur par cas (illisible, facette). Le message utile est le même (« n'est pas une valeur du type `X` »), et le type nommé suffit à retrouver ses facettes.

### D88. Contrôle des facettes partagé avec la validation

`validation::facet_problems(facets, value)` devient `pub(crate)`. La compilation l'appelle et refuse la valeur dès qu'elle rend un problème. Une valeur par défaut et une valeur saisie suivent ainsi exactement les mêmes règles : motifs, bornes, longueurs en caractères.

### D89. Posées par le document, à la demande de la création

Dans `ortelia-model` (`document`), une méthode `Edit::set_defaults(obj)` donne à l'objet la valeur par défaut de chaque attribut de sa classe (`Model::defaults_of`), par `Edit::set`. Chaque valeur est donc un `Change::Set` du journal, dans la transaction en cours. Elle ne touche pas un attribut qui a déjà une valeur ; c'est sans effet sur un objet qui vient d'être créé, et sûr pour un appel ultérieur.

L'action `Create` (`AppState::run_action`, `ortelia-presentation`) l'appelle juste après `create_child`, sur le même `Edit`. Les deux forment une seule transaction : la révision augmente de un, et une annulation future retirerait l'objet et ses valeurs ensemble.

`Edit::create_child` et `Store::create_child` restent sans valeur. Ainsi la lecture d'un fichier (le constructeur) et le squelette des branches des sources à l'ouverture ne reçoivent aucune valeur par défaut : un objet lu reste tel que son fichier le décrit, et l'ouverture ne rend aucune source modifiée. Le changement `sources` appellera `set_defaults` sur l'objet de tête d'une source nouvelle.

*Alternative écartée* : poser les valeurs dans `Edit::create_child`. Le squelette de l'ouverture les recevrait, et chaque nouvel appelant hériterait d'un effet qu'il n'a pas demandé.

### D90. Version du format d'un modèle neuf

`examples/model-editor/metamodel.model.json` déclare `"defaultValue": "0.4"` sur `Model.formatVersion`. Un test de `ortelia-model` compile le métamodèle et vérifie que `Model::default_value` de cet attribut vaut `MODEL_FORMAT_VERSION`. Au prochain changement de format, le test échoue tant que le métamodèle n'a pas suivi.

Les autres valeurs par défaut du métamodèle (`abstract`, `lowerBound`, `upperBound`, `identifier`, `containment`, `severity`) existent déjà. Elles prennent effet dans l'éditeur sans changement du fichier. Le fichier `examples/reseau-meteo/reseau.model.json` (essai S1) déclare `"defaultValue": "true"` sur un booléen. Il doit continuer de se compiler ; un test existant le compile.

### D91. Documents

- `docs/architecture-couches.md` : une section « Valeurs par défaut » et les décisions D86 à D89 en forme courte.
- `CLAUDE.md` : l'état (changement `valeurs-par-defaut` fait).
- `docs/feuille-de-route-editeur-modeles.md` : l'avancement de l'incrément 12.
- Le commentaire de `metamodel/file.rs` qui annonce « `defaultValue` lue mais pas encore utilisée » est mis à jour.

## Risks / Trade-offs

- [Le métamodèle écrit désormais `"lowerBound": 0`, `"upperBound": 1`, `"identifier": false` pour chaque attribut créé dans l'éditeur, clés qu'un humain omet] → c'est le sens retenu (valeur initiale écrite) ; le fichier reste valide et se relit à l'identique. La valeur implicite au sens d'EMF, qui éviterait ces clés, reste une piste.
- [Un attribut identifiant (`identifier`) avec une valeur par défaut donne à chaque objet créé le même identifiant] → la validation signale déjà l'identifiant en double ; rien n'est refusé à la compilation, car ce choix peut se défendre (identifiant à renseigner ensuite).
- [Le format 0.4 se resserre : une `defaultValue` qui n'est pas dans la forme des fichiers de données (`True`, `1,5`, un instant sans décalage), acceptée jusqu'ici car jamais lue, fait désormais échouer la compilation] → aucun fichier du dépôt n'est touché (seul `reseau.model.json` en déclare une, `"true"`) ; l'erreur cite la classe, l'attribut, la valeur et le type, et se corrige dans le fichier ; pas de nouvelle version du format pour une clé que rien n'utilisait.
- [L'éditeur de modèles ne vérifie pas une `defaultValue` saisie : un modèle enregistré avec une valeur fausse ne s'ouvre plus dans l'application qui l'utilise] → l'erreur d'ouverture la nomme, et l'éditeur la corrige ; la contrainte du métamodèle qui la signalerait est hors périmètre (piste).
- [Des tests de l'éditeur ou des actions qui supposent un objet créé sans valeur] → ils sont repris ; l'annuaire ne déclare aucune valeur par défaut, donc ses scénarios ne changent pas.
- [`parse_storable` dépend du `Model` compilé : une erreur de valeur par défaut n'apparaît qu'après les erreurs de mise en page] → la compilation s'arrête à la première erreur, comme aujourd'hui ; l'ordre reste stable (classes dans l'ordre de leur déclaration).
