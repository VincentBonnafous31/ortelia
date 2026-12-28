//! The check of the languages, of the sources and of the channels.

use ortelia_model::metamodel::{ClassId, Model};

use super::checked::{CheckedChannel, CheckedModelImports, CheckedSource, TargetPath};
use super::paths::resolve_target;
use crate::app::{ChannelDef, ModelImportsSourceDef, SourceDef, Widget};
use crate::error::{ConfigError, ConfigWarning};
use crate::location::{Errors, Warnings};

/// Checks the declared channels: each identifier once. Gives them without sender nor receiver;
/// the check of the window fills them.
pub(super) fn check_channels(defs: &[ChannelDef], errors: &mut Errors<'_>) -> Vec<CheckedChannel> {
    let mut channels: Vec<CheckedChannel> = Vec::new();
    for (index, def) in defs.iter().enumerate() {
        let earlier = defs[..index].iter().filter(|d| d.id == def.id).count();
        let errors = &mut errors.at(&format!("channels[{index}]"));
        // Reported once, at the second declaration.
        if earlier == 1 {
            errors.push(
                "id",
                ConfigError::DuplicateChannel {
                    channel: def.id.clone(),
                },
            );
        }
        if earlier > 0 {
            continue;
        }
        channels.push(CheckedChannel {
            id: def.id.clone(),
            senders: Vec::new(),
            receivers: Vec::new(),
        });
    }
    channels
}

/// The channels of the widget of a view: each one declared, and received once. The view is
/// added to the senders and the receivers of its channels.
pub(super) fn check_widget_channels(
    view: &str,
    widget: &Widget,
    channels: &mut [CheckedChannel],
    errors: &mut Errors<'_>,
) {
    let unknown = |channel: &str| ConfigError::UnknownChannel {
        view: view.to_owned(),
        channel: channel.to_owned(),
    };
    if let Some(send) = widget.send() {
        match channels.iter_mut().find(|c| c.id == send) {
            Some(channel) => channel.senders.push(view.to_owned()),
            None => errors.push("send", unknown(send)),
        }
    }
    let receive = widget.receive();
    for (index, name) in receive.iter().enumerate() {
        let earlier = receive[..index].iter().filter(|n| *n == name).count();
        // Reported once, at the second occurrence.
        if earlier == 1 {
            errors.push(
                "receive",
                ConfigError::DuplicateReceive {
                    view: view.to_owned(),
                    channel: name.clone(),
                },
            );
        }
        if earlier > 0 {
            continue;
        }
        match channels.iter_mut().find(|c| c.id == *name) {
            Some(channel) => channel.receivers.push(view.to_owned()),
            None => errors.push("receive", unknown(name)),
        }
    }
}

/// The warnings of the channels: received but never sent, or not used at all. A channel sent
/// but not received is normal: a master whose details will come later.
pub(super) fn channel_warnings(channels: &[CheckedChannel], warnings: &mut Warnings<'_>) {
    // Without error, the channels are those of the file, in the same order.
    for (index, channel) in channels.iter().enumerate() {
        let warnings = &mut warnings.at(&format!("channels[{index}]"));
        match (channel.senders.is_empty(), channel.receivers.is_empty()) {
            (true, false) => warnings.push(
                "id",
                ConfigWarning::ChannelWithoutSender {
                    channel: channel.id.clone(),
                },
            ),
            (true, true) => warnings.push(
                "id",
                ConfigWarning::UnusedChannel {
                    channel: channel.id.clone(),
                },
            ),
            (false, _) => {}
        }
    }
}

pub(super) fn check_languages(languages: &[String], errors: &mut Errors<'_>) {
    if languages.is_empty() {
        errors
            .at("labels")
            .push("languages", ConfigError::NoLanguage);
    }
    for (index, lang) in languages.iter().enumerate() {
        // Reported once, at the second occurrence.
        if languages[..index].iter().filter(|l| *l == lang).count() == 1 {
            let errors = &mut errors.at(&format!("labels.languages[{index}]"));
            errors.push(
                "code",
                ConfigError::DuplicateLanguage { lang: lang.clone() },
            );
        }
    }
}

