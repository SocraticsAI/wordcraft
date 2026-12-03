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

const HIDDEN: Chrome = Chrome { title_bar: false, backstage: false, about: false, automate: false, documents: false, ribbon: true };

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
        // documents
        ("file.new", json!({})),
        ("file.new", json!({"template": "letter"})),
        ("file.open", json!({})),
        ("file.open", json!({"path": "other.docx", "data": ""})),
        ("file.newFromTemplate", json!({"path": "t.dotx"})),
        ("file.close", json!({})),
        ("file.closeDocument", json!({})),
        ("file.recover", json!({})),
        ("view.newWindow", json!({})),
        ("view.switchWindows", json!({})),
        ("view.switchWindows", json!({"id": 1})),
        ("mailings.finish", json!({})),
        ("mailings.printDocuments", json!({})),
        ("mailings.labels", json!({"text": "A"})),
        ("mailings.envelopes", json!({"delivery": "A"})),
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
    assert_eq!(Chrome::default(), Chrome { title_bar: true, backstage: true, about: true, automate: true, documents: true, ribbon: true });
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

// Documents: a host that keeps each document in its own tab is the only thing that opens, closes
// or switches them.

const NO_DOCUMENTS: Chrome = Chrome { documents: false, ..HIDDEN_NONE };
const HIDDEN_NONE: Chrome = Chrome { title_bar: true, backstage: true, about: true, automate: true, documents: true, ribbon: true };

#[test]
fn new_open_close_and_switch_run_by_default() {
    let mut a = app(Chrome::default());
    let first = a.session.document_id();
    a.run("file.new", json!({})).unwrap();
    assert_eq!(a.session.documents().len(), 2, "upstream New opens a second document");
    a.run("view.switchWindows", json!({"id": first})).unwrap();
    assert_eq!(a.session.document_id(), first, "upstream Switch Windows activates it");
}

#[test]
fn no_document_is_added_closed_or_switched_when_documents_is_off() {
    let mut a = app(NO_DOCUMENTS);
    let first = a.session.document_id();
    for (id, params) in hidden_commands().into_iter().skip_while(|(id, _)| *id != "file.new") {
        let err = a.run(id, params.clone()).unwrap_err();
        assert!(err.contains("not available here"), "run {id} {params}: {err}");
        let err = a.execute(id, params.clone()).unwrap_err();
        assert!(err.contains("not available here"), "execute {id} {params}: {err}");
    }
    assert_eq!(a.session.documents().len(), 1);
    assert_eq!(a.session.document_id(), first);
    assert!(a.dialog.is_none());
    // What stays in this document still runs: an envelope added to it, a merge written to a file.
    a.run("mailings.envelopes", json!({"delivery": "A. Person\n1 Road", "add": true})).unwrap();
    if let Err(e) = a.run("mailings.finish", json!({"path": "merged.docx"})) {
        assert!(!e.contains("not available here"), "a merge to a file isn't the switch's: {e}");
    }
    assert_eq!(a.session.documents().len(), 1);
    // The other switches are untouched.
    a.run("ui.tab", json!({"tab": "File"})).unwrap();
    assert!(a.ui.backstage);
}

#[test]
fn no_new_open_or_close_on_the_quick_access_toolbar_when_documents_is_off() {
    use wordcraft_ui_egui::chrome::{qat_button_id, qat_menu_button_id};
    let qat = |chrome: Chrome| {
        let mut h = harness(chrome);
        for id in ["file.new", "file.open", "file.close"] {
            h.state_mut().run("tools.customizeRibbon", json!({"qatAdd": id})).unwrap();
        }
        h.run_steps(3);
        h
    };
    let drawn = |h: &Harness<'_, WordApp>, id: &str| h.ctx.read_response(qat_button_id(id)).is_some();
    let open_menu = |h: &mut Harness<'_, WordApp>| {
        let at = h.ctx.read_response(qat_menu_button_id()).expect("the … button").rect.center();
        h.event(egui::Event::PointerMoved(at));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
        }
        h.run_steps(2);
    };
    let offered = |h: &Harness<'_, WordApp>, label: &str| {
        h.query_all_by_label_contains(label).any(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
    };

    let mut shown = qat(Chrome::default());
    for id in ["file.save", "file.new", "file.open", "file.close"] {
        assert!(drawn(&shown, id), "upstream toolbar draws {id}");
    }
    open_menu(&mut shown);
    assert!(offered(&shown, "Print"), "the menu is open");
    assert!(offered(&shown, "New"), "upstream menu offers New");
    assert!(offered(&shown, "Open"), "upstream menu offers Open");

    let mut h = qat(NO_DOCUMENTS);
    assert!(drawn(&h, "file.save"), "Save stays");
    for id in ["file.new", "file.open", "file.close"] {
        assert!(!drawn(&h, id), "{id} isn't drawn");
    }
    open_menu(&mut h);
    assert!(offered(&h, "Print"), "the menu is open");
    assert!(!offered(&h, "New"), "the menu doesn't offer New");
    assert!(!offered(&h, "Open"), "the menu doesn't offer Open");
    // Its keytips number only the drawn buttons, so no number runs New, Open or Close.
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    let first = h.state().session.document_id();
    for digit in [egui::Key::Num4, egui::Key::Num5, egui::Key::Num6] {
        h.key_press(egui::Key::F10);
        h.run_steps(2);
        h.key_press(digit);
        h.run_steps(2);
    }
    assert_eq!(h.state().session.documents().len(), 1);
    assert_eq!(h.state().session.document_id(), first);
    for id in ["file.new", "file.open", "file.close"] {
        assert!(h.state_mut().run(id, json!({})).unwrap_err().contains("not available here"), "{id} is refused");
    }
}

