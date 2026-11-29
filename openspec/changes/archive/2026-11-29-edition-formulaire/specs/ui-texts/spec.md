# ui-texts

## ADDED Requirements

### Requirement: Textes de la boîte des modifications non appliquées
La boîte des modifications non appliquées SHALL avoir pour textes :

| Texte | Français | Anglais |
|---|---|---|
| Titre | `Modifications non appliquées` | `Unapplied changes` |
| Texte | `Les modifications du formulaire n'ont pas été appliquées.` | `The changes in the form have not been applied.` |
| Boutons | `Appliquer`, `Abandonner` | `Apply`, `Discard` |

#### Scenario: Boîte des modifications non appliquées en français
- **WHEN** l'annuaire est ouvert en français, que la copie de `Dupont` est modifiée, puis que l'on sélectionne `Martin`
- **THEN** la boîte a pour titre `Modifications non appliquées`, pour texte `Les modifications du formulaire n'ont pas été appliquées.`, et pour boutons `Appliquer` et `Abandonner`

### Requirement: Textes du formulaire et du calendrier
Les boutons de la vue d'un formulaire et les libellés des boutons du calendrier SHALL être :

| Texte | Français | Anglais |
|---|---|---|
| Boutons du formulaire | `Appliquer`, `Annuler` | `Apply`, `Cancel` |
| Bouton qui ouvre le calendrier | `Calendrier` | `Calendar` |
| Boutons du calendrier | `Mois précédent`, `Mois suivant` | `Previous month`, `Next month` |

#### Scenario: Boutons du formulaire en anglais
- **WHEN** l'annuaire est ouvert, puis passe à `en`
- **THEN** les boutons de la vue `proprietes` sont `Apply` et `Cancel`, et le bouton du calendrier de `date_naissance` a pour libellé `Calendar`

### Requirement: Noms des listes pour l'accessibilité
La liste des mois et celle des années du calendrier, et l'entrée vide d'une `ComboBox`, SHALL avoir un nom pour l'accessibilité, dans la langue courante : `Mois`, `Année` et `Aucune valeur` en français, `Month`, `Year` et `No value` en anglais.

#### Scenario: Listes du calendrier en français
- **WHEN** l'annuaire est ouvert en français, que la vue `proprietes` montre `Dupont`, et que le calendrier de `date_naissance` est ouvert
- **THEN** la liste de nom `Mois` montre `mars`, et celle de nom `Année` montre `1985`
