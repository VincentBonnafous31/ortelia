//! The channels of the views.

use super::*;

/// Scenario "Canal en double".
#[test]
fn duplicate_channel() {
    let app = with_channels(
        &["personne", "personne", "personne"],
        &split(&[
            &channel_table("personnes", Some("personne"), &[]),
            &channel_form("proprietes", &["personne"]),
        ]),
    );
    let errors = check_errors(&app, &directory_model());
    assert_eq!(
        errors,
        [ConfigError::DuplicateChannel {
            channel: "personne".into()
        }]
    );
    assert!(
        errors[0].to_string().contains("`personne`"),
        "{}",
        errors[0]
    );
}

/// Scenario "Canal du nom d'une vue".
#[test]
fn channel_named_like_a_view() {
    let app = with_channels(
        &["personnes"],
        &split(&[
            &channel_table("personnes", Some("personnes"), &[]),
            &channel_form("proprietes", &["personnes"]),
        ]),
    );
    let checked = app.check(&directory_model()).expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenario "Canal inconnu", for a sent and a received channel.
#[test]
fn unknown_channel() {
    let app = with_channels(
        &["personne"],
        &split(&[
            &channel_table("personnes", Some("persone"), &[]),
            &channel_form("proprietes", &["personne", "personnes"]),
        ]),
    );
    let errors = check_errors(&app, &directory_model());
    assert_eq!(
        errors,
        [
            ConfigError::UnknownChannel {
                view: "personnes".into(),
                channel: "persone".into()
            },
            ConfigError::UnknownChannel {
                view: "proprietes".into(),
                channel: "personnes".into()
            }
        ]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`personnes`") && message.contains("`persone`"),
        "{message}"
    );
}

/// Scenario "Formulaire qui envoie", and a channel that it does not know.
#[test]
fn form_that_sends() {
    let form = |channel: &str| {
        channel_form("proprietes", &["personne"])
            .replace(r#""class""#, &format!(r#""send": "{channel}", "class""#))
    };
    let window = |channel: &str| {
        let content = split(&[&channel_table("personnes", None, &[]), &form(channel)]);
        with_channels(&["personne"], &content)
    };
    let checked = window("personne").check(&directory_model()).expect("check");
    assert_eq!(
        checked.channels,
        [CheckedChannel {
            id: "personne".into(),
            senders: vec!["proprietes".into()],
            receivers: vec!["proprietes".into()]
        }]
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    assert_eq!(
        check_errors(&window("persone"), &directory_model()),
        [ConfigError::UnknownChannel {
            view: "proprietes".into(),
            channel: "persone".into()
        }]
    );
}

/// Scenario "Canal reçu deux fois".
#[test]
fn channel_received_twice() {
    let app = with_channels(
        &["personne"],
        &split(&[
            &channel_table("personnes", Some("personne"), &[]),
            &channel_form("proprietes", &["personne", "personne", "personne"]),
        ]),
    );
    let errors = check_errors(&app, &directory_model());
    assert_eq!(
        errors,
        [ConfigError::DuplicateReceive {
            view: "proprietes".into(),
            channel: "personne".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`proprietes`") && message.contains("`personne`"),
        "{message}"
    );
}

/// Scenarios "Canaux lus" and "Widget sans canal": the routing table, in the order of the
/// channels, then of the window.
#[test]
fn channels_read() {
    let app = with_channels(
        &["c1", "c2"],
        &split(&[
            &channel_table("t", Some("c1"), &["c1", "c2"]),
            &channel_table("u", Some("c2"), &[]),
            &channel_table("sans", None, &[]),
        ]),
    );
    let Some(Content::Split(split)) = &app.window.content else {
        panic!("a split")
    };
    let Content::View(t) = &split.children[0] else {
        panic!("a view")
    };
    assert_eq!(t.widget.send(), Some("c1"));
    assert_eq!(t.widget.receive(), ["c1", "c2"]);
    let Content::View(without) = &split.children[2] else {
        panic!("a view")
    };
    assert_eq!(without.widget.send(), None);
    assert!(without.widget.receive().is_empty());

    let checked = app.check(&directory_model()).expect("check");
    assert_eq!(
        checked.channels,
        [
            CheckedChannel {
                id: "c1".into(),
                senders: vec!["t".into()],
                receivers: vec!["t".into()]
            },
            CheckedChannel {
                id: "c2".into(),
                senders: vec!["u".into()],
                receivers: vec!["t".into()]
            }
        ]
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenarios "Canal sans émetteur", "Canal inutilisé" and "Canal sans récepteur".
#[test]
fn unused_channels() {
    let app = with_channels(
        &["personne", "station", "export"],
        &split(&[
            &channel_table("personnes", Some("export"), &[]),
            &channel_form("proprietes", &["personne"]),
        ]),
    );
    let checked = app.check(&directory_model()).expect("opens");
    assert_eq!(
        warnings(&checked),
        [
            ConfigWarning::ChannelWithoutSender {
                channel: "personne".into()
            },
            ConfigWarning::UnusedChannel {
                channel: "station".into()
            }
        ]
    );
    for (warning, channel) in checked.warnings.iter().zip(["`personne`", "`station`"]) {
        assert!(warning.to_string().contains(channel), "{warning}");
    }
}
