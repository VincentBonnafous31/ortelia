//! Tests of the module `layers`.

use super::*;

/// The internal graph of this change: every crate depends on the layers right below it.
fn workspace() -> (Graph, Members) {
    let mut g = Graph::new();
    let m = Members {
        model: g.add_member("ortelia-model"),
        config: g.add_member("ortelia-config"),
        service: g.add_member("ortelia-service"),
        presentation: g.add_member("ortelia-presentation"),
        ui_egui: g.add_member("ortelia-ui-egui"),
        app: g.add_member("ortelia"),
        xtask: g.add_member("xtask"),
    };
    g.add_dep(m.config, m.model, DepKind::Normal);
    g.add_dep(m.service, m.model, DepKind::Normal);
    g.add_dep(m.service, m.config, DepKind::Normal);
    g.add_dep(m.presentation, m.service, DepKind::Normal);
    g.add_dep(m.ui_egui, m.presentation, DepKind::Normal);
    g.add_dep(m.app, m.presentation, DepKind::Normal);
    g.add_dep(m.app, m.ui_egui, DepKind::Normal);
    (g, m)
}

struct Members {
    model: usize,
    config: usize,
    service: usize,
    presentation: usize,
    ui_egui: usize,
    app: usize,
    xtask: usize,
}

#[test]
fn workspace_of_this_change_is_valid() {
    let (g, _) = workspace();
    assert_eq!(check(&g), vec![]);
}

#[test]
fn dependency_on_lower_layer_is_accepted() {
    let (mut g, m) = workspace();
    g.add_dep(m.presentation, m.model, DepKind::Normal);
    assert_eq!(check(&g), vec![]);
}

#[test]
fn dependency_on_higher_layer_is_refused() {
    let (mut g, m) = workspace();
    g.add_dep(m.service, m.presentation, DepKind::Normal);
    let violations = check(&g);
    assert_eq!(
        violations,
        vec![Violation::NotLower {
            from: "ortelia-service".into(),
            from_level: 2,
            to: "ortelia-presentation".into(),
            to_level: 3,
            kind: DepKind::Normal,
        }]
    );
    let message = violations[0].to_string();
    assert!(message.contains("ortelia-service (layer 2)"), "{message}");
    assert!(
        message.contains("ortelia-presentation (layer 3)"),
        "{message}"
    );
}

#[test]
fn dependency_on_same_layer_is_refused() {
    let (mut g, m) = workspace();
    let other = g.add_member("ortelia-ui-other");
    g.add_dep(m.ui_egui, other, DepKind::Normal);
    let violations = check(&g);
    assert_eq!(violations.len(), 1);
    let message = violations[0].to_string();
    assert!(message.contains("ortelia-ui-egui"), "{message}");
    assert!(message.contains("ortelia-ui-other"), "{message}");
}

#[test]
fn dev_dependency_on_higher_layer_is_refused() {
    let (mut g, m) = workspace();
    g.add_dep(m.model, m.service, DepKind::Dev);
    let violations = check(&g);
    assert_eq!(violations.len(), 1);
    assert!(matches!(
        &violations[0],
        Violation::NotLower {
            kind: DepKind::Dev,
            ..
        }
    ));
    assert!(violations[0].to_string().contains("dev-dependency"));
}

#[test]
fn dependency_on_tool_is_refused() {
    let (mut g, m) = workspace();
    g.add_dep(m.service, m.xtask, DepKind::Normal);
    let violations = check(&g);
    assert_eq!(
        violations,
        vec![Violation::DependsOnTool {
            from: "ortelia-service".into(),
            to: "xtask".into(),
            kind: DepKind::Normal,
        }]
    );
}

#[test]
fn unclassified_crate_is_reported() {
    let (mut g, m) = workspace();
    let geo = g.add_member("ortelia-geo");
    g.add_dep(geo, m.model, DepKind::Normal);
    let violations = check(&g);
    assert_eq!(
        violations,
        vec![Violation::Unclassified {
            krate: "ortelia-geo".into()
        }]
    );
    assert!(
        violations[0]
            .to_string()
            .contains("ortelia-geo is not in any layer")
    );
}

