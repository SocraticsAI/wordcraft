// Added by Socratics, 2026. See MODIFICATIONS.md.
//! The host's palette. Its own test binary: the palette is process-global.
use wordcraft_ui_egui::theme::{Tokens, set_host_tokens};

#[test]
fn host_tokens_replace_light_and_dark() {
    let ctx = egui::Context::default();
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
    let upstream = Tokens::light().accent;
    let mut light = Tokens::light();
    light.accent = egui::Color32::from_rgb(0x10, 0x7C, 0x41);
    let mut dark = Tokens::dark();
    dark.accent = egui::Color32::from_rgb(0x5C, 0xC5, 0x87);
    assert_ne!(upstream, light.accent);

    set_host_tokens(&ctx, light, dark);

    assert_eq!(Tokens::light().accent, light.accent);
    assert_eq!(Tokens::dark().accent, dark.accent);
    // The context is restyled at once, keeping its light/dark choice.
    assert_eq!(ctx.options(|o| o.theme_preference), egui::ThemePreference::Dark);
    assert_eq!(ctx.style_of(egui::Theme::Dark).visuals.selection.stroke.color, dark.accent);
    assert_eq!(ctx.style_of(egui::Theme::Light).visuals.selection.stroke.color, light.accent);
}
