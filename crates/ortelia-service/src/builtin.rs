//! The files built into Ortelia under a reserved name: the application of design (the model
//! editor) is read from `ortelia:design/…`, without a file on the disk.
//!
//! The files are included in the executable when it is compiled (`include_bytes!`), like the
//! resources of a Java jar read by `getResourceAsStream`. A reserved name is a path whose text
//! starts with [`DESIGN_PREFIX`]: it is joined and split like any path, so that a file of the
//! application of design cites another by a relative name (`base-types.json`,
//! `icons/classe.svg`), resolved from `ortelia:design/` as a relative path is from the folder of
//! `app.json`. [`read`] is the only reader of the files of an application: it returns the
//! bytes of a built-in file, or reads the disk.

use std::borrow::Cow;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// The start of the name of a file of the application of design.
pub const DESIGN_PREFIX: &str = "ortelia:design/";

/// The source of the application of design that holds the model edited.
pub const DESIGN_MODEL_SOURCE: &str = "modele";

/// The source of the application of design that holds the configuration edited, the `app.json` of
/// an application.
pub const DESIGN_APP_SOURCE: &str = "application";

/// The `app.json` of the application of design.
pub fn design_app() -> PathBuf {
    PathBuf::from(format!("{DESIGN_PREFIX}app.json"))
}

/// A file of `builtin/design/`: its name in the folder and its bytes.
macro_rules! file {
    ($name:literal) => {
        (
            $name,
            include_bytes!(concat!("../builtin/design/", $name)).as_slice(),
        )
    };
}

/// The files of the application of design, by their name in `ortelia:design/`.
const DESIGN_FILES: &[(&str, &[u8])] = &[
    file!("app.json"),
    file!("editor.model.json"),
    file!("base-types.json"),
    // The units that the conversions know, for the dialog that chooses one.
    ("units.json", ortelia_config::BUILTIN_UNITS.as_bytes()),
    file!("icons/attribut.svg"),
    file!("icons/classe.svg"),
    file!("icons/classe-abstraite.svg"),
    file!("icons/condition.svg"),
    file!("icons/contrainte.svg"),
    file!("icons/enumere.svg"),
    file!("icons/espace.svg"),
    file!("icons/import.svg"),
    file!("icons/intervalle.svg"),
    file!("icons/litteral.svg"),
    file!("icons/modele.svg"),
    file!("icons/multiple.svg"),
    file!("icons/package.svg"),
    file!("icons/reference.svg"),
    file!("icons/type-de-base.svg"),
    file!("icons/type-de-donnee.svg"),
    file!("icons/types-de-base.svg"),
    file!("icons/un.svg"),
    file!("icons/un-ou-plus.svg"),
    file!("icons/application.svg"),
    file!("icons/langue.svg"),
    file!("icons/icone.svg"),
    file!("icons/style.svg"),
    file!("icons/unite.svg"),
    file!("icons/source.svg"),
    file!("icons/canal.svg"),
    file!("icons/action.svg"),
    file!("icons/action-creer.svg"),
    file!("icons/action-supprimer.svg"),
    file!("icons/action-nouvelle-source.svg"),
    file!("icons/action-ouvrir-source.svg"),
    file!("icons/action-recharger-source.svg"),
    file!("icons/action-enregistrer-source.svg"),
    file!("icons/action-enregistrer-source-sous.svg"),
    file!("icons/action-tout-enregistrer.svg"),
    file!("icons/action-quitter.svg"),
    file!("icons/action-mode-design.svg"),
    file!("icons/action-synchroniser.svg"),
    file!("icons/action-synchroniser-presentations.svg"),
    file!("icons/action-importer-modele.svg"),
    file!("icons/action-exporter-csv.svg"),
    file!("icons/action-exporter-json.svg"),
    file!("icons/action-exporter-xml.svg"),
    file!("icons/action-ouvrir-fenetre.svg"),
    file!("icons/presentation.svg"),
    file!("icons/jeu.svg"),
    file!("icons/selecteur.svg"),
    file!("icons/createur.svg"),
    file!("icons/fenetre.svg"),
    file!("icons/vue.svg"),
    file!("icons/pile.svg"),
    file!("icons/split.svg"),
    file!("icons/libelle.svg"),
    file!("icons/champ.svg"),
    file!("icons/groupe.svg"),
    file!("icons/onglets.svg"),
    file!("icons/onglet.svg"),
    file!("icons/separateur.svg"),
    file!("icons/menu.svg"),
];

/// The files of the application of design: their name in `ortelia:design/` and their bytes.
pub fn design_files() -> &'static [(&'static str, &'static [u8])] {
    DESIGN_FILES
}

/// The name of `path` in `ortelia:design/`, with `/` between its segments (a path joined
/// under Windows has `\\`), or `None` for a path that is not reserved.
fn design_name(path: &Path) -> Option<String> {
    let text = path.to_string_lossy().replace('\\', "/");
    text.strip_prefix(DESIGN_PREFIX).map(str::to_owned)
}

/// Whether `path` is the reserved name of a built-in file, which is never written.
pub fn is_builtin(path: &Path) -> bool {
    design_name(path).is_some()
}

/// The bytes of the file `path`: those of a built-in file, borrowed, or those read on the disk.
/// A reserved name that designates no built-in file is not found
/// ([`io::ErrorKind::NotFound`]), as a file missing on the disk.
pub fn read(path: &Path) -> io::Result<Cow<'static, [u8]>> {
    match design_name(path) {
        Some(name) => design_bytes(&name).map(Cow::Borrowed),
        None => std::fs::read(path).map(Cow::Owned),
    }
}

/// The bytes of the file `name` of the application of design.
fn design_bytes(name: &str) -> io::Result<&'static [u8]> {
    DESIGN_FILES
        .iter()
        .find(|(file, _)| *file == name)
        .map(|(_, bytes)| *bytes)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such built-in file"))
}

/// The file `path` opened to be read as a stream: a source of data read without holding the whole
/// file in memory (a file on the disk is not read before its parsing), or a built-in file.
pub fn open(path: &Path) -> io::Result<Box<dyn Read>> {
    Ok(match design_name(path) {
        Some(name) => Box::new(design_bytes(&name)?),
        None => Box::new(std::fs::File::open(path)?),
    })
}

/// The text of the file `path`, read by [`read`]; a text that is not UTF-8 is invalid data, as
/// `std::fs::read_to_string` says.
pub fn read_to_string(path: &Path) -> io::Result<String> {
    let bytes = read(path)?;
    String::from_utf8(bytes.into_owned()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )
    })
}

#[cfg(test)]
mod tests;
