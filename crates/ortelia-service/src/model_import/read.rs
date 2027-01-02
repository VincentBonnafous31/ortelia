//! The first step: what a JSON file holds, class by class, without any conclusion.
//!
//! The file is read as a stream, like a source ([`crate::json`]): only the different keys and
//! class names are kept, with what was seen of their values. The keys of the current objects wait
//! for the end of their object, because `_type_`, which gives the class, may come last.

use std::collections::HashMap;
use std::fmt;
use std::io::{BufReader, Read};

use ortelia_model::metamodel::AttrType;
use ortelia_model::value::base_type_of_text;
use serde::de::{self, DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};

use super::{FileKind, ImportError, MAX_ELEMENTS, can_name_class, class_name};
use crate::json::{BUFFER_SIZE, TYPE_KEY, error_kind, skip_seq};

/// The most literals of an enum.
const MAX_LITERALS: usize = 20;

/// The kinds of values seen for a key: a set of bits, joined by `|`.
pub(super) mod kind {
    pub const NULL: u16 = 1;
    pub const BOOL: u16 = 1 << 1;
    pub const INT: u16 = 1 << 2;
    pub const FLOAT: u16 = 1 << 3;
    pub const DATE: u16 = 1 << 4;
    pub const DATE_TIME: u16 = 1 << 5;
    /// A text that can be the literal of an enum.
    pub const LITERAL: u16 = 1 << 6;
    pub const TEXT: u16 = 1 << 7;
    pub const OBJECT: u16 = 1 << 8;
    pub const LIST: u16 = 1 << 9;
    /// An object was held, alone or in a list.
    pub const HELD: u16 = 1 << 10;
    /// The `_type_` of an object is not the name of a class.
    pub const BAD_TYPE: u16 = 1 << 11;
    /// An object was given twice for the same key of the same object.
    pub const REPEATED: u16 = 1 << 12;

    /// Its classes would inherit from each other: set by the conclusions.
    pub const CYCLE: u16 = 1 << 13;

    pub const NUMBER: u16 = INT | FLOAT;
    pub const ANY_TEXT: u16 = DATE | DATE_TIME | LITERAL | TEXT;
}

/// What was seen of the values of a key.
#[derive(Debug, Clone, Default)]
pub(super) struct Seen {
    pub kinds: u16,
    /// The kinds of what its lists hold, objects excepted.
    pub elements: u16,
    /// The different literals, alone or in a list, in the order of the file: at most
    /// [`MAX_LITERALS`], beyond which they are given up and a [`kind::LITERAL`] is a
    /// [`kind::TEXT`] too.
    pub literals: Vec<Box<str>>,
    /// The classes that `_type_` names, by index.
    pub named: Vec<usize>,
}

impl Seen {
    fn of(kinds: u16) -> Seen {
        Seen {
            kinds,
            ..Seen::default()
        }
    }

    pub fn has(&self, kinds: u16) -> bool {
        self.kinds & kinds != 0
    }

    /// What is seen of a list that holds this value, which is not an object.
    fn in_list(self) -> Seen {
        Seen {
            kinds: kind::LIST,
            elements: self.kinds,
            literals: self.literals,
            named: Vec::new(),
        }
    }

    pub fn merge(&mut self, other: Seen) {
        self.kinds |= other.kinds;
        self.elements |= other.elements;
        for class in other.named {
            if !self.named.contains(&class) {
                self.named.push(class);
            }
        }
        if (self.kinds | self.elements) & kind::TEXT != 0 {
            self.literals = Vec::new();
            return;
        }
        for literal in other.literals {
            if !self.literals.contains(&literal) {
                self.literals.push(literal);
            }
        }
        if self.literals.len() > MAX_LITERALS {
            for kinds in [&mut self.kinds, &mut self.elements] {
                if *kinds & kind::LITERAL != 0 {
                    *kinds |= kind::TEXT;
                }
            }
            self.literals = Vec::new();
        }
    }
}

