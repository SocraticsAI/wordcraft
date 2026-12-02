// Added by Socratics, 2026. See MODIFICATIONS.md.
use egui::{Key, Modifiers};
use wordcraft_ui_egui::{Chrome, Services, WordApp, is_shortcut};

fn app() -> WordApp {
    WordApp::new(wordcraft_engine::Session::new(Default::default()), Services::default())
}

#[test]
fn chords_are_shortcuts_plain_keys_are_not() {
    let app = app();
    let ctrl = Modifiers::CTRL | Modifiers::COMMAND;
    assert!(is_shortcut(&app, Key::B, ctrl));
    assert!(is_shortcut(&app, Key::F7, Modifiers::NONE), "Spelling");
    assert!(!is_shortcut(&app, Key::Enter, Modifiers::NONE), "plain Enter types a paragraph");
    assert!(!is_shortcut(&app, Key::ArrowLeft, Modifiers::NONE));
    assert!(!is_shortcut(&app, Key::A, Modifiers::ALT | Modifiers::CTRL), "AltGr");
}

/// A shortcut whose surface the host hid doesn't count: Alt+F8 (Macros), and off macOS Alt+Q
/// (Search), go with the automate switch.
#[test]
fn hidden_surfaces_shortcuts_do_not_count() {
    let mut app = app();
    assert!(is_shortcut(&app, Key::F8, Modifiers::ALT), "Macros");
    if !cfg!(target_os = "macos") {
        assert!(is_shortcut(&app, Key::Q, Modifiers::ALT), "Search");
    }
    app.chrome = Chrome { automate: false, ..Chrome::default() };
    assert!(!is_shortcut(&app, Key::F8, Modifiers::ALT));
    assert!(!is_shortcut(&app, Key::Q, Modifiers::ALT));
    assert!(is_shortcut(&app, Key::B, Modifiers::CTRL | Modifiers::COMMAND));
}
