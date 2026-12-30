//! The Preferences window (GUI plan G3 `g3-preferences-window`,
//! `docs/specs/gui-plan-2026-10-15.md`; sources: Painter F2 (general
//! preferences: keyboard helper, camera speeds and inverts), Blender
//! F9-F17 (UI scale separate from DPI, tooltips on/off, Reduce Motion,
//! navigation preset), photocraft #10 (each setting syncs onto the egui
//! style ONLY when it differs, since a theme change rebuilds the style; a
//! search box filters the rows)).
//!
//! Edit ▸ Preferences (Ctrl+,) opens a window with searchable sections:
//!
//! - **Interface:** UI scale (Auto follows the OS's native scale — a
//!   manual value write leaves Auto, keeping the value), the dock
//!   separators' hit zone (standard 4 pt / tablet 8 pt, applied per
//!   frame where the dock style is built), tooltips on/off, Reduce
//!   Motion, the status-bar key hints;
//! - **Navigation:** the preset (Painter / Umber / Blender), replacing the
//!   `UMBER_NAV` env var as the normal way to choose; the env still wins
//!   if set, as an override for scripted launches.
//!
//! Persistence is a plain `key=value` file, `preferences`, in the
//! per-user state dir beside `locale` and the GPU startup files (no serde
//! format dependency for a handful of scalars, the gpu_startup precedent).
//! Unknown keys are ignored and bad values fall back to defaults, so an
//! old or hand-edited file never stops the app from starting.
//!
//! # Keymap (kill `g3-keymap-editor`, `docs/specs/gui-plan-2026-10-15.md`)
//!
//! The **Keymap** section edits [`Preferences::keymap_overrides`], an
//! [`actions::Overrides`] delta over the default `actions::BINDINGS`
//! table (the override model is documented in `actions.rs`). It persists
//! as two lines: the id-keyed v2 JSON `keymap_v2=` line
//! ([`actions::bindings_v2`], read first on load) and the legacy
//! name-keyed `keymap=Action:spec,spec;Action:spec` line (empty = none;
//! older builds and the clipboard copy/paste read only it, so both are
//! written), and `main.rs` installs it with `actions::set_overrides` at startup and on
//! every change, so menus, tooltips, status hints, the Help ▸ Keyboard
//! window and the shortcut poll all follow it.
//!
//! The page ([`keymap_section`]) is a 3-column grid (action, binding,
//! alternate) filtered by [`keymap_row_matches`] (action label, or key
//! tokens: "ctrl d" is a reverse lookup). Clicking a binding arms
//! capture: `main.rs`'s `raw_input_hook` hands the raw events to
//! [`KeymapEditor::intercept`] BEFORE egui and the shortcut poll see
//! them, so the press being captured never fires its current action.
//! [`apply_capture`] then assigns (refusing a binding another action
//! owns), cancels (Esc) or clears (Backspace: an overridden action goes
//! back to its defaults). A preset combo, "Copy changed bindings" (the
//! `keymap=` line of the delta) and a paste box ([`parse_pasted`])
//! complete the page.

use std::path::{Path, PathBuf};

use fluent::FluentValue;

use crate::actions::{self, bindings_v2, Binding, Capture, KeymapPreset, Overrides};
use crate::i18n::{tr, tr_args};
use crate::navigation::NavPreset;
use crate::toolbar::ShellAction;

/// The persisted file's name in the state dir.
pub const PREFS_FILE: &str = "preferences";
/// UI scale bounds (egui zoom factor).
pub const SCALE_MIN: f32 = 0.75;
pub const SCALE_MAX: f32 = 2.0;

/// g7-density-scale: `splitter_hit_zone` as a persisted string. Own
/// wrapper so `preferences.rs` never leaks egui's serde machinery, and
/// hand edits read the same way in both catalogs' docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitZoneName {
    /// egui_dock's default (4 pt extra grab width).
    Standard,
    /// Doubled for stylus work (8 pt).
    Tablet,
}

impl HitZoneName {
    /// The persisted token.
    pub fn as_str(self) -> &'static str {
        match self {
            HitZoneName::Standard => "standard",
            HitZoneName::Tablet => "tablet",
        }
    }

    /// Lenient parse (unknown tokens keep the default: [`Self::Standard`]).
    pub fn from_str(text: &str) -> Self {
        match text.trim() {
            "tablet" => HitZoneName::Tablet,
            _ => HitZoneName::Standard,
        }
    }

    /// The resolved hit-zone enum (the dock style's input).
    pub fn hit_zone(self) -> umber_gui::theme::HitZone {
        match self {
            HitZoneName::Standard => umber_gui::theme::HitZone::Standard,
            HitZoneName::Tablet => umber_gui::theme::HitZone::Tablet,
        }
    }

    /// From the resolved enum (round trips with [`Self::hit_zone`]).
    /// Test-only (the round-trip pin); no non-test caller yet.
    #[cfg(test)]
    pub fn of(zone: umber_gui::theme::HitZone) -> Self {
        match zone {
            umber_gui::theme::HitZone::Standard => HitZoneName::Standard,
            umber_gui::theme::HitZone::Tablet => HitZoneName::Tablet,
        }
    }
}

/// The drag-zoom axis (wave-2 absorption N8, TC v0.7.4 `6d249b13`
/// "Choose whether a vertical or horizontal drag zooms"): which drag axis
/// drives the drag-zoom gesture. A persisted string enum, the
/// [`HitZoneName`] pattern, so `preferences.rs` never leaks the consumer's
/// types and hand edits read the same in both catalogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ZoomAxis {
    /// Both axes combined (the pre-N8 behaviour): `delta.x + delta.y`.
    #[default]
    Both,
    /// Only the vertical drag (`delta.y`).
    Vertical,
    /// Only the horizontal drag (`delta.x`).
    Horizontal,
}

impl ZoomAxis {
    /// The persisted token.
    pub fn as_str(self) -> &'static str {
        match self {
            ZoomAxis::Both => "both",
            ZoomAxis::Vertical => "vertical",
            ZoomAxis::Horizontal => "horizontal",
        }
    }

    /// Lenient parse (unknown tokens keep the default: [`Self::Both`]).
    pub fn from_str(text: &str) -> Self {
        match text.trim() {
            "vertical" => ZoomAxis::Vertical,
            "horizontal" => ZoomAxis::Horizontal,
            _ => ZoomAxis::Both,
        }
    }
}

/// The user's preferences.
#[derive(Debug, Clone, PartialEq)]
pub struct Preferences {
    /// UI scale (egui zoom factor; 1.0 = the OS's own scale).
    pub ui_scale: f32,
    /// g7-density-scale: Auto = follow the OS's native scale (the
    /// `ui_scale` value is kept but ignored while this is on, so a
    /// manual value survives a toggle back).
    pub ui_scale_auto: bool,
    /// g4-property-context-menu per-field defaults: the UI scale's persisted
    /// default (the prop menu's "Set as Default" writes it; Reset restores
    /// it). 1.0 = the OS's own scale.
    pub ui_scale_default: f32,
    /// g7-density-scale: how grabbable the dock separators are
    /// (`egui_dock::SeparatorStyle::extra_interact_width` — 4 pt
    /// standard, 8 pt for stylus sessions). Persisted as its string
    /// token.
    pub splitter_hit_zone: HitZoneName,
    /// Show tooltips.
    pub tooltips: bool,
    /// Reduce Motion: no animations (egui `animation_time` = 0).
    pub reduce_motion: bool,
    /// The status bar's mouse / key hints.
    pub key_hints: bool,
    /// The status bar's frame-rate readout (off by default: a debug
    /// readout, not user chrome; UI/UX pass U2-5).
    pub show_fps: bool,
    /// The brush asset shelf along the viewport's bottom (UI/UX pass
    /// U3; on by default).
    pub brush_shelf: bool,
    /// The UI brightness (UI/UX pass U4 + theme matrix): Dark (default),
    /// Dim, Light, High Contrast. `None` = follow the OS appearance,
    /// resolved to Dark / Light per frame.
    pub theme: Option<umber_gui::Theme>,
    /// The accent of the theme matrix, Ember by default.
    pub accent: umber_gui::Accent,
    /// The viewport navigation preset.
    pub nav: NavPreset,
    /// Wheel zoom inverted (wheel up zooms out).
    pub nav_wheel_invert: bool,
    /// The drag-zoom axis (wave-2 absorption N8): which drag axis drives
    /// the drag-zoom gesture. `Both` is the default (the combined behaviour).
    pub nav_zoom_axis: ZoomAxis,
    /// The user's keymap delta over the default bindings (the `keymap_v2=`
    /// id-keyed v2 line, with the legacy `keymap=` line as fallback; see
    /// the module docs).
    pub keymap_overrides: Overrides,
    /// The per-property shortcut bindings (the `prop_keymap=` line; the
    /// g4-property-context-menu "Assign Shortcut" surface).
    pub prop_keymap: actions::PropKeymap,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            ui_scale: 1.0,
            ui_scale_auto: true,
            ui_scale_default: 1.0,
            splitter_hit_zone: HitZoneName::Standard,
            tooltips: true,
            reduce_motion: false,
            key_hints: true,
            show_fps: false,
            brush_shelf: true,
            theme: Some(umber_gui::Theme::Dark),
            accent: umber_gui::Accent::Ember,
            nav: NavPreset::default(),
            nav_wheel_invert: false,
            nav_zoom_axis: ZoomAxis::default(),
            keymap_overrides: Overrides::default(),
            prop_keymap: actions::PropKeymap::default(),
        }
    }
}