/// A key of the objects of a class.
#[derive(Debug, Clone)]
pub(super) struct SeenFeature {
    pub key: Box<str>,
    /// Where the key was first met: `stations.capteurs`.
    pub path: String,
    pub seen: Seen,
    /// The class that the key itself gives to the objects it holds, by index.
    pub place: Option<usize>,
    /// The number of the last object that had the key.
    last_object: u64,
}

/// A class: that of a key, or one named by `_type_`.
#[derive(Debug, Clone, Default)]
pub(super) struct SeenClass {
    pub name: String,
    /// A `_type_` of the file gives this name, which must be kept.
    pub is_named: bool,
    /// At least one object is of this very class.
    pub has_objects: bool,
    pub features: Vec<SeenFeature>,
    by_key: HashMap<u32, usize>,
}

/// What a file holds.
#[derive(Debug)]
pub(super) struct SeenFile {
    pub classes: Vec<SeenClass>,
    /// The class of the root, by index.
    pub root: usize,
    /// For a file that holds a list, the key given to its objects.
    pub list: Option<String>,
    /// The object of the file has a `_type_` that is not the name of a class.
    pub bad_root_type: bool,
}

/// Reads a whole file; `list` is the key given to the objects of a file that holds a list.
pub(super) fn read(reader: impl Read, list: &str) -> Result<SeenFile, ImportError> {
    let mut state = State::default();
    state.classes.push(SeenClass::default());
    let list_key = state.key(list).expect("the first key");
    let reader = BufReader::with_capacity(BUFFER_SIZE, reader);
    let mut de = serde_json::Deserializer::from_reader(reader);
    let seed = ValueSeed {
        state: &mut state,
        holder: Holder::File { list: list_key },
    };
    let seen = match seed
        .deserialize(&mut de)
        .and_then(|seen| de.end().map(|()| seen))
    {
        Ok(seen) => seen,
        Err(_) if state.is_full => return Err(ImportError::TooManyKeys(FileKind::Data)),
        Err(error) => return Err(ImportError::read(error_kind(&error))),
    };
    let holds_list = seen.has(kind::LIST);
    if !seen.has(kind::HELD) || seen.elements != 0 {
        return Err(ImportError::NoObject(FileKind::Data));
    }
    let bad_root_type = !holds_list && seen.has(kind::BAD_TYPE);
    let mut root = 0;
    if holds_list {
        // The file is read as an object that holds this list.
        state.path.clear();
        if state.pour(0, vec![(list_key, seen)]).is_err() {
            return Err(ImportError::TooManyKeys(FileKind::Data));
        }
    } else if let Some(&named) = seen.named.first() {
        root = named;
    }
    Ok(SeenFile {
        classes: state.classes,
        root,
        list: holds_list.then(|| list.to_owned()),
        bad_root_type,
    })
}

/// The file has more than [`MAX_ELEMENTS`] keys, classes or properties.
#[derive(Debug)]
struct Full;

#[derive(Default)]
struct State {
    keys: Vec<Box<str>>,
    key_ids: HashMap<Box<str>, u32>,
    /// By key, the class of the object and that of the objects of the list it holds, once known:
    /// the name of a class is made once.
    places: Vec<[Option<usize>; 2]>,
    classes: Vec<SeenClass>,
    by_name: HashMap<String, usize>,
    /// The keys from the root to the current object.
    path: Vec<u32>,
    objects: u64,
    features: usize,
    is_full: bool,
}

impl State {
    fn check_room(&mut self, count: usize) -> Result<(), Full> {
        if count < MAX_ELEMENTS {
            return Ok(());
        }
        self.is_full = true;
        Err(Full)
    }

