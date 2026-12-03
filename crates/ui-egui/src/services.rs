// Modified by Socratics, 2026: host chrome switches (incl. ribbon). See MODIFICATIONS.md.
use super::state::DefaultApp;
use super::{FileDialogAnswer, FileDialogRequest, WordApp, async_saves, paste_picture, printing, system_clipboard};

/// Platform services injected by the host (file dialogs, file I/O).
#[derive(Default)]
pub struct Services {
    /// Desktop: discover configured printers on a worker.
    pub printers: Option<printing::Discover>,
    /// Desktop: submit the PDF with the chosen settings on a worker.
    pub print_native: Option<printing::Submit>,
    /// Desktop: stop the print job still waiting to be sent (on a sleeping printer's driver,
    /// say). `true`: it will never be sent; `false`: it was already being sent.
    pub cancel_print: Option<Box<dyn Fn() -> bool>>,
    /// Pick a file to open; the argument says what for (`document`, `picture`).
    pub pick_open: Option<Box<dyn Fn(&str) -> Option<String>>>,
    /// Pick a path to save to, given a suggested name.
    pub pick_save: Option<Box<dyn Fn(&str) -> Option<String>>>,
    /// Desktop: show a native file dialog without blocking the UI thread (#94); used instead of
    /// `pick_open` / `pick_save` when set. The host sends the picked path (`Ok(None)` when
    /// cancelled) through the returned channel once the user answers, and wakes the UI; a dropped
    /// sender counts as cancelled. An `Err` says no system dialog could be shown, and the app shows
    /// its built-in file browser instead (#576). The app shows one dialog at a time ([`file_dialogs`]).
    pub file_dialog: Option<Box<dyn Fn(FileDialogRequest) -> std::sync::mpsc::Receiver<FileDialogAnswer>>>,
    /// Desktop: stop waiting for the system file dialog the host is showing, if it can (a portal
    /// that never answers). The app calls it when it gives the dialog up (File › Open › Browse in
    /// WordCraft…), so the host closes the request and answers as cancelled.
    pub cancel_file_dialog: Option<Box<dyn Fn()>>,
    /// Web: open a file picker; the file arrives later through `inbox`.
    pub open_async: Option<Box<dyn Fn(&str)>>,
    /// Web: files (name, bytes) delivered asynchronously (picker, drag and drop).
    pub inbox: Option<Inbox>,
    /// Web: pictures pasted from the browser's clipboard (the bytes; the name is ignored). Kept
    /// apart from `inbox` because a paste only lands in the document when the page is the edit
    /// target (#1349), where a dropped or opened file always lands.
    pub pasted: Option<Inbox>,
    /// Web: hand bytes to the browser as a download. An error means no download started (the
    /// browser can't tell the page whether the user then kept the file).
    pub download: Option<Box<dyn Fn(&str, &[u8]) -> Result<(), String>>>,
    /// Web: saves that `download` started and that finish later (the browser's save picker,
    /// #1315). The hook starts a ticket for such a save and reports how it ended; until then the
    /// document's save isn't confirmed, and a New/Open held back by the Save Changes prompt waits.
    pub async_saves: Option<async_saves::AsyncSaves>,
    /// Web, framed by a page that keeps the files (`?host=parent`): set alongside `download`,
    /// Save, Save As and Export hand the bytes to that page instead, with whether it was Save As
    /// ([`HostSaveFn`]: true for a `file.saveAs` in a format that keeps everything, which File ›
    /// Export to such a format runs too, and for a Save under a name the page never sent; false
    /// for Save and for copies: the PDF and PNG exports and Save As in a format that doesn't keep
    /// everything). Save then writes the opened file
    /// under its own name and format, as on the desktop, and a Save or Save As that keeps
    /// everything makes that name the document's file, so the next Save goes to it.
    pub host_save: Option<HostSaveFn>,
    /// Web: told whether the document has unsaved changes after each pass, for the browser's
    /// leave-page guard (`beforeunload` runs between frames and can't ask the app).
    pub on_dirty: Option<Box<dyn Fn(bool)>>,
    /// Web: hand PDF bytes to the browser's print dialog (no download or intermediate file).
    /// Desktop uses `print_native` instead. An error means nothing was opened.
    pub print: Option<Box<dyn Fn(&[u8]) -> Result<(), String>>>,
    /// Desktop: the picture on the system clipboard, if any — egui's paste only carries text
    /// (#45). Read when Paste finds no text; see [`paste_picture`].
    pub clipboard_picture: Option<Box<dyn Fn() -> Option<paste_picture::ClipboardPicture>>>,
    /// Whether the system has animation effects on (Windows: Animation effects; macOS: Reduce
    /// motion; Linux and the BSDs: the desktop's setting; browsers: `prefers-reduced-motion`), or
    /// `None` when it doesn't say. What "Use system setting" follows ([`theme::Animations`]).
    /// Asked every frame, so a change in the system's settings shows at once: the host answers
    /// from memory and does any slow asking elsewhere. Without the hook, animation effects stay on.
    pub animations_enabled: Option<Box<dyn Fn() -> Option<bool>>>,
    /// Desktop: the text on the system clipboard, if any. Ctrl+V gets it from egui's paste event;
    /// the ribbon and context-menu Paste read it here (#584).
    pub clipboard_text: Option<Box<dyn Fn() -> Option<String>>>,
    /// Desktop: the HTML on the system clipboard — another program's formatted copy (a Word
    /// document, a web page) — if any. Paste keeps its formatting (#687); see [`system_clipboard`].
    pub clipboard_html: Option<Box<dyn Fn() -> Option<String>>>,
    /// Desktop: put a copy on the system clipboard as (text, html, rtf, mathml): its text, with
    /// its HTML (equations as MathML, #816) and RTF beside it where the platform takes them, so
    /// other programs keep the formatting (#1523); an empty one isn't offered. `mathml` is a copy
    /// of one equation alone (else empty), for the platform's MathML formats, which Word reads a
    /// pasted equation from (#1297). `true` when the text and HTML are there; otherwise the copy's
    /// text goes through egui as usual.
    pub set_clipboard_rich: Option<Box<dyn Fn(&str, &str, &str, &str) -> bool>>,
    /// Desktop: publish one picture's pixels, HTML and text together without clearing formats.
    pub set_clipboard_image: Option<Box<dyn Fn(&system_clipboard::CopyImage, &str, &str) -> bool>>,
    /// Whether the clipboard still contains this process's last copy.
    pub clipboard_is_own: Option<Box<dyn Fn() -> bool>>,
    /// Desktop: the RTF on the system clipboard, where the platform offers it (#687).
    pub clipboard_rtf: Option<Box<dyn Fn() -> Option<String>>>,
    /// Desktop: the names of the formats on the system clipboard (MIME types, Windows format
    /// names), where the platform lists them, so a paste that finds nothing it can use says what
    /// is there instead of "empty" (#833).
    pub clipboard_formats: Option<Box<dyn Fn() -> Vec<String>>>,
    /// Web: keep a font the user added (stored file name, original bytes) for the next visit
    /// (#582). Desktop fonts are stored by the font database itself, in the app's font folder.
    pub store_font: Option<Box<dyn Fn(&str, &[u8])>>,
    /// Web: forget a stored font (its stored file name) once the user removes it.
    pub forget_font: Option<Box<dyn Fn(&str)>>,
    /// Web: request browser to query and load local installed fonts (`window.queryLocalFonts()`).
    pub load_system_fonts: Option<Box<dyn Fn()>>,
    /// Desktop: File › Options › General › Make WordCraft the default for Word documents (#295),
    /// only from that button (never a programmatic command). Windows opens the Settings app's
    /// Default apps page (apps can't set defaults themselves); Linux and BSD set it with
    /// `xdg-mime`. `None` (web, macOS) hides the button; macOS shows how to do it in Finder
    /// instead. An error means nothing changed.
    pub make_default_app: Option<Box<dyn Fn() -> Result<DefaultApp, String>>>,
    /// Desktop: write the app's current preferences out now, not only at exit (#2716): a
    /// document taken off the recent list should survive the app being killed before a normal
    /// close. `Ok(true)`: written; `Ok(false)`: nothing written because the host keeps no
    /// preferences (switched off, no settings folder); an error is the reason the write failed.
    /// The recent commands report these as `saved` true / null / false. `None` (web, tests) keeps
    /// the change to this run and reports `saved: null`.
    pub save_prefs: Option<Box<dyn Fn(&WordApp) -> Result<bool, String>>>,
    /// Desktop: the app's own user templates folder (`Templates` in the settings folder, #2852),
    /// used while File › Options names none. File › New lists personal templates from it and Save
    /// as Word Template starts in it. `None` (web) hides personal templates.
    pub templates_dir: Option<std::path::PathBuf>,
}