fn nav_name(n: NavPreset) -> &'static str {
    match n {
        NavPreset::Painter => "painter",
        NavPreset::Umber => "umber",
        NavPreset::Blender => "blender",
    }
}

impl Preferences {
    /// The `key=value` text (stable key order).
    pub fn serialize(&self) -> String {
        // The keymap delta is written twice: the id-keyed v2 JSON
        // `keymap_v2=` line (what load reads first) and the legacy
        // name-keyed `keymap=` line — older builds and the clipboard
        // copy/paste read only the latter, so dropping it would lose
        // the delta for them; writing both costs one line.
        let keymap_v2 =
            serde_json::to_string(&bindings_v2::serialize_overrides_v2(&self.keymap_overrides))
                .unwrap_or_else(|_| "{}".to_string());
        format!(
            "ui_scale={}\nui_scale_auto={}\nui_scale_default={}\nsplitter_hit_zone={}\ntooltips={}\nreduce_motion={}\nkey_hints={}\nshow_fps={}\nbrush_shelf={}\ntheme={}\naccent={}\nnav={}\nnav_wheel_invert={}\nnav_zoom_axis={}\nkeymap={}\nkeymap_v2={}\nprop_keymap={}\n",
            self.ui_scale,
            self.ui_scale_auto,
            self.ui_scale_default,
            self.splitter_hit_zone.as_str(),
            self.tooltips,
            self.reduce_motion,
            self.key_hints,
            self.show_fps,
            self.brush_shelf,
            self.theme.map_or("follow-os", umber_gui::Theme::name),
            self.accent.name(),
            nav_name(self.nav),
            self.nav_wheel_invert,
            self.nav_zoom_axis.as_str(),
            self.keymap_overrides.serialize(),
            keymap_v2,
            self.prop_keymap.serialize()
        )
    }

    /// Parses `text` leniently: unknown keys and junk lines are ignored,
    /// a bad value keeps that field's default, the scale is clamped.
    pub fn parse(text: &str) -> Self {
        let mut p = Self::default();
        // The two keymap lines are resolved after the loop: a `keymap_v2=`
        // line that parses (v2 JSON via bindings_v2) wins; a corrupt or
        // unknown-id v2 line falls back to the legacy `keymap=` line —
        // never a panic, never an error surfaced.
        let mut keymap_v2_line: Option<&str> = None;
        let mut keymap_v1_line: Option<&str> = None;
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let v = v.trim();
            let bool_of = |v: &str| match v {
                "true" | "1" | "yes" => Some(true),
                "false" | "0" | "no" => Some(false),
                _ => None,
            };
            match k.trim() {
                "ui_scale" => {
                    if let Ok(s) = v.parse::<f32>() {
                        if s.is_finite() {
                            p.ui_scale = s.clamp(SCALE_MIN, SCALE_MAX);
                        }
                    }
                }
                "ui_scale_auto" => p.ui_scale_auto = bool_of(v).unwrap_or(p.ui_scale_auto),
                "ui_scale_default" => {
                    if let Ok(s) = v.parse::<f32>() {
                        if s.is_finite() {
                            p.ui_scale_default = s.clamp(SCALE_MIN, SCALE_MAX);
                        }
                    }
                }
                "splitter_hit_zone" => p.splitter_hit_zone = HitZoneName::from_str(v),
                "tooltips" => p.tooltips = bool_of(v).unwrap_or(p.tooltips),
                "reduce_motion" => p.reduce_motion = bool_of(v).unwrap_or(p.reduce_motion),
                "key_hints" => p.key_hints = bool_of(v).unwrap_or(p.key_hints),
                "show_fps" => p.show_fps = bool_of(v).unwrap_or(p.show_fps),
                "brush_shelf" => p.brush_shelf = bool_of(v).unwrap_or(p.brush_shelf),
                "theme" => {
                    if v == "follow-os" {
                        p.theme = None;
                    } else if let Some(t) = umber_gui::Theme::from_name(v) {
                        p.theme = Some(t);
                    }
                }
                "accent" => {
                    if let Some(a) = umber_gui::Accent::from_name(v) {
                        p.accent = a;
                    }
                }
                "nav" => p.nav = NavPreset::from_name(v).unwrap_or(p.nav),
                "nav_wheel_invert" => p.nav_wheel_invert = bool_of(v).unwrap_or(p.nav_wheel_invert),
                "nav_zoom_axis" => p.nav_zoom_axis = ZoomAxis::from_str(v),
                "keymap" => keymap_v1_line = Some(v),
                "keymap_v2" => keymap_v2_line = Some(v),
                "prop_keymap" => p.prop_keymap = actions::PropKeymap::parse(v),
                _ => {}
            }
        }
        let v1_overrides = || keymap_v1_line.map(Overrides::parse).unwrap_or_default();
        p.keymap_overrides = match keymap_v2_line {
            Some(line) => serde_json::from_str::<serde_json::Value>(line)
                .ok()
                .and_then(|doc| bindings_v2::parse_overrides(&doc).ok())
                .unwrap_or_else(v1_overrides),
            None => v1_overrides(),
        };
        p
    }

    /// Loads from `path`; defaults when the file is absent or unreadable.
    pub fn load(path: Option<&Path>) -> Self {
        path.and_then(|p| std::fs::read_to_string(p).ok())
            .map(|t| Self::parse(&t))
            .unwrap_or_default()
    }

    /// Writes to `path` (creating the dir). Errors log; the session keeps
    /// the values either way.
    pub fn save(&self, path: Option<&Path>) {
        let Some(path) = path else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(path, self.serialize()) {
            log::warn!("preferences: could not save {}: {e}", path.display());
        }
    }

    /// The navigation preset in force: `UMBER_NAV` (a scripted-launch
    /// override) wins over the saved choice.
    pub fn effective_nav(&self, env: Option<&str>) -> NavPreset {
        env.and_then(NavPreset::from_name).unwrap_or(self.nav)
    }
}

/// The preferences file path (the state dir `gpu_startup` uses).
pub fn prefs_path() -> Option<PathBuf> {
    umber_brush::preset_library::user_preset_dir()
        .and_then(|p| p.parent().map(|d| d.join(PREFS_FILE)))
}

// ---------------------------------------------------------------------------
// The shared picker recents (picker-app-sites, the W-C3a plan's lane A3)
// ---------------------------------------------------------------------------

use umber_gui::widgets::color_picker::{color_button_with, PickerLabels};
use umber_gui::widgets::swatch_grid::RecentColors;

