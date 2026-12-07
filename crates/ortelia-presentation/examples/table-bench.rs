//! Measure of the table view on a directory application, for the thresholds of the
//! specification (sort and filter under 200 ms, preparation of the filter under a second), of the
//! unfolding of the directory in the tree (under 200 ms), of the validation of the document
//! (under 200 ms), and of the writing of its first source (aim: under a second for 100 000
//! persons).
//!
//! ```text
//! cargo xtask gen-data --model annuaire --count 100000 --out ~/annuaire-100k
//! cargo run --release -p ortelia-presentation --example table-bench -- ~/annuaire-100k
//! ```
//!
//! Each step goes through the presentation as the interface does: an intent, then the
//! `prepare` of the next frame, which is what is timed. Always in release: a debug build is
//! ten times slower.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use ortelia_model::validation::validate;
use ortelia_presentation::{AppState, Intent, MainContent, TableIntent, TreeIntent, ViewRef};
use ortelia_service::app::AppContext;

/// A step of the measure: its name, its time, and the rows shown after it (none before the
/// first `prepare`).
struct Step {
    name: &'static str,
    time: Duration,
    rows: Option<usize>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [folder] = args.as_slice() else {
        eprintln!("usage: table-bench <folder of an application, or its app.json>");
        return ExitCode::from(2);
    };
    let path = app_file(Path::new(folder));
    match measure(&path) {
        Ok(steps) => {
            print!("{}", report(&steps));
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for error in errors {
                eprintln!("table-bench: {error}");
            }
            ExitCode::FAILURE
        }
    }
}

/// The `app.json` of a folder, or the file given.
fn app_file(path: &Path) -> PathBuf {
    if path.is_dir() {
        path.join("app.json")
    } else {
        path.to_owned()
    }
}

/// Opens the application, then times the steps; the errors of the opening otherwise.
fn measure(path: &Path) -> Result<Vec<Step>, Vec<String>> {
    let mut steps = Vec::new();

    let start = Instant::now();
    let mut state = AppState::open(path);
    let opening = start.elapsed();
    if !state.open_errors().is_empty() {
        return Err(state.open_errors());
    }
    // The table measured, and to which the intents go: the first of the window.
    let view = first_view(&state, |view| matches!(view, ViewRef::Table(_)))
        .ok_or_else(|| vec!["the window has no table".to_owned()])?;
    steps.push(Step {
        name: "opening (reading of the files included)",
        time: opening,
        rows: None,
    });

    // The sort of `app.json` (`nom` then `prenom`), with the folding of their texts.
    steps.push(timed(
        &mut state,
        &view,
        "initial sort (nom, prenom; keys folded)",
        None,
    ));
    // A click on `nom`: sorted on it alone, descending (it was ascending), keys kept.
    let click = Intent::table(
        &view,
        TableIntent::SortBy {
            column: 0,
            add: false,
        },
    );
    steps.push(timed(&mut state, &view, "sort by nom", Some(click)));
    // The first character typed builds the text of each row, then filters.
    let first = Intent::table(&view, TableIntent::SetFilter("d".into()));
    steps.push(timed(
        &mut state,
        &view,
        "preparation of the filter (\"d\")",
        Some(first),
    ));
    let dup = Intent::table(&view, TableIntent::SetFilter("dup".into()));
    steps.push(timed(&mut state, &view, "filter \"dup\"", Some(dup)));
    steps.extend(timed_unfolding(&mut state));
    // The application opened again by the service, which gives its document; that opening is
    // not timed.
    let context = AppContext::open(path).map_err(|error| vec![error.to_string()])?;
    steps.push(timed_validation(&context));
    steps.push(timed_writing(&context)?);
    Ok(steps)
}

/// Dispatches `intent`, then times the `prepare` that follows; counts the rows of the table
/// view `view`.
fn timed(state: &mut AppState, view: &str, name: &'static str, intent: Option<Intent>) -> Step {
    if let Some(intent) = intent {
        state.dispatch(intent);
    }
    let start = Instant::now();
    state.prepare();
    let time = start.elapsed();
    Step {
        name,
        time,
        rows: Some(rows(state, view)),
    }
}