/// Ribbon tab `tab`, wide enough that its groups are drawn in full rather than folded into one
/// button each.
fn wide_tab(chrome: Chrome, tab: &str) -> Harness<'static, WordApp> {
    let mut h = Harness::builder().with_size(egui::vec2(2600.0, 900.0)).build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app(chrome),
    );
    h.run_steps(4);
    h.state_mut().run("ui.tab", json!({"tab": tab})).unwrap();
    h.run_steps(4);
    h
}

#[test]
fn no_switch_windows_when_documents_is_off() {
    let shown = wide_tab(Chrome::default(), "View");
    assert!(shown.query_by_label_contains("Switch Windows").is_some(), "upstream View has Switch Windows");
    let h = wide_tab(NO_DOCUMENTS, "View");
    assert!(h.query_by_label_contains("Switch Windows").is_none(), "no Switch Windows");
    assert!(h.query_by_label_contains("Full Screen").is_some(), "the rest of the Window group stays");
}

#[test]
fn no_share_when_backstage_is_off() {
    let share = |h: &Harness<'_, WordApp>| h.query_all_by_label("Share").any(|n| n.accesskit_node().role() == egui::accesskit::Role::Button);
    assert!(share(&harness(Chrome::default())), "upstream tab strip has Share");
    let h = harness(Chrome { backstage: false, ..Chrome::default() });
    assert!(!share(&h), "Share opens File › Export: no Backstage, no Share");
    assert!(h.query_by_label("Comments").is_some(), "Comments stays");
}

/// The text the last frame painted (big ribbon buttons carry no accessible name, only drawn text).
fn painted_text(h: &Harness<'_, WordApp>) -> Vec<String> {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

#[test]
fn no_envelopes_labels_or_finish_and_merge_when_documents_is_off() {
    let shown = wide_tab(Chrome::default(), "Mailings");
    let text = painted_text(&shown);
    for label in ["Envelopes", "Labels"] {
        assert!(text.iter().any(|t| t == label), "upstream Mailings › Create has {label}: {text:?}");
    }
    assert!(shown.query_by_label("Finish & Merge").is_some(), "upstream Mailings has Finish & Merge");
    let h = wide_tab(NO_DOCUMENTS, "Mailings");
    let text = painted_text(&h);
    for label in ["Envelopes", "Labels"] {
        assert!(!text.iter().any(|t| t == label), "no {label}");
    }
    assert!(h.query_by_label("Finish & Merge").is_none(), "no Finish & Merge (Edit Individual Documents, Print Documents)");
    assert!(h.query_by_label("Start Mail Merge").is_some(), "merging into this document stays");
    // Keytips agree: Mailings' badges are those of the drawn controls only.
    let badges = |chrome: Chrome| {
        let mut h = wide_tab(chrome, "Mailings");
        h.key_press(egui::Key::F10);
        h.run_steps(2);
        h.key_press(egui::Key::M);
        h.run_steps(3);
        assert_eq!(h.state().ui.tab, "Mailings");
        h.ctx.data(|d| d.get_temp::<Vec<(egui::Rect, String)>>(wordcraft_ui_egui::keytips::rects_id())).unwrap_or_default().len()
    };
    assert_eq!(badges(Chrome::default()) - badges(NO_DOCUMENTS), 3, "Envelopes, Labels and Finish & Merge lose their badges");
}

#[test]
fn no_ribbon_tabs_or_quick_access_toolbar_when_ribbon_is_off() {
    use wordcraft_ui_egui::chrome::qat_button_id;
    let shown = harness(Chrome::default());
    assert!(shown.query_by_label("Home").is_some(), "upstream shows the ribbon tabs");
    assert!(shown.ctx.read_response(qat_button_id("file.save")).is_some(), "upstream shows the Quick Access Toolbar");
    let h = harness(Chrome { ribbon: false, ..Chrome::default() });
    for tab in ["Home", "Insert", "File", "View"] {
        assert!(h.query_by_label(tab).is_none(), "{tab} tab is hidden");
    }
    assert!(h.ctx.read_response(qat_button_id("file.save")).is_none(), "the Quick Access Toolbar is hidden");
    assert!(h.query_by_label("Account").is_some(), "the title bar stays");
    assert!(search_button(&h), "Search stays");
}

#[test]
fn keytips_never_open_when_ribbon_is_off() {
    let mut shown = harness(Chrome::default());
    shown.key_press(egui::Key::F10);
    shown.run_steps(2);
    assert_ne!(shown.state().ui.keytips, wordcraft_ui_egui::keytips::Phase::Off, "upstream F10 shows keytips");
    let mut h = harness(Chrome { ribbon: false, ..Chrome::default() });
    h.key_press(egui::Key::F10);
    h.run_steps(2);
    assert_eq!(h.state().ui.keytips, wordcraft_ui_egui::keytips::Phase::Off, "F10 opens nothing");
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::Q);
    h.run_steps(2);
    assert_eq!(h.state().ui.keytips, wordcraft_ui_egui::keytips::Phase::Off, "Alt opens nothing");
}

#[test]
fn the_ribbon_switch_is_independent_of_the_others() {
    let h = harness(Chrome { title_bar: false, backstage: false, about: false, automate: false, documents: false, ribbon: true });
    assert!(h.query_by_label("Home").is_some(), "the ribbon stays when everything else is hidden");
    let mut a = app(Chrome { ribbon: false, ..Chrome::default() });
    a.execute("ui.tab", json!({"tab": "File"})).unwrap();
    assert!(a.ui.backstage, "the other switches are untouched");
    a.execute("text.insert", json!({"text": "Hello"})).unwrap();
}