/// The persisted swatch list's file name, beside [`PREFS_FILE`] in the
/// same state dir. Plain text, one `#rrggbb` per line (most recent
/// first), unknown lines skipped — the same key=value-free shape the
/// preferences file itself uses.
pub const SWATCHES_FILE: &str = "swatches";

/// The Assets browser's persisted search string's file name, beside
/// [`PREFS_FILE`]/[`SWATCHES_FILE`] in the same state dir. Plain text,
/// one line (the search field is single-line; newlines stripped on load).
pub const ASSETS_SEARCH_FILE: &str = "assets_search";

/// The assets-search file path (the same state dir `prefs_path` uses).
pub fn assets_search_path() -> Option<PathBuf> {
    umber_brush::preset_library::user_preset_dir()
        .and_then(|p| p.parent().map(|d| d.join(ASSETS_SEARCH_FILE)))
}

/// The Assets browser's saved searches' file name, beside
/// [`ASSETS_SEARCH_FILE`]/[`SWATCHES_FILE`] in the same state dir. JSON:
/// a list of `{ "name": …, "query": … }` (K3).
pub const ASSETS_SAVED_SEARCHES_FILE: &str = "assets_saved_searches.json";

/// The saved-searches file path (the same state dir `prefs_path` uses).
pub fn assets_saved_searches_path() -> Option<PathBuf> {
    umber_brush::preset_library::user_preset_dir()
        .and_then(|p| p.parent().map(|d| d.join(ASSETS_SAVED_SEARCHES_FILE)))
}

/// The swatch file path (the same state dir `prefs_path` uses).
pub fn swatches_path() -> Option<PathBuf> {
    umber_brush::preset_library::user_preset_dir()
        .and_then(|p| p.parent().map(|d| d.join(SWATCHES_FILE)))
}

/// Parses one `#rrggbb` line; `None` for anything else (case-insensitive
/// hex, exactly six digits after the `#`).
fn parse_hex_swatch(line: &str) -> Option<egui::Color32> {
    let hex = line.trim().strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(egui::Color32::from_rgb(r, g, b))
}

/// Loads the persisted swatches from `path` (a missing or unreadable
/// file reads as an empty list). The file is most-recent-first; the
/// list is rebuilt oldest-first so every `push` lands the newest at
/// the front again, and the capacity cap trims an over-long file on
/// load.
pub fn load_swatches(path: Option<&Path>) -> RecentColors {
    let text = path
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    let mut swatches = RecentColors::default();
    for color in text.lines().rev().filter_map(parse_hex_swatch) {
        swatches.push(color);
    }
    swatches
}

/// Writes the swatch list to `path` (creating the dir; mirroring
/// [`Preferences::save`]: errors log, the session keeps its values).
pub fn save_swatches(swatches: &RecentColors, path: Option<&Path>) {
    let Some(path) = path else { return };
    let Some(dir) = path.parent() else { return };
    let _ = std::fs::create_dir_all(dir);
    let mut text = String::new();
    for color in swatches.colors() {
        let [r, g, b] = [color.r(), color.g(), color.b()];
        text.push_str(&format!("#{r:02x}{g:02x}{b:02x}\n"));
    }
    if let Err(e) = std::fs::write(path, text) {
        log::warn!("preferences: could not save {}: {e}", path.display());
    }
}

/// The egui memory slot all three picker sites share (one recents list
/// per session, seeded from the swatch file on first use).
const PICKER_RECENTS_KEY: &str = "umber::picker-recents";

/// The shared colour-button row: [`color_button_with`]'s sliders +
/// swatch-grid popup over the session-shared recents. The list is
/// seeded from the swatch file on first use; any change is written
/// back to memory and persisted to the file. Additive beside the stock
/// `color_button`, whose kittests remain its consumer (the delegate
/// conversion is a named follow-up, not this kill's).
pub fn picker_button(ui: &mut egui::Ui, linear: &mut [f32; 3]) -> egui::Response {
    let labels = PickerLabels {
        rgb: [tr("picker.r"), tr("picker.g"), tr("picker.b")],
        hsv: [tr("picker.h"), tr("picker.s"), tr("picker.v")],
    };
    let id = egui::Id::new(PICKER_RECENTS_KEY);
    let mut recents = ui
        .ctx()
        .memory(|m| m.data.get_temp::<RecentColors>(id))
        .unwrap_or_else(|| load_swatches(swatches_path().as_deref()));
    let before = recents.clone();
    let response = color_button_with(ui, linear, &labels, &mut recents);
    ui.ctx()
        .memory_mut(|m| m.data.insert_temp(id, recents.clone()));
    if recents != before {
        save_swatches(&recents, swatches_path().as_deref());
    }
    response
}

/// What applying a preference set to egui would change: `None` per field
/// when egui already holds that value, so the per-frame sync writes the
/// style only when something differs (photocraft #10: a style write
/// rebuilds every widget's visuals).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StyleDelta {
    pub zoom: Option<f32>,
    pub tooltip_delay: Option<f32>,
    pub animation_time: Option<f32>,
}

impl StyleDelta {
    pub fn is_empty(&self) -> bool {
        self.zoom.is_none() && self.tooltip_delay.is_none() && self.animation_time.is_none()
    }
}

/// The delta from the current egui values to `prefs`. `base_tooltip` /
/// `base_animation` are the theme's own values (restored when a pref is
/// turned back on).
pub fn style_delta(
    prefs: &Preferences,
    zoom: f32,
    tooltip_delay: f32,
    animation_time: f32,
    base_tooltip: f32,
    base_animation: f32,
) -> StyleDelta {
    let want_tooltip = if prefs.tooltips {
        base_tooltip
    } else {
        f32::INFINITY
    };
    let want_anim = if prefs.reduce_motion {
        0.0
    } else {
        base_animation
    };
    let differs = |a: f32, b: f32| !(a == b || (a - b).abs() < 1e-6);
    StyleDelta {
        zoom: (!prefs.ui_scale_auto && differs(zoom, prefs.ui_scale)).then_some(prefs.ui_scale),
        tooltip_delay: differs(tooltip_delay, want_tooltip).then_some(want_tooltip),
        animation_time: differs(animation_time, want_anim).then_some(want_anim),
    }
}

/// The hidpi class for a `pixels_per_point` value: egui's convention is
/// native scale ≥ 1.75 (the same threshold the startup atlas pick at
/// `main.rs` uses). The runtime watcher in `fn ui` compares this per frame
/// so a window dragged between monitors reloads the 1x/2x icon atlas when
/// the class flips (ROADMAP "DPI runtime re-raster", landed 2026-11-16).
pub fn hidpi_class(pixels_per_point: f32) -> bool {
    pixels_per_point >= 1.75
}

#[cfg(test)]
mod hidpi_tests {
    use super::hidpi_class;

    #[test]
    fn hidpi_class_boundary_is_1_75() {
        assert!(!hidpi_class(1.0));
        assert!(!hidpi_class(1.74));
        assert!(hidpi_class(1.75));
        assert!(hidpi_class(2.0));
    }
}

/// The theme to paint with: the preference, or (Follow OS) the OS
/// appearance mapped to Dark / Light.
pub fn resolve_theme(pref: Option<umber_gui::Theme>, os_dark: bool) -> umber_gui::Theme {
    pref.unwrap_or(if os_dark {
        umber_gui::Theme::Dark
    } else {
        umber_gui::Theme::Light
    })
}

/// Whether a row labelled `label` shows under the search `query`
/// (case-insensitive substring; an empty query shows everything).
pub fn row_matches(query: &str, label: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || label.to_lowercase().contains(&q)
}

// ---------------------------------------------------------------------
// The Keymap page (kill g3-keymap-editor; see the module docs).
// ---------------------------------------------------------------------

/// The pieces of `binding` a key search matches: the modifier words
/// (`ctrl`, `shift`), the key's name and, for punctuation, its cap.
fn binding_tokens(binding: Binding) -> Vec<String> {
    let mut tokens: Vec<String> = actions::binding_spec(binding)
        .split('+')
        .map(str::to_owned)
        .collect();
    let cap = actions::key_cap_label(bind_bare(binding), false).to_lowercase();
    if !tokens.contains(&cap) {
        tokens.push(cap);
    }
    tokens
}

