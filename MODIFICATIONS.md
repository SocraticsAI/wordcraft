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
2. **Chrome switches for the host** (2026). `wordcraft_ui_egui::Chrome { title_bar, backstage, about, automate, documents }`
   (all on by default, which keeps WordCraft as it is) is a public `WordApp.chrome` field. Off, `title_bar` drops
   the title bar and Full Screen's bar; `backstage` drops the File tab, the Backstage (whatever asks for it,
   Print and Options included, shows the document instead), its Alt, F keytip, the title bar's account button,
   the tab strip's Share button (it opens File › Export) and the Start screen (`WordApp::start_screen` does nothing); `about` drops Help › Help, Check for Updates
   and Community Discord, the Backstage's About and Discord links, the title bar's Discord button and the About
   dialog with its tabs; `automate` drops View › Macros, Help's Agents group, the Macros dialog and the
   Commands palette (Alt+Q, the Search box in the title bar and Full Screen, its keytip); `documents` drops every route to another document, for a host that keeps each document in its own tab: New, Open, New from Template, Close, Close Document, Recover, New Window and Switch Windows (their commands, keys and ribbon controls, and the Quick Access Toolbar's buttons, menu entries and number keytips for them), and the mailings that open their result as a new document (Finish & Merge without a `path`, Print Documents, Labels, Envelopes without `add`; Mailings › Create and Finish are not drawn). A tab's keytips
   leave out the controls a switch hides, so the badges and what their letters run agree. `run` and
   `execute` refuse the commands behind a hidden surface with "`{id}` is not available here": `ui.backstage`,
   `ui.tab {"tab": "File"}`, `ui.dialog` for `about`/`contributors`/`models`/`languageData`/`macros`/`commands`,
   `ui.checkForUpdates`, `help.checkForUpdates`, `ui.discord`, `tools.macros`, `tools.recordMacro`, and `tools.search` without a
   `query` (a query is still a lookup for scripts), and with `documents` off `file.new`, `file.open`, `file.newFromTemplate`, `file.close`, `file.closeDocument`, `file.recover`, `view.newWindow`, `view.switchWindows`, `mailings.printDocuments`, `mailings.labels`, `mailings.finish` without `path` and `mailings.envelopes` without `add`. `chrome::qat_button_id` and `chrome::qat_menu_button_id` are public, for a host's tests. Files:
   `crates/ui-egui/src/{lib.rs,services.rs,app.rs,app/commands.rs,app/frame.rs,window_ui.rs,ribbon.rs,ribbon/mailings.rs,ribbon/review.rs,ribbon/view.rs,keytips.rs,keytips/tests.rs,widgets/tooltip.rs,backstage.rs,chrome.rs,dialogs.rs}`,
   `crates/ui-egui/tests/host_chrome.rs`. Not proposed upstream.
3. **Host palette** (2026). `wordcraft_ui_egui::theme::set_host_tokens(ctx, light, dark)` replaces the light and
   dark `Tokens` for the rest of the process and restyles `ctx` at once, keeping its light/dark/system choice;
   `Tokens::light()` and `Tokens::dark()` return the host's palettes once set, WordCraft's own before. Files:
   `crates/ui-egui/src/theme.rs`, `crates/ui-egui/tests/host_palette.rs`. Not proposed upstream.
4. **Shortcut query** (2026). `wordcraft_ui_egui::is_shortcut(&app, key, modifiers)` says, running nothing,
   whether a key press is one of WordCraft's chord shortcuts (Ctrl/Cmd, Alt or an F-key bound to a command, or
   the interface's own Alt+Q and Ctrl+F1), so an embedding host can stop the browser acting on it. AltGr
   (Ctrl+Alt) never counts, nor does a shortcut whose surface the host hid with `Chrome`. Files:
   `crates/ui-egui/src/{lib.rs,keys.rs,keys/shortcuts.rs}`, `crates/ui-egui/tests/host_keys.rs`. Not proposed
   upstream.
5. **Theme fonts and colours written back** (2026). craft-libs comes from the
   [SocraticsAI/craft-libs](https://github.com/SocraticsAI/craft-libs) fork, now tag `socratics-93dac78c-2` (upstream
   `93dac78c` plus its changes 1–4: theme references, partial cell margins, a table style's own cell formatting,
   shading turned off; see that fork's `MODIFICATIONS.md`): the root
   `Cargo.toml` has a `[patch."https://github.com/storytold/craft-libs"]` entry for every craft-libs crate in the
   graph, and `[patch.crates-io]`'s `krilla` points at the same fork and rev, so nothing is built from two
   sources. WordCraft's own model mirrors the fork's: `wordcraft_doc::props::ThemeRefs` (and `ThemeColorRef`,
   `ThemeColorSlot`, `ThemeFont`, `LatinThemeFonts`, `ScriptThemeFont`, `BorderThemeRefs`) in a `theme` field on
   `CharProps`, `ParaProps`, `TableProps` and `CellProps` and in `TableStyleParts::theme`, with the same
   `live_theme`, overlay, `minus`, `formatting` and equality rules, so the serde bridge to craft-docx carries
   them and a Word file's `w:asciiTheme`, `w:themeColor`, `w:themeFill`… survive a save. Files: `Cargo.toml`,
   `Cargo.lock`, `crates/doc/src/{props.rs,styles.rs,props/char_props.rs,props/para_props.rs,props/table_props.rs,props/theme_refs.rs}`,
   `crates/docx/tests/it/{main.rs,roundtrip.rs,theme_refs.rs}`. Could be proposed upstream with the craft-libs
   change.
6. **Cell margins, table style cells and shading turned off** (2026). With craft-libs `socratics-93dac78c-2`,
   WordCraft's model mirrors the fork's: `PartialCellMargins` (with its table style) in
   `TableProps::partial_cell_margins`; `TableStyleParts::cell_margin_sides`, `::cell`, `::part_cell_margins` and
   `::part_shading_off`; `StyleSheet::no_default_table_style`; `ShadingOff` in `shading_off` on `CharProps`,
   `ParaProps` and `CellProps`; `WORD_CELL_MARGINS`; with the same overlay, `minus`, `table_style` and
   live-equality rules, so the bridge carries them and a save writes them back. Layout honours shading turned
   off in a cell (`CellProps::live_shading_off`) and in a table style's conditional format
   (`part_shading_off`), and takes a table style's own cell shading and vertical alignment and its inherited
   partial cell margins through `StyleSheet::table_style`. Files: `Cargo.toml`, `Cargo.lock`,
   `crates/doc/src/{props.rs,styles.rs,props/color.rs,props/char_props.rs,props/para_props.rs,props/table_props.rs}`,
   `crates/layout/src/{table.rs,tests.rs,tests/style_cells.rs}`,
   `crates/docx/tests/it/{main.rs,roundtrip.rs,partial_cell_margins.rs,table_style_cells.rs,shading_off.rs}`.
   Could be proposed upstream with the craft-libs changes.
7. **Ribbon switch** (2026). `Chrome::ribbon` (default true) hides the ribbon (tab row and body), the Quick Access
   Toolbar in the title bar and the keytips (Alt, F10); the page takes the space. The status bar, menus, shortcuts,
   panes, the mini toolbar and Read Mode's toolbar stay, and it is independent of the other switches.
   Files: `crates/ui-egui/src/app/frame.rs`, `crates/ui-egui/src/chrome.rs`, `crates/ui-egui/src/keytips.rs`, `crates/ui-egui/src/services.rs`, `crates/ui-egui/tests/host_chrome.rs`. Not proposed upstream.
8. **`network` feature** (2026). The code that reaches the network is optional: `network` on `wordcraft-engine` (the
   font store's language-pack downloads, craft-font-store and craft-font-catalog, which bring ureq, rustls, ring and
   webpki-roots), `wordcraft-ui-egui` (also the self-updater, craft-update) and `wordcraft-cli` (also the `zotero`
   sub-command, wordcraft-zotero's socket to Zotero), all on by default, so upstream builds are unchanged. The
   workspace dependencies on `wordcraft-engine` and `wordcraft-ui-egui` set `default-features = false` and the apps
   ask for the feature. Off, packs behave as in the web build (`use_font_store` sets no backend), Help › Check for
   Updates says it isn't part of this build, and `wordcraft-cli` leaves `zotero` out of its help and refuses it. Left
   as they are: `ui-egui`'s Zotero buttons and `mcp --connect` (both loopback only). Files: `Cargo.toml`,
   `crates/engine/{Cargo.toml,src/packs.rs}`, `crates/ui-egui/{Cargo.toml,src/lib.rs,src/updates_ui.rs}`,
   `apps/wordcraft-cli/{Cargo.toml,src/main.rs,src/tests.rs,tests/it/help.rs}`, `apps/wordcraft/Cargo.toml`,
   `apps/wordcraft-web/Cargo.toml`. Not proposed upstream.