/// Checks the sources: each identifier once, each target against the model, no two branches
/// one inside the other, whatever their kind; then the source followed and the target of each
/// source of the imported models. Gives the sources read from a file and those of the imported
/// models, each in the order of `app.json`.
pub(super) fn check_sources(
    defs: &[SourceDef],
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Errors<'_>,
) -> (Vec<CheckedSource>, Vec<CheckedModelImports>) {
    let mut sources: Vec<CheckedSource> = Vec::new();
    // The branches resolved so far, of both kinds, with their source.
    let mut branches: Vec<(String, TargetPath)> = Vec::new();
    // The sources of the imported models resolved, checked once every file source is known.
    let mut imports: Vec<(usize, &ModelImportsSourceDef, TargetPath)> = Vec::new();
    for (index, def) in defs.iter().enumerate() {
        let errors = &mut errors.at(&format!("sources[{index}]"));
        let id = def.id();
        // An identifier used several times is reported once, at its second use.
        let earlier = defs[..index].iter().filter(|s| s.id() == id).count();
        if earlier == 1 {
            errors.push("id", ConfigError::DuplicateSource { id: id.to_owned() });
        }
        // Without a root, no target can be resolved.
        let Some(root) = root else { continue };
        let target = match resolve_target(model, root, id, def.target()) {
            Ok(target) => target,
            Err(error) => {
                errors.push("target", error);
                continue;
            }
        };
        for (other, branch) in &branches {
            if branch.contains(&target) || target.contains(branch) {
                errors.push(
                    "target",
                    ConfigError::SourceConflict {
                        first: other.clone(),
                        second: id.to_owned(),
                    },
                );
            }
        }
        branches.push((id.to_owned(), target.clone()));
        match def {
            SourceDef::File(source) => sources.push(CheckedSource {
                id: source.id.clone(),
                format: source.format,
                file: source.file.clone(),
                label: source.label.clone(),
                target,
                read_only: source.read_only,
            }),
            SourceDef::ModelImports(source) => imports.push((index, source, target)),
        }
    }
    let model_imports = (imports.into_iter())
        .filter_map(|(index, def, target)| {
            let errors = &mut errors.at(&format!("sources[{index}]"));
            check_model_imports(def, target, &sources, defs, model, errors)
        })
        .collect();
    (sources, model_imports)
}

/// Checks the source followed and the target of a source of the imported models: the source
/// `of` reads a model of Ortelia (an object of the class `Model` of the metamodel built into
/// Ortelia, or of a subclass), and the target is a list that holds such objects.
fn check_model_imports(
    def: &ModelImportsSourceDef,
    target: TargetPath,
    sources: &[CheckedSource],
    defs: &[SourceDef],
    model: &Model,
    errors: &mut Errors<'_>,
) -> Option<CheckedModelImports> {
    let model_class = model.metamodel_class("Model");
    let of = sources.iter().position(|source| source.id == def.of);
    let reads_a_model = |index: usize| {
        let shape = sources[index].target.shape;
        model_class.is_some_and(|class| model.is_subclass_of(shape.class, class))
    };
    let of = match of {
        Some(index) if reads_a_model(index) => Some(index),
        // A file source with an error of its own is reported for it.
        None if defs
            .iter()
            .any(|d| d.as_file().is_some_and(|f| f.id == def.of)) =>
        {
            None
        }
        _ => {
            errors.push(
                "of",
                ConfigError::ModelImportsOf {
                    source: def.id.clone(),
                    of: def.of.clone(),
                },
            );
            None
        }
    };
    let holds_models = target.shape.many
        && model_class.is_some_and(|class| model.is_subclass_of(class, target.shape.class));
    if !holds_models {
        errors.push(
            "target",
            ConfigError::ModelImportsTarget {
                source: def.id.clone(),
                target: def.target.clone(),
            },
        );
        return None;
    }
    Some(CheckedModelImports {
        id: def.id.clone(),
        of: of?,
        label: def.label.clone(),
        target,
    })
}