/// `binding`'s key with no modifiers (its key cap alone).
fn bind_bare(binding: Binding) -> Binding {
    Binding {
        key: binding.key,
        chord: actions::Chord::Bare,
    }
}

/// Whether a keymap row shows under `query`: an empty query shows all;
/// otherwise the row's `label` or `english` label contains it, OR every
/// whitespace / `+`-separated token of the query names a part of one of
/// `bindings` (the reverse lookup: "ctrl d", "shift+c", "["). `cmd` and
/// `command` mean `ctrl`.
pub fn keymap_row_matches(query: &str, label: &str, english: &str, bindings: &[Binding]) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() || label.to_lowercase().contains(&q) || english.to_lowercase().contains(&q) {
        return true;
    }
    let wanted: Vec<&str> = q
        .split(|c: char| c.is_whitespace() || c == '+')
        .filter(|t| !t.is_empty())
        .map(|t| match t {
            "cmd" | "command" | "⌘" => "ctrl",
            "⇧" => "shift",
            t => t,
        })
        .collect();
    !wanted.is_empty()
        && bindings.iter().any(|b| {
            let tokens = binding_tokens(*b);
            wanted.iter().all(|w| tokens.iter().any(|t| t == w))
        })
}

/// What applying one captured press did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureOutcome {
    /// Assigned, cleared or cancelled: capture ends.
    Done,
    /// Refused: the binding belongs to this other action. Capture ends.
    Conflict(ShellAction),
    /// A shape no chord expresses: still capturing.
    Waiting,
}

/// Applies `capture` to `action`'s binding `slot` (0 = primary, 1 =
/// alternate) in `overrides`:
///
/// - `Assign`: refused with [`CaptureOutcome::Conflict`] when another
///   action owns the binding in the effective table (defaults +
///   overrides); otherwise the slot takes it (an empty slot past the
///   list's end appends);
/// - `Clear`: an overridden action goes back to its defaults; a default
///   one loses that slot (an override saying so);
/// - `Cancel`: nothing changes.
pub fn apply_capture(
    overrides: &mut Overrides,
    action: ShellAction,
    slot: usize,
    capture: Capture,
) -> CaptureOutcome {
    match capture {
        Capture::Ignore => CaptureOutcome::Waiting,
        Capture::Cancel => CaptureOutcome::Done,
        Capture::Clear => {
            if overrides.get(action).is_some() {
                overrides.reset(action);
            } else {
                let mut list = overrides.bindings(action);
                if slot < list.len() {
                    list.remove(slot);
                    overrides.set(action, list);
                }
            }
            CaptureOutcome::Done
        }
        Capture::Assign(binding) => {
            let table = actions::table_for(overrides);
            if let Some(other) = actions::conflict_in(&table, action, binding) {
                return CaptureOutcome::Conflict(other);
            }
            let mut list = overrides.bindings(action);
            if slot < list.len() {
                list[slot] = binding;
            } else {
                list.push(binding);
            }
            overrides.set(action, list);
            CaptureOutcome::Done
        }
    }
}

/// The clipboard text of "Copy changed bindings": the persisted line of
/// the delta (`keymap=` + [`Overrides::serialize`]).
pub fn export_line(overrides: &Overrides) -> String {
    format!("keymap={}", overrides.serialize())
}

/// Why a pasted keymap was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteError {
    /// Text that names no valid override.
    Invalid,
    /// The result would bind one key to two actions.
    Conflict(Binding, ShellAction, ShellAction),
}

/// Parses a pasted `keymap=` line (the prefix is optional) into the
/// overrides it describes. An empty value is valid (= the defaults).
pub fn parse_pasted(text: &str) -> Result<Overrides, PasteError> {
    let text = text.trim();
    let value = text.strip_prefix("keymap=").unwrap_or(text).trim();
    let overrides = Overrides::parse(value);
    if overrides.is_empty() && !value.is_empty() {
        return Err(PasteError::Invalid);
    }
    if let Some((b, first, second)) = actions::first_conflict(&overrides) {
        return Err(PasteError::Conflict(b, first, second));
    }
    Ok(overrides)
}

/// The Keymap page's transient state (never persisted).
#[derive(Debug, Clone, Default)]
pub struct KeymapEditor {
    /// The page's own search box.
    pub query: String,
    /// The slot capturing a binding: `(action, slot)`.
    capturing: Option<(ShellAction, usize)>,
    /// A press captured by [`KeymapEditor::intercept`], applied when the
    /// page next draws.
    pending: Option<Capture>,
    /// The last refused assignment: `(row action, owning action)`.
    conflict: Option<(ShellAction, ShellAction)>,
    /// The paste box's text and the last paste's result.
    paste: String,
    paste_error: Option<PasteError>,
}

impl KeymapEditor {
    /// Stops capturing (the window closed).
    pub fn cancel_capture(&mut self) {
        self.capturing = None;
        self.pending = None;
    }

    /// Called from `raw_input_hook`, before egui and the shortcut poll
    /// see the frame's events. While capturing, takes every key, text and
    /// clipboard event out of `events` (so the press never fires its
    /// current action or types into a field) and keeps the first press a
    /// chord can express as the pending capture. Returns whether it is
    /// capturing.
    pub fn intercept(&mut self, events: &mut Vec<egui::Event>) -> bool {
        if self.capturing.is_none() {
            return false;
        }
        let mut pending = self.pending;
        events.retain(|event| match event {
            egui::Event::Key {
                key,
                pressed,
                repeat,
                modifiers,
                ..
            } => {
                if *pressed && !*repeat && pending.is_none() {
                    let capture = actions::capture_shape(*key, *modifiers);
                    if capture != Capture::Ignore {
                        pending = Some(capture);
                    }
                }
                false
            }
            // egui-winit turns Ctrl+C / X / V into these and never sends
            // the key: such a binding could not fire, so it is not
            // captured (and not passed on either).
            egui::Event::Text(_) | egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_) => {
                false
            }
            _ => true,
        });
        self.pending = pending;
        true
    }
}

/// The localized label of `action`: the palette / menu key when it has
/// one, else the keyboard reference's English words, else its name.
pub fn action_label(action: ShellAction) -> String {
    crate::palette::CATALOG
        .iter()
        .find(|e| e.action == action)
        .map_or_else(
            || match actions::reference_label(action) {
                "" => actions::action_name(action),
                text => text.to_owned(),
            },
            |e| tr(e.label),
        )
}

fn preset_label(preset: KeymapPreset) -> String {
    match preset {
        KeymapPreset::Umber => tr("prefs.keymap-preset-umber"),
        KeymapPreset::Blender => tr("prefs.keymap-preset-blender"),
        KeymapPreset::Custom => tr("prefs.keymap-preset-custom"),
    }
}

