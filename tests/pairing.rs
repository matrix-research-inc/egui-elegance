//! `Pairing` behaviour that the visual snapshots cannot show.

use egui_kittest::Harness;
use elegance::{PairItem, Pairing, Theme};

fn items(prefix: &str, n: usize) -> Vec<PairItem> {
    (0..n)
        .map(|i| PairItem::new(format!("{prefix}{i}"), format!("{prefix} {i}")))
        .collect()
}

/// More than the 64 items per side earlier versions allowed, aligned to the
/// other column: the widget grows to fit the longer column.
#[test]
fn long_lists_are_laid_out() {
    let left = items("l", 100);
    let right = items("r", 150);
    let mut pairs: Vec<(String, String)> = (0..100)
        .step_by(7)
        .map(|i| (format!("l{i}"), format!("r{}", 149 - i)))
        .collect();
    let mut height = 0.0;
    let mut harness = Harness::builder()
        .with_size(egui::Vec2::new(600.0, 400.0))
        .build_ui(|ui| {
            Theme::slate().install(ui.ctx());
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_width(560.0);
                for (salt, align_left) in [("left", true), ("right", false)] {
                    let pairing = Pairing::new(salt, &left, &right, &mut pairs);
                    let pairing = if align_left {
                        pairing.align_left()
                    } else {
                        pairing.align_right()
                    };
                    height = pairing.show(ui).rect.height();
                }
            });
        });
    harness.run();
    drop(harness);
    assert!(height > 150.0 * 56.0, "{height}");
    assert_eq!(pairs.len(), 15);
}
