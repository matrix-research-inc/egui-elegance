//! `TabBar` behaviour that the visual snapshots cannot show.

use egui::Rect;
use egui_kittest::Harness;
use elegance::{TabBar, Theme};

/// The rect of a tab bar drawn with an optional label size.
fn bar_rect(font_size: Option<f32>) -> Rect {
    let mut rect = Rect::NOTHING;
    let mut harness = Harness::builder().build_ui(|ui| {
        Theme::slate().install(ui.ctx());
        let mut selected = 0usize;
        let bar = TabBar::new(&mut selected, ["Bookmarks", "Products"]);
        let bar = match font_size {
            Some(size) => bar.font_size(size),
            None => bar,
        };
        rect = ui.add(bar).rect;
    });
    harness.run();
    drop(harness);
    rect
}

/// The default label size is the theme's button size.
#[test]
fn default_font_size_is_the_button_size() {
    let button = Theme::slate().typography.button;
    assert_eq!(bar_rect(None), bar_rect(Some(button)));
}

/// A larger label size makes every tab, and so the bar, bigger.
#[test]
fn larger_font_size_grows_the_bar() {
    let default = bar_rect(None);
    let large = bar_rect(Some(20.0));
    assert!(
        large.height() > default.height(),
        "{large:?} vs {default:?}"
    );
    assert!(large.width() > default.width(), "{large:?} vs {default:?}");
}
