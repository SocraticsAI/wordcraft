// Added by Socratics, 2026. See MODIFICATIONS.md.
//! The product name WordCraft shows in its interface and writes into the files it saves
//! (`docProps/app.xml`, PDF metadata, the default author). A host that embeds WordCraft under its
//! own name sets it once, at startup, before any document opens.

use std::sync::OnceLock;

/// The name used until a host sets another.
pub const DEFAULT_NAME: &str = "WordCraft";

static NAME: OnceLock<String> = OnceLock::new();

/// The product name: the one the host set, else [`DEFAULT_NAME`].
pub fn name() -> &'static str {
    NAME.get().map(String::as_str).unwrap_or(DEFAULT_NAME)
}

/// Sets the product name for the rest of the process, and the application name saved `.docx`
/// files carry. Only the first call takes effect; returns false when a name was already set or
/// `name` is blank.
pub fn set_name(name: &str) -> bool {
    let name = name.trim();
    if name.is_empty() || NAME.set(name.to_owned()).is_err() {
        return false;
    }
    craft_docx::set_application_name(name);
    true
}

/// `text` with every "WordCraft" replaced by the product name; for interface strings that are
/// looked up in a language catalog under their English wording and so can't carry the name.
pub fn apply(text: &str) -> String {
    match name() {
        DEFAULT_NAME => text.to_owned(),
        other => text.replace(DEFAULT_NAME, other),
    }
}
