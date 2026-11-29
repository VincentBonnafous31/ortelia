//! Tests of the recognition of serde's sentences, each on a real error of serde_json.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;

use super::*;

/// The error of `text` read as a JSON value.
fn value_error(text: &str) -> JsonError {
    let error = serde_json::from_str::<serde_json::Value>(text).expect_err(text);
    JsonError::from_serde(&error)
}

/// Every fault of syntax that a text can give, from a text that gives it. Not reachable when
/// reading a text: `FloatKeyMustBeFinite` (writing only), `ExpectedDoubleQuote` (no reader of
/// Ortelia asks for it) and `InvalidUnicodeCodePoint` (bytes that are not UTF-8, while the
/// configuration files are read as texts); their sentence is checked by the table only.
#[test]
fn every_fault_of_syntax() {
    let deep = "[".repeat(200);
    let cases: [(&str, SyntaxFault); 19] = [
        ("[1", SyntaxFault::EofInList),
        ("{\"a\": 1", SyntaxFault::EofInObject),
        ("\"abc", SyntaxFault::EofInString),
        ("", SyntaxFault::EofInValue),
        ("{\"a\" 1}", SyntaxFault::ExpectedColon),
        ("[1 2]", SyntaxFault::ExpectedCommaOrBracket),
        ("{\"a\": 1 \"b\": 2}", SyntaxFault::ExpectedCommaOrBrace),
        ("trux", SyntaxFault::ExpectedIdent),
        ("[,]", SyntaxFault::ExpectedValue),
        (r#""\q""#, SyntaxFault::InvalidEscape),
        ("1.x", SyntaxFault::InvalidNumber),
        ("1e400", SyntaxFault::NumberOutOfRange),
        ("\"a\nb\"", SyntaxFault::ControlCharacterInString),
        ("{1: 2}", SyntaxFault::KeyMustBeAString),
        // serde_json's name for a trailing surrogate without a leading one.
        (r#""\uDC00""#, SyntaxFault::LoneLeadingSurrogate),
        ("[1,]", SyntaxFault::TrailingComma),
        ("1 2", SyntaxFault::TrailingCharacters),
        (r#""\uD800x""#, SyntaxFault::UnexpectedEndOfHexEscape),
        (deep.as_str(), SyntaxFault::RecursionLimitExceeded),
    ];
    for (text, fault) in cases {
        let error = value_error(text);
        assert_eq!(
            error.kind,
            JsonErrorKind::Syntax(fault),
            "{text:?}: {error}"
        );
    }
    // A key that is not a number, for a map of numbers.
    let error = serde_json::from_str::<HashMap<i32, i32>>("{\"a\": 1}").expect_err("key");
    assert_eq!(
        JsonError::from_serde(&error).kind,
        JsonErrorKind::Syntax(SyntaxFault::ExpectedNumericKey)
    );
}

/// The position stays apart, and `Display` is the former one.
#[test]
fn position_and_display() {
    let error = value_error("{\n  \"a\": 1\n  \"b\": 2\n}");
    assert_eq!((error.line, error.column), (3, 3));
    assert_eq!(error.message, "expected `,` or `}`");
    assert_eq!(error.to_string(), "line 3, column 3: expected `,` or `}`");
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)] // read by serde only
struct Window {
    width: u32,
    title: Option<String>,
    sources: Vec<Format>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct Empty {}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
enum Format {
    Json,
    Csv,
    Xml,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "_type_", deny_unknown_fields)]
#[allow(dead_code)]
enum Widget {
    Table,
    Form,
}

/// The kind of the error of `text` read as `T`.
fn kind<T: for<'de> Deserialize<'de> + std::fmt::Debug>(text: &str) -> JsonErrorKind {
    let error = serde_json::from_str::<T>(text).expect_err(text);
    JsonError::from_serde(&error).kind
}

/// The six forms of the errors of data, with the names allowed (one, two, several, none).
#[test]
fn errors_of_data() {
    let names = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        kind::<Window>(r#"{"width": 1, "sourcse": []}"#),
        JsonErrorKind::UnknownKey {
            key: "sourcse".into(),
            expected: names(&["width", "title", "sources"])
        }
    );
    assert_eq!(
        kind::<Empty>(r#"{"x": 1}"#),
        JsonErrorKind::UnknownKey {
            key: "x".into(),
            expected: Vec::new()
        }
    );
    assert_eq!(
        kind::<Window>(r#"{"width": 1}"#),
        JsonErrorKind::MissingKey {
            key: "sources".into()
        }
    );
    assert_eq!(
        kind::<Window>(r#"{"width": 1, "sources": ["yaml"]}"#),
        JsonErrorKind::UnknownValue {
            value: "yaml".into(),
            expected: names(&["json", "csv", "xml"])
        }
    );
    assert_eq!(
        kind::<Widget>(r#"{"_type_": "Tree"}"#),
        JsonErrorKind::UnknownValue {
            value: "Tree".into(),
            expected: names(&["Table", "Form"])
        }
    );
    assert_eq!(
        kind::<Window>(r#"{"width": 1, "width": 2, "sources": []}"#),
        JsonErrorKind::DuplicateKey {
            key: "width".into()
        }
    );
    assert_eq!(
        kind::<Window>(r#"{"width": "grande", "sources": []}"#),
        JsonErrorKind::WrongType {
            found: "string \"grande\"".into(),
            expected: "u32".into()
        }
    );
    assert_eq!(
        kind::<Window>(r#"{"width": -1, "sources": []}"#),
        JsonErrorKind::WrongValue {
            found: "integer `-1`".into(),
            expected: "u32".into()
        }
    );
}

/// A value of the file that holds ", expected " stays what was found.
#[test]
fn text_of_the_file_that_looks_like_the_sentence() {
    assert_eq!(
        kind::<Window>(r#"{"width": "a, expected b", "sources": []}"#),
        JsonErrorKind::WrongType {
            found: "string \"a, expected b\"".into(),
            expected: "u32".into()
        }
    );
}

/// Scenario "Phrase inconnue": a sentence not recognized is kept, with its position.
#[test]
fn sentence_not_recognized() {
    let error =
        serde_json::from_str::<BTreeMap<String, Strange>>("{\"a\": 1}").expect_err("strange");
    let error = JsonError::from_serde(&error);
    assert_eq!(error.kind, JsonErrorKind::Other);
    assert_eq!(error.message, "something unexpected");
    assert_eq!((error.line, error.column), (1, 8));
}

/// A type whose reading always fails with its own sentence.
#[derive(Debug)]
struct Strange;

impl<'de> Deserialize<'de> for Strange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        serde::de::IgnoredAny::deserialize(deserializer)?;
        Err(serde::de::Error::custom("something unexpected"))
    }
}
