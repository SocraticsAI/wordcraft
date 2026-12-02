// Added by Socratics, 2026. See MODIFICATIONS.md.
//! The host's chrome switches: with a surface hidden, its commands are refused and nothing opens it.
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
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
        ("tools.recordMacro", json!({})),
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

// Drawing: what the window shows under each switch, read from its accessibility tree.

fn harness(chrome: Chrome) -> Harness<'static, WordApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app(chrome),
    );
    h.run_steps(4);
    h
}

/// The title bar's (or Full Screen's) Search box, closed.
const SEARCH: &str = "Search commands and help";

fn search_button(h: &Harness<'_, WordApp>) -> bool {
    h.query_all_by_label(SEARCH).any(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
}

fn search_typing(h: &Harness<'_, WordApp>) -> bool {
    h.query_all_by_label(SEARCH).any(|n| n.accesskit_node().role() == egui::accesskit::Role::TextInput)
}

#[test]
fn no_search_box_in_a_shown_title_bar_when_automate_is_off() {
    let shown = harness(Chrome::default());
    assert!(search_button(&shown), "upstream title bar has Search");
    let h = harness(Chrome { automate: false, ..Chrome::default() });
    assert!(h.query_by_label("Account").is_some(), "the title bar stays");
    assert!(!search_button(&h), "Search opens the Commands palette, so it goes with automation");
}

fn full_screen(chrome: Chrome) -> Harness<'static, WordApp> {
    let mut h = harness(chrome);
    h.state_mut().run("view.fullScreenView", json!({})).unwrap();
    h.run_steps(4);
    assert!(h.state().session.view.full_screen_view);
    h
}

#[test]
fn no_search_box_in_full_screen_when_the_title_bar_is_off() {
    let shown = full_screen(Chrome::default());
    assert!(search_button(&shown), "upstream Full Screen bar has Search");
    let h = full_screen(Chrome { title_bar: false, ..Chrome::default() });
    assert!(!search_button(&h), "Full Screen's bar is the title bar's twin");
    let h = full_screen(Chrome { automate: false, ..Chrome::default() });
    assert!(!search_button(&h), "and Search goes with automation there too");
}

#[test]
fn no_file_tab_or_account_button_when_backstage_is_off() {
    let shown = harness(Chrome::default());
    assert!(shown.query_by_label("File").is_some(), "upstream ribbon has File");
    assert!(shown.query_by_label("Account").is_some(), "upstream title bar has the account button");
    let h = harness(Chrome { backstage: false, ..Chrome::default() });
    assert!(h.query_by_label("File").is_none(), "no File tab");
    assert!(h.query_by_label("Account").is_none(), "the account button opens File › Options");
    assert!(h.query_by_label("Home").is_some(), "the other tabs stay");
}

/// F10, Y (Help), then the badge drawn on Help › Commands, the tab's last control (big ribbon
/// buttons carry no accessible name, so the badge is found by drawing order): it runs Commands,
/// which opens the title bar's Search box for typing. Returns the harness and how many badges the
/// Help tab drew.
fn press_commands_keytip(chrome: Chrome) -> (Harness<'static, WordApp>, usize) {
    let mut h = harness(chrome);
    h.key_press(egui::Key::F10);
    h.run_steps(2);
    h.key_press(egui::Key::Y);
    h.run_steps(3);
    assert_eq!(h.state().ui.tab, "Help");
    let badges: Vec<(egui::Rect, String)> = h.ctx.data(|d| d.get_temp(wordcraft_ui_egui::keytips::rects_id())).unwrap_or_default();
    let letter = badges.last().map(|(_, l)| l.clone()).expect("Help has badges");
    assert_eq!(letter.chars().count(), 1, "one-letter badge: {letter}");
    h.key_press(egui::Key::from_name(&letter).expect("a key"));
    h.run_steps(3);
    (h, badges.len())
}

#[test]
fn help_commands_keytip_runs_commands_when_about_is_off() {
    let (shown, badges) = press_commands_keytip(Chrome::default());
    assert_eq!(badges, 3, "upstream Help: Help, Community Discord and Commands (Check for Updates has no keytip)");
    assert!(search_typing(&shown), "upstream: the Commands badge opens Search");
    let (h, badges) = press_commands_keytip(Chrome { about: false, ..Chrome::default() });
    assert_eq!(badges, 1, "only Commands is drawn");
    assert!(search_typing(&h), "the Commands badge still runs Commands");
    assert!(h.state().dialog.is_none(), "nothing else (About) opened");
}