    /// The number of a key: a key read again costs no allocation.
    fn key(&mut self, key: &str) -> Result<u32, Full> {
        if let Some(&id) = self.key_ids.get(key) {
            return Ok(id);
        }
        self.check_room(self.keys.len())?;
        let id = self.keys.len() as u32;
        self.keys.push(key.into());
        self.places.push([None; 2]);
        self.key_ids.insert(key.into(), id);
        Ok(id)
    }

    fn class(&mut self, name: String) -> Result<usize, Full> {
        if let Some(&class) = self.by_name.get(&name) {
            return Ok(class);
        }
        self.check_room(self.classes.len())?;
        let class = self.classes.len();
        self.classes.push(SeenClass {
            name: name.clone(),
            ..SeenClass::default()
        });
        self.by_name.insert(name, class);
        Ok(class)
    }

    /// The class of the objects that a key holds.
    fn place(&mut self, key: u32, is_list: bool) -> Result<usize, Full> {
        if let Some(class) = self.places[key as usize][usize::from(is_list)] {
            return Ok(class);
        }
        let class = self.class(class_name(&self.keys[key as usize], is_list))?;
        self.places[key as usize][usize::from(is_list)] = Some(class);
        Ok(class)
    }

    /// Gives the keys of an object to its class.
    fn pour(&mut self, class: usize, values: Vec<(u32, Seen)>) -> Result<(), Full> {
        self.objects += 1;
        let object = self.objects;
        self.classes[class].has_objects = true;
        for (key, mut seen) in values {
            let known = self.classes[class].by_key.get(&key).copied();
            let place = match known.and_then(|index| self.classes[class].features[index].place) {
                None if seen.has(kind::OBJECT | kind::LIST) => {
                    Some(self.place(key, seen.has(kind::LIST))?)
                }
                place => place,
            };
            if let Some(index) = known {
                let feature = &mut self.classes[class].features[index];
                if feature.last_object == object {
                    seen.kinds |= kind::REPEATED;
                }
                feature.last_object = object;
                feature.place = place;
                feature.seen.merge(seen);
                continue;
            }
            self.check_room(self.features)?;
            self.features += 1;
            let path: Vec<&str> = (self.path.iter().chain([&key]))
                .map(|&key| &*self.keys[key as usize])
                .collect();
            let feature = SeenFeature {
                key: self.keys[key as usize].clone(),
                path: path.join("."),
                seen,
                place,
                last_object: object,
            };
            let class = &mut self.classes[class];
            class.by_key.insert(key, class.features.len());
            class.features.push(feature);
        }
        Ok(())
    }
}

/// Turns [`Full`] into the error that stops serde; [`State::is_full`] tells it from the others.
fn stop<E: de::Error>(_: Full) -> E {
    E::custom("too many keys")
}

/// What holds the value being read.
#[derive(Clone, Copy)]
enum Holder {
    /// The file itself; `list` is the key of its objects if it holds a list.
    File {
        list: u32,
    },
    Key(u32),
    /// A list, whose objects are of the class `place` unless `_type_` says otherwise.
    List {
        place: usize,
    },
}

/// Reads a value and returns what it is; the objects in it go to their classes.
struct ValueSeed<'s> {
    state: &'s mut State,
    holder: Holder,
}

