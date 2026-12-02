# Modifications by Socratics

Each `socratics-vX.Y.Z` tag of the [SocraticsAI/wordcraft](https://github.com/SocraticsAI/wordcraft) fork is
WordCraft vX.Y.Z as released upstream ([storytold/wordcraft](https://github.com/storytold/wordcraft), Apache-2.0
OR MIT), plus the changes below. Socratics builds its document editor from these tags. Every file the changes
touch carries a notice on its first line.

## Changes

1. **Product name set by the host** (2026). A new `wordcraft_doc::brand` module holds the product name shown
   and saved, "WordCraft" by default; an embedding host sets it once at startup with `brand::set_name`, which
   also tells craft-docx (`craft_docx::set_application_name`) so saved `.docx` files carry it in
   `docProps/app.xml`. The PDF creator and producer, the default author ("<name> User"), the sample
   document's creator, and the user-facing names in the interface (window and dialog titles, Options, About,
   Backstage, font download, default-app, file-browser and language-pack text) and in the engine's messages
   read it; translated strings are looked up under their English wording and then rebranded with
   `brand::apply`. Left as they are: `crates/mcp`, `crates/zotero`, the Zotero messages in
   `ui-egui/src/zotero.rs`, the About tab's licence line, app-data folder names, build metadata and
   environment variable names. Files: `crates/doc/{Cargo.toml,src/brand.rs,src/lib.rs,tests/brand.rs}`,
   `crates/pdf/src/metadata.rs`, `crates/engine/{Cargo.toml,tests/host_brand.rs}`,
   `crates/engine/src/{io.rs,packs.rs,sample.rs,cmd/chart.rs,cmd/citations.rs,cmd/smart_art.rs,cmd/view.rs,io/safe_save.rs,session/lifecycle.rs}`,
   `crates/ui-egui/src/{app/commands.rs,backstage.rs,chrome.rs,dialogs/chrome.rs,dialogs/dispatch.rs,file_browser.rs,font_download.rs,language_packs.rs,options.rs,print_page.rs,updates_ui.rs,windows.rs,ribbon/view.rs}`,
   `apps/wordcraft-web/src/{host.rs,web.rs}`, `Cargo.lock`. Not proposed upstream.
