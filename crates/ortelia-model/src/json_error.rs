//! The errors of serde_json on a configuration file (`app.json`, a model file), recognized so
//! that the user sees them in their language: serde gives them as English sentences only.
//!
//! The sentences recognized are those of serde_json 1.0.154 (its `ErrorCode`) and of serde
//! 1.0.229 (`serde::de::Error`): they have not changed for years, and a test per sentence, on a
//! real error, catches a change at an update. A sentence not recognized is kept as it is.

use std::fmt;

use serde::Deserialize;
use serde_json::error::Category;

use crate::builder::shorten;
use crate::message::{ToUserMessage, UserMessage};

/// A configuration file refused by serde_json: not valid JSON, or not of the expected form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub line: usize,
    pub column: usize,
    pub kind: JsonErrorKind,
    /// The sentence of serde_json, without its position: the `Display` (the log), unchanged.
    pub message: String,
}

/// What serde_json found wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonErrorKind {
    /// The text is not valid JSON.
    Syntax(SyntaxFault),
    /// A key of an object is not one of the keys allowed (`expected`, empty if none is).
    UnknownKey { key: String, expected: Vec<String> },
    /// A required key is missing.
    MissingKey { key: String },
    /// A value is not one of the values allowed: a `_type_`, a format, a direction…
    UnknownValue {
        value: String,
        expected: Vec<String>,
    },
    /// A key is twice in an object.
    DuplicateKey { key: String },
    /// A value is of another type than expected. `found` and `expected` are serde's
    /// descriptions, as `string "grande"` and `u32`.
    WrongType { found: String, expected: String },
    /// A value of the expected type is not allowed (a negative number for a size…), described
    /// as by `WrongType`.
    WrongValue { found: String, expected: String },
    /// A sentence that Ortelia does not recognize: [`JsonError::message`] keeps it.
    Other,
}

/// A fault of JSON syntax, one per sentence of serde_json.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxFault {
    EofInList,
    EofInObject,
    EofInString,
    EofInValue,
    ExpectedColon,
    ExpectedCommaOrBracket,
    ExpectedCommaOrBrace,
    ExpectedIdent,
    ExpectedValue,
    ExpectedDoubleQuote,
    InvalidEscape,
    InvalidNumber,
    NumberOutOfRange,
    InvalidUnicodeCodePoint,
    ControlCharacterInString,
    KeyMustBeAString,
    ExpectedNumericKey,
    FloatKeyMustBeFinite,
    LoneLeadingSurrogate,
    TrailingComma,
    TrailingCharacters,
    UnexpectedEndOfHexEscape,
    RecursionLimitExceeded,
}