/// The Keymap section of the Preferences window. `window_query` is the
/// window's own search: the section shows when it is empty, matches the
/// section title, or matches a row. Edits land in `overrides`; the
/// caller saves and installs them when they changed.
pub fn keymap_section(
    ui: &mut egui::Ui,
    editor: &mut KeymapEditor,
    overrides: &mut Overrides,
    window_query: &str,
    is_mac: bool,
) {
    // A press the raw-input hook captured since the last draw
    // (applied first, so this frame's rows show the result).
    if let (Some(capture), Some((action, slot))) = (editor.pending.take(), editor.capturing) {
        match apply_capture(overrides, action, slot, capture) {
            CaptureOutcome::Waiting => {}
            CaptureOutcome::Done => {
                editor.capturing = None;
                editor.conflict = None;
            }
            CaptureOutcome::Conflict(other) => {
                editor.capturing = None;
                editor.conflict = Some((action, other));
            }
        }
    }

    let title = tr("prefs.section-keymap");
    let rows: Vec<(ShellAction, String, Vec<Binding>)> = actions::ALL_ACTIONS
        .iter()
        .map(|a| (*a, action_label(*a), overrides.bindings(*a)))
        .collect();
    let in_window = |a: ShellAction, label: &str, b: &[Binding]| {
        row_matches(window_query, &title)
            || keymap_row_matches(window_query, label, actions::reference_label(a), b)
    };
    if !rows.iter().any(|(a, l, b)| in_window(*a, l, b)) {
        return;
    }

    ui.strong(&title);
    ui.horizontal(|ui| {
        ui.label(tr("prefs.keymap-preset"));
        let current = KeymapPreset::of(overrides);
        egui::ComboBox::from_id_salt("prefs_keymap_preset")
            .selected_text(preset_label(current))
            .show_ui(ui, |ui| {
                for preset in [KeymapPreset::Umber, KeymapPreset::Blender] {
                    if ui
                        .selectable_label(current == preset, preset_label(preset))
                        .clicked()
                    {
                        if let Some(o) = preset.overrides() {
                            *overrides = o;
                            editor.cancel_capture();
                            editor.conflict = None;
                        }
                    }
                }
            });
    });
    ui.add(egui::TextEdit::singleline(&mut editor.query).hint_text(tr("prefs.keymap-search")));

    let warn = ui.visuals().warn_fg_color;
    egui::ScrollArea::vertical()
        .id_salt("prefs_keymap_scroll")
        .max_height(320.0)
        .show(ui, |ui| {
            egui::Grid::new("prefs_keymap_grid")
                .striped(true)
                .num_columns(3)
                .show(ui, |ui| {
                    ui.weak(tr("prefs.keymap-col-action"));
                    ui.weak(tr("prefs.keymap-col-binding"));
                    ui.weak(tr("prefs.keymap-col-alt"));
                    ui.end_row();
                    for (action, label, bindings) in &rows {
                        let english = actions::reference_label(*action);
                        if !in_window(*action, label, bindings)
                            || !keymap_row_matches(&editor.query, label, english, bindings)
                        {
                            continue;
                        }
                        ui.label(label);
                        for slot in 0..actions::MAX_BINDINGS {
                            let capturing = editor.capturing == Some((*action, slot));
                            let text = if capturing {
                                tr("prefs.keymap-press-keys")
                            } else {
                                bindings.get(slot).map_or_else(
                                    || tr("prefs.keymap-unbound"),
                                    |b| actions::key_cap_label(*b, is_mac),
                                )
                            };
                            let button = egui::Button::new(text)
                                .selected(capturing)
                                .min_size(egui::vec2(110.0, 0.0));
                            if ui
                                .add(button)
                                .on_hover_text(tr("prefs.keymap-button-tip"))
                                .clicked()
                            {
                                editor.capturing = Some((*action, slot));
                                editor.pending = None;
                                editor.conflict = None;
                            }
                        }
                        ui.end_row();
                        if let Some((row, other)) = editor.conflict {
                            if row == *action {
                                ui.label("");
                                let args = [("action", FluentValue::from(action_label(other)))];
                                ui.colored_label(warn, tr_args("prefs.keymap-conflict", args));
                                ui.label("");
                                ui.end_row();
                            }
                        }
                    }
                });
        });

    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                !overrides.is_empty(),
                egui::Button::new(tr("prefs.keymap-copy")),
            )
            .clicked()
        {
            ui.ctx().copy_text(export_line(overrides));
        }
    });
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut editor.paste)
                .hint_text(tr("prefs.keymap-paste-hint"))
                .desired_width(220.0),
        );
        if ui.button(tr("prefs.keymap-paste")).clicked() {
            match parse_pasted(&editor.paste) {
                Ok(o) => {
                    *overrides = o;
                    editor.paste.clear();
                    editor.paste_error = None;
                    editor.cancel_capture();
                    editor.conflict = None;
                }
                Err(e) => editor.paste_error = Some(e),
            }
        }
    });
    match editor.paste_error {
        Some(PasteError::Invalid) => {
            ui.colored_label(warn, tr("prefs.keymap-paste-invalid"));
        }
        Some(PasteError::Conflict(b, first, second)) => {
            let args = [
                ("key", FluentValue::from(actions::key_cap_label(b, is_mac))),
                ("first", FluentValue::from(action_label(first))),
                ("second", FluentValue::from(action_label(second))),
            ];
            ui.colored_label(warn, tr_args("prefs.keymap-paste-conflict", args));
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_defaults() {
        let p2 = Preferences {
            nav_wheel_invert: true,
            ..Default::default()
        };
        assert!(Preferences::parse(&p2.serialize()).nav_wheel_invert);

        let p = Preferences {
            ui_scale: 1.25,
            ui_scale_auto: false,
            ui_scale_default: 1.0,
            splitter_hit_zone: HitZoneName::Tablet,
            tooltips: false,
            reduce_motion: true,
            key_hints: false,
            show_fps: true,
            brush_shelf: false,
            theme: Some(umber_gui::Theme::HighContrast),
            accent: umber_gui::Accent::Ember,
            nav: NavPreset::Blender,
            keymap_overrides: actions::blender_overrides(),
            prop_keymap: actions::PropKeymap::default(),
            nav_wheel_invert: false,
            nav_zoom_axis: ZoomAxis::Both,
        };
        assert_eq!(Preferences::parse(&p.serialize()), p);
        assert_eq!(Preferences::parse(""), Preferences::default());
    }

    /// wave-2 absorption N8: the drag-zoom axis round-trips through the
    /// persisted token; an absent or junk line reads as Both (the default).
    #[test]
    fn zoom_axis_round_trips_and_is_lenient() {
        assert_eq!(Preferences::default().nav_zoom_axis, ZoomAxis::Both);
        assert_eq!(Preferences::parse("").nav_zoom_axis, ZoomAxis::Both);
        assert_eq!(
            Preferences::parse("nav_zoom_axis=bogus\n").nav_zoom_axis,
            ZoomAxis::Both
        );
        for axis in [ZoomAxis::Both, ZoomAxis::Vertical, ZoomAxis::Horizontal] {
            let p = Preferences {
                nav_zoom_axis: axis,
                ..Default::default()
            };
            assert_eq!(Preferences::parse(&p.serialize()).nav_zoom_axis, axis);
        }
        assert_eq!(ZoomAxis::Both.as_str(), "both");
        assert_eq!(ZoomAxis::Vertical.as_str(), "vertical");
        assert_eq!(ZoomAxis::Horizontal.as_str(), "horizontal");
        assert_eq!(ZoomAxis::from_str("vertical"), ZoomAxis::Vertical);
        assert_eq!(ZoomAxis::from_str("horizontal"), ZoomAxis::Horizontal);
        assert_eq!(ZoomAxis::from_str("both"), ZoomAxis::Both);
        assert_eq!(ZoomAxis::from_str(" junk "), ZoomAxis::Both);
    }

    /// U4: every theme value round-trips, follow-os included; junk keeps
    /// the default.
    #[test]
    fn theme_round_trips_and_junk_keeps_the_default() {
        let mut p = Preferences::default();
        for t in [
            None,
            Some(umber_gui::Theme::Dark),
            Some(umber_gui::Theme::Dim),
            Some(umber_gui::Theme::Light),
            Some(umber_gui::Theme::HighContrast),
        ] {
            p.theme = t;
            assert_eq!(Preferences::parse(&p.serialize()).theme, t);
        }
        for accent in umber_gui::Accent::ALL {
            p.accent = accent;
            assert_eq!(Preferences::parse(&p.serialize()).accent, accent);
        }
        assert_eq!(
            Preferences::parse("theme=neon\n").theme,
            Preferences::default().theme
        );
        assert_eq!(resolve_theme(None, true), umber_gui::Theme::Dark);
        assert_eq!(resolve_theme(None, false), umber_gui::Theme::Light);
        assert_eq!(
            resolve_theme(Some(umber_gui::Theme::HighContrast), false),
            umber_gui::Theme::HighContrast
        );
    }

    #[test]
    fn parse_is_lenient_and_clamps() {
        let p = Preferences::parse(
            "junk\nfuture_key=1\nui_scale=9\ntooltips=maybe\nnav=houdini\nreduce_motion=yes\n",
        );
        assert_eq!(p.ui_scale, SCALE_MAX, "clamped");
        assert!(p.tooltips, "bad value keeps the default");
        assert_eq!(
            p.nav,
            NavPreset::default(),
            "unknown preset keeps the default"
        );
        assert!(p.reduce_motion);
        assert_eq!(Preferences::parse("ui_scale=NaN").ui_scale, 1.0);
        assert_eq!(Preferences::parse("ui_scale=0.1").ui_scale, SCALE_MIN);
        // g7-density-scale: the auto line parses; a bad value keeps the
        // default (on).
        assert!(!Preferences::parse("ui_scale_auto=false").ui_scale_auto);
        assert!(Preferences::parse("ui_scale_auto=bogus").ui_scale_auto);
        // g7-density-scale: the hit zone line parses; unknown tokens keep
        // the default (standard), and the resolved enum follows.
        assert_eq!(
            Preferences::parse("splitter_hit_zone=tablet").splitter_hit_zone,
            HitZoneName::Tablet
        );
        assert_eq!(
            Preferences::parse("splitter_hit_zone=tablet")
                .splitter_hit_zone
                .hit_zone(),
            umber_gui::theme::HitZone::Tablet
        );
        assert_eq!(
            Preferences::parse("splitter_hit_zone=standard").splitter_hit_zone,
            HitZoneName::Standard
        );
        assert_eq!(
            Preferences::parse("splitter_hit_zone=bogus").splitter_hit_zone,
            Preferences::default().splitter_hit_zone,
        );
    }

    #[test]
    fn the_hit_zone_resolves_its_underscore_width() {
        // Pinned to the umber_gui constants (theme.rs:114-117): the
        // tablet doubling is the 2× contract g7-density-scale pins.
        assert_eq!(HitZoneName::Standard.hit_zone().extra_interact_width(), 4.0);
        assert_eq!(HitZoneName::Tablet.hit_zone().extra_interact_width(), 8.0);
        // The enum round-trips through the persisted token both ways.
        assert_eq!(
            HitZoneName::of(umber_gui::theme::HitZone::Tablet),
            HitZoneName::Tablet
        );
        assert_eq!(
            HitZoneName::of(umber_gui::theme::HitZone::Standard),
            HitZoneName::Standard
        );
    }

    #[test]
    fn auto_scale_follows_native_until_disabled() {
        // Auto (the default): no zoom delta, whatever ui_scale holds —
        // the OS's native scale rules.
        let auto = Preferences {
            ui_scale: 1.5,
            ..Preferences::default()
        };
        assert!(auto.ui_scale_auto);
        let d = style_delta(&auto, 1.0, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(d.zoom, None, "auto = native, no zoom write");
        // Manual: the delta carries the value when it differs.
        let manual = Preferences {
            ui_scale: 1.5,
            ui_scale_auto: false,
            ..Preferences::default()
        };
        let d2 = style_delta(&manual, 1.0, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(d2.zoom, Some(1.5));
        // A round trip keeps both.
        let back = Preferences::parse(&manual.serialize());
        assert!(!back.ui_scale_auto);
        assert_eq!(back.ui_scale, 1.5);
    }

    #[test]
    fn env_overrides_the_saved_nav() {
        let p = Preferences {
            nav: NavPreset::Umber,
            ..Preferences::default()
        };
        assert_eq!(p.effective_nav(None), NavPreset::Umber);
        assert_eq!(p.effective_nav(Some("blender")), NavPreset::Blender);
        assert_eq!(p.effective_nav(Some("bogus")), NavPreset::Umber);
    }

    #[test]
    fn style_delta_is_empty_when_egui_already_matches() {
        let p = Preferences::default();
        let d = style_delta(&p, 1.0, 0.35, 0.12, 0.35, 0.12);
        assert!(d.is_empty(), "{d:?}");
        // Tooltips off -> infinite delay; Reduce Motion -> 0; scale moves
        // (a manual scale write turns auto off — the editor's contract).
        let off = Preferences {
            tooltips: false,
            reduce_motion: true,
            ui_scale: 1.5,
            ui_scale_auto: false,
            ..p
        };
        let d = style_delta(&off, 1.0, 0.35, 0.12, 0.35, 0.12);
        assert_eq!(d.zoom, Some(1.5));
        assert_eq!(d.tooltip_delay, Some(f32::INFINITY));
        assert_eq!(d.animation_time, Some(0.0));
        // Once applied, the next frame's delta is empty again.
        let d2 = style_delta(&off, 1.5, f32::INFINITY, 0.0, 0.35, 0.12);
        assert!(d2.is_empty(), "{d2:?}");
    }

    #[test]
    fn search_filters_rows_case_insensitively() {
        assert!(row_matches("", "UI scale"));
        assert!(row_matches("scale", "UI scale"));
        assert!(row_matches("SCALE", "ui scale"));
        assert!(!row_matches("motion", "UI scale"));
    }

    #[test]
    fn save_then_load_round_trips_through_a_file() {
        let dir = std::env::temp_dir().join(format!("umber-prefs-test-{}", std::process::id()));
        let path = dir.join(PREFS_FILE);
        let p = Preferences {
            ui_scale: 1.5,
            nav: NavPreset::Umber,
            ..Preferences::default()
        };
        p.save(Some(&path));
        assert_eq!(Preferences::load(Some(&path)), p);
        assert_eq!(
            Preferences::load(Some(&dir.join("missing"))),
            Preferences::default()
        );
        assert_eq!(Preferences::load(None), Preferences::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // --- Keymap page (g3-keymap-editor) ---

    use crate::actions::Chord;
    use egui::{Key, Modifiers};

    fn b(key: Key, chord: Chord) -> Binding {
        Binding { key, chord }
    }

    #[test]
    fn keymap_line_round_trips_and_is_lenient() {
        let mut o = Overrides::default();
        o.set(
            ShellAction::Undo,
            vec![b(Key::U, Chord::Cmd), b(Key::F9, Chord::Bare)],
        );
        o.set(ShellAction::ToggleGrid, Vec::new());
        let p = Preferences {
            keymap_overrides: o.clone(),
            ..Preferences::default()
        };
        let text = p.serialize();
        assert!(
            text.contains("\nkeymap=Undo:ctrl+u,f9;ToggleGrid:\n"),
            "{text}"
        );
        assert_eq!(Preferences::parse(&text), p);
        assert_eq!(
            Preferences::parse(&text).serialize(),
            text,
            "exact round trip"
        );
        // Empty / absent line = no overrides; an old file still loads.
        assert!(Preferences::parse("keymap=\n").keymap_overrides.is_empty());
        assert!(Preferences::parse("ui_scale=1.5\n")
            .keymap_overrides
            .is_empty());
        assert!(Preferences::default().serialize().ends_with("keymap=\n"));
        // Junk in the line never stops the rest of the file.
        let junk = Preferences::parse("keymap=Nope:zz;Undo:ctrl+u\nui_scale=1.5\n");
        assert_eq!(junk.ui_scale, 1.5);
        assert_eq!(
            junk.keymap_overrides.get(ShellAction::Undo),
            Some(&[b(Key::U, Chord::Cmd)][..])
        );
    }

    // --- keymap_v2= persistence (row 154 w4: v2 save + v1 fallback) ---

    #[test]
    fn keymap_v2_save_load_round_trips_exactly() {
        let mut o = Overrides::default();
        o.set(
            ShellAction::Undo,
            vec![b(Key::U, Chord::Cmd), b(Key::F9, Chord::Bare)],
        );
        o.set(ShellAction::ToggleGrid, Vec::new()); // unbound
        let p = Preferences {
            keymap_overrides: o.clone(),
            ..Preferences::default()
        };
        let text = p.serialize();
        // Both lines are written: the id-keyed v2 JSON and the legacy
        // name-keyed v1 line (older builds / clipboard read only v1).
        let v2_line = text
            .lines()
            .find(|l| l.starts_with("keymap_v2="))
            .expect("keymap_v2= line present");
        let v2_json: serde_json::Value =
            serde_json::from_str(v2_line.strip_prefix("keymap_v2=").unwrap()).unwrap();
        assert_eq!(v2_json["version"], 2);
        assert!(v2_json["bindings"].get("edit.undo").is_some(), "{v2_line}");
        assert!(
            v2_json["bindings"].get("view.toggle_grid").is_some(),
            "{v2_line}"
        );
        assert!(
            text.contains("\nkeymap=Undo:ctrl+u,f9;ToggleGrid:\n"),
            "{text}"
        );
        // Load: the v2 line wins and preserves the delta exactly.
        let back = Preferences::parse(&text);
        assert_eq!(back, p);
        assert_eq!(back.keymap_overrides, o);
        assert_eq!(back.serialize(), text, "exact serialize round trip");
        // Through a real file too (save -> load).
        let dir =
            std::env::temp_dir().join(format!("umber-prefs-v2-{}-{}", std::process::id(), line!()));
        let path = dir.join(PREFS_FILE);
        p.save(Some(&path));
        assert_eq!(Preferences::load(Some(&path)), p);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_v1_only_file_loads_unchanged_via_the_keymap_fallback() {
        // A pre-v2 prefs file (no keymap_v2= line): the legacy line is
        // what loads, untouched.
        let text = concat!(
            "ui_scale=1.5\n",
            "keymap=Undo:ctrl+u;ToggleGrid:shift+g,f5;InvertMask:\n",
            "tooltips=false\n"
        );
        let p = Preferences::parse(text);
        assert_eq!(p.ui_scale, 1.5);
        assert!(!p.tooltips);
        assert_eq!(
            p.keymap_overrides.get(ShellAction::Undo),
            Some(&[b(Key::U, Chord::Cmd)][..])
        );
        assert_eq!(
            p.keymap_overrides.get(ShellAction::ToggleGrid),
            Some(&[b(Key::G, Chord::Shift), b(Key::F5, Chord::Bare)][..])
        );
        assert!(
            matches!(p.keymap_overrides.get(ShellAction::InvertMask), Some(l) if l.is_empty()),
            "unbound stays unbound"
        );
        // Re-saving writes both lines and loads back to the same prefs.
        assert!(p.serialize().contains("\nkeymap_v2="));
        assert_eq!(Preferences::parse(&p.serialize()), p);
    }

    #[test]
    fn a_corrupt_keymap_v2_line_falls_back_to_v1_never_panics() {
        let good_v1 = "Undo:ctrl+u;ToggleGrid:shift+g";
        for bad_v2 in [
            "not json at all",
            "{\"version\":3,\"bindings\":{}}", // future version
            "{\"bindings\":{\"no.such.command\":[]}}", // unknown id
            "42",
            "{\"bindings\":{\"edit.undo\":{\"id\":\"edit.redo\",\"binding\":[]}}}",
            "{\"bindings\":{\"edit.undo\":{\"binding\":[{\"key\":\"z\",\"chord\":\"alt\"}]}}}",
        ] {
            let text = format!("keymap={good_v1}\nkeymap_v2={bad_v2}\n");
            let p = Preferences::parse(&text);
            assert_eq!(
                p.keymap_overrides.get(ShellAction::Undo),
                Some(&[b(Key::U, Chord::Cmd)][..]),
                "v1 fallback for keymap_v2={bad_v2}"
            );
            assert_eq!(
                p.keymap_overrides.get(ShellAction::ToggleGrid),
                Some(&[b(Key::G, Chord::Shift)][..]),
                "v1 fallback for keymap_v2={bad_v2}"
            );
        }
        // A corrupt v2 line with NO v1 line loads the defaults, no panic.
        let p = Preferences::parse("keymap_v2={oops\nui_scale=1.5\n");
        assert!(p.keymap_overrides.is_empty());
        assert_eq!(p.ui_scale, 1.5, "the rest of the file still parses");
    }

    #[test]
    fn v2_with_an_unknown_action_id_is_skipped_without_error() {
        // parse_overrides is strict per record (a newer build's record
        // must not vanish silently), so a v2 line naming an unknown id
        // is rejected as a whole; at the persistence layer that means
        // the record is skipped and the load still succeeds — via the
        // v1 line when present, else the defaults. Never a panic.
        let text =
            "keymap_v2={\"version\":2,\"bindings\":{\"future.command\":[{\"key\":\"z\",\"chord\":\"cmd\"}]}}\n";
        let p = Preferences::parse(text);
        assert!(
            p.keymap_overrides.is_empty(),
            "unknown id skipped, no error"
        );
        // With a valid v1 line beside it, the v1 delta is what loads.
        let text = concat!(
            "keymap=Undo:ctrl+u\n",
            "keymap_v2={\"version\":2,\"bindings\":{\"future.command\":[]}}\n"
        );
        let p = Preferences::parse(text);
        assert_eq!(
            p.keymap_overrides.get(ShellAction::Undo),
            Some(&[b(Key::U, Chord::Cmd)][..])
        );
    }

    #[test]
    fn a_valid_v2_line_wins_over_a_different_v1_line() {
        // Precedence pin: when both lines are present and v2 parses, v2
        // is authoritative (the v1 line is only the fallback).
        let text = concat!(
            "keymap=Undo:ctrl+u\n",
            "keymap_v2={\"version\":2,\"bindings\":{\"edit.undo\":{\"id\":\"edit.undo\",\"binding\":[{\"key\":\"u\",\"chord\":\"cmdshift\"}]}}}\n"
        );
        let p = Preferences::parse(text);
        assert_eq!(
            p.keymap_overrides.get(ShellAction::Undo),
            Some(&[b(Key::U, Chord::CmdShift)][..]),
            "v2 wins over v1"
        );
    }

    #[test]
    fn capture_assigns_refuses_conflicts_and_clears() {
        let mut o = Overrides::default();
        // Ctrl+Z belongs to Undo: refused, nothing assigned.
        let grid = ShellAction::ToggleGrid;
        let out = apply_capture(&mut o, grid, 0, Capture::Assign(b(Key::Z, Chord::Cmd)));
        assert_eq!(out, CaptureOutcome::Conflict(ShellAction::Undo));
        assert!(o.is_empty());
        // A free key: the primary slot takes it (F5 is bound to
        // ViewportPresetSwap since g5-viewport-presets, so F7).
        let f7 = b(Key::F7, Chord::Bare);
        assert_eq!(
            apply_capture(&mut o, grid, 0, Capture::Assign(f7)),
            CaptureOutcome::Done
        );
        assert_eq!(o.get(grid), Some(&[f7][..]));
        // The alternate slot appends.
        let f6 = b(Key::F6, Chord::Bare);
        apply_capture(&mut o, grid, 1, Capture::Assign(f6));
        assert_eq!(o.bindings(grid), vec![f7, f6]);
        // Now F7 conflicts for anyone else, and is fine for the owner.
        assert_eq!(
            apply_capture(&mut o, ShellAction::Undo, 1, Capture::Assign(f7)),
            CaptureOutcome::Conflict(grid)
        );
        assert_eq!(
            apply_capture(&mut o, grid, 0, Capture::Assign(f7)),
            CaptureOutcome::Done
        );
        // Esc and unexpressible shapes change nothing.
        let before = o.clone();
        assert_eq!(
            apply_capture(&mut o, grid, 0, Capture::Cancel),
            CaptureOutcome::Done
        );
        assert_eq!(
            apply_capture(&mut o, grid, 0, Capture::Ignore),
            CaptureOutcome::Waiting
        );
        assert_eq!(o, before);
        // Backspace on an override: back to the defaults (G).
        apply_capture(&mut o, grid, 0, Capture::Clear);
        assert_eq!(o.get(grid), None);
        assert_eq!(o.bindings(grid), vec![b(Key::G, Chord::Bare)]);
        // Backspace on a default: that slot is unbound (an override).
        apply_capture(&mut o, grid, 0, Capture::Clear);
        assert_eq!(o.get(grid), Some(&[] as &[Binding]));
        // The palette's alternate (F3) clears alone, keeping Ctrl+Shift+P.
        let palette = ShellAction::CommandPalette;
        apply_capture(&mut o, palette, 1, Capture::Clear);
        assert_eq!(o.bindings(palette), vec![b(Key::P, Chord::CmdShift)]);
    }

    #[test]
    fn intercept_takes_keys_only_while_capturing() {
        let key = |key: Key, modifiers: Modifiers, pressed: bool| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        let mut ed = KeymapEditor::default();
        let mut events = vec![key(Key::W, Modifiers::NONE, true)];
        assert!(!ed.intercept(&mut events));
        assert_eq!(events.len(), 1, "idle: nothing taken");
        ed.capturing = Some((ShellAction::ToggleGrid, 0));
        let mut events = vec![
            egui::Event::ModifiersChanged(Modifiers::ALT),
            key(Key::W, Modifiers::ALT, true), // no chord: skipped
            key(Key::K, Modifiers::SHIFT, true),
            egui::Event::Text("K".into()),
            key(Key::K, Modifiers::SHIFT, false),
            key(Key::J, Modifiers::NONE, true), // after the first: ignored
        ];
        assert!(ed.intercept(&mut events));
        assert_eq!(ed.pending, Some(Capture::Assign(b(Key::K, Chord::Shift))));
        // Only the non-key event survives: the press never reaches the poll.
        assert_eq!(events, vec![egui::Event::ModifiersChanged(Modifiers::ALT)]);
        ed.cancel_capture();
        assert_eq!((ed.capturing, ed.pending), (None, None));
    }

    #[test]
    fn keymap_search_matches_labels_and_keys() {
        let ctrl_s = [b(Key::S, Chord::Cmd)];
        assert!(keymap_row_matches("", "Save project", "Save", &ctrl_s));
        assert!(keymap_row_matches(
            "save",
            "Salvar projeto",
            "Save project",
            &ctrl_s
        ));
        assert!(keymap_row_matches("SALVAR", "Salvar projeto", "", &ctrl_s));
        // Reverse lookup by key: every token must name a part.
        assert!(keymap_row_matches("ctrl s", "Salvar", "", &ctrl_s));
        assert!(keymap_row_matches("Ctrl+S", "Salvar", "", &ctrl_s));
        assert!(keymap_row_matches("cmd s", "Salvar", "", &ctrl_s));
        assert!(!keymap_row_matches("ctrl d", "Salvar", "", &ctrl_s));
        assert!(!keymap_row_matches("shift s", "Salvar", "", &ctrl_s));
        // Punctuation by its cap; any of the row's bindings counts.
        let brush = [b(Key::OpenBracket, Chord::Bare)];
        assert!(keymap_row_matches("[", "Brush smaller", "", &brush));
        let palette = [b(Key::P, Chord::CmdShift), b(Key::F3, Chord::Bare)];
        assert!(keymap_row_matches("f3", "Paleta", "", &palette));
        assert!(keymap_row_matches("ctrl shift p", "Paleta", "", &palette));
        assert!(!keymap_row_matches("f3", "Unbound", "", &[]));
    }

    #[test]
    fn export_is_the_delta_and_paste_reverses_it() {
        assert_eq!(export_line(&Overrides::default()), "keymap=");
        let blender = actions::blender_overrides();
        let line = export_line(&blender);
        assert!(line.starts_with("keymap="));
        // Only the changed rows: three Blender swaps.
        assert_eq!(line.matches(';').count(), 2, "{line}");
        assert_eq!(parse_pasted(&line), Ok(blender.clone()));
        assert_eq!(
            parse_pasted(line.trim_start_matches("keymap=")),
            Ok(blender)
        );
        assert_eq!(parse_pasted("  "), Ok(Overrides::default()));
        assert_eq!(parse_pasted("hello world"), Err(PasteError::Invalid));
        // A paste that would double-bind W is refused whole.
        assert_eq!(
            parse_pasted("keymap=ToggleGrid:w"),
            Err(PasteError::Conflict(
                b(Key::W, Chord::Bare),
                ShellAction::ToggleWireframe,
                ShellAction::ToggleGrid
            ))
        );
    }

    #[test]
    fn every_keymap_key_is_in_both_catalogs() {
        let en = include_str!("../../../assets/i18n/en-US.ftl");
        let pt = include_str!("../../../assets/i18n/pt-BR.ftl");
        for key in [
            "section-keymap",
            "keymap-preset",
            "keymap-preset-umber",
            "keymap-preset-blender",
            "keymap-preset-custom",
            "keymap-search",
            "keymap-col-action",
            "keymap-col-binding",
            "keymap-col-alt",
            "keymap-unbound",
            "keymap-press-keys",
            "keymap-button-tip",
            "keymap-conflict",
            "keymap-copy",
            "keymap-paste",
            "keymap-paste-hint",
            "keymap-paste-invalid",
            "keymap-paste-conflict",
        ] {
            assert!(en.contains(&format!("    .{key} =")), "en-US {key}");
            assert!(pt.contains(&format!("    .{key} =")), "pt-BR {key}");
        }
    }
}

#[cfg(test)]
mod swatches_tests {
    use super::*;

    /// Per-test directory (the parallel-tests lesson: two tests sharing
    /// one fixed name race). The first draft keyed the name on `line!()`
    /// — but `line!()` inside THIS body is the same constant for every
    /// caller, so every swatches test shared one directory and raced
    /// anyway (proven live 2026-10-23: the parallel lavapipe run failed
    /// garbage_lines_are_skipped with an empty parse). An atomic
    /// per-CALL counter is actually unique.
    fn unique_dir() -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static CALL: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "umber-swatches-{}-{}",
            std::process::id(),
            CALL.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn round_trips_most_recent_first() {
        let path = unique_dir().join(SWATCHES_FILE);
        let mut swatches = RecentColors::default();
        swatches.push(egui::Color32::from_rgb(0x12, 0x34, 0x56));
        swatches.push(egui::Color32::from_rgb(0xff, 0x00, 0x00));
        save_swatches(&swatches, Some(&path));
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "#ff0000\n#123456\n");
        let loaded = load_swatches(Some(&path));
        assert_eq!(loaded.colors(), swatches.colors());
    }

    #[test]
    fn garbage_lines_are_skipped() {
        let path = unique_dir().join(SWATCHES_FILE);
        // Garbage lines (no leading #, wrong length, non-hex) are skipped;
        // `#AB12CD` proves uppercase hex IS accepted.
        std::fs::write(&path, "#ff0000\nnot a color\n#zz\n\n#00ff00\n#AB12CD\n").unwrap();
        let loaded = load_swatches(Some(&path));
        assert_eq!(
            loaded.colors(),
            &[
                egui::Color32::from_rgb(0xff, 0x00, 0x00),
                egui::Color32::from_rgb(0x00, 0xff, 0x00),
                egui::Color32::from_rgb(0xab, 0x12, 0xcd),
            ]
        );
    }

    #[test]
    fn a_long_file_trims_to_capacity() {
        let path = unique_dir().join(SWATCHES_FILE);
        let text: String = (0..40).map(|i| format!("#{i:02x}0000\n")).collect();
        std::fs::write(&path, text).unwrap();
        let loaded = load_swatches(Some(&path));
        assert_eq!(loaded.colors().len(), 16);
        // The file's first line is the newest; the rebuilt list keeps it
        // at the front and the cap drops the 24 oldest.
        assert_eq!(loaded.colors()[0], egui::Color32::from_rgb(0x00, 0, 0));
        assert_eq!(loaded.colors()[15], egui::Color32::from_rgb(0x0f, 0, 0));
    }

    #[test]
    fn a_missing_file_is_empty() {
        let loaded = load_swatches(Some(Path::new("/nonexistent-umber-swatches-dir/swatches")));
        assert!(loaded.colors().is_empty());
    }
}
