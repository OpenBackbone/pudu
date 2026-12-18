//! Tests for terminal styling.

use pudu::constant::STYLE_ERROR;
use pudu::style::{ColorMode, Painter, should_use_color};

#[test]
fn auto_colors_only_on_terminal_without_no_color() {
    assert!(should_use_color(ColorMode::Auto, true, false));
    assert!(!should_use_color(ColorMode::Auto, true, true));
    assert!(!should_use_color(ColorMode::Auto, false, false));
}

#[test]
fn always_and_never_override_the_terminal() {
    assert!(should_use_color(ColorMode::Always, false, true));
    assert!(!should_use_color(ColorMode::Never, true, false));
}

#[test]
fn painter_wraps_text_only_when_enabled() {
    assert_eq!(Painter::new(false).paint(STYLE_ERROR, "x"), "x");
    assert!(
        Painter::new(true)
            .paint(STYLE_ERROR, "x")
            .contains('\u{1b}')
    );
}