/// Files delivered asynchronously.
pub type Inbox = std::sync::Arc<std::sync::Mutex<Vec<(String, Vec<u8>)>>>;

/// [`Services::host_save`]: `(file name, bytes, save_as)`. An error means the page didn't get
/// the file, and the save failed.
pub type HostSaveFn = Box<dyn Fn(&str, &[u8], bool) -> Result<(), String>>;

/// What an embedding host shows. Ares hides all five: it owns the window, files, documents and help.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chrome {
    /// The title bar: AutoSave, the Quick Access Toolbar, the account initials, the community
    /// button, the "Tell me" Search box and the title; and Full Screen's bar, its twin.
    pub title_bar: bool,
    /// The ribbon's File tab and the Backstage it opens (also Alt, F, `ui.tab {"tab": "File"}`
    /// and `ui.backstage`), the title bar's account button (it opens File › Options), and the
    /// Start screen ([`WordApp::start_screen`]).
    pub backstage: bool,
    /// About (dialog, Backstage link, Help › Help, `ui.dialog {"name": "about"}`), Check for
    /// Updates (`ui.checkForUpdates`, `help.checkForUpdates`) and the community Discord
    /// (`ui.discord`, the Backstage link and the title bar button).
    pub about: bool,
    /// Automation: View › Macros (`tools.macros`, `tools.recordMacro`, the Macros dialog), and
    /// Help's Agents group with the Commands palette (`ui.dialog {"name": "commands"}`,
    /// `tools.search` without a query, Alt+Q, and the Search box in the title bar and in Full
    /// Screen).
    pub automate: bool,
    /// Documents other than the shown one: New, Open, New from Template, Close, Recover, New
    /// Window and Switch Windows (their commands, keys, Quick Access Toolbar buttons and ribbon
    /// controls), and the mailings that make a new document (Finish & Merge without a `path`,
    /// Print Documents, Labels, Envelopes not added to this document). Off, a host that owns the
    /// documents (each in its own tab) is the only thing that opens, closes or switches them.
    pub documents: bool,
    /// The ribbon: tab row and body, the Quick Access Toolbar in the title bar, and the keytips
    /// (Alt, F10). Off, the page takes the space; the status bar, menus, shortcuts, panes and the
    /// mini toolbar stay. Read Mode's own toolbar is not the ribbon and stays.
    pub ribbon: bool,
}