impl<'de> DeserializeSeed<'de> for ValueSeed<'_> {
    type Value = Seen;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Seen, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for ValueSeed<'_> {
    type Value = Seen;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a JSON value")
    }

    fn visit_unit<E: de::Error>(self) -> Result<Seen, E> {
        Ok(Seen::of(kind::NULL))
    }

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<Seen, E> {
        Ok(Seen::of(kind::BOOL))
    }

    fn visit_i64<E: de::Error>(self, _: i64) -> Result<Seen, E> {
        Ok(Seen::of(kind::INT))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Seen, E> {
        // Beyond `i64::MAX`, the reader of data gives a float.
        let fits = i64::try_from(value).is_ok();
        Ok(Seen::of(if fits { kind::INT } else { kind::FLOAT }))
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Seen, E> {
        Ok(Seen::of(kind::FLOAT))
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Seen, E> {
        if is_literal(text) {
            return Ok(Seen {
                literals: vec![text.into()],
                ..Seen::of(kind::LITERAL)
            });
        }
        Ok(Seen::of(match base_type_of_text(text) {
            AttrType::Date => kind::DATE,
            AttrType::DateTime => kind::DATE_TIME,
            _ => kind::TEXT,
        }))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Seen, A::Error> {
        let state = self.state;
        let place = match self.holder {
            Holder::File { list } => {
                state.path.push(list);
                state.place(list, true).map_err(stop)?
            }
            Holder::Key(key) => state.place(key, true).map_err(stop)?,
            // A list in a list: nothing of it is kept.
            Holder::List { .. } => {
                skip_seq(seq)?;
                return Ok(Seen::of(kind::LIST));
            }
        };
        let mut all = Seen::of(kind::LIST);
        while let Some(mut seen) = seq.next_element_seed(ValueSeed {
            state: &mut *state,
            holder: Holder::List { place },
        })? {
            if seen.has(kind::OBJECT) {
                seen.kinds &= !kind::OBJECT;
                all.merge(seen);
            } else {
                all.merge(seen.in_list());
            }
        }
        Ok(all)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Seen, A::Error> {
        let state = self.state;
        let place = match self.holder {
            Holder::File { .. } => 0,
            Holder::Key(key) => state.place(key, false).map_err(stop)?,
            Holder::List { place } => place,
        };
        let mut values: Vec<(u32, Seen)> = Vec::new();
        // Of `_type_`: `Some(None)` if it cannot be the name of a class.
        let mut type_name: Option<Option<String>> = None;
        while let Some(key) = map.next_key_seed(KeySeed { state: &mut *state })? {
            let Some(key) = key else {
                let value: serde_json::Value = map.next_value()?;
                let read = (value.as_str())
                    .filter(|name| can_name_class(name))
                    .map(str::to_owned);
                type_name = Some(match type_name {
                    // The reader of data refuses two names that differ.
                    Some(first) if first != read => None,
                    _ => read,
                });
                continue;
            };
            state.path.push(key);
            let seen = map.next_value_seed(ValueSeed {
                state: &mut *state,
                holder: Holder::Key(key),
            })?;
            state.path.pop();
            values.push((key, seen));
        }
        let mut seen = Seen::of(kind::OBJECT | kind::HELD);
        let class = match type_name {
            None => place,
            Some(Some(name)) => {
                let class = state.class(name).map_err(stop)?;
                state.classes[class].is_named = true;
                seen.named.push(class);
                class
            }
            Some(None) => {
                seen.kinds |= kind::BAD_TYPE;
                // Nothing can be said of the object, except for the root, which has no name yet.
                if !matches!(self.holder, Holder::File { .. }) {
                    return Ok(seen);
                }
                place
            }
        };
        state.pour(class, values).map_err(stop)?;
        Ok(seen)
    }
}

/// Reads a key: its number, or `None` for `_type_`.
struct KeySeed<'s> {
    state: &'s mut State,
}

impl<'de> DeserializeSeed<'de> for KeySeed<'_> {
    type Value = Option<u32>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Option<u32>, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl Visitor<'_> for KeySeed<'_> {
    type Value = Option<u32>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a key")
    }

    fn visit_str<E: de::Error>(self, key: &str) -> Result<Option<u32>, E> {
        if key == TYPE_KEY {
            return Ok(None);
        }
        self.state.key(key).map(Some).map_err(stop)
    }
}

/// `true` for a text written like a literal: capitals and `_`, a letter first, two characters at
/// least. No digit: `PT100` is a code rather than a literal.
fn is_literal(text: &str) -> bool {
    text.len() >= 2
        && text.as_bytes()[0].is_ascii_uppercase()
        && text.bytes().all(|b| b.is_ascii_uppercase() || b == b'_')
}
