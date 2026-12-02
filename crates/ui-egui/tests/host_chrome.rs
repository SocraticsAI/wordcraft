// Added by Socratics, 2026. See MODIFICATIONS.md.
//! The host's chrome switches: with a surface hidden, its commands are refused and nothing opens it.
use serde_json::{Value, json};
use wordcraft_engine::Session;
use wordcraft_ui_egui::{Chrome, Services, WordApp};

fn app(chrome: Chrome) -> WordApp {
    let mut app = WordApp::new(Session::new(wordcraft_doc::Document::new()), Services::default());
    app.chrome = chrome;
    app
}

const HIDDEN: Chrome = Chrome { title_bar: false, backstage: false, about: false, automate: false };

/// Every command a hidden switch covers, with the params that reach that surface.
fn hidden_commands() -> Vec<(&'static str, Value)> {
    vec![
        // backstage
        ("ui.backstage", json!({})),
        ("ui.backstage", json!({"value": true, "page": "options"})),
        ("ui.tab", json!({"tab": "File"})),
        // about
        ("ui.dialog", json!({"name": "about"})),
        ("ui.dialog", json!({"name": "contributors"})),
        ("ui.checkForUpdates", json!({})),
        ("help.checkForUpdates", json!({})),
        ("ui.discord", json!({})),
        // automate
        ("tools.macros", json!({})),
        ("tools.macros", json!({"run": "anything"})),
        ("ui.dialog", json!({"name": "macros"})),
        ("ui.dialog", json!({"name": "commands"})),
        ("tools.search", json!({})),
    ]
}

#[test]
fn hidden_surfaces_are_refused_by_execute() {
    let mut a = app(HIDDEN);
    for (id, params) in hidden_commands() {
        let err = a.execute(id, params.clone()).unwrap_err();
        assert!(err.contains("not available here"), "{id} {params}: {err}");
    }
    assert!(!a.ui.backstage);
    assert!(a.dialog.is_none());
}

#[test]
fn hidden_surfaces_are_refused_by_run() {
    let mut a = app(HIDDEN);
    for (id, params) in hidden_commands() {
        let err = a.run(id, params.clone()).unwrap_err();
        assert!(err.contains("not available here"), "{id} {params}: {err}");
    }
    assert!(!a.ui.backstage);
    assert!(a.dialog.is_none());
}

#[test]
fn the_rest_still_runs_when_hidden() {
    let mut a = app(HIDDEN);
    assert_eq!(a.execute("ui.tab", json!({"tab": "Insert"})).unwrap()["tab"], "Insert");
    // A search with a query is a lookup for scripts and agents, not the Search box.
    assert!(a.execute("tools.search", json!({"query": "insert table"})).unwrap()["matches"].is_array());
    a.execute("text.insert", json!({"text": "Hello"})).unwrap();
}

#[test]
fn no_start_screen_when_backstage_hidden() {
    let mut a = app(HIDDEN);
    assert!(!a.start_screen());
    assert!(!a.ui.backstage);
    assert!(a.has_document());
}

#[test]
fn defaults_keep_everything() {
    assert_eq!(Chrome::default(), Chrome { title_bar: true, backstage: true, about: true, automate: true });
    let mut a = app(Chrome::default());
    a.execute("ui.tab", json!({"tab": "File"})).unwrap();
    assert!(a.ui.backstage);
    assert!(a.start_screen());
    a.execute("ui.dialog", json!({"name": "about"})).unwrap();
    assert!(a.dialog.is_some());
}