#[test]
fn direct_dependency_on_egui_is_refused() {
    let (mut g, m) = workspace();
    let egui = g.add_external("egui");
    g.add_dep(m.presentation, egui, DepKind::Normal);
    let violations = check(&g);
    assert_eq!(
        violations,
        vec![Violation::UiLibrary {
            from: "ortelia-presentation".into(),
            path: vec!["ortelia-presentation".into(), "egui".into()],
        }]
    );
    let message = violations[0].to_string();
    assert!(message.contains("ortelia-presentation"), "{message}");
    assert!(message.contains("egui"), "{message}");
}

#[test]
fn transitive_dependency_on_egui_is_refused_with_its_path() {
    let (mut g, m) = workspace();
    let foo = g.add_external("foo");
    let egui = g.add_external("egui");
    g.add_dep(m.service, foo, DepKind::Normal);
    g.add_dep(foo, egui, DepKind::Normal);
    let violations = check(&g);
    // Reported once, for ortelia-service, and not again for ortelia-presentation above it.
    assert_eq!(
        violations,
        vec![Violation::UiLibrary {
            from: "ortelia-service".into(),
            path: vec!["ortelia-service".into(), "foo".into(), "egui".into()],
        }]
    );
    let message = violations[0].to_string();
    assert!(
        message.contains("ortelia-service -> foo -> egui"),
        "{message}"
    );
}

#[test]
fn ui_crates_may_depend_on_egui() {
    let (mut g, m) = workspace();
    let egui = g.add_external("egui");
    let eframe = g.add_external("eframe");
    let winit = g.add_external("winit");
    g.add_dep(eframe, egui, DepKind::Normal);
    g.add_dep(eframe, winit, DepKind::Normal);
    g.add_dep(m.ui_egui, egui, DepKind::Normal);
    g.add_dep(m.ui_egui, eframe, DepKind::Normal);
    // The executable reaches egui through the UI crate: also allowed.
    assert_eq!(check(&g), vec![]);
}

#[test]
fn dev_dependency_on_egui_is_refused() {
    let (mut g, m) = workspace();
    let kittest = g.add_external("egui_kittest");
    g.add_dep(m.presentation, kittest, DepKind::Dev);
    let violations = check(&g);
    assert_eq!(
        violations,
        vec![Violation::UiLibrary {
            from: "ortelia-presentation".into(),
            path: vec!["ortelia-presentation".into(), "egui_kittest".into()],
        }]
    );
}

#[test]
fn dev_dependencies_of_dependencies_are_not_followed() {
    // ortelia-ui-egui is not checked on its own (layer 4), so a search can go through it.
    // Its dev-dependencies are not compiled when building a crate that depends on it.
    let (mut g, m) = workspace();
    let kittest = g.add_external("egui_kittest");
    g.add_dep(m.ui_egui, kittest, DepKind::Dev);
    g.add_dep(m.service, m.ui_egui, DepKind::Normal);
    let violations = check(&g);
    // Only the forbidden dependency itself is reported, not a path to egui_kittest.
    assert_eq!(violations.len(), 1, "{violations:?}");
    assert!(matches!(&violations[0], Violation::NotLower { .. }));
}

#[test]
fn several_violations_are_reported_together() {
    let (mut g, m) = workspace();
    let egui = g.add_external("egui");
    g.add_dep(m.service, m.presentation, DepKind::Normal);
    g.add_dep(m.model, egui, DepKind::Normal);
    let violations = check(&g);
    assert!(
        violations
            .iter()
            .any(|v| matches!(v, Violation::NotLower { from, .. } if from == "ortelia-service"))
    );
    assert!(
        violations
            .iter()
            .any(|v| matches!(v, Violation::UiLibrary { from, .. } if from == "ortelia-model"))
    );
}
