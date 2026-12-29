//! Tests of the module `template`.

use super::*;

fn text(s: &str) -> Piece {
    Piece::Text(s.to_owned())
}

fn attribute(s: &str) -> Piece {
    Piece::Attribute(s.to_owned())
}

fn error(template: &str) -> String {
    parse_parts(template).expect_err("refused").fragment
}

#[test]
fn texts_and_attributes() {
    assert_eq!(
        parse("Package : {name}"),
        Ok(vec![text("Package : "), attribute("name")])
    );
    assert_eq!(
        parse("Attribut {name} : {type}"),
        Ok(vec![
            text("Attribut "),
            attribute("name"),
            text(" : "),
            attribute("type")
        ])
    );
    assert_eq!(
        parse("{prenom} {nom}"),
        Ok(vec![attribute("prenom"), text(" "), attribute("nom")])
    );
    assert_eq!(parse("Tout l'annuaire"), Ok(vec![text("Tout l'annuaire")]));
    assert_eq!(parse(""), Ok(vec![]));
    assert_eq!(parse("{é}"), Ok(vec![attribute("é")]));
}

#[test]
fn doubled_braces() {
    assert_eq!(
        parse("{{{nom}}}"),
        Ok(vec![text("{"), attribute("nom"), text("}")])
    );
    assert_eq!(parse("a {{b}} c"), Ok(vec![text("a {b} c")]));
    assert_eq!(parse("{{}}"), Ok(vec![text("{}")]));
}

#[test]
fn parts_in_italics() {
    let part = |italic, pieces: &[Piece]| Part {
        italic,
        pieces: pieces.to_vec(),
    };
    assert_eq!(
        parse_parts("{nom} <i><- {prenom}</i>"),
        Ok(vec![
            part(false, &[attribute("nom"), text(" ")]),
            part(true, &[text("<- "), attribute("prenom")]),
            part(false, &[]),
        ])
    );
    // Only the two exact tags: any other `<` is a plain character.
    let plain = "a < b <I> <b>é</b> <i";
    assert_eq!(parse_parts(plain), Ok(vec![part(false, &[text(plain)])]));
}

/// Scenarios « Gabarit de l'annuaire », « Accolades doublées » and « Partie en italique »
/// (`configuration-editor`).
#[test]
fn name_renamed() {
    let renamed = |text| rename_in_template(text, "prenom", "prenoms");
    assert_eq!(
        renamed("{prenom} {nom}").as_deref(),
        Some("{prenoms} {nom}")
    );
    assert_eq!(
        renamed("{{prenom}} {prenom}").as_deref(),
        Some("{{prenom}} {prenoms}")
    );
    assert_eq!(
        renamed("{nom} <i><- {prenom}</i>").as_deref(),
        Some("{nom} <i><- {prenoms}</i>")
    );
    assert_eq!(
        renamed("{prenom} <i>{{{nom}}}</i><i></i>").as_deref(),
        Some("{prenoms} <i>{{{nom}}}</i><i></i>")
    );
    assert_eq!(renamed("{nom} prenom {{prenom}}"), None);
    assert_eq!(renamed("{nom} <i>prenom</i>"), None);
    assert_eq!(renamed("{prenom"), None);
}

#[test]
fn faulty_parts() {
    assert_eq!(error("{nom"), "{nom");
    assert_eq!(error("Classe : {name"), "{name");
    assert_eq!(error("a } b"), "}");
    assert_eq!(error("{nom}}"), "}");
    assert_eq!(error("{}"), "{}");
    assert_eq!(error("{nom{x}"), "{nom");
    assert_eq!(error("{"), "{");
    assert_eq!(error("{nom} <i>{prenom}"), "<i>");
    assert_eq!(error("{nom}</i>"), "</i>");
    assert_eq!(error("{nom}</i> <i>{prenom}</i>"), "</i>");
    assert_eq!(error("<i>{nom} <i>{prenom}</i></i>"), "<i>");
    assert_eq!(error("<i>{nom</i>"), "{nom");
}
