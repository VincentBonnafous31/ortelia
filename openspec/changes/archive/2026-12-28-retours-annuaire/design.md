# Conception

## Context

Sept remarques d'un test manuel. Chacune se corrige là où est sa cause : la configuration de l'application de design, la vérification de `columns` (`ortelia-config`), la logique d'affichage (`ortelia-presentation`), et le seul don du focus dans `ortelia-ui-egui`. Aucune bibliothèque nouvelle : egui 0.37, `Memory::request_focus` déjà employé par la boîte de création.

## Goals / Non-Goals

- But : chaque geste du pas à pas est utile, et mène où l'on s'attend.
- Hors but : changer le format de `app.json`.

## Decisions

- **D441.** Les créations sont à plat dans le menu contextuel de l'arbre de design. Le menu, élagué, n'en montre que quelques-unes pour un objet donné ; deux libellés disent alors seuls ce qu'ils créent (« Nouvelle source de fichier », « Nouvelle source de modèles importés »). C'est une affaire de configuration : les sous-menus restent permis, et sont testés sur une application d'essai.
- **D442.** Le focus est demandé par la présentation, par une demande numérotée du formulaire (`FormRef::focus_request`), attachée à l'objet qu'une action vient de créer. L'interface donne le focus au premier champ, non à ses boutons, une fois par numéro ; la demande est oubliée quand le formulaire montre un autre objet ou que l'on y agit. *Écarté* : donner le focus à chaque changement d'objet, qui le retirerait à la table pendant qu'on la parcourt aux flèches. Conséquence : un second Ctrl+N demande de revenir dans la table ou l'arbre.
- **D443.** `columns` d'un `ContentTable` accepte une liste d'objets contenus que la ligne montre par `ContentColumns`, et les propriétés citées de même clé de libellé partagent leur colonne, comme sans `columns`. Une propriété non citée n'a jamais de cellule. *Écarté* : une clé `details` de plus, pour nommer les propriétés sans colonne.
- **D444.** Le libellé créé avec un élément a son nom pour texte dans chaque langue ; un renommage les suit tous. Le texte d'une autre langue que la première, égal au nom, est signalé à traduire, en information. *Limite* : un nom anglais qui est aussi le bon texte anglais (`Name`) est signalé, car rien ne le distingue d'un texte jamais relu.
- **D445.** Cocher une section garde le chemin du contenu créé, et la mise en place suivante montre les onglets qui y mènent, comme pour un objet reçu (D343).
- **D446.** Le widget d'une date est écrit par le préremplissage, et non changé dans le widget par défaut, qui montre déjà un calendrier : le réglage du format est alors sous les yeux.
- **D447.** Une vue formulaire sans classe et sans objet montre un texte d'invite au lieu de rien : vide, elle paraissait en panne. En mode design, la classe d'un widget `Form` n'est montrée que si elle est déclarée ; la clé reste dans le format.

## Risks / Trade-offs

- Un modèle aux noms anglais a des informations « à traduire » de trop (D444) : elles ne figent ni l'aperçu ni l'enregistrement.