/// Times the unfolding of the second row of the first tree view of the window (in the directory,
/// the directory itself), folded first: the intent, which computes the rows again, and the
/// `prepare` that follows. `None` without tree view, or if the row cannot be unfolded.
fn timed_unfolding(state: &mut AppState) -> Option<Step> {
    let view = first_view(state, |view| matches!(view, ViewRef::Tree(_)))?;
    let toggle = || Intent::tree(&view, TreeIntent::Toggle { row: 1 });
    let unfolded = |state: &AppState| matches!(state.view(&view), Some(ViewRef::Tree(tree)) if tree.expanded(1));
    if !unfolded(state) {
        return None;
    }
    state.dispatch(toggle());
    state.prepare();
    let start = Instant::now();
    state.dispatch(toggle());
    state.prepare();
    let time = start.elapsed();
    let rows = match state.view(&view) {
        Some(ViewRef::Tree(tree)) => tree.row_count(),
        _ => 0,
    };
    Some(Step {
        name: "unfolding of the directory in the tree",
        time,
        rows: Some(rows),
    })
}

/// Times the validation of the whole document, as the presentation does at each revision; the
/// rows are the problems found.
fn timed_validation(context: &AppContext) -> Step {
    let start = Instant::now();
    let problems = validate(context.document().store());
    Step {
        name: "validation of the document",
        time: start.elapsed(),
        rows: Some(problems.len()),
    }
}

/// Times the writing of the first source of the application into a temporary folder, never
/// into its own file, through a temporary file renamed afterwards, as Enregistrer does.
fn timed_writing(context: &AppContext) -> Result<Step, Vec<String>> {
    if context.sources().is_empty() {
        return Err(vec!["the application has no source".to_owned()]);
    }
    let dir = tempfile::tempdir().map_err(|error| vec![error.to_string()])?;
    let start = Instant::now();
    let written = context
        .write_source(0, &dir.path().join("data.json"))
        .map_err(|error| vec![error.to_string()])?;
    Ok(Step {
        name: "writing of the first source (temporary folder)",
        time: start.elapsed(),
        rows: Some(written),
    })
}

/// The identifier of the first view of the window whose widget is `wanted`.
fn first_view(state: &AppState, wanted: impl Fn(&ViewRef<'_>) -> bool) -> Option<String> {
    let MainContent::Layout(layout) = state.content() else {
        return None;
    };
    layout
        .views()
        .into_iter()
        .map(|view| view.id())
        .find(|id| state.view(id).is_some_and(|view| wanted(&view)))
        .map(str::to_owned)
}

/// The number of rows shown by the table view `view`.
fn rows(state: &AppState, view: &str) -> usize {
    match state.view(view) {
        Some(ViewRef::Table(table)) => table.row_count(),
        _ => 0,
    }
}

/// The steps as a Markdown table.
fn report(steps: &[Step]) -> String {
    let mut text = String::from("| Step | Time (ms) | Rows |\n|---|---:|---:|\n");
    for step in steps {
        let rows = step.rows.map_or("–".to_owned(), |rows| rows.to_string());
        text += &format!(
            "| {} | {:.1} | {rows} |\n",
            step.name,
            step.time.as_secs_f64() * 1000.0,
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The measure runs on `examples/annuaire` (the times of a debug build mean nothing).
    #[test]
    fn measure_of_the_directory_example() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/annuaire");
        let steps = measure(&app_file(&folder)).unwrap_or_else(|errors| panic!("{errors:?}"));
        let rows: Vec<usize> = steps.iter().filter_map(|step| step.rows).collect();
        // 10 persons; `d` is in `Dupont`, `Durand`, `Richard`… and `dup` only in `Dupont`.
        // Then the tree unfolded (the root, the directory and its 10 persons), no validation
        // problem, and the 10 persons written.
        assert_eq!(rows, [10, 10, rows[2], 1, 12, 0, 10]);
        assert!(rows[2] < 10, "{rows:?}");
        let report = report(&steps);
        assert_eq!(report.lines().count(), 2 + steps.len(), "{report}");
        assert!(report.contains("filter \"dup\""), "{report}");
    }

    #[test]
    fn opening_errors_are_returned() {
        let dir = tempfile::tempdir().expect("temp dir");
        let errors = measure(&dir.path().join("app.json")).err().expect("errors");
        assert!(errors[0].contains("app.json"), "{errors:?}");
    }
}
