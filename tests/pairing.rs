//! `Pairing` behaviour that the visual snapshots cannot show.

use egui::{Key, Pos2, Rect, Vec2};
use egui_kittest::Harness;
use elegance::{Modal, PairItem, Pairing, Theme};

fn items(prefix: &str, n: usize) -> Vec<PairItem> {
    (0..n)
        .map(|i| PairItem::new(format!("{prefix}{i}"), format!("{prefix} {i}")))
        .collect()
}

fn click<S>(harness: &mut Harness<'_, S>, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(2);
    harness.drag_at(pos);
    harness.run_steps(1);
    harness.drop_at(pos);
    harness.run_steps(2);
}

fn press<S>(harness: &mut Harness<'_, S>, key: Key) {
    harness.key_press(key);
    harness.run_steps(2);
}

/// A pairing widget in a modal dialog.
struct Dialog {
    open: bool,
    pairs: Vec<(String, String)>,
    rect: Rect,
}

/// The first press of `Esc` cancels the pending pairing, the next one closes
/// the dialog.
#[test]
fn escape_cancels_the_pairing_before_the_modal() {
    let left = items("l", 2);
    let right = items("r", 2);
    let mut harness = Harness::builder()
        .with_size(Vec2::new(800.0, 600.0))
        .build_ui_state(
            |ui, d: &mut Dialog| {
                Theme::slate().install(ui.ctx());
                Modal::new("dialog", &mut d.open).show(ui.ctx(), |ui| {
                    d.rect = Pairing::new("pairing", &left, &right, &mut d.pairs)
                        .show(ui)
                        .rect;
                });
            },
            Dialog {
                open: true,
                pairs: Vec::new(),
                rect: Rect::NOTHING,
            },
        );
    harness.run_steps(2);
    let inner = harness.state().rect.shrink(Theme::slate().card_padding);
    let first_left = inner.left_top() + Vec2::new(20.0, 20.0);
    let first_right = inner.right_top() + Vec2::new(-20.0, 20.0);

    click(&mut harness, first_left);
    press(&mut harness, Key::Escape);
    assert!(
        harness.state().open,
        "Esc closed the dialog, not the pairing"
    );
    // The pairing from the left node was cancelled: this click starts a new
    // one instead of completing it.
    click(&mut harness, first_right);
    assert!(harness.state().pairs.is_empty());
    press(&mut harness, Key::Escape);
    assert!(harness.state().open);
    press(&mut harness, Key::Escape);
    assert!(!harness.state().open);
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

/// A name too long for its node is cut, and shows in full on hover.
#[test]
fn cut_names_show_on_hover() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable as _;

    const LONG: &str = "A column header far too long for a node of this narrow widget";
    let left = vec![PairItem::new("long", LONG), PairItem::new("short", "Key")];
    let right = items("r", 2);
    let mut harness = Harness::builder()
        .with_size(Vec2::new(420.0, 300.0))
        .build_ui_state(
            |ui, rect: &mut Rect| {
                Theme::slate().install(ui.ctx());
                let mut pairs = Vec::new();
                *rect = Pairing::new("pairing", &left, &right, &mut pairs)
                    .show(ui)
                    .rect;
            },
            Rect::NOTHING,
        );
    harness.run_steps(2);
    let inner = harness.state().shrink(Theme::slate().card_padding);
    let tooltips = |harness: &Harness<'_, Rect>, text: &str| {
        harness
            .query_all_by_role_and_label(Role::Label, text)
            .count()
    };

    // The second node (short name) has no tooltip, the first one has.
    harness.hover_at(inner.left_top() + Vec2::new(20.0, 56.0 + 8.0 + 20.0));
    harness.run_steps(8);
    assert_eq!(tooltips(&harness, "Key"), 0);
    harness.hover_at(inner.left_top() + Vec2::new(20.0, 20.0));
    harness.run_steps(8);
    assert_eq!(tooltips(&harness, LONG), 1);
}
