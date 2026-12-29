//! The folding of texts, for the sort and the filter of tables: lowercase, then canonical
//! decomposition (NFD) and removal of the combining marks, such as accents. `Émile` and `emile`
//! fold to the same text.
//!
//! It is not a linguistic collation (ICU): it is enough for French and English, and it gives a
//! key computed once per text, which keeps the sort of 100 000 rows fast. Everything goes
//! through [`fold`], which can be replaced.

use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_normalizer::properties::CanonicalCombiningClassMapBorrowed;

/// The folded form of `text`.
pub fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    fold_into(text, &mut folded);
    folded
}

/// Appends the folded form of `text` to `out`, without allocating a string per text.
pub fn fold_into(text: &str, out: &mut String) {
    // Most texts are plain ASCII: no accent to remove, and a much cheaper lowercase.
    if text.is_ascii() {
        out.extend(text.chars().map(|c| c.to_ascii_lowercase()));
        return;
    }
    // Both are constant data compiled into the program: creating them costs nothing.
    let nfd = DecomposingNormalizerBorrowed::new_nfd();
    let classes = CanonicalCombiningClassMapBorrowed::new();
    // `flat_map`: a character may lowercase to several (`İ` gives `i` and a combining dot).
    let lowercase = text.chars().flat_map(char::to_lowercase);
    // A combining mark has a non-zero canonical combining class (230 for the acute accent).
    out.extend(
        nfd.normalize_iter(lowercase)
            .filter(|&c| classes.get_u8(c) == 0),
    );
}

/// Between two cells in the text of a row: a word of a filter, cut at the spaces, cannot hold
/// it, so "each word in at least one cell" is "each word in the text of the row".
const CELL_SEPARATOR: char = '\u{1F}';

/// Appends a cell to `row`, the text of a row prepared for a filter.
pub fn push_cell(cell: &str, row: &mut String) {
    fold_into(cell, row);
    row.push(CELL_SEPARATOR);
}

/// The words of the filter of a table, folded.
pub struct FilterWords(Vec<String>);

impl FilterWords {
    pub fn new(filter: &str) -> FilterWords {
        let folded = fold(filter);
        FilterWords(folded.split_whitespace().map(str::to_owned).collect())
    }

    /// `true` for a filter that keeps every row.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `true` if each word is in one of the cells of `row` (see [`push_cell`]).
    pub fn all_in(&self, row: &str) -> bool {
        self.0.iter().all(|word| row.contains(word.as_str()))
    }
}

#[cfg(test)]
mod tests;