impl SyntaxFault {
    /// The faults with their sentence in serde_json.
    pub const ALL: [(SyntaxFault, &'static str); 23] = [
        (SyntaxFault::EofInList, "EOF while parsing a list"),
        (SyntaxFault::EofInObject, "EOF while parsing an object"),
        (SyntaxFault::EofInString, "EOF while parsing a string"),
        (SyntaxFault::EofInValue, "EOF while parsing a value"),
        (SyntaxFault::ExpectedColon, "expected `:`"),
        (SyntaxFault::ExpectedCommaOrBracket, "expected `,` or `]`"),
        (SyntaxFault::ExpectedCommaOrBrace, "expected `,` or `}`"),
        (SyntaxFault::ExpectedIdent, "expected ident"),
        (SyntaxFault::ExpectedValue, "expected value"),
        (SyntaxFault::ExpectedDoubleQuote, "expected `\"`"),
        (SyntaxFault::InvalidEscape, "invalid escape"),
        (SyntaxFault::InvalidNumber, "invalid number"),
        (SyntaxFault::NumberOutOfRange, "number out of range"),
        (
            SyntaxFault::InvalidUnicodeCodePoint,
            "invalid unicode code point",
        ),
        (
            SyntaxFault::ControlCharacterInString,
            "control character (\\u0000-\\u001F) found while parsing a string",
        ),
        (SyntaxFault::KeyMustBeAString, "key must be a string"),
        (
            SyntaxFault::ExpectedNumericKey,
            "invalid value: expected key to be a number in quotes",
        ),
        (
            SyntaxFault::FloatKeyMustBeFinite,
            "float key must be finite (got NaN or +/-inf)",
        ),
        (
            SyntaxFault::LoneLeadingSurrogate,
            "lone leading surrogate in hex escape",
        ),
        (SyntaxFault::TrailingComma, "trailing comma"),
        (SyntaxFault::TrailingCharacters, "trailing characters"),
        (
            SyntaxFault::UnexpectedEndOfHexEscape,
            "unexpected end of hex escape",
        ),
        (
            SyntaxFault::RecursionLimitExceeded,
            "recursion limit exceeded",
        ),
    ];

    /// The fault of a sentence of serde_json, if it is one of them.
    fn of(sentence: &str) -> Option<SyntaxFault> {
        SyntaxFault::ALL
            .iter()
            .find(|(_, text)| *text == sentence)
            .map(|(fault, _)| *fault)
    }
}

/// The `formatVersion` that a configuration file declares, read before the file itself: a file
/// of another format is then refused for its version, and not for a key or a form that its own
/// format allowed (`$schema` in an older `app.json`). `None` if the text is not a JSON object
/// whose `formatVersion` is a text; the reading of the file then says what is wrong.
pub fn declared_format_version(text: &str) -> Option<String> {
    // No `deny_unknown_fields`: serde skips the other keys without building their values.
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Envelope {
        format_version: Option<String>,
    }
    serde_json::from_str::<Envelope>(text).ok()?.format_version
}

impl JsonError {
    /// The error of `error`, with its kind recognized from serde's sentence.
    pub fn from_serde(error: &serde_json::Error) -> JsonError {
        let message = without_position(error);
        let kind = match error.classify() {
            Category::Syntax | Category::Eof => {
                SyntaxFault::of(&message).map_or(JsonErrorKind::Other, JsonErrorKind::Syntax)
            }
            Category::Data => data_kind(&message),
            // A file read from a text in memory: no reading error.
            Category::Io => JsonErrorKind::Other,
        };
        JsonError {
            line: error.line(),
            column: error.column(),
            kind,
            message,
        }
    }
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {}, column {}: {}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for JsonError {}

impl SyntaxFault {
    /// The identifier of the message of the fault.
    fn message_id(self) -> &'static str {
        match self {
            SyntaxFault::EofInList => "json-eof-in-list",
            SyntaxFault::EofInObject => "json-eof-in-object",
            SyntaxFault::EofInString => "json-eof-in-string",
            SyntaxFault::EofInValue => "json-eof-in-value",
            SyntaxFault::ExpectedColon => "json-expected-colon",
            SyntaxFault::ExpectedCommaOrBracket => "json-expected-comma-or-bracket",
            SyntaxFault::ExpectedCommaOrBrace => "json-expected-comma-or-brace",
            SyntaxFault::ExpectedIdent => "json-expected-ident",
            SyntaxFault::ExpectedValue => "json-expected-value",
            SyntaxFault::ExpectedDoubleQuote => "json-expected-double-quote",
            SyntaxFault::InvalidEscape => "json-invalid-escape",
            SyntaxFault::InvalidNumber => "json-invalid-number",
            SyntaxFault::NumberOutOfRange => "json-number-out-of-range",
            SyntaxFault::InvalidUnicodeCodePoint => "json-invalid-unicode-code-point",
            SyntaxFault::ControlCharacterInString => "json-control-character-in-string",
            SyntaxFault::KeyMustBeAString => "json-key-must-be-a-string",
            SyntaxFault::ExpectedNumericKey => "json-expected-numeric-key",
            SyntaxFault::FloatKeyMustBeFinite => "json-float-key-must-be-finite",
            SyntaxFault::LoneLeadingSurrogate => "json-lone-surrogate",
            SyntaxFault::TrailingComma => "json-trailing-comma",
            SyntaxFault::TrailingCharacters => "json-trailing-characters",
            SyntaxFault::UnexpectedEndOfHexEscape => "json-unexpected-end-of-hex-escape",
            SyntaxFault::RecursionLimitExceeded => "json-recursion-limit-exceeded",
        }
    }
}

impl ToUserMessage for JsonError {
    fn user_message(&self) -> UserMessage {
        let detail = match &self.kind {
            JsonErrorKind::Syntax(fault) => UserMessage::new(fault.message_id()),
            JsonErrorKind::UnknownKey { key, expected } if expected.is_empty() => {
                UserMessage::new("json-unknown-key-none").text("key", shorten(key))
            }
            JsonErrorKind::UnknownKey { key, expected } => UserMessage::new("json-unknown-key")
                .text("key", shorten(key))
                .list("expected", expected),
            JsonErrorKind::MissingKey { key } => {
                UserMessage::new("json-missing-key").text("key", shorten(key))
            }
            JsonErrorKind::UnknownValue { value, expected } if expected.is_empty() => {
                UserMessage::new("json-unknown-value-none").text("value", shorten(value))
            }
            JsonErrorKind::UnknownValue { value, expected } => {
                UserMessage::new("json-unknown-value")
                    .text("value", shorten(value))
                    .list("expected", expected)
            }
            JsonErrorKind::DuplicateKey { key } => {
                UserMessage::new("json-duplicate-key").text("key", shorten(key))
            }
            JsonErrorKind::WrongType { found, expected } => UserMessage::new("json-wrong-type")
                .text("found", shorten(found))
                .text("expected", expected),
            JsonErrorKind::WrongValue { found, expected } => UserMessage::new("json-wrong-value")
                .text("found", shorten(found))
                .text("expected", expected),
            JsonErrorKind::Other => UserMessage::new("json-other").text("message", &self.message),
        };
        UserMessage::new("json-position")
            .count("line", self.line)
            .count("column", self.column)
            .message("detail", detail)
    }
}

/// The message of a serde_json error without the ` at line L column C` that ends it.
fn without_position(error: &serde_json::Error) -> String {
    let message = error.to_string();
    let suffix = format!(" at line {} column {}", error.line(), error.column());
    match message.strip_suffix(&suffix) {
        Some(stripped) => stripped.to_owned(),
        None => message,
    }
}

/// The kind of an error of data (a sentence of `serde::de::Error`).
fn data_kind(message: &str) -> JsonErrorKind {
    if let Some(rest) = message.strip_prefix("unknown field `") {
        if let Some((key, expected)) = name_and_allowed(rest) {
            return JsonErrorKind::UnknownKey { key, expected };
        }
    } else if let Some(rest) = message.strip_prefix("unknown variant `") {
        if let Some((value, expected)) = name_and_allowed(rest) {
            return JsonErrorKind::UnknownValue { value, expected };
        }
    } else if let Some(key) = quoted_to_end(message, "missing field `") {
        return JsonErrorKind::MissingKey { key };
    } else if let Some(key) = quoted_to_end(message, "duplicate field `") {
        return JsonErrorKind::DuplicateKey { key };
    } else if let Some((found, expected)) = found_and_expected(message, "invalid type: ") {
        return JsonErrorKind::WrongType { found, expected };
    } else if let Some((found, expected)) = found_and_expected(message, "invalid value: ") {
        return JsonErrorKind::WrongValue { found, expected };
    }
    JsonErrorKind::Other
}

/// After "unknown field `": the name, then the names allowed, from "x`, expected `a` or `b`",
/// "x`, expected one of `a`, `b`, `c`" or "x`, there are no fields".
fn name_and_allowed(rest: &str) -> Option<(String, Vec<String>)> {
    if let Some((name, allowed)) = rest.rsplit_once("`, expected ") {
        return Some((name.to_owned(), quoted_names(allowed)));
    }
    let (name, _) = rest.rsplit_once("`, there are no ")?;
    Some((name.to_owned(), Vec::new()))
}

/// The names between backquotes of `text`: `` `a`, `b` `` gives `a` and `b`. The names of the
/// keys and values of the configuration have no backquote.
fn quoted_names(text: &str) -> Vec<String> {
    // The pieces between two backquotes are the odd pieces.
    text.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// The name of "missing field `x`": what follows `prefix`, without the final backquote.
fn quoted_to_end(message: &str, prefix: &str) -> Option<String> {
    let name = message.strip_prefix(prefix)?.strip_suffix('`')?;
    Some(name.to_owned())
}

/// What was found and what was expected, from "invalid type: string \"x\", expected u32". The
/// last ", expected " separates them: what was found may be a text of the file, which could
/// hold it; serde's descriptions of what is expected do not.
fn found_and_expected(message: &str, prefix: &str) -> Option<(String, String)> {
    let (found, expected) = message.strip_prefix(prefix)?.rsplit_once(", expected ")?;
    Some((found.to_owned(), expected.to_owned()))
}

#[cfg(test)]
mod tests;
