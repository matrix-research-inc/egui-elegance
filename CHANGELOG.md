# Changelog

Notable changes to `egui-elegance`. Where a version has [GitHub release notes](https://github.com/matrix-research-inc/egui-elegance/releases), its heading links to them for the full detail including migration examples.

Versions before 0.11.0 predate tagging; see the git history for those.

## [0.22.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.22.0) — 2026-12-16

### Breaking

- Targets egui 0.38, so your app must move to 0.38 as well.

### Added

- `TabBar::font_size` sets the size of the tab labels.

### Changed

- `Pairing` takes any number of items per side; it no longer panics beyond 64. Long lists belong in a `ScrollArea`, as the widget grows to fit the longer column.

### Fixed

- `Esc` on a `Pairing` with a pending selection cancels only the selection instead of also closing a `Modal` or `Drawer` holding the widget. Without a pending selection the key is left alone, as before.
- `Pairing` cuts a name or detail that does not fit its node with an ellipsis and shows the full text on hover, instead of painting it across the lines and the other column.

## [0.21.1](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.21.1) — 2026-11-13

### Added

- `glyphs::FILE_IMAGE`, for image files.

### Changed

- `Button::icon` and `DockStripButton` show their name as a tooltip, since the icon alone doesn't say what the button does. Drop any `on_hover_text` that repeats it.

## [0.21.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.21.0) — 2026-11-13

### Added

- `IndicatorState::Idle`, a grey dot for something stopped with nothing wrong.
- `Checkbox::indeterminate`, `Checkbox::hide_label` and `Switch::hide_label`.
- Glyphs `SERVER`, `MONITOR`, `COLUMNS` and `ROWS`.

### Changed

- **Breaking:** `IndicatorState` is `#[non_exhaustive]`.
- Menu labels line up when any item has an icon, check or radio mark.
- `Button::accent` tints an `outline` button's border and label (it was ignored), e.g. red for a risky secondary action. Outline buttons without an accent stay neutral.
- Focus rings show only after keyboard input (Tab, arrows), not after a click, so a dialog opened by mouse no longer rings its close button. Outline buttons now show a ring.

### Fixed

- `Callout` text truncates or wraps before its actions instead of running under them.
- `Checkbox` reports its checked state to screen readers and leaves no gap with an empty label.
- `Switch` reports itself to screen readers as a switch, with its on/off state. A disabled switch's label fades.

## [0.20.1](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.20.1) — 2026-11-13

### Added

- `DockLayout::to_node` reads a layout's shape back as a `DockNode`, e.g. to compare layouts in tests.
- `DockGroupContext::id` gives a stable id for each pane, for keying state such as a popup.
- `glyphs::FILE` and `FILE_TEXT`.

## [0.20.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.20.0) — 2026-11-13

### Added

- `DockViewer::tab_strip_ui` adds widgets to the right end of each tab strip, such as a "+" button; its `DockGroupContext` can `add` a tab to that group. `DockStripButton` matches the strip's own buttons.
- `DockLayout::insert_node_beside` inserts several panes at once with a chosen share of the space.
- `DockLayout::focused_tab` returns the focused group's active tab, e.g. to split beside it.
- `DockTab::tint` colours a tab's label and icon.

### Changed

- **Breaking:** `DockTab` is `#[non_exhaustive]`; build it with `DockTab::new` and its builder methods.

## [0.19.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.19.0) — 2026-11-13

### Added

- `DockLayout::split_tab` and `DockLayout::insert_beside` split a pane from code, e.g. for a tab context menu's "Split Right"; `DockSide` picks the edge.

### Changed

- **Breaking:** `DockViewer::context_menu` takes a `&mut DockTabContext`. It lists the tab's group and can `split` or `close` the tab directly; the dock applies the action and emits the usual events. Add the parameter to your override.

## [0.18.1](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.18.1) — 2026-11-04

### Added

- `Select::size` sizes a select like a `Button` or `SegmentedButton` of that size, so it lines up in a row of them.
- `Select::corner_radius` and `Select::bordered(false)` let a select sit as a cell in a strip of segmented buttons.

### Fixed

- A `Select` with a fixed `.width(...)` keeps that width when its selected label, or its field label, is longer, truncating the selected label instead of growing over its neighbours.
- A `Select` sized to its options no longer shifts width by a point between selections in a theme whose horizontal control padding is not a whole number.

## [0.18.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.18.0) — 2026-11-03

### Added

- `Button::disabled_reason` disables a button and shows why, as a tooltip and to screen readers.

### Changed

- **Breaking:** disabled widgets now return disabled responses, as egui's own do. `Response::enabled()` is `false`, `on_disabled_hover_text` shows, `on_hover_text` no longer does, and `hovered()` is `false` (use `contains_pointer()`). Switch disabled-state tooltips to `on_disabled_hover_text`. Applies to `Button`, `Switch`, `Knob`, `RangeSlider`, `FileDropZone`, `RemovableChip`, `MenuItem`, `SubMenuItem` and accordion items.

### Fixed

- A toast raised while the window was hidden no longer expires before it is seen.
- A disabled `SubMenuItem` no longer opens its flyout on hover.
- A disabled `Knob` now reports as disabled to screen readers.
- A `RemovableChip` without a placeholder now has an accessible name.

## [0.17.4](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.17.4) — 2026-10-29

### Added

- `Select::option_enabled` greys out options that can't be picked, leaving them in the list.

### Fixed

- Stock egui widgets losing the theme after the OS switches between dark and light mode.
- docs.rs builds, failing since 0.17.2. docs.rs now also documents the `serde` API.
- `Select` options now have accessible names.

## [0.17.3](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.17.3) — 2026-10-29

### Added

- `glyphs::PLAY`, `PAUSE` and `STOP` for media and run controls.

## [0.17.2](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.17.2) — 2026-10-26

### Added

- `DockLayout::deserialize_lenient` loads a saved layout while skipping tabs that no longer deserialize, for use directly or via `#[serde(deserialize_with = ...)]`. Needs a self-describing format (JSON, RON).

## [0.17.1](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.17.1) — 2026-10-26

### Added

- **`Dock`** for tabbed split panes: drag tabs to reorder, move between panes, or drop on an edge to split; drag gutters to resize. Tabs are your own type (e.g. an enum carrying data) held in a serializable `DockLayout<T>` (optional `serde` feature); a `DockViewer` supplies labels, content and an optional per-tab context menu. Crowded tab strips scroll, fade at ends with hidden tabs and offer a menu of every tab; `min_tab_width`/`max_tab_width` set how far tabs shrink first. Truncated labels show in full on hover, and tabs can opt into scrolling their content. `DockLayout::retain` and `filter_map` drop or convert tabs, e.g. to load a saved layout that names tabs the app no longer has.

## [0.17.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.17.0) — 2026-10-21

### Breaking

- Targets egui 0.37, so your app must move to 0.37 as well.
- Id salts are scoped, so the same salt can be reused under different parents. Widgets shown in a `Ui` scope it with the `Ui`; `Popover`, `Menu`, and `ContextMenu` scope it with their trigger. `Modal` and `Drawer` salts stay app-wide.
- `Popover::popup_id(salt)` is now `Popover::popup_id(trigger.id, salt)`.
- **Emoji need a font now.** egui 0.37 no longer bundles emoji fonts, so emoji passed to elegance widgets (e.g. `.icon("🔔")`) render as empty boxes. Enable egui's `monochrome_emoji_fonts` feature or eframe's `system_fonts`, or switch to the bundled `glyphs`.

### Added

- **`Button::icon_text(glyph, label)`** draws one of the bundled `glyphs` before the label, at the same height as a text button of the same size.

### Changed

- `IdSalt` is now an alias of egui's equivalent `AsIdSalt` trait. Code that uses it as a bound is unaffected.
- `Select` is 1pt taller, because egui's `ComboBox` now shares `Button`'s layout.

### Fixed

- `flash_success` / `flash_error` not tinting a non-revealable `TextInput` or a `TextArea` under egui 0.37.
- `ColorPicker`'s hex field now has an accessible name.
- `TagInput` and `RemovableChip` keep their placeholders vertically centered under egui 0.37.

## [0.16.2](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.16.2) — 2026-10-08

### Changed

- **`Select` sizes to its widest option by default.** Without `.width(...)`, every select was a fixed 160pt wide, contradicting its docs. It now fits its longest option label plus the chevron, and its width doesn't change with the selection. Pass `.width(160.0)` to keep the old size.

## [0.16.1](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.16.1) — 2026-09-30

### Added

- **`Button::icon(glyph, label)`** — a square icon-only button showing one of the bundled Lucide `glyphs`. A glyph passed to `Button::new` was laid out at the size preset's *label* size inside a box padded for text, so it inked under a third of a wide rectangle at every `ButtonSize`. An icon button is as tall as a text button of the same size, so the two line up in a row, and sizes its glyph off that box instead. `label` is the accessible name rather than a painted label, and is required: an icon alone announces nothing to a screen reader. Every other builder method applies unchanged.
- **Custom content in `MenuBar`.** `MenuBarUi::ui()` exposes the strip's `Ui` for widgets inline with the menu triggers, and `MenuBarUi::trailing(|ui| …)` pins content to the right edge, outside the status slot. The trailing slot suits window controls when the bar serves as an app's title bar.
- **`MenuBar::title_bar(true)`** lets the strip stand in for a hidden native title bar: dragging its empty area moves the window, and double-clicking it toggles maximised. Menu triggers and custom widgets keep their own clicks.

### Changed

- `Button::new` now documents that it uses only the string content of its argument. It takes `impl Into<WidgetText>` to match egui's own signature, but the label is always laid out at the size preset in the button's state colour, so a `RichText`'s size, colour, and style are silently dropped. Reach for `Button::icon` instead of sizing the text.

## [0.16.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.16.0) — 2026-08-10

### Added

- **Commit signal.** New `ResponseCommitExt::committed()` reports the frame a value adjustment settles: on pointer release after a drag or a click (any mouse button, plus touch long-press), immediately on a keyboard nudge, and — for the `Knob`'s scroll wheel — once when the scroll stops rather than once per frame of its smoothed delta. `changed()` still fires on every intermediate value, which is what a live preview wants; `committed()` is for reactions you would not want to repeat dozens of times for one gesture, such as a network write or a disk persist. A `MetricSlider` in `stops` mode previously fired `changed()` once per stop a drag crossed, with no affordance to tell an intermediate value from a settled one. Works on `MetricSlider`, `PercentSlider`, `Slider`, `RangeSlider`, and `Knob`.
- **Per-item icon tint on `Pairing`.** `PairItem::icon_tone(BadgeTone)` tints a node's leading icon with the crate's status vocabulary; `PairItem::icon_color(impl Into<Color32>)` takes an explicit colour. Untinted icons are unchanged.
- `BadgeTone::foreground(&Palette)` is now public — the resolver behind badge labels and icon tones.
- **`glyphs::FOLDER` and `glyphs::FOLDER_OPEN`** (Lucide `folder` / `folder-open`, `U+E023`–`U+E024`), for directories, collections, and breadcrumb roots, with the open variant for the expanded or current node. Apps were falling back to the 📁 emoji, which renders in the system emoji font and reads as a different icon set beside elegance's Lucide glyphs.
- **`Select::saved(&T)`** marks a *staged* select — one whose selection has moved off the last committed value — with the focus-accent dot `BrowserTab` already uses for unsaved work, so a picker can read as unsaved beside a dirty `TextInput` in the same form. Pass the last committed value rather than a `dirty` flag and the select makes the comparison itself. Needs `.label(…)`, since the dot rides the label.
- **`ColorPicker` is keyboard-operable.** Its saturation/value plane, hue strip, and alpha strip were pointer-only: `Tab` landed on them, because they were focusable, but they answered no keys, so the arrows navigated straight back off and a keyboard user could not pick a colour at all. The plane now takes `←`/`→` for saturation and `↑`/`↓` for value; the two strips take `←`/`→` plus `Home`/`End`; `Shift` is a 10x nudge throughout. Each surface draws a focus ring, announces itself to screen readers (previously three unlabelled targets), and records to the recents row on a keyboard adjustment just as it does on a pointer release — one entry per run of presses, so holding an arrow key down cannot flood the row.

### Changed

- **Grabbing a value widget now gives it keyboard focus.** Clicking a `MetricSlider`, `PercentSlider`, `Slider`, or `Knob` and then pressing an arrow key did nothing: the widget never took focus on press, so the key went to focus navigation instead. You can now set a coarse value with the pointer and refine it with the arrow keys, without tabbing to the widget first. `RangeSlider` already did this for a click on the track, and now does it for a press that lands directly on a thumb too.
- **`Knob` no longer resets to its `default` on Space**, only on `0` (and the documented Alt+click / double-click). egui synthesises a click from Space on any focused widget, and knobs are now focused by the pointer, so the old binding would have wiped the value of a knob you had just set by hand.

### Fixed

- Arrow keys on a focused `Knob` moved the value *and* handed focus to the neighbouring widget, because the knob never claimed the arrows the way the sliders do. A knob next to another control nudged once and then drove its neighbour; a knob above a slider became unreachable by keyboard entirely. `Tab` and `Esc` still move focus away.
- `ColorPicker` now adds to its recents list on a non-primary click or a touch long-press of the SV plane, hue strip, or alpha slider, matching what those controls already did for a primary click or drag.
- **Breaking:** `PairItem` gained a public `icon_tint` field and is now `#[non_exhaustive]`, as is the new `IconTint` enum. Construct with `PairItem::new(...)` plus the builder methods; struct literals, functional record update (`..other`), and destructuring without `..` no longer compile. Doing this once now avoids a second break the next time the struct grows.

## [0.15.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.15.0) — 2026-08-06

- **Breaking:** targets egui 0.36, so your app must move to 0.36 as well. MSRV 1.92 → 1.95.
- **Breaking:** `FileDropResponse::dropped_files` is now `Vec<egui::DroppedFileHandle>`; `path` and `bytes` are methods rather than fields.
- Fixed overlay layering: a foreground `egui::Window` rendered above an open `Modal`'s backdrop and stayed clickable ([#13](https://github.com/matrix-research-inc/egui-elegance/issues/13)). `Esc` now dismisses only the topmost overlay, and focus restoration works when the overlay is drawn before the widget that held focus.
- `Toast` no longer justifies wrapped title and description text.

## [0.14.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.14.0) — 2026-07-13

- **Breaking:** targets egui 0.35, so your app must move to 0.35 as well.
- Added the `IdSalt` trait, blanket-implemented over every `Hash + Debug` type, so the id-salt bound lives in one place. Additive: existing id-salt arguments still compile.

## [0.13.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.13.0) — 2026-06-18

- Added `TextInput::revealable(bool)`: a masked field with a trailing eye toggle, operable by mouse, keyboard, and screen reader. Implies masking, so `.password(true)` is not also needed.

## [0.12.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.12.0) — 2026-06-17

- Added 23 Lucide glyphs to the bundled Elegance Symbols font (U+E00C–U+E022) covering actions, navigation, status, and editing. All are exposed as `glyphs` constants.
- `Callout`'s per-tone icons now use a uniform Lucide set, replacing base-font marks that sat on a different baseline and weight.

## [0.11.2](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.11.2) — 2026-06-17

- Fixed filled sub-frames painting square corners over rounded cards: the modal footer fill and accordion row highlight/focus ring both squared off the card they sat in ([#7](https://github.com/matrix-research-inc/egui-elegance/issues/7)).
- Fixed `Modal` focus restoration for callers that drop the modal the instant it closes.
- A disabled `Select` now reports as disabled to screen readers.
- Added `Modal::closable(bool)` and `Select::enabled(bool)`.

## 0.11.1 — 2026-06-01

- Added the `trash` and `pencil` glyphs to the Symbols font.

## [0.11.0](https://github.com/matrix-research-inc/egui-elegance/releases/tag/v0.11.0) — 2026-05-30

- **Breaking:** `Palette::sky` renamed to `Palette::focus`. It drives every structural focus, active, and selection treatment, and the old name collided with the unrelated `Accent::Sky` button variant. Migration: replace `palette.sky` with `palette.focus`. The `Accent::Sky`, `AvatarTone::Sky`, and `SegmentDot::Sky` variants are unchanged.
- Documented the two accent roles: the structural `palette.focus` field versus the semantic `Accent` enum, with a worked re-theming example.