impl Default for Chrome {
    fn default() -> Self {
        Chrome { title_bar: true, backstage: true, about: true, automate: true, documents: true, ribbon: true }
    }
}

impl Chrome {
    /// Whether these switches hide what command `id` with `params` reaches.
    pub(crate) fn refuses(&self, id: &str, params: &serde_json::Value) -> bool {
        let s = |k: &str| params.get(k).and_then(serde_json::Value::as_str);
        match id {
            "ui.backstage" => !self.backstage,
            "ui.tab" => !self.backstage && s("tab") == Some("File"),
            "ui.dialog" => s("name").is_some_and(|name| self.hides_dialog(name)),
            "ui.checkForUpdates" | "help.checkForUpdates" | "ui.discord" => !self.about,
            "tools.macros" | "tools.recordMacro" => !self.automate,
            // With a query it's a lookup for scripts and agents; without one it opens Search.
            "tools.search" => !self.automate && params.get("query").is_none(),
            "file.new"
            | "file.open"
            | "file.newFromTemplate"
            | "file.close"
            | "file.closeDocument"
            | "file.recover"
            | "view.newWindow"
            | "view.switchWindows"
            | "mailings.printDocuments"
            | "mailings.labels" => !self.documents,
            // With a `path` the merge is written to that file; without one it opens as a new document.
            "mailings.finish" => !self.documents && params.get("path").is_none(),
            // `add` puts the envelope in this document; otherwise it opens as a new one.
            "mailings.envelopes" => !self.documents && params.get("add").and_then(serde_json::Value::as_bool) != Some(true),
            _ => false,
        }
    }

    /// Whether these switches hide the dialog named `name` ([`crate::dialogs::Dialog::open`]).
    pub(crate) fn hides_dialog(&self, name: &str) -> bool {
        match name {
            // The About dialog, and the tabs it can open on.
            "about" | "contributors" | "models" | "languageData" => !self.about,
            "macros" | "commands" => !self.automate,
            _ => false,
        }
    }
}
