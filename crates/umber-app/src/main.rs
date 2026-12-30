//! umber-app — the desktop application shell.
//!
//! Wave 1: egui/eframe boot + dockable panel shell (egui_dock) + app state
//! wiring. The GPU pass lands the viewport widget: `UmberApp::new` captures
//! eframe's `wgpu_render_state` (available because `NativeOptions.renderer`
//! is forced to `Renderer::Wgpu` below) and builds a `GpuContext` from it —
//! no `wgpu::Instance`/`Adapter` is ever constructed in this crate.
//!
//! API note: egui 0.36 replaced menu::bar with MenuBar/MenuButton
//! containers, TopBottomPanel with the unified Panel API, and moved
//! NativeOptions to eframe; this file was written against the vendored
//! source, not remembered APIs. Threading: the UI thread owns everything
//! except Bakes-panel bakes, which run on a `std::thread` worker
//! (`bakes_panel::BakeJobHandle`, polled each frame below); the
//! paint-thread + ring-buffer architecture (docs/specs/architecture.md)
//! lands with the paint engine.
//!
//! Paint-pixel persistence (CORE-LOOP CRITICAL 4, the 2026-10-12 strategy
//! review): `save_project` also writes every materialized plane (Base AND
//! every live layer-owned one — per-layer-pool stage 2,
//! docs/specs/per-layer-pool-design.md §6) as a byte-exact PNG under
//! `<project>/paint/` (Base keeps the `<project>/paint/tile-<N>.png` and
//! `<channel>/` layout; layer planes nest under
//! `paint/layers/<id>/<channel>/`), and `open_project` publishes them back
//! through the per-plane publish path (`PaintState::publish_plane`).
//! Judgment calls (v1 boundaries):
//!
//! * Sidecar files, not `project.json`: the project schema is owned by
//!   `umber-core` (another kill's surface) and this crate has no serde
//!   dependency, so a `paint` section with `AssetRef`s cannot be added
//!   here. The `AssetStore` sits BEHIND the sidecar instead: every saved
//!   artifact is also stored by content hash under `<project>/assets/`
//!   (the same store the mesh-map import uses — unchanged tiles dedupe),
//!   and `paint/manifest.txt` records name → hash (provenance). The
//!   sidecar files stay authoritative for the load path, so the layout
//!   `load_paint_tiles` reads — and every v1/v2 project — is unchanged.
//! * Crash-safe commit (the audit's paint-loss vector): a save (1) sweeps
//!   or rolls forward any earlier interrupted save, (2) stages every
//!   artifact as `paint/<name>.tmp.<pid>` plus its store blob, both
//!   fsynced, (3) writes `paint/manifest.pending` by tmp+fsync+rename —
//!   the ONE commit point — then (4) renames each temp over its sidecar,
//!   prunes unlisted tiles, and renames the manifest to `manifest.txt`.
//!   Open runs the same recovery first: a pending manifest rolls forward
//!   (idempotent; the content-addressed blob re-materializes any sidecar
//!   whose temp is gone), and with none pending every staged temp is an
//!   uncommitted orphan and is deleted. Reopen is therefore the old paint
//!   or the new paint, never a mix — provided the roll-forward can run
//!   (v1 boundary: a post-commit crash on a project that is now
//!   unwritable, or whose `assets/` blob went missing, logs a warning and
//!   opens the sidecars as they lie; the next writable open finishes the
//!   commit). Per-file renames alone could not
//!   promise that (a crash between two renames is torn); the manifest
//!   rename can. Judgment calls: a staging I/O failure aborts the whole
//!   save (old paint intact) where the pre-commit code skipped the one
//!   tile; a plane whose GPU readback fails re-stages its previous file so
//!   the commit does not prune it — but ONLY for an in-place save (the
//!   re-stage reads the target dir, and a save-as must never re-stage bytes
//!   from a dir the plane was not committed to: there it is a loud
//!   per-plane failure instead); a clean plane (same dir + same blake3 as
//!   its recorded commit) re-stages its on-disk bytes with no readback at
//!   all (§6.2); the store is the roll-forward source,
//!   so its blob is fsynced through a mirrored shard path (pinned by a
//!   test against the real store). Power-loss durability rests on
//!   `sync_all` + the unix directory fsync; only process-crash states are
//!   test-pinned. Superseded blobs are reclaimed by the store GC
//!   (`asset_gc`: `umber gc <project>` / control `assets.gc`, dry run by
//!   default, manifest-referenced live set). v1 boundaries: each saved
//!   tile is written twice (sidecar + blob) — hard-links were not worth
//!   the cross-platform surface; a hand-clobbered sidecar is not checked
//!   against `manifest.txt` on open (the sidecar wins).
//! * Every present tile is written; the verified boundary is tile 1001
//!   (the same tile the viewport bind shows).
//! * `Transfer::Linear`: the export dialog's `Srgb` moves bytes through
//!   the IEC curve, which would break the save→load byte comparison.
//! * `read_png_rgba8` flips rows into its equirect GPU row order, so the
//!   load path flips them back (`flip_rows_vertical`) — without it the
//!   round trip is a vertical mirror, and the byte-compare test pins this.
//! * Open resizes the session to the saved tile dims first (a resize drops
//!   contents and clears the session-scoped stroke-undo history, so no
//!   stale rect can undo against the restored pixels). A project with no
//!   `paint/` sidecar clears the session to transparent instead of keeping
//!   the previous document's pixels (the layer stack is replaced wholesale
//!   on open; the paint must not bleed across documents).
//! * Journal coexistence: the autosave journal records layer-metadata ops
//!   only (`umber_core::journal::JournalOp` has no pixel op) and the stroke
//!   undo history is RAM-only, so save/open and the journal share nothing
//!   but the `journal_seq` stamp — paint pixels ride beside both. The paint
//!   commit is atomic on its own, but a crash between the `project.json`
//!   commit and the paint commit can still leave new metadata with old
//!   paint; one atomic commit spanning both is deferred.
//! * Save prunes `tile-*.png` files for tiles the session no longer holds,
//!   so a re-save into a project dir never resurrects a dropped tile.
//! * The per-set paint sizes ride in `<project>/paint/target_sizes.txt`
//!   (v2: one `<set>=<width>x<height>` line per sized set plus one
//!   `tile-<N>=<set>` assignment line per saved tile, plus one
//!   `channel/<set>/<channel>=<width>x<height>` line per recorded
//!   per-channel override — absent means that channel inherits its set's
//!   size, so every pre-channel file loads all-inherit; `#` comments and
//!   blank lines skipped). The v1 `<project>/paint/target_size.txt`
//!   global is still written (the active set's size, for old readers) and
//!   still read: a v1 project (tiles + global, no mapping) opens with its
//!   global applied to every set (the migration — see `load_paint_tiles`).
//!   With pixels, the PNG dims lead per tile: a tile whose PNG disagrees
//!   with its set's size is SKIPPED loudly (warn log + the load report's
//!   skip list), never silently resampled or torn. Any positive dims
//!   round-trip: the UI offers squares only, but clamping a stored size
//!   down would drop pixels silently. Sidecar files (not `project.json`)
//!   for the same schema-ownership reason as the pixels above.
//! * Save writes sizes for sets holding saved tiles plus the active set
//!   (a size choice with no paint yet survives the round trip); sets the
//!   session only ever read from an old mapping (no tiles, never
//!   activated) are not rewritten — activating a set to edit it always
//!   re-registers it first. Channel overrides ride for exactly those same
//!   sets (an override on an unwritten set is dropped from the file, the
//!   set-size rule applied to channels).

mod actions;
mod asset_thumbs;
mod assets_panel;
mod axis_gizmo;
mod bake_sources;
mod bakes_panel;
mod brush_cursor;
mod brush_panel;
mod commands;
mod control;
mod crash;
mod display_keys;
mod display_panel;
mod dock_floor;
mod document;
mod empty_state;
mod env;
mod export_dialog;
mod fill_layer;
mod filter_apply;
mod first_run;
mod gpu_startup;
mod graph_canvas;
mod graph_panel;
mod history_panel;
mod i18n;
#[cfg(test)]
mod input_photon;
#[cfg(test)]
mod keyboard_journeys;
mod layers_panel;
mod logfile;
mod navigation;
mod palette;
mod preferences;
mod quick_mask_undo;
mod recent;
mod recovery;
mod rich_tooltip;
mod shell_menu;
mod workspaces;
use umber_paint::material_layer;
mod mesh_map_import;
use umber_paint::paint_state;
mod path_tool;
#[cfg(test)]
mod perf_soak;
mod plugins;
mod postfx_panel;
mod psd_import;
mod vector_edit;
mod vector_panel;
use umber_paint::persistence::{
    dormancy_for, load_paint_tiles_reported, load_quick_masks, paint_manifest_path,
    paint_save_version, parse_manifest_header, save_paint_tiles, save_quick_masks, LayerDormancy,
    OpenSeedRow,
};
use umber_paint::snapshot::build_composite_snapshot;
mod size_presets;
mod spp_import;
mod status_bar;
mod stylus_input;
mod thumbnails;
mod tile_selection;
mod toolbar;
mod uv_view;
mod viewport;

// The lib now owns the stencil session module (the set-switch L1
// extraction): the bin re-exports it at the crate root so every
// existing `crate::stencil::` / `stencil::` path in the shell keeps
// resolving unchanged, and the glue module likewise.
use set_switch::PendingResize;
pub use umber_app::dock_rail;
pub use umber_app::set_switch;
pub use umber_app::stencil;
// The decal projector's session module (projection-fill rows 278/281):
// the lib owns it; this re-export gives the shell the same `projection::`
// path the stencil has (row 280's viewport docs named it missing).
pub use umber_app::projection;

use bakes_panel::{BakesContext, BakesPanel};
use brush_panel::BrushPanel;
use egui::containers::menu::{MenuBar, MenuButton};
use egui::{CentralPanel, Id, Ui, WidgetText};
use egui_dock::{DockArea, DockState, NodePath, Style, TabViewer};
use export_dialog::{ExportContext, ExportDialog};
use graph_panel::GraphPanel;
use i18n::tr;
use std::path::{Path, PathBuf};
use umber_gpu::GpuContext;
use umber_gui::widgets::tab_overflow;
use uv_view::UvView;
use viewport::Viewport;

/// wave-a11y-first-pass: egui_dock registers each tab title as a bare
/// focusable node (Tab reaches it, Enter/Space selects it) with no role
/// and no name, so a screen reader announced "unknown". This names it
/// with the panel title, as a Tab. Called from `on_tab_button`.
fn dock_tab_a11y(ctx: &egui::Context, title: &str, response: &egui::Response) {
    umber_gui::widgets::a11y::name(ctx, response.id, Some(egui::accesskit::Role::Tab), title);
}

/// A panel's localized title: the dock tab and Window ▸ Panels read it
/// from here, so the two never name a panel differently.
fn panel_title(panel: &Panel) -> String {
    tr(match panel {
        Panel::Viewport => "panel.viewport",
        Panel::UvView => "panel.uv-view",
        Panel::LayerStack => "panel.layers",
        Panel::Properties => "panel.properties",
        Panel::Assets => "panel.assets",
        Panel::History => "panel.history",
        Panel::TextureSets => "panel.texture-sets",
        Panel::Bakes => "panel.bakes",
        Panel::Export => "panel.export",
        Panel::Graph => "panel.graph",
        Panel::Display => "panel.display",
    })
}

// --- Tab-strip overflow (GUI plan g5-tab-overflow, the dock wiring) ---
//
// The pure half lives in `umber_gui::widgets::tab_overflow`; this is the
// shell side (docs/specs/g5-tab-overflow-design.md §1, §4):
// - `TabViewer::title` returns a PRE-LAID galley, elided at
//   `TAB_TITLE_MAX`: egui_dock 0.21.1 lays a string/LayoutJob title out
//   at an infinite width (`leaf.rs` `tab_title`), but passes a
//   `WidgetText::Galley` through untouched. The full title rides the
//   tab's hover text (`on_tab_button`) whenever the galley was cut.
// - After each `DockArea::show`, every leaf whose ACTIVE tab changed
//   since the last pass gets its `LeafNode::scroll` set so that tab is
//   visible (`tab_overflow::scroll_into_view`). Only a change moves the
//   strip, so a user's own wheel/drag scroll is never fought.
//
// The width arithmetic below restates egui_dock 0.21.1's `tab_bar` /
// `tab_title` layout (its button sizes are `pub(crate)`); the pinned
// tests in `tab_overflow_dock_tests` fail loudly if a bump changes it.

/// egui_dock 0.21.1's tab-bar button size (`Style::TAB_CLOSE_BUTTON_SIZE`,
/// `TAB_CLOSE_ALL_BUTTON_SIZE`, `TAB_COLLAPSE_BUTTON_SIZE`: all 24 pt and
/// crate-private there).
const DOCK_BUTTON_SIZE: f32 = 24.0;
/// egui_dock 0.21.1's horizontal title padding inside a tab (`x_spacing`
/// in `tab_title`, applied on both sides).
const DOCK_TAB_X_SPACING: f32 = 8.0;

/// A tab title as the dock draws it: one row, cut with "…" past
/// `TAB_TITLE_MAX`, pre-laid so egui_dock cannot re-wrap it.
fn tab_title_text(ctx: &egui::Context, title: &str, font: egui::FontId) -> WidgetText {
    WidgetText::Galley(tab_overflow::elided_title(
        ctx,
        title,
        font,
        tab_overflow::TAB_TITLE_MAX,
    ))
}

/// Each tab's laid-out width from its title galley widths, the way
/// egui_dock 0.21.1 allocates them: `max(minimum_width, text + 2·8 +
/// close)`, plus the inter-tab `spacing`. The spacing is counted at the
/// END of every tab but the last, so `sum(widths[..k])` is exactly tab
/// `k`'s left edge and the sum is the strip's full width — the contract
/// `tab_overflow::scroll_into_view` reads.
fn dock_tab_widths(text: &[f32], spacing: f32, minimum: Option<f32>, close: f32) -> Vec<f32> {
    let n = text.len();
    text.iter()
        .enumerate()
        .map(|(i, &w)| {
            let tab = minimum
                .unwrap_or(0.0)
                .max(w + 2.0 * DOCK_TAB_X_SPACING + close);
            if i + 1 < n {
                tab + spacing
            } else {
                tab
            }
        })
        .collect()
}

/// The visible width of a leaf's tab strip: the leaf's width less the
/// tab bar's horizontal inner margin and the one button the shell's
/// `DockArea` shows at the bar's end (the panel-group menu; F3 hid the
/// per-tab close, close-all and collapse buttons) — egui_dock 0.21.1
/// `tab_bar`'s `available_width`.
fn dock_bar_width(leaf_width: f32, margin_x: f32) -> f32 {
    (leaf_width - margin_x - DOCK_BUTTON_SIZE).max(0.0)
}

/// Scrolls every leaf whose active tab changed since the last call so
/// that tab is visible; `seen` remembers each leaf's last active panel.
/// A leaf not laid out yet (its rect is still `Rect::NOTHING`) is left
/// unrecorded, so it is handled once it has a width. Returns whether
/// any strip moved (the caller repaints, since the dock already drew).
fn scroll_active_tabs_into_view(
    dock: &mut DockState<Panel>,
    seen: &mut std::collections::HashMap<NodePath, Panel>,
    ctx: &egui::Context,
    font: &egui::FontId,
    style: &Style,
) -> bool {
    // F3 (2026-11-10 round-3 audit): per-tab close buttons are hidden
    // (DockArea::show_close_buttons(false)), so a tab costs no close glyph.
    let close = 0.0;
    let margin_x = style.tab_bar.inner_margin.sum().x;
    let mut live = std::collections::HashSet::new();
    let mut moved = false;
    for (path, leaf) in dock.iter_leaves_mut() {
        live.insert(path);
        let Some(active) = leaf.tabs.get(leaf.active.0) else {
            continue;
        };
        if seen.get(&path) == Some(active) {
            continue;
        }
        let leaf_width = leaf.rect.width();
        if !leaf_width.is_finite() || leaf_width <= 0.0 {
            continue;
        }
        seen.insert(path, active.clone());
        let text: Vec<f32> = leaf
            .tabs
            .iter()
            .map(|panel| {
                tab_overflow::elided_title(
                    ctx,
                    &panel_title(panel),
                    font.clone(),
                    tab_overflow::TAB_TITLE_MAX,
                )
                .size()
                .x
            })
            .collect();
        let widths = dock_tab_widths(&text, style.tab.spacing, style.tab.minimum_width, close);
        let bar = dock_bar_width(leaf_width, margin_x);
        let scroll = tab_overflow::scroll_into_view(&widths, leaf.active.0, bar, leaf.scroll);
        if scroll != leaf.scroll {
            leaf.scroll = scroll;
            moved = true;
        }
    }
    seen.retain(|path, _| live.contains(path));
    moved
}

/// Every panel the shell can dock. Serializable: the workspace layouts
/// persist across launches (`workspaces::save_layouts`).
#[derive(Clone, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
pub enum Panel {
    Viewport,
    UvView,
    LayerStack,
    Properties,
    Assets,
    History,
    TextureSets,
    Bakes,
    Export,
    Graph,
    Display,
}

impl Panel {
    /// The 3D and 2D views: never folded into a rail (U7 R-RAIL-2).
    pub fn is_protected(&self) -> bool {
        matches!(self, Panel::Viewport | Panel::UvView)
    }

    /// The rail glyph for a side panel (U7): reuses the baked panel
    /// family so the rail needs no new atlas cells.
    pub fn rail_icon(&self) -> &'static str {
        match self {
            Panel::LayerStack => "layers",
            Panel::Properties => "sliders-horizontal",
            Panel::Assets => "library",
            Panel::History => "history",
            Panel::TextureSets => "layout-grid",
            // Distinct from Toggle Grid / Cycle View Mode (R3-1).
            Panel::Bakes => "file",
            Panel::Export => "upload",
            Panel::Graph => "panel-left",
            Panel::Display => "eye",
            Panel::Viewport | Panel::UvView => "box",
        }
    }

    /// The smallest size the panel stays readable at (R-LAYOUT-1,
    /// `dock_floor`): the 3D view needs room to navigate, the 2D view a
    /// usable square, every side panel one readable column of rows.
    pub fn min_size(&self) -> egui::Vec2 {
        match self {
            Panel::Viewport => egui::vec2(360.0, 240.0),
            Panel::UvView => egui::vec2(240.0, 200.0),
            Panel::Graph => egui::vec2(260.0, 160.0),
            _ => egui::vec2(260.0, 140.0),
        }
    }
}

/// What the dock closure hands back to the app to drain after the dock:
/// the home_actions / pick_notices / env_loads / filter_loads rails plus
/// the Ctrl+LMB chord's live values (kept as one tuple so
/// `UmberApp::ui` drains them in a single destructuring).
type DockDrain = (
    Vec<crate::empty_state::HomeCardAction>,
    Vec<String>,
    Vec<std::path::PathBuf>,
    Vec<(std::path::PathBuf, u64)>,
    Vec<std::path::PathBuf>,
    Option<f32>,
    Option<f32>,
);

/// Implements the egui_dock tab interface. Built fresh each frame, borrowing
/// the pieces of `UmberApp` it needs — `egui_dock::TabViewer` has no access
/// to the app otherwise, so this is how the viewport panel reaches the GPU
/// context and the camera/mesh state that outlive a single frame.
struct PanelViewer<'a> {
    /// The UI context, for laying out the elided tab titles: `title()`
    /// gets no `Ui` (g5-tab-overflow).
    ctx: egui::Context,
    /// The font the tab titles are laid out in (the Button text style,
    /// egui_dock's own choice for a plain-string title).
    tab_font: egui::FontId,
    viewport: &'a mut Viewport,
    uv_view: &'a mut UvView,
    /// The home card's recent-projects source (the empty-viewport card,
    /// g5-home-screen). None keeps the card at its no-input shape.
    home_recent: Option<&'a mut recent::RecentProjects>,
    /// The autosave snapshot a previous run left (the card's Recover row;
    /// None hides the row).
    home_recovery: Option<&'a recovery::RecoveryMeta>,
    /// The home card's actions this frame (drained by the app after the
    /// dock: the viewer cannot dispatch on the app itself).
    home_actions: Vec<crate::empty_state::HomeCardAction>,
    /// The material pick's toast texts this frame (drained by the app
    /// after the dock, the home_actions rail's own pattern: the viewer
    /// cannot post on the app's notices itself).
    pick_notices: Vec<String>,
    /// The Assets browser's env-map row clicks this frame (drained by the
    /// app after the dock and applied through the exact File▸Load
    /// Environment… path, `UmberApp::apply_env_file`).
    env_loads: Vec<std::path::PathBuf>,
    /// The Assets browser's filter row clicks this frame as
    /// `(path, active layer)` (drained by the app after the dock and
    /// applied through `UmberApp::apply_filter_file` — one undo step).
    filter_loads: Vec<(std::path::PathBuf, u64)>,
    /// The Assets browser's mesh row clicks, drained by the app after the
    /// dock and applied through the exact `load_mesh_path` transaction.
    mesh_loads: Vec<std::path::PathBuf>,
    bakes: &'a mut BakesPanel,
    /// The Assets panel's session state (R-C1's library browser).
    assets: &'a mut assets_panel::AssetsPanel,
    export: &'a mut ExportDialog,
    graph: &'a mut GraphPanel,
    mesh: Option<&'a umber_mesh::MeshData>,
    mesh_path: Option<&'a std::path::Path>,
    gpu: &'a GpuContext,
    paint: Option<&'a mut paint_state::PaintState>,
    doc: &'a mut document::Document,
    brush: &'a mut BrushPanel,
    /// The shell's stashed Ctrl+LMB flow alpha, adopted into the active
    /// preset at the brush sync (g1 flow chord).
    pending_flow_alpha: &'a mut Option<f32>,
    pending_stamp_angle: &'a mut Option<f32>,
    /// The Properties context rail's state (the Properties panel draws
    /// it; deciding apparatus itself is `properties_kinds`).
    properties_rail: &'a mut umber_gui::ContextRail,
    /// The icon atlas (the rail's kinds draw from the Panel family).
    icons: &'a umber_gui::IconAtlas,
    mesh_import: &'a mut mesh_map_import::MeshMapImportState,
    /// Inactive sets' channel lists (C2-9 stage 4).
    parked_texture_sets: &'a mut std::collections::BTreeMap<String, umber_core::TextureSet>,
    /// The PSD import state (the Assets tab's PSD section).
    psd_import: &'a mut psd_import::PsdImportState,
    spp_import: &'a mut spp_import::SppImportState,
    /// The project's asset store (`None` before the first Save/Open —
    /// the mesh-map import Apply path waits for it; see `mesh_map_import`).
    store: Option<&'a umber_core::AssetStore>,
    polygon_fill: &'a mut fill_layer::PolygonFillTool,
    path_tool: &'a mut path_tool::PaintPathTool,
    vector_edit: &'a mut vector_edit::VectorEditTool,
    /// Embedded material definitions (the session copy of
    /// `ProjectModel::material_defs_mtlx` — the frame refresh reads them,
    /// the Layers panel lists them, the Graph panel extends them).
    material_defs: &'a mut std::collections::BTreeMap<String, String>,
    /// The last failed-refresh message per material layer (the row badge source).
    material_badges: &'a std::collections::HashMap<u64, String>,
    /// The last material drain's one-line summary (`None` = quiet).
    material_status: Option<&'a str>,
    /// The material live-eval states (the explicit-refresh button marks dirty here).
    material_states: &'a mut material_layer::MaterialLayerStates,
    display: &'a mut umber_color::DisplaySettings,
    /// The display LUT's sync state (the Display panel marks it dirty).
    display_lut_state: &'a mut display_panel::DisplayLutState,
    /// The OCIO section's state (the `ocio` feature; the no-feature
    /// build has no field and the call site compiles without it).
    #[cfg(feature = "ocio")]
    ocio_state: &'a mut display_panel::OcioSectionState,
    /// The device display LUT both GPU views sample, already narrowed
    /// by the EFFECTIVE HDR mode (`HdrMode::select_lut` — `None` once
    /// HDR is live: the SDR table's transfer function must not apply to
    /// an HDR surface). `Some` unconditionally today, since the
    /// EFFECTIVE mode is always `Sdr` in this eframe version (see
    /// `umber_gpu::hdr`'s module boundary note) — the type stays
    /// `Option` so the bypass needs no signature change once it isn't.
    display_lut: Option<&'a umber_gpu::DisplayLut>,
    /// The post-effects chain (the Display panel's postfx section).
    postfx: &'a mut umber_gpu::postfx::PostChain,
    /// The postfx section's session state (add pick, drag in flight).
    postfx_panel: &'a mut postfx_panel::PostFxPanel,
    /// The requested HDR surface mode (§5 P1 row 85); the Display
    /// panel's HDR row edits this.
    hdr_mode: &'a mut umber_gpu::HdrMode,
    /// This frame's stylus pressure (XI2), or `None` when no stylus
    /// Motion drained this frame — the viewport prefers it over Touch.
    stylus_pressure: Option<f32>,
    /// The Base pseudo-row's composite visibility (stage 4's toggle):
    /// the Layers panel edits this; the end-of-update flush reads it.
    base_visible: &'a mut bool,
    /// The layer thumbnails (g2-layer-thumbnails).
    thumbnails: &'a mut thumbnails::Thumbnails,
    /// The Layers panel's gesture state (g2-layer-gestures): selection,
    /// mask solo, the pending ✕ confirm.
    layer_gestures: &'a mut layers_panel::gestures::GestureState,
    /// The loaded mesh's part map (R-B2 K4): the Layers panel's geometry
    /// section lists it, the viewport's hide-excluded seam consumes it.
    mesh_parts: Option<&'a umber_mesh::MeshParts>,
    /// The geometry-mask session clipboard (R-B2 K4), edited by the
    /// Layers panel's Copy/Paste.
    geometry_clipboard: &'a mut Option<umber_core::layers::GeometryMask>,
    /// A texture-set resize waiting for its confirm.
    pending_resize: &'a mut Option<PendingResize>,
    /// Fill layers blocked by the plane budget: layer id → badge line.
    fill_badges: &'a std::collections::HashMap<u64, String>,
    /// Import-created layers with refused publishes: layer id → line.
    import_badges: &'a std::collections::HashMap<u64, String>,
    /// Dormant fill/material layers (§6.3): layer ids.
    dormant: &'a std::collections::HashSet<u64>,
    /// The session stencil (the Display panel's stencil section edits it).
    stencil: &'a mut stencil::StencilState,
    /// The session decal projector (projection-fill row 281): the
    /// Display panel's projection section edits it, the viewport draws
    /// and chord-edits it while armed.
    projection: &'a mut projection::ProjectionState,
    /// The rect the viewport last drew in (captured at its ui call, read
    /// by the projection section's Arm/Apply; `None` before the viewport
    /// tab has drawn once).
    projection_view_rect: &'a mut Option<egui::Rect>,
    /// Preferences ▸ Interface ▸ brush shelf (U3).
    show_brush_shelf: &'a bool,
    /// Each leaf's tab list and the closed panels, snapshotted before the
    /// dock draws: `add_popup` gets only a `NodePath` and the viewer
    /// cannot borrow the dock the `DockArea` is drawing (U2-3).
    group_tabs: std::collections::HashMap<NodePath, Vec<Panel>>,
    closed_panels: Vec<Panel>,
    /// The group menu's pick this frame, applied after the dock.
    group_pick: Option<shell_menu::GroupPick>,
}

impl TabViewer for PanelViewer<'_> {
    type Tab = Panel;

    fn id(&mut self, tab: &mut Self::Tab) -> Id {
        Id::new(tab)
    }

    fn title(&mut self, tab: &mut Self::Tab) -> WidgetText {
        tab_title_text(&self.ctx, &panel_title(tab), self.tab_font.clone())
    }

    /// The panel-group menu under each tab bar's end button
    /// (g5-tab-overflow part 3, U2-3): this leaf's tabs (pick = show it,
    /// the route to a tab scrolled out of an overflowing strip), then the
    /// panels docked nowhere (pick = dock it in this group).
    fn add_popup(&mut self, ui: &mut egui::Ui, path: NodePath) {
        ui.set_min_width(180.0);
        if let Some(tabs) = self.group_tabs.get(&path) {
            for (i, panel) in tabs.iter().enumerate() {
                if ui.button(panel_title(panel)).clicked() {
                    self.group_pick = Some(shell_menu::GroupPick::Activate(path, i));
                    ui.close();
                }
            }
        }
        if !self.closed_panels.is_empty() {
            ui.separator();
            ui.weak(tr("dock.group-closed"));
            for panel in &self.closed_panels {
                if ui.button(format!("+ {}", panel_title(panel))).clicked() {
                    self.group_pick = Some(shell_menu::GroupPick::Dock(path, panel.clone()));
                    ui.close();
                }
            }
        }
    }

    fn on_tab_button(&mut self, tab: &mut Self::Tab, response: &egui::Response) {
        // A cut title keeps its full text in the hover (g5-tab-overflow);
        // the layout is memoized, so re-laying it here is a cache hit.
        let title = panel_title(tab);
        dock_tab_a11y(&self.ctx, &title, response);
        let galley = tab_overflow::elided_title(
            &self.ctx,
            &title,
            self.tab_font.clone(),
            tab_overflow::TAB_TITLE_MAX,
        );
        if galley.elided {
            response.clone().on_hover_text(title);
        }
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Self::Tab) {
        match tab {
            Panel::Viewport => {
                // The brush asset shelf (UI/UX pass U3): a swatch strip
                // along the viewport's bottom while a paint session is
                // up and the shelf preference is on. Drawn first so the
                // viewport takes the rest of the rect.
                if self.paint.is_some() && *self.show_brush_shelf {
                    let picked = egui::Panel::bottom(egui::Id::new("umber-brush-shelf-strip"))
                        .resizable(false)
                        .show_separator_line(true)
                        .show(ui, |ui| {
                            assets_panel::brush_shelf_ui(ui, self.assets, self.brush)
                        })
                        .inner;
                    if let Some(name) = picked {
                        if !self.brush.select_preset_by_name(&name) {
                            log::warn!("shelf: brush '{name}' left the library (a stale swatch)");
                        }
                    }
                }
                // The contextual strip (GUI plan g6-contextual-toolbar):
                // the active tool's key params over the viewport, same
                // values the Brush panel edits. The strip edits the
                // panel's own state (no second copy); size/hardness ride
                // StripEdit back into the paint session through the same
                // setters the [` / `] keys use.
                {
                    let size = self.paint.as_deref().map_or(1.0, |p| p.brush_size());
                    let preset = self
                        .brush
                        .active
                        .and_then(|i| self.brush.library.entries.get_mut(i))
                        .map(|e| &mut e.preset);
                    let mut view = toolbar::ContextualView {
                        size,
                        preset,
                        mirror: &mut self.brush.symmetry.mirror,
                        paint_available: self.paint.is_some(),
                    };
                    for edit in toolbar::contextual_strip(ui, &mut view) {
                        match edit {
                            toolbar::StripEdit::Size(v) => {
                                if let Some(paint) = self.paint.as_deref_mut() {
                                    paint.set_brush_size(v);
                                }
                            }
                            toolbar::StripEdit::Preset => {
                                self.brush.dirty = true;
                            }
                            toolbar::StripEdit::LazyToggle => {
                                self.brush.dirty = true;
                            }
                            toolbar::StripEdit::SymmetryToggle => {
                                // sync_symmetry hands the panel's settings
                                // to the session at the next begin_stroke
                                // (the end-of-frame flush does the sync).
                            }
                        }
                    }
                }
                // The eyedropper arm syncs from the strip's tool state each
                // frame (Pick highlights; the brush keeps its last real
                // tool — Pick never strokes, the viewport suppresses paint
                // while armed). A sample becomes the brush color through
                // the paint session's existing color seam.
                let pick_armed = self.brush.strip == toolbar::ToolKind::Pick;
                self.viewport.set_pick_armed(pick_armed);
                // The picker samples what the artist sees: the session's
                // viewer chain (the same DisplaySettings the Display panel
                // edits) rides along every frame, identity by default.
                self.viewport.set_display_settings(self.display);
                // R-B2 K4: feed the hide-excluded seam (K5's
                // `set_triangle_visibility`) the ACTIVE layer's mask
                // predicates through `viewport::triangle_visibility`. Cheap
                // every frame: an unchanged input re-derives nothing; with
                // the toggle off or an empty mask the input is `None` and
                // the full mesh draws (byte-identical to pre-feature).
                {
                    let active_layer =
                        self.layer_gestures.selection.primary().or_else(|| {
                            match self.paint.as_ref().map(|p| p.active_target()) {
                                Some(paint_state::PlaneOwner::Layer(id)) => Some(id),
                                _ => None,
                            }
                        });
                    let mask = active_layer
                        .and_then(|id| self.doc.stack.layer(id))
                        .map(|l| l.geometry_mask.clone());
                    let vis = match (self.mesh, mask) {
                        (Some(mesh), Some(m)) if self.viewport.hide_excluded() && !m.is_empty() => {
                            let (tp, pn): (&[u16], &[String]) = match self.mesh_parts {
                                Some(p) if p.is_complete_for(mesh) => (&p.triangle_parts, &p.names),
                                _ => (&[], &[]),
                            };
                            Some(viewport::triangle_visibility(
                                mesh,
                                tp,
                                pn,
                                &m.excluded_meshes,
                                &m.excluded_tiles,
                            ))
                        }
                        _ => None,
                    };
                    self.viewport.set_triangle_visibility(vis.as_deref());
                }
                // The ID-mask arm (C1 worklist #11): same strip-only shape.
                // A click bakes the mesh's region IDs at the paint target's
                // size and selects the clicked region through the paint
                // session (which arms the quick-mask gate); failures log
                // and leave the mask alone.
                let idmask_armed = self.brush.strip == toolbar::ToolKind::IdMask;
                self.viewport.set_idmask_armed(idmask_armed);
                // The W-C4 L3 kill: pre-warm the ID bake cache at tool
                // entry — the first click's full-frame bake (the
                // 16M-texel hitch) happens HERE, on the armed frame,
                // so the click selects without the entry-latency
                // hitch. Opportunistic: no stroke in flight, a
                // missing mesh, and a bake error all no-op cleanly.
                if idmask_armed {
                    if let (Some(p), Some(mesh)) = (self.paint.as_deref_mut(), self.mesh.as_ref()) {
                        let _ = p.prewarm_id_bake_cache(mesh);
                    }
                }
                let home = self.home_recent.as_deref_mut().zip(self.home_recovery).map(
                    |(recent, recovery)| crate::empty_state::HomeCardInput {
                        recent,
                        recovery: Some(recovery),
                    },
                );
                // The rect the viewport is about to claim: `ui_with_stencil`
                // allocates exactly `available_rect_before_wrap()` (nothing
                // draws on `ui` between here and there), so this IS its
                // rect. Kept for the projection section's Arm (the frozen
                // placement) and Apply — the Display tab cannot see it.
                let view_rect = ui.available_rect_before_wrap();
                if view_rect.width() > 0.0 && view_rect.height() > 0.0 {
                    *self.projection_view_rect = Some(view_rect);
                }
                let click = self.viewport.ui_with_stencil(
                    ui,
                    self.gpu,
                    self.paint.as_deref_mut(),
                    self.stylus_pressure,
                    self.display_lut,
                    self.postfx,
                    viewport::ViewportExtras {
                        home,
                        stencil: Some(&mut *self.stencil),
                        projection: Some(&mut *self.projection),
                    },
                );
                // The card's click (or the double-click) is collected and
                // the app drains it after the dock: the viewer cannot
                // reach the app's dispatch/open methods from here.
                if let Some(action) = self.viewport.take_home_action() {
                    self.home_actions.push(action);
                }
                if let Some(click) = click {
                    match click {
                        viewport::ViewportClick::Pick(sample) => {
                            // The sample is sRGBA bytes; the brush wants LINEAR
                            // [f32; 4]. Convert here (the same curve the viewport
                            // applied when reading).
                            let [r, g, b, a] = sample.0;
                            let lin = |v: u8| {
                                let s = v as f32 / 255.0;
                                if s <= 0.040_45 {
                                    s / 12.92
                                } else {
                                    ((s + 0.055) / 1.055).powf(2.4)
                                }
                            };
                            let color = [lin(r), lin(g), lin(b), a as f32 / 255.0];
                            if let Some(paint) = self.paint.as_deref_mut() {
                                paint.set_brush_color(color);
                            }
                        }
                        viewport::ViewportClick::IdMask(uv) => {
                            if let (Some(paint), Some(mesh)) =
                                (self.paint.as_mut(), self.mesh.as_ref())
                            {
                                match paint.bake_and_select_id(mesh, uv) {
                                    Ok(id) => log::info!(
                                        "id-mask: selected region [{}, {}, {}]",
                                        id[0],
                                        id[1],
                                        id[2]
                                    ),
                                    Err(err) => {
                                        log::warn!("id-mask: selection failed: {err:#}")
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Panel::UvView => {
                let vector_active = if self.path_tool.is_armed() || self.polygon_fill.is_armed() {
                    None
                } else {
                    match self.paint.as_deref().map(|paint| paint.active_target()) {
                        Some(paint_state::PlaneOwner::Layer(id)) => self
                            .doc
                            .layers()
                            .iter()
                            .find(|layer| layer.id == id)
                            .filter(|layer| matches!(layer.kind, umber_core::LayerKind::Vector))
                            .map(|layer| (id, layer.vector.as_ref())),
                        _ => None,
                    }
                };
                self.vector_edit.adopt(vector_active);
                self.uv_view.ui(
                    ui,
                    self.mesh,
                    self.gpu,
                    self.paint.as_deref_mut(),
                    self.display_lut,
                    Some(&mut *self.polygon_fill),
                    Some(&mut *self.path_tool),
                    Some(&mut *self.vector_edit),
                    &mut *self.doc,
                );
                // The material pick shares one production helper for the
                // active-channel v1 and the grouped all-channel mode.
                if let Some(pick) = self.uv_view.take_pick() {
                    if let Some(paint) = self.paint.as_deref_mut() {
                        match apply_material_pick(
                            self.doc,
                            paint,
                            self.layer_gestures,
                            pick.tile,
                            pick.uv,
                            pick.all_channels,
                        ) {
                            MaterialPickOutcome::Active { color } => {
                                let id = self.layer_gestures.selection.primary().unwrap_or(0);
                                log::info!("material pick: layer {id} <- {color:?}");
                                let hex = format!(
                                    "#{:02x}{:02x}{:02x}",
                                    (color[0] * 255.0) as u8,
                                    (color[1] * 255.0) as u8,
                                    (color[2] * 255.0) as u8
                                );
                                self.pick_notices.push(crate::i18n::tr_args(
                                    "uv.pick-applied",
                                    [("color", fluent::FluentValue::from(hex))],
                                ));
                            }
                            MaterialPickOutcome::All { ids } => {
                                log::info!("all-channel material pick: created {ids:?}");
                                self.pick_notices.push(crate::i18n::tr_args(
                                    "uv.pick-applied-count",
                                    [("count", fluent::FluentValue::from(ids.len()))],
                                ));
                            }
                            MaterialPickOutcome::Failed { channel } => {
                                log::warn!("all-channel material pick failed on {channel}");
                                self.pick_notices.push(crate::i18n::tr_args(
                                    "uv.pick-failed",
                                    [("channel", fluent::FluentValue::from(channel))],
                                ));
                            }
                            MaterialPickOutcome::Ignored => {}
                        }
                    }
                }
            }
            Panel::LayerStack => {
                let mats = layers_panel::MaterialPanelContext {
                    defs: &*self.material_defs,
                    badges: self.material_badges,
                    status: self.material_status,
                    states: &mut *self.material_states,
                };
                // Per-layer pool stage 3 (§2.2) + stage 4 (§4–§6): the panel
                // returns the selection intent; the shell applies it to the
                // paint session OUTSIDE the material-context borrow above.
                let active = self
                    .paint
                    .as_ref()
                    .map(|paint| paint.active_target())
                    .unwrap_or(paint_state::PlaneOwner::Base);
                let badges = document::LayerRowBadges {
                    fill_budget: (*self.fill_badges).clone(),
                    import_refusals: (*self.import_badges).clone(),
                    dormant: (*self.dormant).clone(),
                };
                // Thumbnails first (they read the paint session), then the
                // rows draw from the finished map. Rebuild-budgeted.
                let mut thumbs = document::LayerThumbs::default();
                if let Some(paint) = self.paint.as_deref_mut() {
                    let live: Vec<(u64, bool)> = self
                        .doc
                        .layers()
                        .iter()
                        .map(|l| (l.id, l.mask.is_some()))
                        .collect();
                    let live_ids: Vec<u64> = live.iter().map(|(id, _)| *id).collect();
                    self.thumbnails.prune(&live_ids);
                    let mut budget = thumbnails::MAX_REBUILDS_PER_FRAME;
                    for &(id, has_mask) in &live {
                        if let Some(t) = self.thumbnails.get(ui.ctx(), paint, id, &mut budget) {
                            thumbs.layer.insert(id, t);
                        }
                        if has_mask {
                            if let Some(t) =
                                self.thumbnails.mask_get(ui.ctx(), paint, id, &mut budget)
                            {
                                thumbs.mask.insert(id, t);
                            }
                        }
                    }
                    // Budget spent = possibly more stale thumbnails: come
                    // back next frame. A budget left over means everything
                    // is current, so an idle panel never spins frames.
                    if budget == 0 {
                        ui.ctx().request_repaint();
                    }
                }
                // The panel chords (Ctrl/Cmd+D, Ctrl/Cmd+G, Delete) only
                // while the pointer is over this tab's body: egui_dock draws
                // only the visible tab, and the hover keeps the graph
                // canvas's own Delete (and every other panel's keys) intact.
                // Polled before the rows so the chord is consumed first.
                // A session that never clicked a row still has a paint
                // target (auto-resolved, or restored on open): seed the
                // selection with it, so Delete / Ctrl+D act on the layer
                // the rows highlight.
                // Seed only when the paint TARGET moved since the last
                // seed (a target switch invalidates an empty selection);
                // a deliberate deselect (selection emptied, target
                // unchanged) must STICK, so no per-frame reseed.
                if self.layer_gestures.should_reseed_from(active) {
                    sync_gesture_selection(&mut *self.layer_gestures, active);
                }
                let layer_key = if ui.rect_contains_pointer(ui.max_rect()) {
                    layers_panel::gestures::poll_layer_keys(ui.ctx())
                } else {
                    None
                };
                let mut outcome = document::layers_ui(
                    ui,
                    self.doc,
                    mats,
                    active,
                    *self.base_visible,
                    &badges,
                    &thumbs,
                    &*self.layer_gestures,
                );
                if let Some(key) = layer_key {
                    outcome.gestures.push(self.layer_gestures.key_gesture(key));
                }
                // The rows' gestures + the key, through the ONE gesture
                // state; each outcome mirrors onto the paint session.
                for gesture in std::mem::take(&mut outcome.gestures) {
                    let applied = self.layer_gestures.apply(self.doc, gesture);
                    if applied.solo_changed {
                        // No render path reads the solo yet (the gestures
                        // module docs); the row outline is the only
                        // consumer, so a repaint is the whole refresh.
                        ui.ctx().request_repaint();
                    }
                    // The R-B1 flatten (the gesture outcome's heavy half,
                    // owned by the shell): the selection's isolated bake
                    // becomes ONE new paint layer's own planes; the
                    // sources remove through the journal. Fully undoable —
                    // the sources' planes tombstone (§5.4), the journal's
                    // reverts restore both halves. No confirm gate: undo
                    // IS the safety net (the named follow-up may add one).
                    if !applied.flatten.is_empty() {
                        let ids = applied.flatten.clone();
                        if let Some(paint) = self.paint.as_deref_mut() {
                            let snapshot = paint.synthesized_snapshot();
                            if let Some(baked) = paint.bake_layers(&snapshot, &ids) {
                                // The journaled half (add + removes) as ONE
                                // undo group — the compound one-step (the R-B1
                                // report's named follow-up): one undo reverts
                                // the whole flatten, and the History window
                                // shows a single "Flatten layers" row.
                                let mut new_id = None;
                                self.doc
                                    .run_grouped(history_panel::HistoryKind::Flatten, |doc| {
                                        let n = doc.layers().len() + 1;
                                        let name = crate::i18n::tr_args(
                                            "layers.default-paint-name",
                                            [("n", fluent::FluentValue::from(n))],
                                        );
                                        doc.run(umber_core::layers::LayerCommand::add(
                                            name,
                                            umber_core::layers::LayerKind::Paint,
                                        ));
                                        new_id = doc.layers().last().map(|l| l.id);
                                        for id in &ids {
                                            doc.run(umber_core::layers::LayerCommand::remove(*id));
                                        }
                                    });
                                let Some(new_id) = new_id else {
                                    continue;
                                };
                                for plane in &baked {
                                    let _ = paint.publish_plane(
                                        paint_state::PlaneOwner::Layer(new_id),
                                        plane.tile,
                                        &plane.channel,
                                        plane.width,
                                        plane.height,
                                        plane.data.clone(),
                                    );
                                }
                                // The baked layer becomes the selection,
                                // the paint target, and — if a source was
                                // being mask-edited — the mask edit closes.
                                self.layer_gestures.selection.set_single(new_id);
                                paint.set_active_target(paint_state::PlaneOwner::Layer(new_id));
                                if paint.mask_edit_layer().is_some_and(|m| ids.contains(&m)) {
                                    paint.set_mask_edit_layer(None);
                                }
                            } else {
                                // The engine refused (a stale selection, a
                                // one-id floor): log it, the same surface
                                // the duplicate-refusal uses.
                                log::warn!(
                                    "flatten: the bake refused for {ids:?} — the selection \
                                     must hold two or more live rows"
                                );
                            }
                        }
                    }
                    if let Some(paint) = self.paint.as_deref_mut() {
                        apply_layer_session_ops(paint, &layer_session_ops(&applied));
                    }
                    // Drag-to-stack: a library asset dropped on the rows
                    // (the Assets browser's follow-up). The panel handed
                    // up the ref + slot + resolved target; resolve the
                    // full definition by name from the same scan and run
                    // the SAME flows the ＋ buttons use.
                    if let Some((asset, slot, target)) = applied.asset_drop.clone() {
                        match asset {
                            layers_panel::AssetDropRef::Material(name) => {
                                let material =
                                    document::list_smart_materials(&document::smart_dirs())
                                        .into_iter()
                                        .find(|(n, _)| *n == name)
                                        .map(|(_, m)| m);
                                let Some(material) = material else {
                                    log::warn!(
                                        "assets: material '{name}' left the library mid-drag"
                                    );
                                    continue;
                                };
                                if self.apply_library_material(&material).is_some() {
                                    // Land the new layer at the drop slot,
                                    // not always on top.
                                    let len = self.doc.layers().len();
                                    let from = len.saturating_sub(1);
                                    if let Some((a, b)) =
                                        layers_panel::drop_to_reorder(len, from, slot)
                                    {
                                        self.doc
                                            .run(umber_core::layers::LayerCommand::reorder(a, b));
                                    }
                                }
                            }
                            layers_panel::AssetDropRef::Mask(name) => {
                                let mask = document::list_smart_masks(&document::smart_dirs())
                                    .into_iter()
                                    .find(|(n, _)| *n == name)
                                    .map(|(_, m)| m);
                                let (Some(mask), Some(target)) = (mask, target) else {
                                    log::warn!(
                                        "assets: mask '{name}' dropped with no layer under it"
                                    );
                                    continue;
                                };
                                self.doc.run(umber_core::layers::LayerCommand::attach_mask(
                                    target,
                                    mask.name.clone(),
                                ));
                                if let Some(paint) = self.paint.as_deref_mut() {
                                    compose_mask_flow(paint, self.doc, self.bakes, target, &mask);
                                }
                            }
                        }
                    }
                }
                // Smart material generators (C2-10): each fill's mesh map is
                // the Bakes panel's newest bake of it, snapshotted now.
                if let Some((material, ids)) = &outcome.smart_applied {
                    let missing =
                        document::bind_smart_generators(self.doc, material, ids, |name| {
                            let path = self.bakes.latest_map(name)?;
                            match umber_export::png::read_png_rgba8(path) {
                                Ok(image) => Some(image),
                                Err(e) => {
                                    log::warn!("smart material: {}: {e}", path.display());
                                    None
                                }
                            }
                        });
                    if !missing.is_empty() {
                        log::info!(
                            "smart material '{}': bake {} in the Bakes panel, then apply again to bind them",
                            material.name,
                            missing.join(", ")
                        );
                    }
                }
                // Smart mask (C2-10): the attached mask's pixels are the
                // preset composed over the newest bakes, on every tile of
                // the active set at the set's size. The bakes' sRGB PNGs
                // are linearized first (vector maps are already linear).
                if let Some((layer, mask)) = &outcome.smart_mask_applied {
                    if let Some(paint) = self.paint.as_deref_mut() {
                        compose_mask_flow(paint, self.doc, self.bakes, *layer, mask);
                    }
                }
                // Duplicate with content (C2-8): the document made the copy's
                // settings; its pixels come from the source's planes.
                if let Some((source, copy)) = outcome.duplicated {
                    if let Some(paint) = self.paint.as_deref_mut() {
                        if let Err(refusal) = paint.copy_owner_planes(
                            paint_state::PlaneOwner::Layer(source),
                            paint_state::PlaneOwner::Layer(copy),
                        ) {
                            log::warn!("duplicate: plane copy refused: {refusal:?}");
                        }
                    }
                }
                if let Some(target) = outcome.select {
                    if let Some(paint) = self.paint.as_deref_mut() {
                        paint.set_active_target(target);
                    }
                    // The add buttons, the shelf and the Base row select
                    // outside the gestures: the multi-selection follows.
                    sync_gesture_selection(&mut *self.layer_gestures, target);
                }
                if let Some(visible) = outcome.base_visible {
                    *self.base_visible = visible;
                }
                // Stage-4 status lines (the status bar's snapshot is fixed
                // — `status_bar.rs` stays outside the lock — so the
                // LayerStack panel carries them): the plane-budget line and
                // the last stroke refusal. The paint borrow ends first
                // (the panel borrows end here).
                let plane_line = self.paint.as_ref().map(|paint| {
                    (
                        paint.plane_bytes(),
                        paint.is_over_budget(),
                        paint.stroke_refusal().clone(),
                    )
                });
                if let Some((bytes, over, refusal)) = plane_line {
                    if over {
                        ui.separator();
                        ui.label(crate::i18n::tr_args(
                            "layers.budget-line",
                            [
                                ("used", fluent::FluentValue::from(bytes as i64)),
                                (
                                    "cap",
                                    fluent::FluentValue::from(
                                        paint_state::PLANE_BUDGET_BYTES as i64,
                                    ),
                                ),
                            ],
                        ));
                    }
                    if let Some(refusal) = refusal {
                        ui.separator();
                        ui.label(format!(
                            "{}: {refusal}",
                            crate::i18n::tr("layers.stroke-refused")
                        ));
                    }
                }
                // Layer masks need the paint session too (the edit
                // selection is session state there); without one the
                // metadata rows have nothing to route strokes to.
                if let Some(paint) = self.paint.as_deref_mut() {
                    document::layer_mask_ui(ui, self.doc, paint);
                }
                // The geometry-mask section (R-B2 K4): per-layer excluded
                // mesh names + UV tiles, bulk actions, copy/paste over the
                // session clipboard. Drawn under the rows, same arm.
                {
                    let geo_layer = self.layer_gestures.selection.primary();
                    let tiles: Vec<u16> =
                        self.mesh.map(umber_mesh::present_tiles).unwrap_or_default();
                    let mut ctx = layers_panel::GeometrySectionCtx {
                        parts: self.mesh_parts,
                        tiles: &tiles,
                        selection: &self.layer_gestures.selection,
                        clipboard: self.geometry_clipboard,
                        notices: &mut self.pick_notices,
                    };
                    layers_panel::geometry_section(ui, self.doc, geo_layer, &mut ctx);
                }
            }
            Panel::Properties => {
                // The paint session adopts the panel's tool and symmetry
                // (and hands back an alt-click-resolved clone offset and a
                // UV-view mirror-manipulator drag).
                if let Some(paint) = self.paint.as_deref_mut() {
                    paint.sync_tool(&mut self.brush.tool);
                    paint.sync_symmetry(&mut self.brush.symmetry);
                    paint.sync_line_constraint(self.brush.line_constraint);
                    paint.sync_projection(self.brush.projection);
                    // ... plus the active preset's wash mode (build-up
                    // when no preset is selected).
                    let wash = self
                        .brush
                        .active_preset()
                        .map_or(umber_brush::WashMode::BuildUp, |preset| {
                            preset.params.wash_mode
                        });
                    paint.sync_wash_mode(wash);
                    // ... and the preset's dab params, stroke method and
                    // size (brush-wiring, 2026-10-15). Before this, the
                    // session painted BrushParams::default() forever: the
                    // preset editor's alpha / hardness / gamma / falloff /
                    // color never reached a stroke.
                    // Live size / hardness edits from the viewport (`[` / `]`,
                    // Ctrl+RMB) flow into the preset first, so the sync
                    // below does not snap them back.
                    if !paint.is_stroking() {
                        self.brush
                            .adopt_live_size(paint.brush_size(), paint.brush_hardness());
                        if let Some(alpha) = self.pending_flow_alpha.take() {
                            self.brush.adopt_live_alpha(alpha);
                        }
                        if let Some(deg) = self.pending_stamp_angle.take() {
                            self.brush.adopt_live_angle(deg);
                        }
                    }
                    let preset_changed = self.brush.take_preset_changed();
                    if let Some(preset) = self.brush.active_preset() {
                        // An eyedropper pick overrides the preset's color
                        // until the preset itself changes.
                        paint.sync_brush_params(&preset.engine_params(), !preset_changed);
                        paint.sync_stroke_method(preset.stroke_method);
                        if preset_changed {
                            paint.set_brush_size(preset.size);
                        }
                    }
                }
                // g2-properties-context (the shell half): the rail
                // decides which contexts apply to the target, the bodies
                // below are per kind. The sync above runs EVERY frame —
                // the viewport strokes while another context's body
                // shows, so its session sync may never gate on the
                // rail's kind.
                let (crumb_set_name, mask_focus) = match self.paint.as_deref() {
                    Some(paint) => {
                        let set = paint.active_set().to_string();
                        let mask = paint.mask_edit_layer();
                        ((!set.is_empty()).then_some(set), mask)
                    }
                    None => (None, None),
                };
                let mask_name = mask_focus.and_then(|id| {
                    self.doc
                        .layers()
                        .iter()
                        .find(|l| l.id == id)
                        .map(|l| l.name.clone())
                });
                // Owned snapshot: the rail call needs `&mut self.doc` and
                // friends in its bodies — the borrow cannot stay held.
                let target = self
                    .layer_gestures
                    .selection
                    .primary()
                    .and_then(|id| self.doc.layers().iter().find(|l| l.id == id))
                    .map(|l| (l.id, l.kind.clone(), l.mask.is_some(), l.name.clone()));
                let kinds = properties_kinds(
                    target.as_ref().map(|(_, kind, _, _)| kind.clone()),
                    target.as_ref().is_some_and(|(_, _, has_mask, _)| *has_mask),
                    mask_focus.is_some(),
                );
                // The rail keeps its own active kind (radio); a fallback
                // switch reads back through `rail.active()` next body.
                let _ = self.properties_rail.set_applicable(&kinds);
                let set_name = crumb_set_name.unwrap_or_else(|| tr("ctx-rail.texture-set"));
                let mut crumb = vec![set_name];
                if let Some((_, _, _, name)) = &target {
                    crumb.push(name.clone());
                }
                if let Some(name) = mask_name {
                    crumb.push(name);
                }
                let tips_raw = [
                    tr("ctx-rail.brush"),
                    tr("ctx-rail.layer"),
                    tr("ctx-rail.fill"),
                    tr("ctx-rail.vector"),
                    tr("ctx-rail.mask"),
                    tr("ctx-rail.texture-set"),
                ];
                let hint = tr("ctx-rail.search-hint");
                let rail_ctx = umber_gui::ContextRailCtx {
                    atlas: self.icons,
                    tooltips: [
                        &tips_raw[0],
                        &tips_raw[1],
                        &tips_raw[2],
                        &tips_raw[3],
                        &tips_raw[4],
                        &tips_raw[5],
                    ],
                    breadcrumb: &crumb,
                    search_hint: &hint,
                };
                // The body reads the kind the rail held BEFORE this
                // frame's clicks: the closure's captures are fixed at
                // construction, and `rail_ui` runs inside the widget
                // after them (a same-frame re-read is a shared-borrow
                // conflict). A click switches the body next frame — the
                // rail's own highlight still lands this frame.
                let kind = self.properties_rail.active();
                let body_kind = kind;
                // The search's vocabulary: the same kind's row labels,
                // re-registered every frame (an unchanged list keeps the
                // current hit; a switch restarts at the new list's first).
                self.properties_rail
                    .set_labels(properties_row_labels(body_kind));
                let target_id = target.as_ref().map(|(id, _, _, _)| *id);
                let (_, ()) = self
                    .properties_rail
                    .ui(ui, &rail_ctx, |ui, _| match body_kind {
                        umber_gui::ContextKind::Brush => {
                            self.brush.show(ui, self.paint.as_deref_mut());
                        }
                        umber_gui::ContextKind::Layer => {
                            if let Some(id) = target_id {
                                document::layer_properties_row(ui, self.doc, id);
                            }
                        }
                        umber_gui::ContextKind::Fill => {
                            // One collapsible row per fill layer (projection
                            // picker + v1 source editor) plus the
                            // polygon-fill tool rows; edits run through
                            // Document as undoable, journaled SetFill ops.
                            fill_layer::fill_section_ui(
                                ui,
                                self.doc,
                                self.mesh,
                                &mut *self.polygon_fill,
                                &self
                                    .mesh_import
                                    .session_set
                                    .channels
                                    .iter()
                                    .map(|c| c.name.clone())
                                    .collect::<Vec<String>>(),
                            );
                            // The paint-path tool rows (editable polyline →
                            // replayed stroke / closed-path fill through the
                            // paint session).
                            path_tool::path_tool_rows(
                                ui,
                                self.paint.as_deref_mut(),
                                &mut *self.path_tool,
                            );
                        }
                        umber_gui::ContextKind::Vector => {
                            // K4: fill/stroke/closure edits ride K3's SetVector
                            // command, journal, adoption, and raster refresh.
                            if let Some(outcome) = vector_panel::vector_section_ui(ui, self.doc) {
                                let notice = match &outcome {
                                    vector_panel::VectorPanelOutcome::ExportSaved(path) => {
                                        crate::i18n::tr_args(
                                            "vector.export-saved",
                                            [(
                                                "path",
                                                fluent::FluentValue::from(
                                                    path.display().to_string(),
                                                ),
                                            )],
                                        )
                                    }
                                    vector_panel::VectorPanelOutcome::ExportFailed(error) => {
                                        crate::i18n::tr_args(
                                            "vector.export-failed",
                                            [("error", fluent::FluentValue::from(error))],
                                        )
                                    }
                                    vector_panel::VectorPanelOutcome::Imported(ids) => {
                                        if ids.len() == 1 {
                                            crate::i18n::tr_args(
                                                "vector.imported",
                                                [("id", fluent::FluentValue::from(ids[0]))],
                                            )
                                        } else {
                                            crate::i18n::tr_args(
                                                "vector.imported-many",
                                                [("count", fluent::FluentValue::from(ids.len()))],
                                            )
                                        }
                                    }
                                    vector_panel::VectorPanelOutcome::ImportFailed(error) => {
                                        crate::i18n::tr_args(
                                            "vector.import-failed",
                                            [("error", fluent::FluentValue::from(error))],
                                        )
                                    }
                                };
                                if let vector_panel::VectorPanelOutcome::Imported(ids) = outcome {
                                    if let Some(id) = ids.last().copied() {
                                        self.layer_gestures.selection.set_single(id);
                                        if let Some(paint) = self.paint.as_deref_mut() {
                                            paint.set_active_target(
                                                paint_state::PlaneOwner::Layer(id),
                                            );
                                        }
                                    }
                                }
                                self.pick_notices.push(notice);
                            }
                        }
                        umber_gui::ContextKind::Mask => {
                            if let Some(paint) = self.paint.as_deref_mut() {
                                document::layer_mask_ui(ui, self.doc, paint);
                            }
                        }
                        umber_gui::ContextKind::TextureSet => {
                            // A channel add/remove/rename edits the session
                            // set's declaration: the document is unsaved.
                            if texture_sets_panel_ui(
                                ui,
                                self.paint.as_deref_mut(),
                                Some(&mut *self.stencil),
                                &mut self.mesh_import.session_set,
                                self.pending_resize,
                            ) {
                                self.doc.dirty = true;
                            }
                            // The document follows the paint session's
                            // active set (C2-9): the Layers panel, undo and
                            // History then act on that set's own stack.
                            if let Some(paint) = self.paint.as_deref() {
                                let active = paint.active_set().to_string();
                                // (The first activation adopts the current
                                // stack: see `Document::activate_set`.)
                                if !active.is_empty() && self.doc.active_set() != active {
                                    self.doc.activate_set(&active);
                                    // Its channel list follows (C2-9
                                    // stage 4).
                                    self.mesh_import
                                        .switch_set(&active, self.parked_texture_sets);
                                }
                            }
                        }
                    });
                // (The outcome's flags are consumed states: switched is
                // the rail's own next-frame active, the search flags are
                // informational — the row-label registry is the named
                // follow-up, see the module docs.)
            }
            Panel::Assets => {
                // R-C1's library browser: the searchable face over the
                // three existing libraries (the brief's discoverability
                // layer). The import sections stay below.
                let selected = self.layer_gestures.selection.primary();
                let outcome = assets_panel::library_ui(
                    ui,
                    self.assets,
                    self.brush,
                    selected,
                    preferences::assets_search_path().as_deref(),
                    preferences::assets_saved_searches_path().as_deref(),
                );
                if let Some(name) = outcome.brush {
                    if !self.brush.select_preset_by_name(&name) {
                        log::warn!("assets: brush '{name}' left the shelf (a stale row)");
                    }
                }
                if let Some(material) = &outcome.material {
                    // The shelf's own three-step: apply, bind the
                    // generators to the newest bakes, select the top.
                    // Shared with the drag-to-stack drop.
                    self.apply_library_material(material);
                }
                if let Some((target, mask)) = &outcome.mask {
                    // The Layers panel's own mask path: the journal binds
                    // the mask to the layer by name, THEN the shared compose
                    // flow publishes the pixels (the extraction both arms
                    // call).
                    self.doc.run(umber_core::layers::LayerCommand::attach_mask(
                        *target,
                        mask.name.clone(),
                    ));
                    if let Some(paint) = self.paint.as_deref_mut() {
                        compose_mask_flow(paint, self.doc, self.bakes, *target, mask);
                    }
                }
                if let Some(path) = &outcome.env {
                    // K1: the env-map row forwards the click; the shell
                    // applies it after the dock through the exact File▸Load
                    // Environment… path (`apply_env_file`).
                    self.env_loads.push(path.clone());
                }
                if let Some(path) = &outcome.filter {
                    // The filter row forwards the click with the active
                    // layer; the shell applies it after the dock (the
                    // env_loads rail's pattern) as ONE undo step.
                    if let Some(target) = selected {
                        self.filter_loads.push((path.clone(), target));
                    } else {
                        log::warn!(
                            "assets: filter '{}' clicked with no active layer",
                            path.display()
                        );
                    }
                }
                if let Some(path) = &outcome.mesh {
                    // The mesh row is applied by the app after the dock through
                    // the exact existing import transaction.
                    self.mesh_loads.push(path.clone());
                }
                // The import dialog (the R-C1 brief: the three import
                // sections MOVE out of the tab body into one Import…
                // window).
                ui.separator();
                if ui.button(tr("assets.import")).clicked() {
                    self.assets.import_open = true;
                }
                egui::Window::new(tr("assets.import-title"))
                    .open(&mut self.assets.import_open)
                    .collapsible(false)
                    .show(ui.ctx(), |ui| {
                        self.mesh_import.show(
                            ui,
                            self.doc,
                            self.store,
                            mesh_map_import::read_pending_from_disk,
                        );
                        ui.separator();
                        psd_import::show_section(ui, self.psd_import, self.doc);
                        ui.separator();
                        spp_import::show_section(ui, self.spp_import);
                    });
            }
            Panel::History => {
                // The pi review's LOW: a graph command queued earlier in
                // this frame's dock pass (the Graph panel drew first) must
                // reach the timeline before the Undo/Redo buttons decide —
                // drain here, in the viewer, the one place both journals
                // are in hand. The frame-top drain already ran; this take
                // is the between-panels remainder.
                let epoch = self.graph.graph_epoch();
                let commits = self.graph.take_graph_commits();
                history_panel::apply_graph_commits(self.doc, epoch, commits);
                // L6: the graph journal is the timeline's third arm. The
                // viewer may name the panel directly (bin-side), so the
                // dyn bridge is built here, at the one call site that has
                // all three journals in hand.
                history_panel::history_ui_with_graph(
                    ui,
                    self.doc,
                    self.paint.as_deref_mut(),
                    Some(&mut *self.graph as &mut dyn history_panel::GraphJournal),
                    self.thumbnails,
                );
                // Single-step stroke buttons below the session log: the
                // log's stroke rows above jump whole depths on the same
                // journal; these step one entry at a time.
                if let Some(paint) = self.paint.as_deref_mut() {
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(tr("history.strokes"));
                        let undo = egui::Button::new(tr("history.undo-stroke"));
                        if ui.add_enabled(paint.can_undo_stroke(), undo).clicked() {
                            paint.undo_stroke();
                        }
                        let redo = egui::Button::new(tr("history.redo-stroke"));
                        if ui.add_enabled(paint.can_redo_stroke(), redo).clicked() {
                            paint.redo_stroke();
                        }
                    });
                }
            }
            Panel::TextureSets => {
                // A channel add/remove/rename edits the session set's
                // declaration: the document is unsaved.
                if texture_sets_panel_ui(
                    ui,
                    self.paint.as_deref_mut(),
                    Some(&mut *self.stencil),
                    &mut self.mesh_import.session_set,
                    self.pending_resize,
                ) {
                    self.doc.dirty = true;
                }
                // The document follows the paint session's active set
                // (C2-9): the Layers panel, undo and History then act on
                // that set's own stack.
                if let Some(paint) = self.paint.as_deref() {
                    let active = paint.active_set().to_string();
                    // (The first activation adopts the current stack: see
                    // `Document::activate_set`.)
                    if !active.is_empty() && self.doc.active_set() != active {
                        self.doc.activate_set(&active);
                        // Its channel list follows (C2-9 stage 4).
                        self.mesh_import
                            .switch_set(&active, self.parked_texture_sets);
                    }
                }
            }
            Panel::Bakes => {
                let ctx = BakesContext {
                    gpu: Some(self.gpu),
                    mesh: self.mesh,
                    mesh_path: self.mesh_path,
                };
                self.bakes.show(ui, ctx);
                if self.bakes.take_open_mesh_request() {
                    self.home_actions
                        .push(crate::empty_state::HomeCardAction::OpenMesh);
                }
            }
            Panel::Export => {
                let ctx = ExportContext {
                    gpu: Some(self.gpu),
                    mesh: self.mesh,
                    mesh_path: self.mesh_path,
                    // Shared reborrow (not `take()`): the Export panel
                    // reads the live target for the painted bridge while
                    // the center views keep staging strokes into it.
                    paint: self.paint.as_deref(),
                    doc: Some(&mut *self.doc),
                    graph: Some(&*self.graph),
                    baked_normal: self.bakes.baked_normal(),
                };
                self.export.show(ui, ctx);
                if self.export.take_open_mesh_request() {
                    self.home_actions
                        .push(crate::empty_state::HomeCardAction::OpenMesh);
                }
                // The button's click runs here, with `&mut` paint: flush the
                // pending composites first (a fill added this frame would
                // otherwise export stale), then the same path export.run
                // takes (commands.rs run_export).
                if self.export.take_run_request() {
                    if let Some(paint) = self.paint.as_deref_mut() {
                        paint.flush_for_export();
                    }
                    let ctx = ExportContext {
                        gpu: Some(self.gpu),
                        mesh: self.mesh,
                        mesh_path: self.mesh_path,
                        paint: self.paint.as_deref(),
                        doc: Some(&mut *self.doc),
                        graph: Some(&*self.graph),
                        baked_normal: self.bakes.baked_normal(),
                    };
                    self.export.run_requested_export(ctx);
                }
            }
            Panel::Graph => {
                // The anchor picker binds within the active texture set:
                // refresh the panel's layer list from the document every
                // frame (v1 holds one set's stack, so the list IS the set).
                let layers: Vec<(u64, String)> = self
                    .doc
                    .layers()
                    .iter()
                    .map(|l| (l.id, l.name.clone()))
                    .collect();
                self.graph.set_anchor_layers(layers);
                self.graph.show(ui);
                self.graph.show_material_section(ui, self.material_defs);
            }
            Panel::Display => {
                // Scrolls: the postfx section grows one group per effect.
                egui::ScrollArea::vertical().show(ui, |ui| {
                    display_panel::show(
                        ui,
                        self.display,
                        self.display_lut_state,
                        #[cfg(feature = "ocio")]
                        self.ocio_state,
                    );
                    ui.separator();
                    display_panel::hdr_row(ui, self.hdr_mode, &self.gpu.hdr_probe);
                    ui.separator();
                    // The stencil section: loads, toggles, Resets,
                    // re-stages the label bytes, and hands the RAW gate
                    // to umber-paint's hook (`stencil`).
                    stencil::panel_section(ui, self.stencil, self.paint.as_deref_mut());
                    ui.separator();
                    // The decal projector (projection-fill row 281): Load
                    // adopts + arms, Arm toggles (re-freezing), Apply
                    // writes through the frozen camera.
                    projection_section(
                        ui,
                        ProjectionSectionCtx {
                            projection: &mut *self.projection,
                            view_rect: *self.projection_view_rect,
                            viewport: &mut *self.viewport,
                            mesh: self.mesh,
                            paint: self.paint.as_deref_mut(),
                        },
                    );
                    ui.separator();
                    // The view mode decides whether an active chain is
                    // live or bypassed (data modes) — the status line.
                    let mode = self.viewport.view_mode();
                    postfx_panel::show(ui, self.postfx, self.postfx_panel, mode);
                });
            }
        }
    }
}

/// What the Display panel's projection section reads and edits (one
/// struct: the section needs six inputs and the borrow split is clearer
/// spelled out at the call site).
struct ProjectionSectionCtx<'a> {
    projection: &'a mut projection::ProjectionState,
    /// The rect the viewport last drew in (`None` before its first frame).
    view_rect: Option<egui::Rect>,
    viewport: &'a mut Viewport,
    mesh: Option<&'a umber_mesh::MeshData>,
    paint: Option<&'a mut paint_state::PaintState>,
}

/// The `view` a freshly loaded projection fits to (`[width, height]`).
///
/// Judgment call (row 281): the brief said "the active tile dims, mirroring
/// the stencil", but a projection's transform lives in VIEWPORT-LOCAL px
/// (`projection.rs` module docs: the S-chords, `overlay_quad` and the
/// raster through the frozen rect all read that space), so the viewport
/// rect's size wins when the viewport has drawn. Without it the stencil's
/// rule applies: the active tile's dims, else the image's own dims
/// (scale 1), else zero.
fn projection_fit_view(
    view_rect: Option<[f32; 2]>,
    tile_dims: Option<(u32, u32)>,
    image_dims: Option<(u32, u32)>,
) -> [f32; 2] {
    match (view_rect, tile_dims, image_dims) {
        (Some(view), _, _) => view,
        (None, Some((w, h)), _) | (None, None, Some((w, h))) => [w as f32, h as f32],
        (None, None, None) => [0.0, 0.0],
    }
}

/// The Display panel's projection section (projection-fill row 281, the
/// last v1 row of `docs/specs/projection-fill-plan.md`): draws
/// [`display_panel::projection_rows`] over the session's
/// [`projection::ProjectionState`] and acts on its response. With this
/// the decal projector is usable end to end: Load adopts the image and
/// ARMS (freezing the viewport's live camera + rect), the S-chords place
/// it on the viewport (row 280), Apply rasterizes through the FROZEN
/// placement and writes into the ordinary paint layers, stencil-gated
/// (row 279's `PaintState::apply_projection`).
///
/// Judgment calls: Arm without a known viewport rect (the viewport tab
/// has not drawn yet) stays unarmed and logs, because a frozen placement
/// needs a rect; a refused load keeps the previous image and does not
/// re-arm; Apply passes the frozen rect as the "live" rect argument
/// (`Viewport::apply_projection` ignores it by design). Follow camera
/// (R-A2 v2b, row 288): the checkbox writes `state.follow_camera`
/// through the row; Apply then passes the LIVE view rect (the viewport
/// supplies its live camera), and flipping follow OFF while armed
/// re-arms so a placement is frozen again (else Apply would refuse an
/// armed state with no freeze). Flipping it ON while armed keeps the old
/// freeze (unused while following; harmless).
fn projection_section(ui: &mut Ui, ctx: ProjectionSectionCtx<'_>) {
    let ProjectionSectionCtx {
        projection: state,
        view_rect,
        viewport,
        mesh,
        paint,
    } = ctx;
    let mut opacity = state.opacity;
    let followed = state.follow_camera;
    let response = display_panel::projection_rows(
        ui,
        display_panel::ProjectionRow {
            path: state.path.as_deref(),
            load_error: state.load_error.as_deref(),
            has_image: state.image.is_some(),
            armed: state.armed,
            opacity: &mut opacity,
            tiling: &mut state.tiling,
            follow_camera: &mut state.follow_camera,
            cull_backfaces: &mut state.cull_backfaces,
            occlusion: &mut state.occlusion,
        },
    );
    if let Some(v) = response.opacity {
        state.opacity = v;
    }
    // Follow flipped OFF while armed (row 288): the follow arm froze
    // nothing, so re-arm to freeze the live view and keep Apply valid.
    if followed && !state.follow_camera && state.armed && !response.toggled_arm {
        arm_projection(state, viewport, view_rect);
    }
    if let Some(path) = response.picked {
        // The cap: the module's own constant, the same 2048² as
        // `umber_core::svg::DEFAULT_SVG_RASTER_PIXELS` but already `u32`.
        let cap = projection::DEFAULT_MAX_PROJECTION_PIXELS;
        let result = projection::load_image_rgba8(&path, cap);
        let tile_dims = paint
            .as_deref()
            .map(|p| p.quick_mask_for_tile(p.active_tile()).dimensions());
        let image_dims = result.as_ref().ok().map(|i| (i.width(), i.height()));
        let view = projection_fit_view(
            view_rect.map(|r| [r.width(), r.height()]),
            tile_dims,
            image_dims,
        );
        let loaded = result.is_ok();
        state.adopt(path, result, view);
        if loaded {
            arm_projection(state, viewport, view_rect);
        }
    }
    if response.toggled_arm {
        if state.armed {
            state.disarm();
        } else {
            arm_projection(state, viewport, view_rect);
        }
    }
    if response.apply {
        // Follow camera (row 288) projects through the LIVE view rect;
        // the frozen path passes its frozen rect (ignored by design).
        let apply_rect = if state.follow_camera {
            view_rect
        } else {
            state.frozen.map(|f| f.rect)
        };
        match (mesh, paint, apply_rect) {
            (Some(mesh), Some(paint), Some(rect)) => {
                if !viewport.apply_projection(rect, mesh, paint, state) {
                    log::info!("projection: Apply wrote nothing (refused or no texel changed)");
                }
            }
            _ => log::warn!("projection: Apply needs a mesh, a paint session and an armed view"),
        }
    }
}

/// Arms `state` with the viewport's LIVE camera and `view_rect` (the
/// frozen placement; re-arming re-freezes). Without a rect (the viewport
/// tab has not drawn yet) it stays unarmed and logs.
fn arm_projection(
    state: &mut projection::ProjectionState,
    viewport: &Viewport,
    view_rect: Option<egui::Rect>,
) {
    match view_rect {
        Some(rect) => state.arm(viewport.camera(), rect),
        None => log::warn!("projection: the viewport has not drawn yet; Arm needs its rect"),
    }
}

/// The last-observed material sizing: the set's size plus every set
/// channel's size (the re-dirty trigger for channel-override resizes —
/// `MaterialLayerState` tracks the set size but not per-channel
/// overrides, so this snapshot is what a resize compares against).
type MaterialSizesSnapshot = ((u32, u32), Vec<(String, (u32, u32))>);

/// Shared application state (grows per wave).
#[derive(Default)]
pub struct AppState {
    pub mesh: Option<umber_mesh::MeshData>,
    /// The loaded mesh's part map (R-B2 K4): the side table
    /// `umber_mesh::load_with_parts` returns beside the mesh; feeds the
    /// Layers panel's geometry section and the viewport's hide-excluded
    /// seam. `None` until a mesh loads.
    pub mesh_parts: Option<umber_mesh::MeshParts>,
    pub mesh_path: Option<PathBuf>,
    pub viewport: Viewport,
    pub uv_view: UvView,
    /// The paint session; `None` when the device lacks the storage-texture
    /// feature (constructed in `UmberApp::new`, falls back to view-only).
    pub paint: Option<paint_state::PaintState>,
    /// The open document: layers + undo journal.
    pub doc: document::Document,
    /// Whole-layer smart-filter applies (the Assets panel's Filters
    /// category), one undo step each — the stroke journal cannot carry a
    /// plane publish, so the shell keeps its own plane-op stack here and
    /// the Undo/Redo arms interleave it via the history row's op id.
    pub filter_undos: filter_apply::FilterUndoStack,
    /// The quick-mask undo stack (razul-quickmask-undo, 2026-11-18): one
    /// step per mask-mode stroke and per ID-mask click, interleaved with the
    /// journals by op id like `filter_undos`.
    pub mask_undos: quick_mask_undo::QuickMaskUndoStack,
    /// The polygon-fill lasso tool: the armed click-path capture feeding
    /// pixel masks into fill layers (session state, never serialized).
    pub polygon_fill: fill_layer::PolygonFillTool,
    /// The fill layers' evaluation caches + the panel's dirty queue.
    pub fill_states: fill_layer::FillLayerStates,
    /// Live vector layers' raster caches and dirty queue (K2).
    pub vector_states: fill_layer::VectorLayerStates,
    /// The dynamic-material live eval states beside the document (the
    /// `fill_states` precedent): one state per live material layer plus the
    /// dirty queue the frame's refresh drain consumes (Kill B).
    pub material_states: material_layer::MaterialLayerStates,
    /// Embedded material definitions (`material_id` → definition `.mtlx`):
    /// the session copy of `ProjectModel::material_defs_mtlx` — restored on
    /// open, committed on save, extended by the Graph panel's "Save as
    /// material". A copy store (the design's non-goal 3): later
    /// source-graph edits never propagate into saved definitions.
    pub material_defs: std::collections::BTreeMap<String, String>,
    /// The last failed-refresh message per material layer (the Layers
    /// panel's error-badge source; pruned against live layers every drain).
    pub material_badges: std::collections::HashMap<u64, String>,
    /// The last material drain's one-line summary for the Layers panel
    /// (`None` = nothing to report — the status line stays quiet).
    pub material_status: Option<String>,
    /// The channel-size census the last material adoption saw: the active
    /// set's size plus every set channel's size. `MaterialLayerState` tracks
    /// the set size but not per-channel overrides, so a channel-override
    /// resize would otherwise never re-dirty (the design's "size changed
    /// invalidates the caches").
    pub material_sizes: Option<MaterialSizesSnapshot>,
    /// The Base pseudo-row's composite visibility (stage 4's toggle):
    /// session state, never in the layer JSON, never journaled. Rides
    /// every composite snapshot; shown whenever the stack is non-empty
    /// or Base holds planes.
    pub base_visible: bool,
    /// Layer thumbnails, content-keyed (g2-layer-thumbnails).
    pub thumbnails: thumbnails::Thumbnails,
    /// The Layers panel's gesture state (g2-layer-gestures): the
    /// multi-selection, the mask solo and the pending ✕ confirm. Session
    /// state keyed by layer id, so it dies with its document.
    pub layer_gestures: layers_panel::gestures::GestureState,
    /// The geometry-mask session clipboard (R-B2 K4): the Layers panel's
    /// Copy/Paste; never persisted (the `BakeSync` clipboard precedent).
    pub geometry_clipboard: Option<umber_core::layers::GeometryMask>,
    /// A texture-set resize armed by the size combo (confirm first).
    pub pending_resize: Option<PendingResize>,
    /// Dormant fill/material layers (§6.3 [B2, M11]): their pre-v2 result
    /// lives in the Base paint, so they seed CLEAN and never re-evaluate
    /// until an explicit edit. Survives save/reopen via `# dormant <id>`
    /// manifest lines while untouched.
    pub dormant: std::collections::HashSet<u64>,
    /// The last frame's composite snapshot (the retire census + `Full`
    /// diff baseline, §4.2/§5.4).
    pub prev_snapshot: Option<paint_state::CompositeSnapshot>,
    /// The Assets panel's library-browser state (R-C1: the search
    /// field; the lists cache in egui memory, the smart shelf's own
    /// precedent).
    pub assets_panel: assets_panel::AssetsPanel,
    /// Fill layers blocked by the plane budget: layer id → badge line
    /// (the Layers rows render these — fills have no `material_badges`
    /// slot).
    pub fill_badges: std::collections::HashMap<u64, String>,
    /// Import-created layers whose plane publish was refused: layer id →
    /// badge line (the layer still exists, empty — §5.6).
    pub import_badges: std::collections::HashMap<u64, String>,
    /// The paint-path tool: the editable polyline replayed as
    /// paint/erase/smudge strokes (session state, never serialized).
    pub path_tool: path_tool::PaintPathTool,
    /// The active vector layer's document-backed edit session (K3).
    pub vector_edit: vector_edit::VectorEditTool,
    /// g7-polish-batch: the held-key temp-tool state (hold E = erase
    /// while held, restore on release; Space = pan hold the viewport
    /// will read). Fed by [`toolbar::poll_temp_keys`] every frame.
    pub temp_tools: toolbar::TempTools,
    /// The bakes panel: mesh-map bake settings + last-bake status.
    pub bakes: BakesPanel,
    /// Whether a bake was in flight last frame (to detect completion).
    pub prev_baking: bool,
    /// The export dialog: preset choice, output dir + last-export status.
    pub export: ExportDialog,
    /// The node-graph panel: procedural graph + cached eval (wave-5).
    pub graph: GraphPanel,
    /// The viewer chain (Display panel; saved in the project). Reaches
    /// the viewport + UV view through the GPU display LUT.
    pub display: umber_color::DisplaySettings,
    /// Whether the device display LUT matches `display` (starts dirty;
    /// the frame loop rebuilds + uploads).
    pub display_lut: display_panel::DisplayLutState,
    /// The OCIO section's session state (the `ocio` feature): the held
    /// config + the adopted processor. Never serialized — the selection
    /// saves in `display` (DisplaySettings::ocio) and this rebuilds on
    /// load. Absent in no-ocio builds (a zero-sized field compiles the
    /// same call sites with the feature off).
    #[cfg(feature = "ocio")]
    pub ocio_state: display_panel::OcioSectionState,
    /// The post-effects chain (§7:84; Display panel's postfx section).
    /// Live in the viewport whenever an effect is enabled (see
    /// `umber_gpu::postfx_viewport`); saved in the project through the
    /// `postfx` settings carry (only the panel's add-pick + drag state
    /// stays session-only — see `postfx_panel::PostFxPanel`).
    pub postfx: umber_gpu::postfx::PostChain,
    /// The postfx section's UI state (never serialized).
    pub postfx_panel: postfx_panel::PostFxPanel,
    /// The session stencil (stencil-engine design step 2): image,
    /// transform, gating flag, overlay opacity and the staged gate.
    /// Session state, never serialized.
    pub stencil: stencil::StencilState,
    /// The session decal projector (projection-fill row 281): image,
    /// placement, opacity, arm + the frozen camera. Session state, never
    /// serialized (like the stencil).
    pub projection: projection::ProjectionState,
    /// The rect the viewport last drew in (the projection's Arm freezes
    /// it). Session-only; `None` until the viewport tab first draws.
    pub projection_view_rect: Option<egui::Rect>,
    /// Mesh-map import by naming convention (§7 P1 row): the folder-scan
    /// routing + unmatched report + session texture set (channels ensured
    /// on apply). Owns the session set so imported user channels survive
    /// until the next save (see `mesh_map_import`).
    pub mesh_import: mesh_map_import::MeshMapImportState,
    /// Every inactive texture set's channel list (C2-9 stage 4): the
    /// import session holds the active set; these wait for their switch.
    pub parked_texture_sets: std::collections::BTreeMap<String, umber_core::TextureSet>,
    /// PSD flatten-import (requirements §7 row 101, the designed-deferred
    /// clause now built): drop-scan + import state mirroring the mesh-map
    /// shape (composite-first; the honest rasterizer fallback reports
    /// every deviation). The panel section lives in the Assets tab.
    pub psd_import: psd_import::PsdImportState,
    /// The Ctrl+LMB flow chord's alpha, drained after the dock and
    /// adopted into the active preset at the brush sync.
    pub pending_flow_alpha: Option<f32>,
    pub pending_stamp_angle: Option<f32>,
    /// The .spp import state (ruling 1: import-only; the reader crate's
    /// report is the artifact this presents).
    pub spp_import: spp_import::SppImportState,
    /// The project directory of the last Save/Open (`None` for a
    /// never-saved document — the import Apply path and the autosave
    /// journal both wait for it).
    pub project_dir: Option<PathBuf>,
    /// The tablet poller (Linux XI2 when the `xi2` feature is compiled
    /// in, Touch fallback otherwise): drained once per frame before the
    /// viewport's paint arm reads, so stylus pressure wins over Touch.
    /// Opens its stream on construction; headless/CI degrades to `None`
    /// (no stream) by design — see `stylus_input`.
    pub stylus: stylus_input::StylusPoller,
}

impl AppState {
    /// Resets the document-scoped state for File > New (the headless half
    /// of [`UmberApp::new_project`], which adds the paint-session rebuild
    /// that needs the GPU): a fresh document (fresh stack + fresh undo
    /// journal + detached autosave journal — the same outcome as
    /// [`document::Document::load_stack`] minus the load), defaulted
    /// import session states, identity display settings with a dirty LUT
    /// flag (the frame loop rebuilds + uploads), the identity postfx
    /// chain ([`umber_gpu::postfx::PostChain::new`]), fresh (empty) material
    /// states/definitions/badges/status/size census (document-scoped — a new
    /// document carries no materials), and no project directory (unsaved).
    ///
    /// Deliberately NOT reset: the loaded mesh + viewport (mesh buffers
    /// have no unload path; clearing the handle alone would leave a ghost
    /// on screen), the viewport environment (a studio asset, not document
    /// state — [`Viewport::set_environment`](viewport::Viewport::set_environment)
    /// is never called here), the graph panel (its plugin paths load at
    /// construction), and the fill/path/bake/export panel states
    /// (session-scoped caches keyed by layer id sit unused once their
    /// layers are gone — the same shape as deleting a layer today). The
    /// dirty-document confirm is the named follow-up: the repo has no
    /// modal pattern (the only `egui::Window` is the Perf HUD), and a
    /// half-modal would be worse than none.
    pub fn reset_for_new(&mut self) {
        self.doc = document::Document::default();
        // A resize armed against the old document must not fire on the new.
        self.pending_resize = None;
        self.mesh_import = mesh_map_import::MeshMapImportState::default();
        self.parked_texture_sets.clear();
        self.psd_import = psd_import::PsdImportState::default();
        self.pending_flow_alpha = None;
        self.pending_stamp_angle = None;
        self.spp_import = spp_import::SppImportState::default();
        self.display = umber_color::DisplaySettings::default();
        self.display_lut.mark_display_lut_dirty();
        self.postfx = umber_gpu::postfx::PostChain::new();
        self.project_dir = None;
        self.material_states = material_layer::MaterialLayerStates::default();
        self.material_defs = std::collections::BTreeMap::new();
        self.material_badges = std::collections::HashMap::new();
        self.material_status = None;
        self.material_sizes = None;
        // §6.3 [M10]: fill states are session state keyed by layer id —
        // without this reset document B's Fill 3 inherits document A's
        // Fill 3 state (§8 T30).
        self.fill_states = fill_layer::FillLayerStates::default();
        self.vector_states = fill_layer::VectorLayerStates::default();
        self.vector_edit.clear();
        // Stage-4 session pixel state: Base shows again, dormancy and
        // badges die with their document, and the snapshot baseline
        // restarts (the next frame diffs against nothing).
        self.base_visible = true;
        self.dormant.clear();
        // Layer ids restart per document: a selection or solo must not
        // alias document B's layer that reuses an id.
        self.layer_gestures = layers_panel::gestures::GestureState::default();
        self.prev_snapshot = None;
        self.fill_badges.clear();
        self.import_badges.clear();
        // §6.3's session lifecycle: layer ids restart at 0 per document,
        // so layer-owned pixel state must not outlive its document. (The
        // File > New path rebuilds the paint session wholesale right
        // after; this covers every other reset caller.)
        if let Some(paint) = self.paint.as_mut() {
            paint.clear_layer_planes();
        }
    }
}

/// Publishes one applied mesh-map import into its layer's own plane
/// (§5.6): decodes the PNG (the source path when the scan saw the
/// filesystem, else the stored asset bytes through a temp file),
/// converts straight → premultiplied, and publishes
/// `(Layer(layer_id), tile, channel)`.
///
/// A size mismatch against the plane's `tile_channel_size` is refused
/// loudly (warn log + row badge — the layer still exists, exactly like
/// the sidecar load's loud skip); a plane-budget refusal badges the
/// same way; an undecodable file badges too (imports store raw bytes —
/// only PNG decodes). Import never moves an existing selection.
fn publish_import_plane(
    paint: &mut paint_state::PaintState,
    store: Option<&umber_core::AssetStore>,
    badges: &mut std::collections::HashMap<u64, String>,
    applied: &mesh_map_import::ImportApplied,
) {
    use paint_state::{PaintRefusal, PlaneOwner};
    let id = applied.layer_id;
    let refuse = |badges: &mut std::collections::HashMap<u64, String>, key: &str| {
        badges.insert(id, crate::i18n::tr(key));
    };
    // The PNG bytes: the source path decodes directly; bytes-only
    // fixtures (drops carrying bytes, tests) round-trip through a temp
    // file (`read_png_rgba8` is path-based — `umber-app` carries no
    // direct PNG decoder, and adding one is a dependency change outside
    // this kill's surface).
    let decoded = match applied.source_path.as_ref() {
        Some(path) => umber_export::png::read_png_rgba8(path).map_err(|e| e.to_string()),
        None => (|| -> Result<(u32, u32, std::vec::Vec<u8>), String> {
            let store = store.ok_or_else(|| "no project store".to_string())?;
            let bytes = store.load(&applied.asset).map_err(|e| e.to_string())?;
            static IMPORT_TMP_SEQ: std::sync::atomic::AtomicU64 =
                std::sync::atomic::AtomicU64::new(0);
            let seq = IMPORT_TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let tmp =
                std::env::temp_dir().join(format!("umber-import-{}-{seq}.png", std::process::id()));
            std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
            let decoded = umber_export::png::read_png_rgba8(&tmp).map_err(|e| e.to_string())?;
            std::fs::remove_file(&tmp).ok();
            Ok(decoded)
        })(),
    };
    let Ok((width, height, rgba)) = decoded else {
        log::warn!("import: layer {id} PNG undecodable; leaving the layer empty");
        refuse(badges, "import.decode-failed");
        return;
    };
    // The reader yields GPU row order (output row 0 = the file's last
    // stored row): the plane's row order, no flip (unlike the sidecar
    // load, whose files store GPU order and flip back).
    let expected = paint.tile_channel_size(applied.tile, &applied.channel);
    if (width, height) != expected {
        let (ew, eh) = expected;
        log::warn!(
            "import: layer {id} is {width}x{height}, want {ew}x{eh}; leaving the layer empty"
        );
        badges.insert(id, crate::i18n::tr("import.size-mismatch"));
        return;
    }
    // C2-32: an ordinary colour PNG (e.g. `Body_baseColor.png`) stores
    // sRGB-encoded bytes; the planes are LINEAR (the picker and the
    // eyedropper linearize on the way in, export re-curves baseColor and
    // emissive), so publishing the bytes as-is curves them twice on
    // export (washed out) and renders too light in the viewport. Color
    // channels linearize BEFORE the premultiply — data channels (AO,
    // roughness, ...) are unit-range values, not encoded colour, and
    // pass through unchanged. `curvature_png_to_linear` is the shared
    // sRGB→linear curve (RGB only, alpha/coverage untouched).
    let mut rgba = rgba;
    if crate::mesh_map_import::channel_kind_for(&applied.channel) == umber_core::ChannelKind::Color
    {
        umber_paint::paint_state::curvature_png_to_linear(&mut rgba);
    }
    let plane = material_layer::straight_to_premultiplied(&rgba);
    match paint.publish_plane(
        PlaneOwner::Layer(id),
        applied.tile,
        &applied.channel,
        width,
        height,
        plane,
    ) {
        Ok(()) => {
            badges.remove(&id);
        }
        Err(PaintRefusal::PlaneBudget { bytes }) => {
            log::warn!("import: layer {id} plane budget refused ({bytes} bytes)");
            badges.insert(
                id,
                crate::i18n::tr_args(
                    "import.budget-refused",
                    [("bytes", fluent::FluentValue::from(bytes as i64))],
                ),
            );
        }
        Err(other) => {
            log::warn!("import: layer {id} publish refused ({other:?})");
            refuse(badges, "import.decode-failed");
        }
    }
}

/// The W-GUI-3 PSD binding: drains one queued [`psd_import::PsdPublish`]
/// — publishes the flattened import into the layer JUST created for it
/// (`apply_session_set`'s `doc.run(LayerCommand::add(..))`, the same
/// user step — undo removes layer + pixels together). The flat's OWN
/// w/h are passed (never recomputed — `publish_plane` drops on
/// mismatch, which the size gate here turns into the row badge so the
/// layer is left empty loudly, exactly like the mesh-map drain).
///
/// The curve: `publish_psd_pixels` linearizes (Photoshop gamma-space →
/// the linear planes, the C2-32 rule) and premultiplies, so the drain
/// carries no extra curve. Badges reuse the mesh-map import row keys —
/// the layer row treats both imports the same.
fn publish_psd_plane(
    paint: &mut paint_state::PaintState,
    badges: &mut std::collections::HashMap<u64, String>,
    applied: &psd_import::PsdPublish,
) {
    use paint_state::{PaintRefusal, PlaneOwner};
    let id = applied.layer_id;
    let expected =
        paint.tile_channel_size(psd_import::PSD_PUBLISH_TILE, psd_import::PSD_TARGET_CHANNEL);
    if (applied.flat.width, applied.flat.height) != expected {
        let (ew, eh) = expected;
        log::warn!(
            "psd import: layer {id} flat is {}x{}, want {ew}x{eh}; leaving the layer empty",
            applied.flat.width,
            applied.flat.height
        );
        badges.insert(id, crate::i18n::tr("import.size-mismatch"));
        return;
    }
    let rgba = psd_import::publish_psd_pixels(&applied.flat);
    match paint.publish_plane(
        PlaneOwner::Layer(id),
        psd_import::PSD_PUBLISH_TILE,
        psd_import::PSD_TARGET_CHANNEL,
        applied.flat.width,
        applied.flat.height,
        rgba,
    ) {
        Ok(()) => {
            badges.remove(&id);
        }
        Err(PaintRefusal::PlaneBudget { bytes }) => {
            log::warn!("psd import: layer {id} plane budget refused ({bytes} bytes)");
            badges.insert(
                id,
                crate::i18n::tr_args(
                    "import.budget-refused",
                    [("bytes", fluent::FluentValue::from(bytes as i64))],
                ),
            );
        }
        Err(other) => {
            log::warn!("psd import: layer {id} publish refused ({other:?})");
            badges.insert(id, crate::i18n::tr("import.decode-failed"));
        }
    }
}

/// Adapts the live paint session to the headless material seam
/// ([`material_layer::MaterialTileIo`], Kill A): sizes/tiles stay on the
/// session's channel-aware paths (non-side-effecting reads), publishes
/// land in the refreshed layer's OWN plane (premultiplied — never the
/// flattened target, so refreshes replace instead of compounding),
/// anchors resolve to the stack composited THROUGH the anchored layer
/// (stage 5's downward partial flatten, §5.3 — the CPU prefix over
/// `snapshot`, the same rows the frame's flush folds, so an anchor never
/// sees layers above it nor the material's own output), and mesh maps
/// are the Graph panel's flat placeholders
/// at the set size. The bake bridge exposes no live in-memory bakes yet,
/// so the placeholders mirror `graph_panel`'s private stand-ins (same
/// bytes: opaque white AO, tangent-space-up Normal); unknown map names
/// read as absent, so the eval fails loud — never a silent default.
struct PaintMaterialIo<'a> {
    paint: &'a mut paint_state::PaintState,
    set: String,
    live_layers: Vec<u64>,
    /// The stack's composite rows (built once per refresh pass from the
    /// document — the anchor prefix folds exactly what the flush will).
    snapshot: paint_state::CompositeSnapshot,
}

impl material_layer::MaterialTileIo for PaintMaterialIo<'_> {
    fn set_size(&self) -> (u32, u32) {
        self.paint.size_of_set(&self.set)
    }

    fn channel_size(&self, channel: &str) -> (u32, u32) {
        self.paint.size_of_channel(&self.set, channel)
    }

    /// The IO's OWN set's tiles (C2-9): with several sets, a material
    /// layer evaluates only onto its set's tiles, never another set's
    /// (there its planes would be invisible and still cost the budget).
    /// A single-set session's tiles are all of them, as before.
    fn tiles(&self) -> Vec<u16> {
        self.paint.tiles_of_set(&self.set)
    }

    fn publish_channel(
        &mut self,
        layer: u64,
        tile: u16,
        channel: &str,
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    ) -> Result<(), paint_state::PaintRefusal> {
        self.paint.publish_plane(
            paint_state::PlaneOwner::Layer(layer),
            tile,
            channel,
            width,
            height,
            rgba,
        )
    }

    fn anchor_image(
        &mut self,
        tile: u16,
        layer: u64,
        channel: &str,
    ) -> Option<(u32, u32, Vec<u8>)> {
        // A deleted source layer is an eval error (never a silent default);
        // a live one resolves to the prefix composite through it (§5.3).
        if !self.live_layers.contains(&layer) {
            return None;
        }
        self.paint
            .read_anchor_prefix(
                &self.snapshot,
                tile,
                channel,
                paint_state::PlaneOwner::Layer(layer),
            )
            .map(|buffer| (buffer.width, buffer.height, buffer.data))
    }

    fn mesh_map_image(&mut self, name: &str) -> Option<(u32, u32, Vec<u8>)> {
        let (width, height) = self.set_size();
        let texels = width as usize * height as usize;
        match name {
            "AO" => Some((width, height, vec![255u8; texels * 4])),
            "Normal" => {
                let mut bytes = Vec::with_capacity(texels * 4);
                for _ in 0..texels {
                    bytes.extend_from_slice(&[128, 128, 255, 255]);
                }
                Some((width, height, bytes))
            }
            _ => None,
        }
    }
}

/// A smart mask's anchor stages, read once per tile: `(layer name,
/// channel)` → the layer plane's `(w, h, rgba8)`, `None` when absent.
type AnchorReads = std::collections::HashMap<(String, String), Option<(u32, u32, Vec<u8>)>>;

/// The eframe app.
pub struct UmberApp {
    pub state: AppState,
    /// The toast stack (GUI plan G0 integration): user-facing failures
    /// that used to reach only the log (mesh / environment / project /
    /// export) post here too, so a failed action is never silent.
    notices: umber_gui::Notices,
    /// The command palette (GUI plan G3).
    palette: palette::Palette,
    /// Where the Shift+Space brush popup is open (U3), `None` = closed.
    brush_popup: Option<egui::Pos2>,
    /// The pointer position as of the last frame (the popup's anchor:
    /// `dispatch` runs without a `Ui`).
    last_pointer: Option<egui::Pos2>,
    /// Preferences (GUI plan G3): the values, whether the window is open,
    /// and its search query.
    prefs: preferences::Preferences,
    /// File ▸ Recent (GUI plan g5-menu-completion), persisted beside the
    /// locale preference.
    recent: recent::RecentProjects,
    prefs_open: bool,
    prefs_query: String,
    /// The Preferences ▸ Keymap page's capture / search / paste state
    /// (GUI plan g3-keymap-editor).
    keymap_editor: preferences::KeymapEditor,
    /// A property's "Assign Shortcut" menu click parks its action id in
    /// egui temp memory; the next frame starts capturing a binding for it
    /// (g4-property-context-menu's per-property shortcuts).
    prop_shortcut_capture: Option<&'static str>,
    /// A fired property shortcut: the owning panel opens and focuses the
    /// field (delivered after the panels draw, at the end of `ui`).
    prop_focus_request: Option<&'static str>,
    /// The Quick Setup window (g5-first-run): opens on the very first
    /// launch (no preferences file yet) and from Help.
    quick_setup: first_run::QuickSetup,
    /// Which landed Curvature bakes the paint session already loaded (the
    /// cavity mask's input).
    curvature_feed: CurvatureFeed,
    /// The style was installed on both OS-theme branches (once, first
    /// frame: `umber_gui::theme::apply`).
    style_installed: bool,
    /// The theme the installed style was built for (U4): a preference
    /// change or an OS appearance flip under Follow OS re-applies.
    applied_theme: Option<umber_gui::Theme>,
    /// The accent of the theme matrix the installed style was built for.
    applied_accent: Option<umber_gui::Accent>,
    /// Debug-only live theme reload (g0-style): `UMBER_THEME_FILE`, polled
    /// every 400 ms in `fn ui`.
    #[cfg(debug_assertions)]
    theme_file: Option<std::path::PathBuf>,
    #[cfg(debug_assertions)]
    theme_file_mtime: Option<std::time::SystemTime>,
    #[cfg(debug_assertions)]
    theme_last_poll: f64,
    dock: DockState<Panel>,
    /// Side columns folded into icon rails, and the open flyout (UI/UX
    /// U7, [`dock_rail`]). Saved unfolded: a folded panel is never lost.
    rails: dock_rail::Rails<Panel>,
    /// Width at which narrow-layout compaction last ran; a same-width
    /// manual unfold is not re-folded by the next frame.
    last_compact_width: Option<f32>,
    /// Each dock leaf's active panel at the last scroll-into-view pass
    /// (g5-tab-overflow): a change scrolls that leaf's strip once.
    tab_active_seen: std::collections::HashMap<NodePath, Panel>,
    gpu: GpuContext,
    /// File > New with unsaved work arms this; the confirm window
    /// (drawn in `ui` beside the Perf HUD) offers Save / Discard /
    /// Cancel. `None` = no confirmation pending. `Some(true)` = a
    /// discard was confirmed; `Some(false)` = the user asked to save
    /// first (the save dialog runs, then the reset).
    pending_new: Option<bool>,
    /// The quit guard (C2-1): the window's close was requested with
    /// unsaved edits. While set, the close is cancelled each frame and the
    /// Save / Discard / Cancel window shows.
    pending_quit: bool,
    /// The user chose to quit (Discard, or a successful Save): the next
    /// close request goes through.
    quit_confirmed: bool,
    /// The pixel autosave's timer (C2-3).
    autosave: recovery::AutosaveClock,
    /// A snapshot the previous run left, offered once at launch (C2-3).
    pending_recovery: Option<recovery::RecoveryMeta>,
    /// File ▸ Revert is asking to discard the unsaved edits.
    pending_revert: bool,
    /// Help ▸ About is open.
    about_open: bool,
    /// Help ▸ Keyboard shortcuts is open (G5 menu completion).
    shortcuts_open: bool,
    /// Hide UI / maximize (GUI plan g5-focus-modes).
    focus: shell_menu::FocusState,
    /// Named layouts (GUI plan g5-workspaces).
    workspaces: workspaces::Workspaces,
    /// A bare Tab arrived with nothing focused: `raw_input_hook` took it
    /// out of egui's input (where it would move keyboard focus) and the
    /// frame turns it into Hide UI.
    tab_hide_pending: bool,
    /// The device display LUT (created at startup on eframe's device;
    /// rewritten in place when `state.display_lut` is dirty). Handed to
    /// the viewport's mesh pass and the UV view's paint display.
    display_lut: umber_gpu::DisplayLut,
    brush_panel: BrushPanel,
    /// The Properties context rail (g2-properties-context, shell half):
    /// the active kind, the applicable per-target set, the property-row
    /// search. Session state (menu switching survives across panels).
    properties_rail: umber_gui::ContextRail,
    /// Whether the axis gizmo draws (View menu; GUI plan G1
    /// `g1-axis-gizmo`). Shell state synced into the viewport each
    /// frame, like the view toggles. On by default.
    show_gizmo: bool,
    /// Perf HUD toggle (View menu). `perf` feature only.
    #[cfg(feature = "perf")]
    show_perf_hud: bool,
    /// Previous frame's `egui::InputState::time`, for the HUD's frame-ms
    /// line (`perf` feature only).
    #[cfg(feature = "perf")]
    last_frame_time: Option<f64>,
    /// Cumulative `dabs_composited` at the previous frame, for the HUD's
    /// dab-throughput delta (`perf` feature only).
    #[cfg(feature = "perf")]
    last_dabs_composited: u64,
    /// The view toggles: wireframe (View menu / toolbar / W), ground grid
    /// (G), shading mode (V cycles lit ↔ unlit). Synced into the viewport
    /// each frame; off/off/Lit by default (off renders byte-identical to
    /// the mesh-only frame, Lit is today's render).
    view: toolbar::ViewToggles,
    /// The icon atlas the toolbar's tool strip draws from. Empty until
    /// the lucide raster step lands (see `toolbar`'s module docs), so the
    /// strip shows placeholder glyphs.
    icons: umber_gui::IconAtlas,
    /// The hidpi class `icons` was baked for; the runtime watcher in
    /// `fn ui` reloads the atlas when `pixels_per_point` crosses 1.75
    /// mid-session (ROADMAP "DPI runtime re-raster", landed 2026-11-16).
    last_hidpi: bool,
    /// The requested HDR surface mode (§5 P1 row 85). Persisted as a
    /// user preference (`display_panel::hdr_pref_path`), not a project
    /// field — see `umber_gpu::hdr`'s module boundary note. The EFFECTIVE
    /// mode a frame actually draws with is `hdr_mode.effective(&gpu.hdr_probe)`,
    /// computed fresh each frame rather than stored, since `gpu.hdr_probe`
    /// never changes within a session.
    hdr_mode: umber_gpu::HdrMode,
    /// The `--control <port>` loopback channel (queue row 153), when started.
    /// v2: `ui.inspect`/`viewport.screenshot` execute on the UI thread — the
    /// app drains `server.requests` at the top of `fn ui` (`drain_control`).
    /// The field keeps the server alive for the app's lifetime.
    control: Option<control::ControlServer>,
    /// The `--bridge <port>` loopback MCP relay (queue row 153 step 5), when
    /// started. Same lifetime rule as `control`.
    bridge: Option<control::BridgeServer>,
    /// A `viewport.screenshot` request in flight: the viewport command was
    /// sent, the reply lands as `egui::Event::Screenshot` on a later frame
    /// (handled at the top of `fn ui`, right after `drain_control`).
    /// Bounded: a capture that is never delivered fails at `deadline` instead
    /// of re-arming forever after the control client has already timed out.
    pending_screenshot: Option<PendingScreenshot>,
    /// Monotonic generation for `pending_screenshot`, so a stale
    /// `Event::Screenshot` or an expired slot can never satisfy a newer
    /// request.
    screenshot_generation: u64,
}

struct PendingScreenshot {
    reply: std::sync::mpsc::Sender<Result<serde_json::Value, String>>,
    deadline: std::time::Instant,
    generation: u64,
    /// Earliest time another capture command may be armed. Repaint pacing
    /// alone is insufficient: unrelated UI activity can drive frames far
    /// more often than the retry interval.
    next_retry: std::time::Instant,
}

/// Retry pacing leaves room for ordinary UI work instead of spinning the
/// frame loop while a screenshot event is missing. The existing reply
/// deadline remains the hard upper bound on the number of retries.
const SCREENSHOT_RETRY_INTERVAL: std::time::Duration = std::time::Duration::from_millis(50);

#[derive(Debug, PartialEq, Eq)]
enum ScreenshotRetryAction {
    Idle,
    Wait,
    Arm(u64),
    Expire,
}

/// Only the `u64` generation attached to the live request may complete it.
/// Missing or wrongly typed egui user data is stale by construction.
fn screenshot_event_matches_pending(
    user_data: &egui::UserData,
    pending_generation: Option<u64>,
) -> bool {
    let event_generation = user_data
        .data
        .as_ref()
        .and_then(|data| data.downcast_ref::<u64>())
        .copied();
    pending_generation.is_some_and(|generation| event_generation == Some(generation))
}

/// Take the live slot only for its own event. In particular, a stale event
/// leaves a replacement request armed and a duplicate event finds no slot.
fn take_matching_screenshot(
    slot: &mut Option<PendingScreenshot>,
    user_data: &egui::UserData,
) -> Option<PendingScreenshot> {
    let matches = slot.as_ref().is_some_and(|pending| {
        screenshot_event_matches_pending(user_data, Some(pending.generation))
    });
    if matches {
        slot.take()
    } else {
        None
    }
}

/// The initial arm belongs to `drain_control`; later passes pace retries.
/// Expiry wins over retry so an event-free request always clears its slot.
/// `next_retry` gates the COMMAND, not just the repaint, so a busy UI cannot
/// emit one capture per frame while no screenshot event arrives.
fn screenshot_retry_action(
    pending: Option<&PendingScreenshot>,
    now: std::time::Instant,
    armed_this_pass: bool,
) -> ScreenshotRetryAction {
    let Some(pending) = pending else {
        return ScreenshotRetryAction::Idle;
    };
    if now >= pending.deadline {
        ScreenshotRetryAction::Expire
    } else if armed_this_pass || now < pending.next_retry {
        ScreenshotRetryAction::Wait
    } else {
        ScreenshotRetryAction::Arm(pending.generation)
    }
}

impl UmberApp {
    /// Captures eframe's `wgpu_render_state` (see module docs) and builds
    /// the one `GpuContext` the app uses for its lifetime.
    pub fn new(cc: &eframe::CreationContext<'_>) -> anyhow::Result<Self> {
        let render_state = cc
            .wgpu_render_state
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("umber requires eframe's wgpu backend"))?;
        let gpu = GpuContext::new(
            render_state.adapter.clone(),
            render_state.device.clone(),
            render_state.queue.clone(),
            render_state.target_format,
            // Depth: eframe threads NativeOptions::depth_buffer into the egui
            // renderer's depth_stencil_format (wgpu_integration.rs:232 ->
            // egui_wgpu::depth_format_from_bits), which attaches depth to the
            // shared render pass our callback draws into. Value comes from
            // umber-gpu so this crate never names a wgpu type directly
            // (review #1 + architecture rule).
            umber_gpu::renderer::depth_format(),
        );
        // The display LUT, identity until the first frame's rebuild
        // (`AppState::display_lut` starts dirty) uploads the chain.
        let display_lut = umber_gpu::DisplayLut::new(&gpu, &umber_gpu::identity_lut_bytes());

        // Layout: the last session's workspaces (`<state>/layouts.json`),
        // else the boot shape (`shell_menu::default_dock`, which Window ▸
        // Reset Layout rebuilds).
        let saved = workspaces::load_layouts(&layouts_path());
        let (workspaces, dock) = saved
            .map(workspaces::Workspaces::restore)
            .unwrap_or_else(|| {
                (
                    workspaces::Workspaces::default(),
                    shell_menu::default_dock(),
                )
            });

        // Paint session on the eframe-owned device/queue (cloned for the
        // thread). Feature-missing devices degrade to view-only with a
        // logged warning, never a hard startup failure.
        let paint = match paint_state::PaintState::new(
            render_state.device.clone(),
            render_state.queue.clone(),
        ) {
            Ok(session) => Some(session),
            Err(err) => {
                log::warn!("paint disabled: {err:#}");
                None
            }
        };

        let mut graph = GraphPanel::new();
        graph.load_plugins(&plugins::plugin_paths());

        // The HDR request (§5 P1 row 85): the persisted preference, or
        // Sdr if there is none yet — a missing/unrecognized file is not
        // an error (same contract as the locale preference).
        let hdr_mode = display_panel::hdr_pref_path()
            .and_then(|path| display_panel::read_hdr_pref(&path))
            .unwrap_or_default();

        // The baked atlas (§11): real pixels from the icon-raster step. The
        // 2x family loads when the screen is hidpi (native scale ≥ 1.75,
        // egui's convention — eframe publishes pixels_per_point into the
        // input BEFORE app creation, wgpu_integration.rs:246-252). Any
        // load failure keeps the empty atlas: every lookup misses cleanly
        // and callers keep their text placeholders (icons.rs' contract) —
        // a missing atlas is never a startup error.
        let hidpi = preferences::hidpi_class(cc.egui_ctx.input(|input| input.pixels_per_point));
        // BOTH families in one atlas (UI/UX pass U1-3): the toolbar paints
        // Panel ids (file / undo / view glyphs) beside the Tool row, and
        // the Properties rail its own Panel ids, all through this atlas.
        let icons =
            umber_gui::icons::load_baked_atlas_merged(&cc.egui_ctx, hidpi).unwrap_or_else(|err| {
                log::warn!("icon atlas unavailable ({err}); falling back to empty");
                umber_gui::IconAtlas::empty()
            });

        Ok(Self {
            state: AppState {
                paint,
                graph,
                // The Base row shows until the user hides it (stage 4's
                // toggle — `Default` would hide it; see `reset_for_new`).
                base_visible: true,
                ..AppState::default()
            },
            dock,
            rails: dock_rail::Rails::default(),
            last_compact_width: None,
            tab_active_seen: std::collections::HashMap::new(),
            gpu,
            display_lut,
            brush_panel: BrushPanel::new(),
            properties_rail: umber_gui::ContextRail::new(
                "properties-rail",
                umber_gui::ContextKind::Brush,
            ),
            show_gizmo: true,
            #[cfg(feature = "perf")]
            show_perf_hud: false,
            notices: pending_crash_notices(),
            palette: palette::Palette::default(),
            brush_popup: None,
            last_pointer: None,
            prefs: {
                // The saved keymap overrides become the effective table
                // before the first frame polls a key (g3-keymap-editor).
                let prefs = preferences::Preferences::load(preferences::prefs_path().as_deref());
                actions::set_overrides(&prefs.keymap_overrides);
                prefs
            },
            recent: recent::recent_path()
                .map(|p| recent::RecentProjects::load(&p))
                .unwrap_or_default(),
            prefs_open: false,
            prefs_query: String::new(),
            keymap_editor: preferences::KeymapEditor::default(),
            prop_shortcut_capture: None,
            prop_focus_request: None,
            quick_setup: {
                let mut s = first_run::QuickSetup::default();
                if first_run::should_show() {
                    s.open();
                }
                s
            },
            curvature_feed: CurvatureFeed::default(),
            style_installed: false,
            applied_theme: None,
            applied_accent: None,
            #[cfg(debug_assertions)]
            theme_file: std::env::var_os("UMBER_THEME_FILE").map(Into::into),
            #[cfg(debug_assertions)]
            theme_file_mtime: None,
            #[cfg(debug_assertions)]
            theme_last_poll: 0.0,
            #[cfg(feature = "perf")]
            last_frame_time: None,
            #[cfg(feature = "perf")]
            last_dabs_composited: 0,
            view: toolbar::ViewToggles::default(),
            icons,
            // The hidpi class the icon atlas was baked for (see the
            // runtime watcher in `fn ui`); initialized from the same
            // input read as the atlas.
            last_hidpi: hidpi,
            hdr_mode,
            pending_new: None,
            pending_quit: false,
            quit_confirmed: false,
            autosave: recovery::AutosaveClock::default(),
            pending_recovery: recovery::pending(&gpu_startup::state_dir()),
            pending_revert: false,
            about_open: false,
            shortcuts_open: false,
            focus: shell_menu::FocusState::default(),
            workspaces,
            tab_hide_pending: false,
            control: None,
            bridge: None,
            pending_screenshot: None,
            screenshot_generation: 0,
        })
    }
}

/// App-level actions (kept out of the App impl to keep that block small).
impl UmberApp {
    /// Debug-only live theme reload (g0-style, PC:#9): polls
    /// `UMBER_THEME_FILE` at most every 400 ms; on an mtime change parses
    /// the `name = #rrggbb` tokens, stores them on the context and
    /// re-applies the style on both OS-theme branches. An unreadable file
    /// (mid-write) is retried on the next poll.
    #[cfg(debug_assertions)]
    fn poll_theme_file(&mut self, ctx: &egui::Context, now: f64) {
        if now - self.theme_last_poll < 0.4 {
            return;
        }
        self.theme_last_poll = now;
        let Some(path) = self.theme_file.clone() else {
            return;
        };
        let Ok(meta) = std::fs::metadata(&path) else {
            return;
        };
        let Ok(mtime) = meta.modified() else {
            return;
        };
        if self.theme_file_mtime == Some(mtime) {
            return;
        }
        self.theme_file_mtime = Some(mtime);
        if let Ok(text) = std::fs::read_to_string(&path) {
            umber_gui::theme::set_token_overrides(
                ctx,
                umber_gui::theme::parse_token_overrides(&text),
            );
            umber_gui::theme::apply(ctx, umber_gui::Density::Comfortable, 1.0);
        }
    }

    /// The one place a [`toolbar::ShellAction`] takes effect: the toolbar
    /// buttons and the shell shortcuts both land here, so a button and its
    /// key cannot drift (see `toolbar`'s module docs for the key table and
    /// the routing calls).
    /// The Preferences window (when open) and the per-frame style sync.
    /// The sync writes egui only when a value differs (`style_delta`), so
    /// an unchanged preference set costs nothing per frame.
    fn show_preferences(&mut self, ctx: &egui::Context) {
        let before = self.prefs.clone();
        if self.prefs_open {
            let mut open = true;
            egui::Window::new(tr("prefs.title"))
                .open(&mut open)
                .collapsible(false)
                .resizable(true)
                .default_width(380.0)
                .show(ctx, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.prefs_query)
                            .hint_text(tr("prefs.search")),
                    );
                    ui.separator();
                    let q = self.prefs_query.clone();
                    let p = &mut self.prefs;
                    let interface = tr("prefs.section-interface");
                    let scale = tr("prefs.ui-scale");
                    let auto_scale = tr("prefs.ui-scale-auto");
                    let hit_zone = tr("prefs.splitter-hit-zone");
                    let tips = tr("prefs.tooltips");
                    let motion = tr("prefs.reduce-motion");
                    let hints = tr("prefs.key-hints");
                    let show_fps = tr("prefs.show-fps");
                    let brush_shelf = tr("prefs.brush-shelf");
                    let theme_label = tr("prefs.theme");
                    let accent_label = tr("prefs.accent");
                    let navigation = tr("prefs.section-navigation");
                    let nav = tr("prefs.nav-preset");
                    let any =
                        |labels: &[&str]| labels.iter().any(|l| preferences::row_matches(&q, l));
                    if any(&[
                        &interface,
                        &scale,
                        &auto_scale,
                        &hit_zone,
                        &tips,
                        &motion,
                        &hints,
                        &theme_label,
                        &accent_label,
                    ]) {
                        ui.strong(&interface);
                        // U4: the theme (Follow OS / Dark / Light / High
                        // Contrast); the frame's theme check applies it.
                        if preferences::row_matches(&q, &theme_label)
                            || preferences::row_matches(&q, &accent_label)
                            || preferences::row_matches(&q, &interface)
                        {
                            let name = |t: Option<umber_gui::Theme>| match t {
                                None => tr("setup.theme-follow-os"),
                                Some(umber_gui::Theme::Dark) => tr("setup.theme-dark"),
                                Some(umber_gui::Theme::Dim) => tr("setup.theme-dim"),
                                Some(umber_gui::Theme::Light) => tr("setup.theme-light"),
                                Some(umber_gui::Theme::HighContrast) => {
                                    tr("setup.theme-high-contrast")
                                }
                            };
                            ui.horizontal(|ui| {
                                ui.label(&theme_label);
                                egui::ComboBox::from_id_salt("prefs-theme")
                                    .selected_text(name(p.theme))
                                    .show_ui(ui, |ui| {
                                        for t in [
                                            None,
                                            Some(umber_gui::Theme::Dark),
                                            Some(umber_gui::Theme::Dim),
                                            Some(umber_gui::Theme::Light),
                                            Some(umber_gui::Theme::HighContrast),
                                        ] {
                                            ui.selectable_value(&mut p.theme, t, name(t));
                                        }
                                    });
                                let accent_name = |a: umber_gui::Accent| match a {
                                    umber_gui::Accent::Ember => tr("setup.accent-ember"),
                                    umber_gui::Accent::Amber => tr("setup.accent-amber"),
                                    umber_gui::Accent::Azure => tr("setup.accent-azure"),
                                    umber_gui::Accent::Verdant => tr("setup.accent-verdant"),
                                    umber_gui::Accent::Violet => tr("setup.accent-violet"),
                                    umber_gui::Accent::Crimson => tr("setup.accent-crimson"),
                                    umber_gui::Accent::Cyan => tr("setup.accent-cyan"),
                                };
                                ui.label(accent_label);
                                egui::ComboBox::from_id_salt("prefs-accent")
                                    .selected_text(accent_name(p.accent))
                                    .show_ui(ui, |ui| {
                                        for a in umber_gui::Accent::ALL {
                                            ui.selectable_value(&mut p.accent, a, accent_name(a));
                                        }
                                    });
                            });
                        }
                        if preferences::row_matches(&q, &scale)
                            || preferences::row_matches(&q, &auto_scale)
                            || preferences::row_matches(&q, &interface)
                        {
                            ui.horizontal(|ui| {
                                ui.label(&scale);
                                // g7-density-scale: Auto = native scale; the
                                // manual value survives a toggle back.
                                ui.checkbox(&mut p.ui_scale_auto, auto_scale.as_str());
                                // g4-property-context-menu per-field
                                // defaults: the menu's "Set as Default"
                                // reports the value through ctx data (the
                                // field itself borrows p.ui_scale), applied
                                // to the persisted default right below;
                                // Reset now restores that persisted default.
                                let scale_default = p.ui_scale_default;
                                let cb_ctx = ui.ctx().clone();
                                let field = umber_gui::ValueField::new(&mut p.ui_scale)
                                    .context_menu(crate::i18n::prop_menu_labels())
                                    .default_value(scale_default)
                                    .with_default_cb(move |v| {
                                        cb_ctx.data_mut(|d| {
                                            d.insert_temp(
                                                egui::Id::new("umber-set-scale-default"),
                                                v,
                                            );
                                        });
                                    })
                                    .range(preferences::SCALE_MIN..=preferences::SCALE_MAX)
                                    .step(0.05);
                                let response = ui.add(field);
                                let default_id = egui::Id::new("umber-set-scale-default");
                                if let Some(v) = ui.ctx().data(|d| d.get_temp::<f64>(default_id)) {
                                    p.ui_scale_default = (v as f32)
                                        .clamp(preferences::SCALE_MIN, preferences::SCALE_MAX);
                                    ui.ctx().data_mut(|d| d.remove::<f64>(default_id));
                                }
                                // Writing a number IS leaving Auto (the
                                // pinned contract: the re-pinned
                                // `style_delta_is_empty...` test encodes
                                // it); the written value becomes the zoom
                                // on the next frame's delta.
                                if response.changed() {
                                    p.ui_scale_auto = false;
                                }
                            });
                        }
                        // g7-density-scale: the dock separators' hit zone
                        // (the dock style applies it where it is built).
                        if preferences::row_matches(&q, &hit_zone)
                            || preferences::row_matches(&q, &interface)
                        {
                            let mut tablet =
                                p.splitter_hit_zone == preferences::HitZoneName::Tablet;
                            if ui.checkbox(&mut tablet, hit_zone.as_str()).changed() {
                                p.splitter_hit_zone = if tablet {
                                    preferences::HitZoneName::Tablet
                                } else {
                                    preferences::HitZoneName::Standard
                                };
                            }
                        }
                        for (label, value) in [
                            (&tips, &mut p.tooltips),
                            (&motion, &mut p.reduce_motion),
                            (&hints, &mut p.key_hints),
                            (&show_fps, &mut p.show_fps),
                            (&brush_shelf, &mut p.brush_shelf),
                        ] {
                            if preferences::row_matches(&q, label)
                                || preferences::row_matches(&q, &interface)
                            {
                                ui.checkbox(value, label.as_str());
                            }
                        }
                        ui.add_space(6.0);
                    }
                    if any(&[&navigation, &nav]) {
                        ui.strong(&navigation);
                        ui.horizontal(|ui| {
                            ui.label(&nav);
                            for (preset, key) in [
                                (navigation::NavPreset::Painter, "prefs.nav-painter"),
                                (navigation::NavPreset::Umber, "prefs.nav-umber"),
                                (navigation::NavPreset::Blender, "prefs.nav-blender"),
                            ] {
                                ui.selectable_value(&mut p.nav, preset, tr(key));
                            }
                        });
                        {
                            let invert = tr("prefs.nav-wheel-invert");
                            if preferences::row_matches(&q, &invert)
                                || preferences::row_matches(&q, &navigation)
                            {
                                ui.checkbox(&mut p.nav_wheel_invert, &invert);
                            }
                        }
                        {
                            // wave-2 absorption N8: which drag axis drives
                            // the drag-zoom gesture (TC v0.7.4 `6d249b13`).
                            let axis = tr("prefs.nav-zoom-axis");
                            if preferences::row_matches(&q, &axis)
                                || preferences::row_matches(&q, &navigation)
                            {
                                ui.label(&axis);
                                ui.horizontal(|ui| {
                                    for (a, key) in [
                                        (preferences::ZoomAxis::Both, "prefs.nav-zoom-both"),
                                        (
                                            preferences::ZoomAxis::Vertical,
                                            "prefs.nav-zoom-vertical",
                                        ),
                                        (
                                            preferences::ZoomAxis::Horizontal,
                                            "prefs.nav-zoom-horizontal",
                                        ),
                                    ] {
                                        ui.selectable_value(&mut p.nav_zoom_axis, a, tr(key));
                                    }
                                });
                            }
                        }
                        if std::env::var("UMBER_NAV").is_ok() {
                            ui.label(
                                egui::RichText::new(tr("prefs.nav-env-override"))
                                    .small()
                                    .color(umber_gui::muted()),
                            );
                        }
                        ui.add_space(6.0);
                    }
                    // Keymap (g3-keymap-editor): the page lives in
                    // `preferences::keymap_section`.
                    let is_mac = ui.ctx().os() == egui::os::OperatingSystem::Mac;
                    preferences::keymap_section(
                        ui,
                        &mut self.keymap_editor,
                        &mut p.keymap_overrides,
                        &q,
                        is_mac,
                    );
                });
            self.prefs_open = open;
            if !open {
                self.keymap_editor.cancel_capture();
            }
        }
        if self.prefs.keymap_overrides != before.keymap_overrides {
            actions::set_overrides(&self.prefs.keymap_overrides);
        }
        if self.prefs != before {
            self.prefs.save(preferences::prefs_path().as_deref());
            let env = std::env::var("UMBER_NAV").ok();
            self.state
                .viewport
                .set_nav_preset(self.prefs.effective_nav(env.as_deref()));
            self.state
                .viewport
                .set_wheel_invert(self.prefs.nav_wheel_invert);
            self.state.viewport.set_zoom_axis(self.prefs.nav_zoom_axis);
        }
        // The style sync: only what differs is written (photocraft #10).
        let style = ctx.global_style();
        let delta = preferences::style_delta(
            &self.prefs,
            ctx.zoom_factor(),
            style.interaction.tooltip_delay,
            style.animation_time,
            umber_gui::theme::TOOLTIP_DELAY_SECS,
            umber_gui::MOTION_SECS,
        );
        if delta.is_empty() {
            return;
        }
        if let Some(zoom) = delta.zoom {
            ctx.set_zoom_factor(zoom);
        }
        if delta.tooltip_delay.is_some() || delta.animation_time.is_some() {
            ctx.all_styles_mut(|s| {
                if let Some(t) = delta.tooltip_delay {
                    s.interaction.tooltip_delay = t;
                }
                if let Some(a) = delta.animation_time {
                    s.animation_time = a;
                    // Smooth scrolling is its own animation in egui
                    // (not keyed on animation_time): Reduce Motion
                    // jumps scroll areas too (U4 audit).
                    s.scroll_animation = if a == 0.0 {
                        egui::style::ScrollAnimation::none()
                    } else {
                        egui::style::ScrollAnimation::default()
                    };
                }
            });
        }
    }

    /// Posts a sticky error toast: the translated `key` headline and the
    /// underlying error's text (errors stay until dismissed — a failed
    /// save must not vanish while the user looks away).
    fn notify_error(&mut self, key: &str, detail: &str) {
        let text = format!("{}\n{detail}", tr(key));
        self.notices
            .post_sticky(umber_gui::NoticeLevel::Error, text);
    }

    /// W-B3: fill the active tile's quick-mask plane from a user-picked
    /// image (absorption B9 / TC #373). Decode failure leaves the mask
    /// untouched and reports via the notify_error precedent; success pushes
    /// ONE undo step through the existing mask-op stack — the same shape
    /// the stroke-event drain at the top of ui() uses.
    fn mask_fill_from_image(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(tr("brush.quick-mask-fill-images"), &["png"])
            .pick_file()
        else {
            return;
        };
        let Ok((w, h, rgba)) = umber_export::png::read_png_rgba8(&path) else {
            self.notify_error(
                "notice.mask-fill-failed",
                &format!("could not decode {}", path.display()),
            );
            return;
        };
        let Some(paint_ref) = self.state.paint.as_ref() else {
            return;
        };
        let tile = paint_ref.active_tile();
        let (tw, th) = paint_ref.quick_mask().dimensions();
        let values = brush_panel::mask_fill_coverage(&rgba, w, h, tw, th);
        let Some(paint) = self.state.paint.as_mut() else {
            return;
        };
        let Some((set, before, after)) = paint.fill_quick_mask_tile(tile, values) else {
            self.notify_error(
                "notice.mask-fill-failed",
                "the mask plane rejected the coverage",
            );
            return;
        };
        // ONE undo step: the history row + the mask-op push, mirroring the
        // stroke-event drain verbatim (the mask is already mutated; the op
        // only restores bytes on undo/redo).
        self.state
            .doc
            .session_history
            .record_context(history_panel::HistoryKind::QuickMask);
        let op_id = self
            .state
            .doc
            .session_history
            .entries()
            .last()
            .map_or(0, |e| e.op_id);
        self.state.mask_undos.push(
            op_id,
            quick_mask_undo::QuickMaskOp::from_event(crate::paint_state::MaskUndoEvent {
                set,
                before,
                after,
                id_select: false,
            }),
        );
    }

    /// The registry's view of the shell this frame (`actions::availability`).
    ///
    /// g7-keyboard-only: Esc closes every app-owned overlay — the
    /// Window-based dialogs and the pending confirms. egui menus/popups and
    /// the command palette already close on Esc themselves (egui's popup
    /// layer, palette.rs). The recovery window is deliberately NOT closed:
    /// Esc there must not silently discard unsaved work.
    fn close_overlays_on_esc(&mut self, ctx: &egui::Context) {
        if !actions::esc_closes_overlays(ctx, self.palette.is_open()) {
            return;
        }
        self.prefs_open = false;
        self.about_open = false;
        self.shortcuts_open = false;
        self.pending_new = None;
        self.pending_revert = false;
        self.pending_quit = false;
        if self.quick_setup.is_open() {
            self.quick_setup.close();
        }
    }

    /// Undo/Redo availability is the TIMELINE's, not the layer journal's
    /// (L6): the three-arm dispatch below undoes the newest applied row of
    /// ANY journal, so gating Ctrl+Z on `doc.history` alone refused it in a
    /// graph-only (or stroke-only) session — the very sessions this kill
    /// makes undoable. These are the same two targets the History panel
    /// computes for its buttons, so the menu, the key and the button agree.
    fn shell_state(&self) -> actions::ShellState {
        let entries = self.state.doc.session_history.entries();
        let layer_len = self.state.doc.history.len();
        let stroke_len = self.state.paint.as_ref().map(|p| p.stroke_len());
        let graph_len = Some(self.state.graph.graph_history_len());
        let undo = history_panel::unified_undo_target(entries, layer_len, stroke_len, graph_len);
        let redo = history_panel::unified_redo_target(entries, layer_len, stroke_len, graph_len);
        actions::ShellState {
            can_undo: undo.is_some(),
            can_redo: redo.is_some(),
            paint_available: self.state.paint.is_some(),
            mask_editing: self
                .state
                .paint
                .as_ref()
                .is_some_and(|p| p.quick_mask().is_editing()),
            mesh_loaded: self.state.mesh.is_some(),
            baking: self.state.bakes.is_baking(),
        }
    }

    /// Drains the Graph panel's queued commits into the session history —
    /// the `drain_stroke_commits` twin (L6). Main-side (bin), so it may name
    /// `GraphPanel` directly and needs no trait here; the lib-side
    /// [`history_panel::apply_graph_commits`] does the row math.
    fn drain_graph_commits(&mut self) {
        let epoch = self.state.graph.graph_epoch();
        let commits = self.state.graph.take_graph_commits();
        history_panel::apply_graph_commits(&mut self.state.doc, epoch, commits);
    }

    /// Queue row 153 steps 3-4: drain the `--control` channel's UI-thread
    /// request queue. `ui.inspect` answers from app state; `viewport.screenshot`
    /// asks egui for the last painted frame — the callback fires on the UI
    /// thread, so no pixels cross a thread boundary by hand.
    fn drain_control(&mut self, ctx: &egui::Context) -> bool {
        // Collect first: the `&self.control` borrow must end before any
        // arm takes `&mut self` (command.run dispatches into the app).
        let reqs: Vec<control::ControlRequest> = {
            let Some(server) = &self.control else {
                return false;
            };
            server.requests.try_iter().collect()
        };
        let mut screenshot_armed = false;
        for req in reqs {
            match req {
                control::ControlRequest::Inspect { reply } => {
                    let _ = reply.send(Ok(self.inspect_json(ctx)));
                }
                control::ControlRequest::Screenshot { reply } => {
                    // egui 0.36 has no callback API: send the viewport
                    // command and stash the reply; `fn ui` completes it when
                    // `egui::Event::Screenshot` arrives on a later frame.
                    // The slot is generation-tagged and deadline-bounded so a
                    // capture that never arrives cannot spin the repaint loop.
                    self.screenshot_generation = self.screenshot_generation.wrapping_add(1);
                    let generation = self.screenshot_generation;
                    let now = std::time::Instant::now();
                    let pending = PendingScreenshot {
                        reply,
                        deadline: now + control::UI_REPLY_TIMEOUT,
                        generation,
                        next_retry: now + SCREENSHOT_RETRY_INTERVAL,
                    };
                    if let Some(old) = self.pending_screenshot.replace(pending) {
                        let _ = old.reply.send(Err(format!(
                            "screenshot already in flight (superseded generation {})",
                            old.generation
                        )));
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::new(
                        generation,
                    )));
                    screenshot_armed = true;
                    ctx.request_repaint();
                }
                control::ControlRequest::ListCommands { reply } => {
                    let _ = reply.send(Ok(commands::command_list_json(self)));
                }
                control::ControlRequest::JobStatus { reply } => {
                    // Land a finished bake first, so the reply never lags
                    // the frame loop's own poll.
                    self.state.bakes.poll_job();
                    let _ = reply.send(Ok(commands::job_status_json(self)));
                }
                control::ControlRequest::RunCommand { id, reply } => {
                    let result = commands::run_command_id(self, &id)
                        .map(|_| serde_json::json!({ "ran": id }))
                        .map_err(|e| e.to_string());
                    let _ = reply.send(result);
                }
                control::ControlRequest::LoadMesh { path, reply } => {
                    let result = if path.is_file() {
                        self.load_mesh_path(path.clone());
                        match &self.state.mesh_path {
                            Some(loaded) if *loaded == path => {
                                let paint_info = self.state.paint.as_ref().map(|p| {
                                    let tiles = self
                                        .state
                                        .mesh
                                        .as_ref()
                                        .map(umber_mesh::udim::present_tiles)
                                        .unwrap_or_default();
                                    let mut tile_sets = serde_json::Map::new();
                                    for tile in tiles {
                                        tile_sets
                                            .insert(tile.to_string(), p.set_of_tile(tile).into());
                                    }
                                    serde_json::json!({
                                        "seam_graph": p.seam_graph_loaded(),
                                        "multi_tile": p.is_multi_tile(),
                                        "tile_sets": tile_sets,
                                    })
                                });
                                Ok(serde_json::json!({
                                    "loaded": path.display().to_string(),
                                    "vertices": self.state.mesh.as_ref().map(|m| m.vertex_count()),
                                    "paint": paint_info,
                                }))
                            }
                            _ => Err(format!(
                                "mesh failed to load: {} (see the log)",
                                path.display()
                            )),
                        }
                    } else {
                        Err(format!("no such file: {}", path.display()))
                    };
                    let _ = reply.send(result);
                }
                control::ControlRequest::OpenProject { path, reply } => {
                    let result = if path.is_dir() {
                        self.open_project_at(path.clone());
                        Ok(serde_json::json!({ "opened": path.display().to_string() }))
                    } else {
                        Err(format!("no such folder: {}", path.display()))
                    };
                    let _ = reply.send(result);
                }
            }
        }
        screenshot_armed
    }

    /// `ui.inspect`'s payload: the dock's panels (each leaf's tabs, active
    /// tab and rect), the active tool + brush params, the active set's
    /// layer census, and the document's dirty/mesh flags. Read-only.
    fn inspect_json(&self, ctx: &egui::Context) -> serde_json::Value {
        // The content origin and dock rects are egui logical points, so both
        // scale by the EFFECTIVE ppp (native scale times zoom). Native ppp is
        // separate because xdotool resize requests use native window units.
        let (pixels_per_point, native_pixels_per_point, content_origin) = ctx.input(|input| {
            let viewport = input.viewport();
            let native_ppp = viewport
                .native_pixels_per_point
                .unwrap_or(input.pixels_per_point);
            let content_origin = viewport.inner_rect.map(|rect| {
                [
                    rect.min.x * input.pixels_per_point,
                    rect.min.y * input.pixels_per_point,
                ]
            });
            (input.pixels_per_point, native_ppp, content_origin)
        });
        let panels: Vec<serde_json::Value> = self
            .dock
            .iter_leaves()
            .map(|(path, leaf)| {
                serde_json::json!({
                    "leaf": format!("{path:?}"),
                    "rect": [leaf.rect.min.x, leaf.rect.min.y, leaf.rect.max.x, leaf.rect.max.y],
                    "tabs": leaf.tabs.iter().map(|p| format!("{p:?}")).collect::<Vec<_>>(),
                    "active": leaf.tabs.get(leaf.active.0).map(|p| format!("{p:?}")),
                })
            })
            .collect();
        let brush = self.state.paint.as_ref().map(|p| {
            let b = p.brush_params();
            serde_json::json!({
                "size": p.brush_size(),
                "hardness": p.brush_hardness(),
                "alpha": b.alpha,
                "color": b.color,
                "active_channel": p.active_channel(),
            })
        });
        let preset = self
            .brush_panel
            .active
            .and_then(|i| self.brush_panel.library.entries.get(i))
            .map(|e| e.preset.name.clone());
        let layers: Vec<serde_json::Value> = self
            .state
            .doc
            .layers()
            .iter()
            .map(|l| {
                serde_json::json!({
                    "id": l.id,
                    "name": l.name,
                    "kind": format!("{:?}", l.kind),
                    "visible": l.visible,
                    "opacity": l.opacity,
                    "blend": format!("{:?}", l.blend_mode),
                    "masked": l.mask.is_some(),
                })
            })
            .collect();
        serde_json::json!({
            "app": "umber-app",
            "version": env!("CARGO_PKG_VERSION"),
            "pixels_per_point": pixels_per_point,
            "native_pixels_per_point": native_pixels_per_point,
            "content_origin": content_origin,
            "panels": panels,
            "rails": self.rails.folded_sides().iter().map(|s| serde_json::json!({
                "side": format!("{s:?}"),
                "tabs": self.rails.column(*s).map(|c| c.tabs().map(|p| format!("{p:?}")).collect::<Vec<_>>()),
            })).collect::<Vec<_>>(),
            "flyout": self.rails.flyout_tab().map(|(s, p)| format!("{s:?}:{p:?}")),
            "tool": format!("{:?}", self.brush_panel.tool),
            "strip": format!("{:?}", self.brush_panel.strip),
            "preset": preset,
            "brush": brush,
            "active_set": self.state.doc.active_set(),
            "sets": self.state.doc.all_sets().iter().map(|(n, _)| n.to_string()).collect::<Vec<_>>(),
            "layers": layers,
            "dirty": self.state.doc.is_dirty(),
            "mesh": self.state.mesh_path.as_ref().map(|p| p.display().to_string()),
            "uv_view": self.state.mesh.as_ref().map(|m| {
                let present = umber_mesh::udim::present_tiles(m);
                let active = self
                    .state
                    .paint
                    .as_ref()
                    .map(|p| p.active_tile())
                    .or_else(|| present.first().copied())
                    .unwrap_or(umber_mesh::udim::FIRST_TILE);
                serde_json::json!({ "present_tiles": present, "active_tile": active })
            }),
            "paint_available": self.state.paint.is_some(),
        })
    }

    fn dispatch(&mut self, action: toolbar::ShellAction) {
        commands::run_command(self, action);
    }

    /// File > Open Mesh / the toolbar button: picker → [`Self::load_mesh_path`].
    fn open_mesh(&mut self) {
        if let Some(path) = rfd_pick_mesh() {
            self.load_mesh_path(path);
        }
    }

    /// One paint-session mesh handoff, shared by every mesh entry point
    /// (picker, `mesh.load`, CLI mesh arg, drop, recovery): active set +
    /// placeholder adoption + `set_mesh` (seam graph, multi-tile flag,
    /// per-material tile auto-assignment) + the geometry source for the
    /// composite coverage cache.
    fn hand_paint_mesh(
        paint: &mut paint_state::PaintState,
        mesh: &umber_mesh::MeshData,
        parts: &umber_mesh::MeshParts,
        set_name: &str,
    ) {
        paint.set_active_set(set_name);
        // The boot tile still sits in the placeholder set: the first real
        // set adopts it, or fills on this mesh stage onto no tile.
        paint.adopt_placeholder_tiles(set_name);
        // R-B2 K4 + L5c: the paint session's first mesh source — the seam
        // graph for seam-aware stamping, the multi-tile router, and the
        // per-material UDIM auto-assignment all arm here, once per load.
        paint.set_mesh(mesh);
        paint.set_geometry_source(Some(std::sync::Arc::new((mesh.clone(), parts.clone()))));
    }

    /// Loads `path` as the session mesh (the picker and a mesh drop on
    /// the window both land here). Failures log; the current mesh stays.
    fn load_mesh_path(&mut self, path: PathBuf) {
        match umber_mesh::load_with_parts(&path) {
            Ok((mesh, parts)) => {
                let n = mesh.vertex_count();
                match self.state.viewport.load_mesh(&self.gpu, &mesh) {
                    Ok(()) => {
                        // The import session set follows the mesh's set
                        // name (channels kept); the paint session is wired
                        // through the one shared handoff (active set,
                        // placeholder tiles, set_mesh, geometry source).
                        let set_name = umber_mesh::texture_set_name(&path, &mesh);
                        self.state.mesh_import.retarget_set(&set_name);
                        if let Some(paint) = self.state.paint.as_mut() {
                            Self::hand_paint_mesh(paint, &mesh, &parts, &set_name);
                        }
                        self.state.mesh_parts = Some(parts);
                        self.state.mesh = Some(mesh);
                        self.state.mesh_path = Some(path);
                        log::info!("loaded mesh: {n} vertices");
                    }
                    Err(e) => {
                        log::error!("mesh upload failed: {e:#}");
                        self.notify_error("notice.mesh-upload-failed", &format!("{e:#}"));
                    }
                }
            }
            Err(e) => {
                log::error!("mesh load failed: {e}");
                self.notify_error("notice.mesh-load-failed", &e.to_string());
            }
        }
    }

    /// Drag-out (Painter's Assets window): releasing an asset drag outside
    /// every drop target saves a byte-copy of the asset's library file to a
    /// chosen path. egui/winit cannot hand OS file drags out of the window,
    /// so the save dialog IS the drag-out surface. Runs at the END of the
    /// frame (after the dock) and detects the payload's in-flight → gone
    /// transition; a payload the Layers panel consumed is a drop, not a
    /// drag-out.
    fn poll_asset_drag_out(&mut self, ctx: &egui::Context) {
        use crate::layers_panel::{
            AssetDrag, AssetDropRef, ASSET_DRAG_IN_FLIGHT_ID, ASSET_DRAG_SEEN_ID,
            ASSET_DROP_CONSUMED_ID,
        };
        let in_flight_id = egui::Id::new(ASSET_DRAG_IN_FLIGHT_ID);
        let seen_id = egui::Id::new(ASSET_DRAG_SEEN_ID);
        let consumed_id = egui::Id::new(ASSET_DROP_CONSUMED_ID);
        let now = egui::DragAndDrop::payload::<AssetDrag>(ctx);
        if let Some(drag) = now.as_ref() {
            ctx.data_mut(|d| d.insert_temp(seen_id, drag.clone()));
        }
        let now = now.is_some();
        let prev = ctx
            .data_mut(|d| d.get_temp::<bool>(in_flight_id))
            .unwrap_or(false);
        ctx.data_mut(|d| d.insert_temp(in_flight_id, now));
        if !(prev && !now) {
            return;
        }
        let consumed = ctx
            .data_mut(|d| d.get_temp::<bool>(consumed_id))
            .unwrap_or(false);
        let seen = ctx.data_mut(|d| d.get_temp::<AssetDrag>(seen_id));
        ctx.data_mut(|d| {
            d.remove::<AssetDrag>(seen_id);
            d.remove::<bool>(consumed_id);
        });
        let Some(drag) = seen else { return };
        if consumed {
            return;
        }
        let (ext, name) = match &drag.0 {
            AssetDropRef::Material(n) => ("umbersmart", n.clone()),
            AssetDropRef::Mask(n) => ("umbermask", n.clone()),
        };
        let loader = |p: &std::path::Path| -> Option<String> {
            if ext == "umbersmart" {
                umber_core::smart::SmartMaterial::load_file(p)
                    .ok()
                    .map(|m| m.name)
            } else {
                umber_core::smart::SmartMask::load_file(p)
                    .ok()
                    .map(|m| m.name)
            }
        };
        let Some(src) = document::smart_file_for(&document::smart_dirs(), ext, &name, loader)
        else {
            self.notify_error(
                "assets.drag-out-failed",
                &format!("asset '{name}' not found in the library"),
            );
            return;
        };
        let Some(dst) = rfd::FileDialog::new()
            .set_file_name(
                src.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| name.clone()),
            )
            .add_filter(ext, &[ext])
            .save_file()
        else {
            return; // cancelled: no notice
        };
        match std::fs::copy(&src, &dst) {
            Ok(_) => {
                self.notices.post(
                    umber_gui::NoticeLevel::Info,
                    crate::i18n::tr_args(
                        "assets.drag-out-saved",
                        [("path", fluent::FluentValue::from(dst.display().to_string()))],
                    ),
                );
            }
            Err(e) => {
                self.notify_error("assets.drag-out-failed", &format!("{}: {e}", dst.display()));
            }
        }
    }

    /// Mesh files dropped on the window this frame load as the mesh (the
    /// empty-state hero's promise; `empty_state` has the routing call).
    /// One mesh per session in v1: the first loads, the rest are logged.
    fn load_dropped_mesh(&mut self, ctx: &egui::Context) {
        let meshes: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| empty_state::is_mesh_file(p))
                .collect()
        });
        let Some((first, rest)) = meshes.split_first() else {
            return;
        };
        for skipped in rest {
            log::warn!(
                "one mesh per session: ignored dropped {}",
                skipped.display()
            );
        }
        self.load_mesh_path(first.clone());
    }

    /// Loads the committed studio default if present (procedural
    /// otherwise) — called once at startup, after construction, so a
    /// missing asset degrades to the fallback instead of failing.
    fn load_default_env(&mut self) {
        if let Some(env) = env::load_default_environment(&self.gpu) {
            self.state.viewport.set_environment(&self.gpu, Some(env));
        }
        // Startup is also where the navigation preset is read
        // (`UMBER_NAV`, until the G3 preferences window owns it).
        let env = std::env::var("UMBER_NAV").ok();
        self.state
            .viewport
            .set_nav_preset(self.prefs.effective_nav(env.as_deref()));
        self.state
            .viewport
            .set_wheel_invert(self.prefs.nav_wheel_invert);
        self.state.viewport.set_zoom_axis(self.prefs.nav_zoom_axis);
    }

    /// File > Load Environment…: file dialog → decode → convolve →
    /// viewport swap. Failures log; the current environment is kept.
    fn load_environment(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(tr("shell.filter-environment"), &["png", "exr"])
            .pick_file()
        else {
            return;
        };
        self.apply_env_file(&path);
    }

    /// The Load Environment… apply step — decode → convolve → viewport
    /// swap — shared with the Assets browser's env-map rows (K1), which
    /// click a library row instead of opening the dialog. Failures log;
    /// the current environment is kept.
    fn apply_env_file(&mut self, path: &std::path::Path) {
        match env::load_environment_file(&self.gpu, path) {
            Ok(ibl) => {
                self.state.viewport.set_environment(&self.gpu, Some(ibl));
                log::info!("loaded environment: {}", path.display());
            }
            Err(err) => {
                log::error!("environment load failed: {err:#}");
                self.notify_error("notice.environment-failed", &format!("{err:#}"));
            }
        }
    }

    /// Applies an `.umberfilter` file to `layer` as ONE undo step (the
    /// Assets panel's Filters category): builds the plane op through
    /// [`filter_apply::build_filter_op`] (read + CPU filter, no publish),
    /// publishes it via the op's own `Command::apply` inside the shell's
    /// filter undo stack, and records one context row on the session
    /// history so the Undo/Redo arms interleave it newest-first.
    fn apply_filter_file(&mut self, path: &std::path::Path, layer: u64) {
        let filter = match umber_core::smart::SmartFilter::load_file(path) {
            Ok(f) => f,
            Err(err) => {
                log::error!("filter load failed: {err:#}");
                self.notify_error("notice.filter-failed", &format!("{err:#}"));
                return;
            }
        };
        let built = match self.state.paint.as_mut() {
            Some(paint) => filter_apply::build_filter_op(paint, layer, &filter),
            None => {
                log::warn!("filter '{}': no paint session", path.display());
                return;
            }
        };
        match built {
            Ok(Some(op)) => {
                let name = op.filter_name.clone();
                self.state
                    .doc
                    .session_history
                    .record_context(history_panel::HistoryKind::FilterApply);
                let op_id = self
                    .state
                    .doc
                    .session_history
                    .entries()
                    .last()
                    .map_or(0, |e| e.op_id);
                if let Some(paint) = self.state.paint.as_mut() {
                    self.state.filter_undos.push(op_id, op, paint);
                }
                log::info!("applied filter '{name}' to layer {layer} ({op_id})");
            }
            Ok(None) => {
                log::warn!(
                    "filter '{}': layer {layer} has no pixels to filter",
                    filter.name
                );
            }
            Err(err) => {
                log::error!("filter '{}' apply failed: {err:#}", filter.name);
                self.notify_error("notice.filter-failed", &format!("{err:#}"));
            }
        }
    }
    /// Exports the current paint target as an sRGB PNG via a save dialog.
    ///
    /// Readback is blocking (one full-target copy); acceptable for a
    /// user-triggered export at the session target size.
    fn export_paint_png(&mut self) {
        // Flush-first composite read (§1.1 [B3]): the export sees the
        // composite (cache-else-Base), never a stale cache.
        let tile = self.state.paint.as_ref().map(|paint| paint.active_tile());
        if let Some(paint) = self.state.paint.as_mut() {
            if let Some(tile) = tile {
                let _ = paint.read_composite(tile, paint_state::BASE_COLOR_CHANNEL);
            }
        }
        let Some(paint) = self.state.paint.as_ref() else {
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("painted_map.png")
            .add_filter("PNG", &["png"])
            .save_file()
        else {
            return;
        };
        let target = paint.paint_target();
        match target.read_back_rgba8(&self.gpu.device, &self.gpu.queue) {
            Ok(bytes) => {
                let (w, h) = target.dimensions();
                match umber_export::png::write_png(
                    &path,
                    w,
                    h,
                    &bytes,
                    umber_export::png::Transfer::Srgb,
                ) {
                    Ok(()) => log::info!("exported painted map: {}", path.display()),
                    Err(e) => {
                        log::error!("png write failed: {e:#}");
                        self.notify_error("notice.export-failed", &format!("{e:#}"));
                    }
                }
            }
            Err(e) => {
                log::error!("readback failed: {e:#}");
                self.notify_error("notice.export-failed", &format!("{e:#}"));
            }
        }
    }

    /// The texture-set name for project save: the loaded mesh's set
    /// name, else the fallback default.
    fn project_texture_set_name(&self) -> String {
        umber_mesh::texture_set_name(
            self.state
                .mesh_path
                .as_deref()
                .unwrap_or(Path::new("TextureSet")),
            self.state
                .mesh
                .as_ref()
                .unwrap_or(&umber_mesh::MeshData::default()),
        )
    }
}

/// One Texture Sets channel row's combo state: inherit the set's size
/// (the default — no override recorded), a square `SIZE_PRESETS` pick, or
/// a stored non-square override the combo only DISPLAYS (the UI writes
/// squares; the load path honors what it stored — the set combo's rule).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChannelSizeChoice {
    Inherit,
    Preset(u32),
    Custom(u32, u32),
}

impl ChannelSizeChoice {
    /// The combo's initial state for a recorded override (`None` =
    /// inherit): a square size becomes its preset row, a non-square its
    /// display-only custom.
    fn from_override(current: Option<(u32, u32)>) -> Self {
        match current {
            None => Self::Inherit,
            Some((size, other)) if size == other => Self::Preset(size),
            Some((width, height)) => Self::Custom(width, height),
        }
    }

    /// The combo's selected text (R-COPY-2): "Inherit" instead of the
    /// full "Inherit document resolution", which no side panel fits; the
    /// open list keeps the long form.
    fn short_label(self) -> String {
        match self {
            Self::Inherit => tr("texturesets.inherit-short"),
            other => other.label(),
        }
    }

    /// The combo's list text for this state.
    fn label(self) -> String {
        match self {
            Self::Inherit => tr("texturesets.inherit"),
            Self::Preset(size) => size_presets::preset_label(size),
            Self::Custom(width, height) => format!("{width} × {height}"),
        }
    }
}

/// The Properties rail's per-target applicable kinds (g2-properties-context,
/// the shell dispatch's decision half — pure, so the kittest pins it):
/// - every target with a selected layer shows Layer + TextureSet; a fill
///   layer adds Fill,
/// - a mask target (the layer owns a mask, or the paint session is
///   editing one) adds Mask,
/// - the Brush body applies whenever the panel exists (the strokes'
///   session sync runs per frame regardless of the rail's kind).
/// - hidden kinds are ABSENT from the rail (the widget's
///   `set_applicable` contract), never greyed.
///
/// No selection (or a stale id, e.g. after a set switch): Brush +
/// TextureSet only.
fn properties_kinds(
    target: Option<umber_core::LayerKind>,
    has_mask: bool,
    mask_focus: bool,
) -> Vec<umber_gui::ContextKind> {
    use umber_gui::ContextKind;
    let mut kinds = vec![ContextKind::Brush];
    if target.is_some() {
        kinds.push(ContextKind::Layer);
    }
    if target == Some(umber_core::LayerKind::Fill) {
        kinds.push(ContextKind::Fill);
    }
    if target == Some(umber_core::LayerKind::Vector) {
        kinds.push(ContextKind::Vector);
    }
    if has_mask || mask_focus {
        kinds.push(ContextKind::Mask);
    }
    kinds.push(ContextKind::TextureSet);
    kinds
}

/// The row labels the Properties rail's search runs over for `kind`: the
/// label fn sitting beside the body the shell draws for that kind
/// (`rail-row-labels`, the W-GUI-3 shell-halves follow-up). Pure, so a
/// unit test pins the kind → list pairing; the arm registers the result
/// before `rail.ui` every frame (`ContextRail::set_labels` keeps the
/// current hit while the list is unchanged). Fill is the fill section's
/// rows then the path tool's, the order the Fill body draws them.
fn properties_row_labels(kind: umber_gui::ContextKind) -> Vec<String> {
    use umber_gui::ContextKind;
    match kind {
        ContextKind::Brush => brush_panel::row_labels(),
        ContextKind::Layer => document::layer_properties_row_labels(),
        ContextKind::Fill => {
            let mut labels = fill_layer::row_labels();
            labels.extend(path_tool::row_labels());
            labels
        }
        ContextKind::Vector => vector_panel::row_labels(),
        ContextKind::Mask => document::layer_mask_row_labels(),
        ContextKind::TextureSet => texture_sets_row_labels(),
    }
}

/// One set row's readable resolution and explicit tile-count summary.
fn texture_set_summary(name: &str, width: u32, height: u32, tiles: usize) -> String {
    let count = if tiles == 1 {
        tr("texturesets.tile-count-one")
    } else {
        crate::i18n::tr_args(
            "texturesets.tile-count-other",
            [("count", fluent::FluentValue::from(tiles.to_string()))],
        )
    };
    format!("{name} ({width}×{height}, {count})")
}

/// The Texture Sets panel's per-set paint-target size section (CORE-LOOP
/// CRITICAL 2, the 2026-10-12 strategy review): one selectable row per
/// known set (the session set is always listed — mesh load retargets it),
/// and the shared `SIZE_PRESETS` combo (512..8K — the same list the Bakes
/// panel and the Export dialog offer) editing the SELECTED set's size
/// through [`paint_state::PaintState::resize_set`]. Selecting a set also
/// activates it (new tiles join it; the mask rows read it). The resize is
/// INTENTIONAL-clear (that set's canvas, the session stroke-undo history
/// and that set's quick mask all reset — see `resize_set`): the hint
/// string names it per set, so a size change is never a silent undo loss.
/// The choice persists per set (`target_sizes.txt` — see
/// [`save_paint_tiles`]).
///
/// Single-set sessions (everything today: one mesh, one session set) show
/// one row and behave exactly as the v1 global combo did. No paint session
/// (no GPU target) shows the unavailable string instead of the rows.
///
/// Per-channel sizes (requirements §2's sizing row, the deferred half)
/// ride the same panel: one row per document channel under the set's
/// combo, each the shared `SIZE_PRESETS` combo plus the `inherit` default.
/// A channel WITHOUT an override reads the set's size — inherit stays the
/// default row state, and baseColor has no row (it IS the set's size —
/// the set combo above edits it). Picking a size records the override and
/// rebuilds that channel's targets through
/// [`paint_state::PaintState::resize_channel`]; picking inherit drops the
/// override and rebuilds at the set's size. The same intentional-clear
/// contract as the set resize (that channel's canvas plus the session
/// stroke-undo history) — the hint string below names it.
fn texture_sets_panel_ui(
    ui: &mut Ui,
    paint: Option<&mut paint_state::PaintState>,
    stencil: Option<&mut stencil::StencilState>,
    session: &mut umber_core::TextureSet,
    pending: &mut Option<PendingResize>,
) -> bool {
    let Some(paint) = paint else {
        ui.label(tr("texturesets.no-paint"));
        return false;
    };
    let session_set = session.name.clone();
    paint.ensure_set(&session_set);
    // Selection first (owned, so the borrow ends before the size combo
    // and the activation mutate the session below).
    let mut active = paint.active_set().to_string();
    let sets = paint.set_names();
    ui.horizontal_wrapped(|ui| {
        ui.label(tr("texturesets.set"));
        for name in &sets {
            let (width, height) = paint.size_of_set(name);
            let tiles = paint.tiles_of_set(name).len();
            // The eye per set (g2-texture-set-list's open tail): hides
            // the set's tiles from the composite without switching.
            let hidden = paint.set_hidden(name);
            let visibility = ui
                .selectable_label(!hidden, if hidden { "·" } else { "👁" })
                .on_hover_text(tr("texturesets.toggle-visible"));
            visibility.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "visibility")
            });
            if visibility.clicked() {
                paint.set_set_hidden(name, !hidden);
            }
            ui.selectable_value(
                &mut active,
                name.clone(),
                texture_set_summary(name, width, height, tiles),
            );
        }
    });
    ui.horizontal_wrapped(|ui| {
        if ui.button(tr("texturesets.show-all")).clicked() {
            for name in &sets {
                paint.set_set_hidden(name, false);
            }
        }
        if ui.button(tr("texturesets.hide-all")).clicked() {
            for name in &sets {
                paint.set_set_hidden(name, true);
            }
        }
        if ui.button(tr("texturesets.invert")).clicked() {
            for name in &sets {
                let hidden = paint.set_hidden(name);
                paint.set_set_hidden(name, !hidden);
            }
        }
    });
    // The set-switch glue (W-C4 L1): the switch + Amendment A point 4's
    // guarded re-stage now live in the lib fn — the guard inside, so
    // the headless test exercises it (see `set_switch`'s module docs).
    set_switch::switch_active_set(paint, stencil, &active);
    let (width, height) = paint.size_of_set(&active);
    let mut size = width;
    ui.horizontal(|ui| {
        ui.label(tr("texturesets.size"));
        size_presets::size_combo(ui, "", &tr("texturesets.size"), &mut size);
    })
    // R-COPY-1 (UI/UX pass U1-5): the destructive-resize note rides the
    // control that triggers it (and the confirm below), not an always-on
    // paragraph.
    .response
    .on_hover_text(tr("texturesets.resize-clears"));
    // A resize clears the set's canvas and the stroke undo history (Painter
    // B4 warns that a resolution change triggers long recomputation). The
    // combo pick only ARMS it; the change runs on an explicit confirm, so
    // one stray click never wipes a painted set (GUI plan rule 8:
    // destructive = confirm). The confirm also arms when the set has no
    // paint yet: the rule is the same everywhere, and the click is cheap.
    if (size, size) != (width, height) {
        *pending = Some(PendingResize {
            set: active.clone(),
            from: (width, height),
            to: size,
        });
    }
    // The stale-pending clear (the W-C4 L1 extraction): a pending armed
    // for a different set dies with the switch — the glue fn owns the
    // rule now.
    set_switch::reconcile_pending_resize(pending, &active);
    if let Some(p) = pending.clone() {
        {
            ui.group(|ui| {
                ui.label(
                    egui::RichText::new(crate::i18n::tr_args(
                        "texturesets.resize-confirm",
                        [
                            ("set", fluent::FluentValue::from(p.set.as_str())),
                            ("from", fluent::FluentValue::from(p.from.0.to_string())),
                            ("to", fluent::FluentValue::from(p.to.to_string())),
                        ],
                    ))
                    .color(umber_gui::theme::warn()),
                );
                ui.horizontal(|ui| {
                    if ui.button(tr("texturesets.resize-apply")).clicked() {
                        paint.resize_set(&p.set, p.to, p.to);
                        *pending = None;
                    }
                    if ui.button(tr("texturesets.resize-cancel")).clicked() {
                        *pending = None;
                    }
                });
            });
        }
    }
    // The Channels manage section (R-B4 tail): add / rename / remove on
    // the active set's DECLARATION. Only when the panel's active set IS
    // the session set — on a switch frame the caller swaps the session
    // set right after this returns, and an edit would land on the
    // outgoing one.
    let mut declared_changed = false;
    if active == session.name {
        ui.separator();
        ui.label(tr("texturesets.channels"))
            .on_hover_text(tr("texturesets.channels-hint"));
        declared_changed = channel_manage_ui(ui, session, Some(&mut *paint));
    }
    // Per-channel rows for the SELECTED set: the document's channels plus
    // any materialized-but-unlisted one (an override outliving its import
    // still edits — dropping it from the panel would strand it).
    let mut rows: Vec<String> = session.channels.iter().map(|c| c.name.clone()).collect();
    for tile in paint.tiles_of_set(&active) {
        for channel in paint.channels_present(tile) {
            if !rows.contains(&channel) {
                rows.push(channel);
            }
        }
    }
    rows.sort();
    rows.retain(|channel| channel.as_str() != paint_state::BASE_COLOR_CHANNEL);
    if rows.is_empty() {
        return declared_changed;
    }
    ui.label(tr("texturesets.per-channel"))
        .on_hover_text(tr("texturesets.channel-resize-clears"));
    for channel in &rows {
        let current = paint.channel_override(&active, channel);
        let initial = ChannelSizeChoice::from_override(current);
        let mut picked = initial;
        ui.horizontal(|ui| {
            ui.label(channel.as_str());
            egui::ComboBox::from_id_salt(format!("channel-size:{active}/{channel}"))
                .selected_text(picked.short_label())
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut picked,
                        ChannelSizeChoice::Inherit,
                        tr("texturesets.inherit"),
                    );
                    for size in size_presets::SIZE_PRESETS {
                        ui.selectable_value(
                            &mut picked,
                            ChannelSizeChoice::Preset(size),
                            size_presets::preset_label(size),
                        );
                    }
                });
        })
        .response
        .on_hover_text(tr("texturesets.channel-resize-clears"));
        if picked != initial {
            match picked {
                ChannelSizeChoice::Inherit => paint.clear_channel_size(&active, channel),
                ChannelSizeChoice::Preset(size) => {
                    paint.resize_channel(&active, channel, size, size);
                }
                // Display-only (never offered as a row): a changed pick is
                // always inherit or a square preset.
                ChannelSizeChoice::Custom(..) => {}
            }
        }
    }
    declared_changed
}

/// The localized label of a channel kind (the add row's kind combo).
fn channel_kind_label(kind: umber_core::ChannelKind) -> String {
    tr(match kind {
        umber_core::ChannelKind::Color => "texturesets.kind-color",
        umber_core::ChannelKind::Data => "texturesets.kind-data",
    })
}

/// The localized reason a channel command was refused.
fn channel_error_text(err: &umber_core::ChannelError) -> String {
    use umber_core::ChannelError as E;
    let (key, name) = match err {
        E::EmptyName => ("texturesets.channel-error-empty", ""),
        E::Duplicate(name) => ("texturesets.channel-error-duplicate", name.as_str()),
        E::InvalidName(name) => ("texturesets.channel-error-invalid", name.as_str()),
        E::Unknown(name) => ("texturesets.channel-error-unknown", name.as_str()),
        E::BaseColorProtected => ("texturesets.channel-error-base-color", ""),
    };
    crate::i18n::tr_args(key, [("name", fluent::FluentValue::from(name))])
}

/// The localized reason the paint session refused to move a renamed
/// channel's planes (w5-channel-rename-planes).
fn channel_rename_refusal_text(refusal: &paint_state::ChannelRenameRefusal) -> String {
    use paint_state::ChannelRenameRefusal as R;
    let (key, name) = match refusal {
        R::StrokeInFlight => ("texturesets.channel-error-busy", ""),
        R::BaseColor => ("texturesets.channel-error-base-color", ""),
        R::InvalidName(name) => ("texturesets.channel-error-invalid", name.as_str()),
        R::PlaneExists(name) => ("texturesets.channel-error-plane-exists", name.as_str()),
        R::CaseOnly(name) => ("texturesets.channel-error-case-only", name.as_str()),
    };
    crate::i18n::tr_args(key, [("name", fluent::FluentValue::from(name))])
}

/// The Channels section's rename (w5-channel-rename-planes design brief,
/// Target 4): the declaration rename runs on a CLONE of the set first,
/// then the paint session moves the planes keyed by the old name, and
/// only then does the clone replace the set. A refusal on either side
/// leaves the declaration AND the planes untouched (atomic in memory);
/// the moved planes reach disk on the next Save through the paint
/// commit, which prunes the emptied `paint/<old>/`. `paint` is `None`
/// where no paint session exists (headless tests): the declaration
/// renames alone, as nothing is painted.
fn rename_declared_channel(
    session: &mut umber_core::TextureSet,
    paint: Option<&mut paint_state::PaintState>,
    old: &str,
    new: &str,
) -> Result<(), String> {
    let mut renamed = session.clone();
    renamed
        .rename_channel(old, new)
        .map_err(|err| channel_error_text(&err))?;
    // Core accepted the trimmed name (its `check_new_name`); the planes
    // move under exactly that name.
    let accepted = new.trim();
    if let Some(paint) = paint {
        paint
            .rename_channel(&session.name, old, accepted)
            .map_err(|refusal| channel_rename_refusal_text(&refusal))?;
    }
    *session = renamed;
    Ok(())
}

/// One edit the Channels section collected this frame, applied after
/// the rows are drawn (the rows borrow the channel list).
enum ChannelEdit {
    Rename(String, String),
    ArmRemove(String),
    Remove(String),
    CancelRemove,
    Add(String, umber_core::ChannelKind),
}

/// The Channels manage section of [`texture_sets_panel_ui`] (R-B4 tail):
/// one row per declared channel with a rename field (committed on focus
/// loss through [`document::rename_commit`], the layer rename's rule) and
/// a remove button, plus an add row (name, kind, add). baseColor is
/// listed but neither renamable nor removable — core refuses too.
///
/// Remove is destructive-confirmed (GUI plan rule 8) though it only drops
/// the DECLARATION: painted planes stay and keep editing through the
/// per-channel rows below. Rename re-declares under the new name AND
/// moves the planes painted under the old name with it
/// ([`rename_declared_channel`], w5-channel-rename-planes); `paint` is
/// the live session (`None` in the headless tests). A refused command
/// shows its reason in the warn colour until the next edit. Returns
/// whether the declaration changed (the caller marks the document dirty
/// so the change saves).
fn channel_manage_ui(
    ui: &mut Ui,
    session: &mut umber_core::TextureSet,
    mut paint: Option<&mut paint_state::PaintState>,
) -> bool {
    let error_id = Id::new(("channel-manage-error", session.name.as_str()));
    let pending_id = Id::new(("channel-manage-remove", session.name.as_str()));
    let add_id = Id::new(("channel-manage-add", session.name.as_str()));
    let kind_id = Id::new(("channel-manage-kind", session.name.as_str()));
    let pending: Option<String> = ui.ctx().data(|d| d.get_temp(pending_id)).flatten();
    let mut edits = Vec::new();
    for channel in &session.channels {
        let name = channel.name.as_str();
        ui.horizontal_wrapped(|ui| {
            if name == umber_core::BASE_COLOR_CHANNEL {
                ui.label(name)
                    .on_hover_text(tr("texturesets.channel-base-color"));
                return;
            }
            let edit_id = Id::new(("channel-rename", session.name.as_str(), name));
            let mut text: String = ui
                .ctx()
                .data(|d| d.get_temp(edit_id))
                .unwrap_or_else(|| name.to_owned());
            let editor_width = (ui.available_width() - 140.0).clamp(60.0, 120.0);
            let response = ui
                .add(egui::TextEdit::singleline(&mut text).desired_width(editor_width))
                .on_hover_text(tr("texturesets.channel-rename"));
            if response.changed() {
                ui.ctx().data_mut(|d| d.insert_temp(edit_id, text.clone()));
            }
            if response.lost_focus() {
                ui.ctx().data_mut(|d| d.remove::<String>(edit_id));
                if let Some(new) = document::rename_commit(name, &text) {
                    edits.push(ChannelEdit::Rename(name.to_owned(), new));
                }
            }
            ui.label(channel_kind_label(channel.kind));
            if ui
                .button(tr("texturesets.channel-remove"))
                .on_hover_text(tr("texturesets.channel-remove-hint"))
                .clicked()
            {
                edits.push(ChannelEdit::ArmRemove(name.to_owned()));
            }
        });
    }
    if let Some(armed) = &pending {
        ui.group(|ui| {
            ui.label(
                egui::RichText::new(crate::i18n::tr_args(
                    "texturesets.channel-remove-confirm",
                    [
                        ("channel", fluent::FluentValue::from(armed.as_str())),
                        ("set", fluent::FluentValue::from(session.name.as_str())),
                    ],
                ))
                .color(umber_gui::theme::warn()),
            );
            ui.horizontal(|ui| {
                if ui.button(tr("texturesets.channel-remove-apply")).clicked() {
                    edits.push(ChannelEdit::Remove(armed.clone()));
                }
                if ui.button(tr("texturesets.channel-remove-cancel")).clicked() {
                    edits.push(ChannelEdit::CancelRemove);
                }
            });
        });
    }
    let mut add_name: String = ui.ctx().data(|d| d.get_temp(add_id)).unwrap_or_default();
    let mut kind: umber_core::ChannelKind = ui
        .ctx()
        .data(|d| d.get_temp(kind_id))
        .unwrap_or(umber_core::ChannelKind::Data);
    ui.horizontal_wrapped(|ui| {
        let label = ui.label(tr("texturesets.channel-add-name"));
        let editor_width = (ui.available_width() - 140.0).clamp(60.0, 120.0);
        let response = ui
            .add(egui::TextEdit::singleline(&mut add_name).desired_width(editor_width))
            .labelled_by(label.id);
        if response.changed() {
            ui.ctx()
                .data_mut(|d| d.insert_temp(add_id, add_name.clone()));
        }
    });
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_id_salt(("channel-add-kind", session.name.as_str()))
            .width(100.0)
            .selected_text(channel_kind_label(kind))
            .show_ui(ui, |ui| {
                for option in [
                    umber_core::ChannelKind::Data,
                    umber_core::ChannelKind::Color,
                ] {
                    ui.selectable_value(&mut kind, option, channel_kind_label(option));
                }
            });
        ui.ctx().data_mut(|d| d.insert_temp(kind_id, kind));
        if ui.button(tr("texturesets.channel-add")).clicked() {
            edits.push(ChannelEdit::Add(add_name.clone(), kind));
        }
    });
    let mut changed = false;
    for edit in edits {
        let result = match edit {
            ChannelEdit::Rename(old, new) => {
                rename_declared_channel(session, paint.as_deref_mut(), &old, &new)
            }
            ChannelEdit::ArmRemove(name) => {
                ui.ctx().data_mut(|d| d.insert_temp(pending_id, Some(name)));
                continue;
            }
            ChannelEdit::CancelRemove => {
                ui.ctx()
                    .data_mut(|d| d.remove::<Option<String>>(pending_id));
                continue;
            }
            ChannelEdit::Remove(name) => {
                ui.ctx()
                    .data_mut(|d| d.remove::<Option<String>>(pending_id));
                session
                    .remove_channel(&name)
                    .map(|_| ())
                    .map_err(|err| channel_error_text(&err))
            }
            ChannelEdit::Add(name, kind) => {
                let added = session.add_channel(&name, kind);
                if added.is_ok() {
                    ui.ctx().data_mut(|d| d.remove::<String>(add_id));
                }
                added.map_err(|err| channel_error_text(&err))
            }
        };
        match result {
            Ok(()) => {
                changed = true;
                ui.ctx().data_mut(|d| d.remove::<String>(error_id));
            }
            Err(reason) => {
                log::info!("channel edit refused on '{}': {reason}", session.name);
                ui.ctx().data_mut(|d| d.insert_temp(error_id, reason));
            }
        }
    }
    if let Some(error) = ui.ctx().data(|d| d.get_temp::<String>(error_id)) {
        ui.label(egui::RichText::new(error).color(umber_gui::theme::warn()));
    }
    changed
}

/// The catalog keys of [`texture_sets_panel_ui`]'s labelled rows, in draw
/// order (the set picker, the size combo, the Channels heading, the
/// per-channel heading): the
/// Properties rail's search vocabulary for the TextureSet context
/// (`rail-row-labels`; the inclusion rule is stated on
/// `brush_panel::ROW_LABEL_KEYS`). The per-channel rows are labelled by
/// channel name (data, not a catalog key), and the resize confirm, the
/// hints and the no-paint line are skipped. Static: the per-channel
/// heading stays listed when no channel row is drawn (the Brush list's
/// v1 boundary).
const TEXTURE_SET_LABEL_KEYS: &[&str] = &[
    "texturesets.set",
    "texturesets.size",
    "texturesets.channels",
    "texturesets.per-channel",
];

/// The TextureSet body's row labels, localized. Pure: no `Ui`, no paint
/// session.
fn texture_sets_row_labels() -> Vec<String> {
    TEXTURE_SET_LABEL_KEYS.iter().copied().map(tr).collect()
}

impl UmberApp {
    /// File > New / the toolbar button: resets the document-scoped state
    /// to the boot-fresh shape ([`AppState::reset_for_new`]) and rebuilds
    /// the paint session on the eframe-owned device/queue — the same
    /// default texture set + channel stack the boot builds, so no stroke,
    /// mask, or tile from the previous document survives. The viewport
    /// keeps its environment: the IBL is a studio asset, not document
    /// state (and the loaded mesh stays too — see `reset_for_new`'s
    /// boundary note).
    ///
    /// Unsaved work gates through the confirm window
    /// ([`Self::pending_new`]): Save offers the save dialog first,
    /// Discard resets now, Cancel disarms.
    fn new_project(&mut self) {
        if self.state.doc.is_dirty() && self.pending_new.is_none() {
            // Unsaved work exists: arm the confirm window instead of
            // discarding silently (the never-lose-work doctrine).
            self.pending_new = Some(false);
            log::info!("new project: unsaved edits — confirm dialog armed");
            return;
        }
        self.confirm_new_project();
    }

    /// The pixel autosave (C2-3): while the document has unsaved edits,
    /// every `recovery::AUTOSAVE_SECS` (never mid-stroke, never twice for
    /// the same edits) write a full snapshot into the state dir's
    /// recovery folder. The user's project dir, recents and journal are
    /// untouched (`write_project_files`).
    fn autosave_tick(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        // Every edit adds a history row (layer op or stroke), so the row
        // count is the edit generation.
        let generation = self.state.doc.session_history.len() as u64;
        let stroking = self.state.paint.as_ref().is_some_and(|p| p.is_stroking());
        if !self
            .autosave
            .due(now, generation, self.state.doc.is_dirty(), stroking)
        {
            return;
        }
        self.autosave.snapshotted(now, generation);
        let state = gpu_startup::state_dir();
        let dir = recovery::snapshot_dir(&state);
        match self.write_project_files(&dir) {
            Ok(_) => {
                let meta = recovery::RecoveryMeta {
                    source_project: self.state.project_dir.clone(),
                    mesh: self.state.mesh_path.clone(),
                    written_unix: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs()),
                };
                if let Err(e) = recovery::write_meta(&state, &meta) {
                    log::warn!("autosave meta not written: {e}");
                }
                log::info!("autosave snapshot: {}", dir.display());
            }
            Err(e) => log::warn!("autosave snapshot failed: {e}"),
        }
    }

    /// The launch-time offer (C2-3): a snapshot a previous run left (a
    /// crash, a kill) asks Recover / Discard once.
    fn recovery_prompt(&mut self, ctx: &egui::Context) {
        let Some(meta) = self.pending_recovery.clone() else {
            return;
        };
        let mut choice = None;
        egui::Window::new(tr("recovery.title"))
            .id(egui::Id::new("recovery-prompt"))
            .collapsible(false)
            .resizable(false)
            .min_width(320.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(tr("recovery.body"));
                if let Some(p) = &meta.source_project {
                    ui.weak(p.display().to_string());
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(tr("recovery.recover")).clicked() {
                        choice = Some(true);
                    }
                    if ui.button(tr("shell.new-confirm-discard")).clicked() {
                        choice = Some(false);
                    }
                });
            });
        match choice {
            Some(true) => {
                self.pending_recovery = None;
                self.recover(&meta);
            }
            Some(false) => {
                self.pending_recovery = None;
                recovery::discard(&gpu_startup::state_dir());
            }
            None => {}
        }
    }

    /// Opens the snapshot as the document: the mesh first (so the paint
    /// lands on it), then the snapshot project. The session then forgets
    /// the snapshot's directory: the project dir becomes the ORIGINAL
    /// project (when there was one) or none, so Ctrl+S never writes into
    /// the state dir, and the recovered work stays dirty until saved.
    fn recover(&mut self, meta: &recovery::RecoveryMeta) {
        if let Some(mesh) = meta.mesh.clone().filter(|p| p.is_file()) {
            self.load_mesh_path(mesh);
        }
        let snapshot = recovery::snapshot_dir(&gpu_startup::state_dir());
        self.open_project_at(snapshot.clone());
        if self.state.project_dir.as_deref() != Some(snapshot.as_path()) {
            // The open failed (logged by open_project_at): keep the
            // snapshot on disk for another try.
            return;
        }
        self.state.doc.detach_journal();
        self.state.project_dir = meta.source_project.clone().filter(|p| p.is_dir());
        if let Some(dir) = self.state.project_dir.clone() {
            let set = self.project_texture_set_name();
            let seq = self.state.doc.journal_seq();
            if let Err(e) = self.state.doc.attach_journal(&dir, &set, seq) {
                log::warn!("autosave journal unavailable: {e}");
            }
        }
        // The recovered state is not on disk anywhere the user chose.
        self.state.doc.dirty = true;
        self.recent.remove(&snapshot);
        self.save_recent();
    }

    /// Closes the window for real: marks the quit confirmed (so the next
    /// close request is not intercepted again) and asks the viewport to
    /// close.
    fn quit_now(&mut self, ctx: &egui::Context) {
        self.pending_quit = false;
        self.quit_confirmed = true;
        // A deliberate quit (Discard, or after a save): no crash to recover.
        recovery::discard(&gpu_startup::state_dir());
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// The File > New reset itself, post-confirmation (or when clean).
    fn confirm_new_project(&mut self) {
        self.pending_new = None;
        self.state.reset_for_new();
        // The boot shape (see `UmberApp::new`): a fresh default session on
        // the same device/queue, degrading to view-only with a logged
        // warning on feature-missing devices, never a failure. The old
        // session (its tiles, stroke history, masks) drops here.
        self.state.paint =
            match paint_state::PaintState::new(self.gpu.device.clone(), self.gpu.queue.clone()) {
                Ok(session) => Some(session),
                Err(err) => {
                    log::warn!("paint disabled: {err:#}");
                    None
                }
            };
        log::info!("new project: document reset (unsaved)");
    }

    /// Saves the document as a `.umber` project directory via a save
    /// dialog: one texture set (named from the loaded mesh), the
    /// layer stack + project settings through `umber_core::project`,
    /// plus the graph panel's graph as a `.mtlx` string (the additive
    /// wave-5 carry — omitted when the panel's graph is empty, so
    /// graph-less projects save exactly the old shape) and the postfx
    /// chain as the `postfx` settings carry (empty chains save the empty
    /// list, which loads back as the identity — the additive rule is
    /// load-compat: pre-postfx files simply lack the key), and the session's
    /// embedded material definitions (unreferenced ids ride along — a
    /// save-as-material entry not yet layered survives the save).
    ///
    /// Paint pixels ride along as the `paint/` sidecar
    /// (`save_paint_tiles`, after the `project.json` commit so the
    /// directory is guaranteed to exist).
    ///
    /// The saved texture set is the mesh-map import session set (its name
    /// retargeted to the mesh's set name, channels kept): user channels an
    /// earlier `<Set>_<suffix>` import created survive the save instead of
    /// being reset to the five defaults.
    /// Save (C2-4, Ctrl+S): re-saves SILENTLY to the open project's
    /// directory once it has one (the atomic manifest commit makes the
    /// in-place overwrite crash-safe); a never-saved document asks for a
    /// folder, which is Save As.
    fn save_project(&mut self) {
        match save_target(self.state.project_dir.as_deref()) {
            SaveTarget::InPlace(dir) => self.save_project_to(dir),
            SaveTarget::Ask => self.save_project_as(),
        }
    }

    /// Save As (Ctrl+Shift+S): always asks for a new directory.
    fn save_project_as(&mut self) {
        let set_name = self.project_texture_set_name();
        let Some(dir) = rfd::FileDialog::new()
            .set_file_name(format!("{set_name}.umber"))
            .save_file()
        else {
            return;
        };
        self.save_project_to(dir);
    }

    /// Writes the project (metadata + the paint sidecar) to `dir` and
    /// returns the stamped journal mark, WITHOUT touching the session's
    /// project dir, recents or journal: the shared core of a user save and
    /// an autosave snapshot (C2-3).
    fn write_project_files(&mut self, dir: &std::path::Path) -> Result<u64, String> {
        let set_name = self.project_texture_set_name();
        // Keep the import session set (and its user channels) as the saved
        // set: a rename keeps channels (see `retarget_set`). The paint
        // session's active set follows it (the saved set is the session
        // set — the mapping's active entry names it).
        self.state.mesh_import.retarget_set(&set_name);
        if let Some(paint) = self.state.paint.as_mut() {
            paint.set_active_set(&set_name);
            // File > New keeps the mesh but rebuilds the paint session with
            // tile 1001 in the placeholder set: the saved set adopts it, or
            // the save would persist 1001 -> placeholder (see load_mesh_path).
            paint.adopt_placeholder_tiles(&set_name);
        }
        // The stack's live layer ids: the version decision's (§6.3) and
        // the sidecar save's (§6.4) shared orphan filter.
        // Every set's ids (C2-9): the sidecar's orphan filter must keep the
        // parked sets' planes, or a multi-set save would prune them.
        let live: std::collections::HashSet<u64> = self
            .state
            .doc
            .all_sets()
            .iter()
            .flat_map(|(_, stack)| stack.layers.iter().map(|layer| layer.id))
            .chain(self.state.doc.stack.layers.iter().map(|layer| layer.id))
            .collect();
        // §6.3's minimal bump [M2]: version 2 iff this save stages a live
        // layer plane, else the default 1 (`ProjectModel::new`'s stamp —
        // headless/CLI sessions always write 1, §8 T24).
        let texture_set = self.state.mesh_import.session_set.clone();
        let graphs_mtlx = if self.state.graph.graph().nodes.is_empty() {
            Vec::new()
        } else {
            vec![self.state.graph.to_mtlx()]
        };
        // Every set (C2-9): the active one is the import session's set, the
        // parked ones their own saved channel lists (stage 4). A single-set
        // document writes exactly what it did before.
        let mut texture_sets = vec![texture_set];
        let mut layer_sets = vec![umber_core::project::TextureSetLayers {
            texture_set: set_name.clone(),
            stack: self.state.doc.stack.clone(),
        }];
        for (name, stack) in self.state.doc.all_sets() {
            if name == set_name || name == self.state.doc.active_set() {
                continue;
            }
            texture_sets.push(
                self.state
                    .parked_texture_sets
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| umber_core::TextureSet::new_default(name)),
            );
            layer_sets.push(umber_core::project::TextureSetLayers {
                texture_set: name.to_string(),
                stack: stack.clone(),
            });
        }
        let mut model = umber_core::project::ProjectModel::new(
            texture_sets,
            layer_sets,
            umber_core::project::ProjectSettings {
                active_texture_set: Some(set_name.clone()),
                display: self.state.display.clone(),
                postfx: postfx_panel::carry_from_chain(&self.state.postfx),
                symmetry: symmetry_carry_from(&self.brush_panel.symmetry),
                replay_exact: self
                    .state
                    .paint
                    .as_ref()
                    .map(|p| p.replay_exact())
                    .unwrap_or(false),
            },
        )
        .with_graphs_mtlx(graphs_mtlx)
        // Embedded material definitions (the session map — every definition
        // a material layer references is in there, so the saved project
        // evaluates identically on another machine).
        .with_material_defs_mtlx(self.state.material_defs.clone())
        // The journal high-water mark: every entry recorded so far is in
        // this saved state, so none may replay on top of it.
        .with_journal_seq(self.state.doc.journal_seq())
        // R-D1: persist the baker sync carry (per-set blocks + linked
        // groups) with the project; empty carry is not serialized.
        .with_bake_sync(self.state.bakes.sync_carry());
        if let Some(paint) = self.state.paint.as_ref() {
            model.version = paint_save_version(paint, &live);
        }
        match umber_core::project::save_to_dir(&model, dir) {
            Ok(()) => {
                log::info!("project saved: {}", dir.display());
                // The painted pixels ride along as the `paint/` sidecar,
                // after the commit so the directory exists (the paint
                // commit is atomic on its own; a failed one logs, keeps
                // the metadata save and leaves the old paint intact — the
                // cross-commit window is in the module docs).
                if let Some(paint) = self.state.paint.as_mut() {
                    // Layer-mask planes for deleted layers prune here, not
                    // in the sidecar walk: only live layers' masks commit
                    // (a re-save never resurrects a detached mask — the
                    // apply step prunes whatever the manifest omits). The
                    // same `live` set filters orphan pixel planes in the
                    // sidecar walk itself (§6.4).
                    paint.prune_layer_masks(&live);
                    // Still-dormant layers ride the v2 header's `# dormant`
                    // lines (§6.3): only live fill/material ids, sorted by
                    // the formatter.
                    let dormant: Vec<u64> = self
                        .state
                        .dormant
                        .iter()
                        .filter(|id| {
                            live.contains(*id)
                                && self.state.doc.stack.layer(**id).is_some_and(|layer| {
                                    matches!(
                                        layer.kind,
                                        umber_core::LayerKind::Fill
                                            | umber_core::LayerKind::Material
                                    )
                                })
                        })
                        .copied()
                        .collect();
                    let tiles = save_paint_tiles(paint, dir, &live, &dormant);
                    log::info!("paint saved: {tiles} tile(s)");
                    // The quick masks ride the same paint/ sidecar
                    // (paint/quick_mask/, the 2026-10-31 persistence
                    // kill): a second commit point right after the paint
                    // one — a crash between them keeps the old masks.
                    match save_quick_masks(paint, dir) {
                        Ok(sets) => log::info!("quick masks saved: {sets} set(s)"),
                        Err(e) => log::warn!("quick mask save not committed: {e:#}"),
                    }
                }
                Ok(model.journal_seq)
            }
            Err(e) => Err(e.to_string()),
        }
    }

    /// The save itself, to `dir`: write, then make `dir` the session's
    /// project (recents, journal) and drop any recovery snapshot (C2-3).
    fn save_project_to(&mut self, dir: PathBuf) {
        let set_name = self.project_texture_set_name();
        match self.write_project_files(&dir) {
            Ok(journal_seq) => {
                // The import Apply path (and future drops) now have a
                // content-hash store to write into.
                self.state.project_dir = Some(dir.clone());
                self.note_recent(&dir);
                // From here on the document journals into `dir`, its seq
                // continuing past the stamped mark (a Save As clears the
                // old directory's journal — `dir` now holds those edits).
                if let Err(e) = self.state.doc.attach_journal(&dir, &set_name, journal_seq) {
                    log::warn!("autosave journal unavailable: {e}");
                }
                // On disk now: the crash snapshot is redundant.
                recovery::discard(&gpu_startup::state_dir());
            }
            Err(e) => {
                log::error!("project save failed: {e}");
                self.notify_error("notice.save-failed", &e.to_string());
            }
        }
    }

    /// Loads a `.umber` project directory (recovering any autosave
    /// journal a crash left — see `umber_core::journal`): restores the
    /// active texture set's layer stack into the document (undo history
    /// starts fresh; the journal is session-scoped by design), the paint
    /// sidecar's pixels into the paint session (`load_paint_tiles` — the
    /// stroke-undo history restarts empty with them), attaches
    /// the project's autosave journal, the carried postfx chain into the
    /// Display panel's postfx section, and the first carried
    /// `.mtlx` graph into the graph panel (a parse failure keeps the
    /// current panel graph and logs — the panel's status line says so).
    /// File ▸ Recent: the submenu of recent project dirs, most recent
    /// first (missing ones greyed with the reason), plus Clear. Returns
    /// the dir to open. With an empty list the entry draws disabled.
    fn recent_menu(&mut self, ui: &mut Ui) -> Option<PathBuf> {
        if self.recent.paths().is_empty() {
            ui.add_enabled(false, egui::Button::new(tr("menu.recent")))
                .on_disabled_hover_text(tr("menu.recent-empty"));
            return None;
        }
        let mut open = None;
        let mut clear = false;
        ui.menu_button(tr("menu.recent"), |ui| {
            for (path, exists) in self.recent.existing(std::path::Path::exists) {
                let row = ui
                    .add_enabled(exists, egui::Button::new(recent::display_name(path)))
                    .on_hover_text(path.display().to_string())
                    .on_disabled_hover_text(tr("menu.recent-missing"));
                if row.clicked() {
                    open = Some(path.to_path_buf());
                }
            }
            ui.separator();
            if ui.button(tr("menu.recent-clear")).clicked() {
                clear = true;
            }
        });
        if clear {
            self.recent.clear();
            self.save_recent();
            ui.close();
        }
        open
    }

    /// Switches the dock to workspace `to`, leaving any focus mode first so
    /// the outgoing workspace stores its real layout.
    fn switch_workspace(&mut self, to: workspaces::Workspace) {
        self.focus.restore(&mut self.dock);
        self.rails.restore_all(&mut self.dock);
        if self.workspaces.switch(to, &mut self.dock) {
            self.save_layouts();
        }
    }

    /// Persists every workspace's layout (exit + workspace switch). Saved
    /// out of any focus mode, so the one-tab stand-in is never what
    /// reopens. A failure only logs.
    fn save_layouts(&mut self) {
        let live = self.rails.unfolded(self.focus.real_layout(&self.dock));
        let saved = self.workspaces.snapshot(&live);
        if let Err(e) = workspaces::save_layouts(&layouts_path(), &saved) {
            log::warn!("layouts not saved: {e}");
        }
    }

    /// Folds the `side` column into an icon rail, or unfolds it (UI/UX
    /// U7, Window ▸ Fold / `window.fold_left|right`). Leaves a focus mode
    /// first, like every layout edit. No column on that side: a no-op.
    pub fn toggle_fold(&mut self, side: dock_rail::Side) {
        self.focus.restore(&mut self.dock);
        if self.rails.toggle(&mut self.dock, side, Panel::is_protected) {
            self.save_layouts();
        }
    }

    /// Shift+Space (U3): opens the brush popup at the last pointer
    /// position, or closes it when open.
    fn toggle_brush_popup(&mut self) {
        self.brush_popup = match self.brush_popup {
            Some(_) => None,
            None => Some(self.last_pointer.unwrap_or(egui::pos2(480.0, 360.0))),
        };
    }

    fn open_project(&mut self) {
        let Some(dir) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        self.open_project_at(dir);
    }

    /// Records `dir` as the most recent project and persists the list (a
    /// write failure only logs: the list is a convenience).
    fn note_recent(&mut self, dir: &std::path::Path) {
        if self.recent.note(dir) {
            self.save_recent();
        }
    }

    fn save_recent(&self) {
        if let Some(path) = recent::recent_path() {
            if let Err(e) = self.recent.save(&path) {
                log::warn!("recent projects not saved: {e}");
            }
        }
    }

    /// [`Self::open_project`]'s body for a known dir (the dialog, or a
    /// File ▸ Recent row).
    fn open_project_at(&mut self, dir: PathBuf) {
        match umber_core::project::load_from_dir(&dir) {
            Ok(model) => {
                // R-D1: restore the baker sync carry (groups + per-set
                // blocks) into the Bakes panel before anything reads it.
                self.state.bakes.load_sync_carry(&model.bake_sync);
                let active = model
                    .settings
                    .active_texture_set
                    .or_else(|| model.texture_sets.first().map(|ts| ts.name.clone()));
                let Some(name) = active else {
                    log::error!("project has no texture sets: {}", dir.display());
                    return;
                };
                let Some(entry) = model.layers.iter().find(|l| l.texture_set == name) else {
                    log::error!("texture set {name:?} has no layers entry");
                    return;
                };
                // Every set's stack (C2-9): `name` live, the rest parked.
                let sets: Vec<(String, umber_core::LayerStack)> = model
                    .layers
                    .iter()
                    .map(|l| (l.texture_set.clone(), l.stack.clone()))
                    .collect();
                // Each parked set's channel list (C2-9 stage 4).
                self.state.parked_texture_sets = model
                    .texture_sets
                    .iter()
                    .filter(|ts| ts.name != name)
                    .map(|ts| (ts.name.clone(), ts.clone()))
                    .collect();
                if sets.len() > 1 {
                    self.state.doc.load_sets(sets, &name);
                } else {
                    self.state.doc.load_stack(entry.stack.clone());
                }
                // The import session set restores the saved set wholesale
                // (channels included — user channels from earlier imports
                // survive the open); unknown-name fallback is the default.
                // The paint session's active set follows it (new tiles join
                // the opened set; the sidecar re-derives the rest).
                if let Some(saved) = model.texture_sets.iter().find(|ts| ts.name == name) {
                    self.state.mesh_import.set_session_set(saved.clone());
                } else {
                    self.state
                        .mesh_import
                        .set_session_set(umber_core::TextureSet::new_default(&name));
                }
                if let Some(paint) = self.state.paint.as_mut() {
                    paint.set_active_set(&name);
                }
                self.state.project_dir = Some(dir.clone());
                self.note_recent(&dir);
                // `load_from_dir` already replayed + truncated any journal
                // a crash left behind; resume journaling from its mark.
                if let Err(e) = self
                    .state
                    .doc
                    .attach_journal(&dir, &name, model.journal_seq)
                {
                    log::warn!("autosave journal unavailable: {e}");
                }
                // Hand-edited files can carry out-of-range values; the
                // sliders' ranges are the contract.
                self.state.display = model.settings.display.sanitized();
                self.state.display_lut.mark_display_lut_dirty();
                // The carried postfx chain (the conversion clamps — the
                // same hand-edited-file rule). No dirty flag: the viewport
                // reads the chain every frame and `PostStack` builds a
                // newly-seen kind on first use (params ride uniforms).
                self.state.postfx = postfx_panel::chain_from_carry(&model.settings.postfx);
                // The carried symmetry (the mirror + radial settings
                // adopt into the brush panel; the paint session syncs
                // on the next stroke through its own adoption path).
                self.brush_panel.symmetry = symmetry_from_carry(&model.settings.symmetry);
                // The replay-exact flag: adopt into the paint session so
                // stroke replay (path tool, undo/redo, journal recovery)
                // uses deterministic RNG and iteration order when enabled.
                if let Some(paint) = self.state.paint.as_mut() {
                    paint.set_replay_exact(model.settings.replay_exact);
                }
                // The painted pixels (or a clear to transparent when the
                // project predates the sidecar — never the previous
                // document's paint). The session lifecycle (§6.3 [M10])
                // clears every layer-owned plane BEFORE the sidecar load:
                // layer ids restart at 0 in every LayerStack, so pixel
                // state keyed by id must not outlive its document.
                // Every loaded set's ids (C2-9): planes of parked sets load too.
                let live: std::collections::HashSet<u64> = self
                    .state
                    .doc
                    .all_sets()
                    .iter()
                    .flat_map(|(_, stack)| stack.layers.iter().map(|layer| layer.id))
                    .chain(self.state.doc.stack.layers.iter().map(|layer| layer.id))
                    .collect();
                // The paint commit's provenance header (§6.1 [B2, M11]):
                // v2 + `# dormant` lines, or legacy (absent/unreadable
                // counts as v1 — erring toward dormancy).
                let (header_v2, header_dormant) =
                    std::fs::read_to_string(paint_manifest_path(&dir))
                        .ok()
                        .map(|text| parse_manifest_header(&text))
                        .unwrap_or((false, Vec::new()));
                let mut base_nonempty = false;
                if let Some(paint) = self.state.paint.as_mut() {
                    paint.clear_layer_planes();
                    let report = load_paint_tiles_reported(paint, &dir, &live);
                    base_nonempty = report.base_nonempty;
                    log::info!("paint restored: {} tile(s)", report.restored);
                    // Masks restore session-side keyed by layer id: drop
                    // whatever the loaded stack no longer holds, so a
                    // previous document's masks never gate the new one.
                    paint.prune_layer_masks(&live);
                    // The quick masks restore from the paint/ sidecar's
                    // quick_mask/ subdir (2026-10-31 persistence kill);
                    // projects saved before it simply restore zero.
                    let masks = load_quick_masks(paint, &dir);
                    log::info!("quick masks restored: {masks} set(s)");
                }
                // Session pixel state keyed by layer id dies with the
                // document: queued import publishes (another document's
                // ids), Base visibility, dormancy, badges and the snapshot
                // baseline all reset. Fill and vector evaluation caches
                // reset too, so document B cannot inherit document A's
                // dirty queue or tile bytes.
                self.state.mesh_import.to_publish.clear();
                self.state.fill_states = fill_layer::FillLayerStates::default();
                self.state.vector_states = fill_layer::VectorLayerStates::default();
                self.state.vector_edit.clear();
                self.state.base_visible = true;
                self.state.dormant.clear();
                self.state.prev_snapshot = None;
                self.state.fill_badges.clear();
                self.state.import_badges.clear();
                if let Some(doc) = model.graphs_mtlx.first() {
                    if self.state.graph.load_mtlx(doc) {
                        log::info!("project graph restored into the Graph panel");
                    } else {
                        log::error!(
                            "project graph failed to parse; panel graph unchanged: {}",
                            self.state.graph.status()
                        );
                    }
                }
                // Embedded material definitions: the session copy the frame
                // refresh and the Layers panel read (a pre-material project
                // simply carries none).
                self.state.material_defs = model.material_defs_mtlx.clone();
                // Project-open seeding is CLEAN (design §2): the paint
                // sidecars already hold the published result, so
                // re-publishing on open would double-count over the legacy
                // Base. `ensure_open` inserts every fill/material state
                // clean; then §6.3's dormancy decides (§8 T18/T31):
                // dormant layers stay clean AND badged (their pre-v2
                // result lives in Base — never re-evaluated until an
                // explicit edit), v2 planeless layers seed DIRTY (their
                // result lives nowhere). Without a paint session there is
                // nothing to size against — states materialize dirty at
                // runtime instead.
                if let Some(paint) = self.state.paint.as_ref() {
                    let size = paint.size_of_set(&name);
                    let planed: std::collections::HashSet<u64> = paint
                        .planes_present()
                        .into_iter()
                        .filter_map(|(owner, _, _)| match owner {
                            paint_state::PlaneOwner::Layer(id) => Some(id),
                            paint_state::PlaneOwner::Base => None,
                        })
                        .collect();
                    let vector_tiles = paint.tiles_of_set(&name);
                    let vector_planes = paint.planes_present();
                    let vector_complete = |layer_id| {
                        fill_layer::vector_planes_complete(&vector_planes, layer_id, &vector_tiles)
                    };
                    // Borrow-split: the layer rows clone out first (the
                    // seeding mutates sibling state below).
                    let rows: Vec<OpenSeedRow> = self
                        .state
                        .doc
                        .stack
                        .layers
                        .iter()
                        .map(|layer| {
                            (
                                layer.id,
                                layer.kind.clone(),
                                layer.fill.clone(),
                                layer.material.clone(),
                                layer.blend_mode,
                                layer.opacity,
                            )
                        })
                        .collect();
                    for (id, kind, fill, material, blend, opacity) in &rows {
                        let has_planes = planed.contains(id);
                        let listed = header_dormant.contains(id);
                        match kind {
                            umber_core::LayerKind::Fill => {
                                if let Some(params) = fill {
                                    let complete = fill_layer::fill_planes_complete(
                                        &vector_planes,
                                        *id,
                                        &params.channel,
                                        &vector_tiles,
                                    );
                                    self.state
                                        .fill_states
                                        .ensure_seeded(*id, params, *blend, *opacity, complete);
                                    match dormancy_for(complete, header_v2, listed, base_nonempty) {
                                        LayerDormancy::Dormant => {
                                            self.state.dormant.insert(*id);
                                        }
                                        LayerDormancy::Dirty => {
                                            self.state.fill_states.mark_dirty(*id);
                                        }
                                        LayerDormancy::Clean => {}
                                    }
                                }
                            }
                            umber_core::LayerKind::Material => {
                                if let Some(params) = material {
                                    let def = self
                                        .state
                                        .material_defs
                                        .get(&params.material_id)
                                        .cloned()
                                        .unwrap_or_default();
                                    self.state
                                        .material_states
                                        .ensure_open(*id, params, &def, size);
                                    match dormancy_for(has_planes, header_v2, listed, base_nonempty)
                                    {
                                        LayerDormancy::Dormant => {
                                            self.state.dormant.insert(*id);
                                        }
                                        LayerDormancy::Dirty => {
                                            self.state.material_states.mark_dirty(*id);
                                        }
                                        LayerDormancy::Clean => {}
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    // Vectors have no legacy pre-v2/Base dormancy case:
                    // restored planes seed clean; planeless vectors evaluate
                    // without waiting for a mesh (K2).
                    for layer in &self.state.doc.stack.layers {
                        if !matches!(layer.kind, umber_core::LayerKind::Vector) {
                            continue;
                        }
                        let Some(params) = layer.vector.clone() else {
                            continue;
                        };
                        self.state.vector_states.ensure_open(layer.id, &params);
                        if !vector_complete(layer.id) {
                            self.state.vector_states.mark_dirty(layer.id);
                        }
                    }
                    // The size-census baseline: set now, so the first frame's
                    // adoption sees no change and marks nothing dirty.
                    let census: Vec<(String, (u32, u32))> = self
                        .state
                        .mesh_import
                        .session_set
                        .channels
                        .iter()
                        .map(|channel| {
                            (
                                channel.name.clone(),
                                paint.size_of_channel(&name, &channel.name),
                            )
                        })
                        .collect();
                    self.state.material_sizes = Some((size, census));
                }
                log::info!(
                    "project loaded: {} ({} layers in {name:?})",
                    dir.display(),
                    self.state.doc.stack.layers.len()
                );
            }
            Err(e) => {
                log::error!("project load failed: {e}");
                self.notify_error("notice.open-failed", &e.to_string());
                // A dir that exists but no longer loads (not a project any
                // more, corrupt) leaves File ▸ Recent: it would fail again.
                if self.recent.remove(&dir) {
                    self.save_recent();
                }
            }
        }
    }
}

/// Turns the Bakes panel's record list into "newly landed Curvature maps"
/// exactly once each. A record is new when its `(path, modified time)`
/// was not seen before, so a re-bake to the same path (newer mtime) is
/// loaded again, and an unchanged list loads nothing.
#[derive(Debug, Default)]
struct CurvatureFeed {
    seen: std::collections::BTreeMap<std::path::PathBuf, std::time::SystemTime>,
}

impl CurvatureFeed {
    fn take_new(&mut self, records: &[bakes_panel::BakeRecord]) -> Vec<(u16, std::path::PathBuf)> {
        let mut out = Vec::new();
        for r in records {
            if r.selection != Some(bakes_panel::BakeSelection::Curvature) {
                continue;
            }
            let Ok(mtime) = std::fs::metadata(&r.path).and_then(|m| m.modified()) else {
                continue;
            };
            if self.seen.get(&r.path) != Some(&mtime) {
                self.seen.insert(r.path.clone(), mtime);
                out.push((r.tile, r.path.clone()));
            }
        }
        out
    }
}

/// The workspace layouts file (GUI plan g5-workspaces): the state dir.
fn layouts_path() -> PathBuf {
    gpu_startup::state_dir().join("layouts.json")
}

impl eframe::App for UmberApp {
    /// Last chance to persist the dock: the workspace layouts.
    fn on_exit(&mut self) {
        self.save_layouts();
    }

    /// Bare Tab with nothing focused is Hide UI (Painter's Tab), not
    /// egui's "focus the first widget". Taken out of the input here, before
    /// egui's focus logic runs on it; Tab inside a focused widget still
    /// moves focus as usual.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        // Preferences ▸ Keymap capturing a binding owns the keyboard: the
        // press is taken before egui and the shortcut poll see it, so it
        // never fires the action it is about to be bound away from.
        if self.prefs_open && self.keymap_editor.intercept(&mut raw_input.events) {
            ctx.request_repaint();
            return;
        }
        if ctx.memory(|m| m.focused().is_some()) {
            return;
        }
        // Only while bare Tab is still Hide UI (a keymap override may have
        // moved it).
        let tab = actions::resolve(egui::Key::Tab, egui::Modifiers::NONE);
        if tab != Some(toolbar::ShellAction::ToggleHideUi) {
            return;
        }
        let before = raw_input.events.len();
        raw_input.events.retain(|e| {
            !matches!(
                e,
                egui::Event::Key {
                    key: egui::Key::Tab,
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.is_none()
            )
        });
        if raw_input.events.len() != before {
            self.tab_hide_pending = true;
        }
    }

    /// The window clear: the theme's app background (U4). eframe's
    /// default is a fixed near-black, and the menu bar draws on the root
    /// `Ui` with no panel fill of its own, so under Light the top bar
    /// stayed black.
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.extreme_bg_color.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        // The on_begin_pass half of the OS-bitmap cursor lifecycle
        // (photocraft #1's plugin): any widget may set a cursor image
        // during the pass; clearing here first keeps the normal cursor
        // everywhere except where the viewport sets the brush bitmap.
        ui.ctx().set_cursor_image(None);
        profiling::scope!("frame");
        // Graph-commit drain (L6): a finished graph command queues its
        // History-window row on the panel (which owns the graph journal)
        // and the rows live on the document. Drained at the TOP of the
        // frame — before any menu/toolbar/key dispatch below — so a Ctrl+Z
        // this frame sees the row it should undo; the stroke drain's rule
        // (later in this fn), moved earlier because the lib-side unified undo
        // cannot reach the bin-only panel to drain it itself.
        self.drain_graph_commits();
        // Control channel (queue row 153 steps 3-4): drain the UI-thread
        // request queue at the top of the frame — the UMBER_THEME_FILE
        // poll's pattern. Inspect reads app state; screenshot sends
        // ViewportCommand::Screenshot and stashes the reply sender.
        let screenshot_armed_this_pass = self.drain_control(ui.ctx());
        // W-B2: Esc cancels a live stroke (paint or quick-mask; retouch is
        // the documented no-op — cancel_stroke returns false). The engine's
        // cancel latch keeps a held primary from re-stroking until release;
        // the release clear below runs before any panel sees input. The
        // app-level Esc handlers stand down for this frame when a stroke
        // ate it (the design note's precedence ruling).
        let mut stroke_ate_esc = false;
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            if let Some(paint) = self.state.paint.as_mut() {
                if paint.is_stroking() {
                    stroke_ate_esc = paint.cancel_stroke();
                }
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            if let Some(paint) = self.state.paint.as_mut() {
                paint.clear_stroke_cancel();
            }
        }
        // W-B3: the mask section's "Fill from image…" request — dialog,
        // decode, engine hook and undo push need shell services, so they
        // live here (the viewport's take_home_action split).
        if self.brush_panel.mask_fill_requested {
            self.brush_panel.mask_fill_requested = false;
            self.mask_fill_from_image();
        }
        // A vector drag must finish on primary release even if the UV tab was
        // hidden before its handle could emit `drag_stopped` (K3). The editor's
        // document-baseline check still wins if another command edited the path.
        let primary_released = ui.ctx().input(|input| input.pointer.primary_released());
        self.state
            .vector_edit
            .finish_on_primary_release(&mut self.state.doc, primary_released);
        // DPI runtime watcher (ROADMAP "DPI runtime re-raster", landed
        // 2026-11-16): when `pixels_per_point` crosses the 1.75 hidpi
        // boundary mid-session (window dragged to another monitor), reload
        // the icon atlas at the new density and force a repaint so the
        // viewport re-rasterizes at the new scale. Under `ui_scale_auto`
        // egui's zoom already follows `pixels_per_point`; under a manual
        // `ui_scale` the zoom stays pinned by `style_delta` below.
        let ppp = ui.ctx().input(|i| i.pixels_per_point);
        let hidpi = preferences::hidpi_class(ppp);
        if hidpi != self.last_hidpi {
            self.last_hidpi = hidpi;
            self.icons =
                umber_gui::icons::load_baked_atlas_merged(ui.ctx(), hidpi).unwrap_or_else(|err| {
                    log::warn!("icon atlas reload unavailable ({err}); keeping the previous atlas");
                    std::mem::replace(&mut self.icons, umber_gui::IconAtlas::empty())
                });
            ui.ctx().request_repaint();
        }
        // Screenshot replies carry the requesting generation. Stale and
        // duplicate events are ignored without disturbing the live slot.
        let shots = ui.ctx().input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Screenshot {
                        user_data, image, ..
                    } => Some((user_data.clone(), image.clone())),
                    _ => None,
                })
                .collect::<Vec<_>>()
        });
        for (user_data, image) in shots {
            if let Some(reply) = take_matching_screenshot(&mut self.pending_screenshot, &user_data)
            {
                let _ = reply.reply.send(control::screenshot_reply(&image));
            }
        }
        // A single Screenshot command can be consumed without delivering its
        // event when the desktop is otherwise idle. Retry only after the
        // initial-arm pass, pace repaints, and clear the slot at the deadline
        // even when no event ever arrives.
        let screenshot_now = std::time::Instant::now();
        match screenshot_retry_action(
            self.pending_screenshot.as_ref(),
            screenshot_now,
            screenshot_armed_this_pass,
        ) {
            ScreenshotRetryAction::Idle => {}
            ScreenshotRetryAction::Wait => {
                if let Some(pending) = &self.pending_screenshot {
                    ui.ctx().request_repaint_after(
                        pending.next_retry.saturating_duration_since(screenshot_now),
                    );
                }
            }
            ScreenshotRetryAction::Expire => {
                if let Some(pending) = self.pending_screenshot.take() {
                    let _ = pending.reply.send(Err(format!(
                        "screenshot timed out after {:?} (generation {})",
                        control::UI_REPLY_TIMEOUT,
                        pending.generation
                    )));
                }
            }
            ScreenshotRetryAction::Arm(generation) => {
                if let Some(pending) = self.pending_screenshot.as_mut() {
                    pending.next_retry = screenshot_now + SCREENSHOT_RETRY_INTERVAL;
                }
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::new(
                        generation,
                    )));
                ui.ctx().request_repaint_after(SCREENSHOT_RETRY_INTERVAL);
            }
        }
        // Crash-safe GPU startup: the 3rd frame confirms the backend.
        gpu_startup::note_frame();
        // The Umber style on BOTH OS-theme branches, once (GUI plan G0
        // g0-style: an OS light/dark flip can no longer swap egui's stock
        // palette in). Chrome panels still apply their own density.
        // U4: the resolved theme (the preference, or the OS appearance
        // under Follow OS) re-applies whenever it changes.
        let os_dark = ui.ctx().system_theme() != Some(egui::Theme::Light);
        let want = preferences::resolve_theme(self.prefs.theme, os_dark);
        if !self.style_installed
            || self.applied_theme != Some(want)
            || self.applied_accent != Some(self.prefs.accent)
        {
            umber_gui::theme::apply_matrix(
                ui.ctx(),
                want,
                self.prefs.accent,
                umber_gui::Density::Comfortable,
                1.0,
            );
            self.applied_theme = Some(want);
            self.applied_accent = Some(self.prefs.accent);
            self.style_installed = true;
        }
        // Debug-only live theme reload (g0-style): UMBER_THEME_FILE polled
        // every 400 ms; an mtime change re-applies the style over the
        // file's tokens.
        #[cfg(debug_assertions)]
        self.poll_theme_file(ui.ctx(), ui.input(|i| i.time));
        // Async bake (wave 5): drain a finished bake job here, not only in
        // the Bakes tab's `show` (egui_dock skips hidden tabs), and keep
        // frames coming while one runs — egui otherwise repaints only on
        // input, so the result would sit until the mouse moved. (The click
        // frame itself starts the job after this poll; the tab's spinner
        // requests the next frame, and this keeps it going from there.)
        // The File > New confirm (the dirty-document gate): one small
        // centered window — Save (the save dialog, then the reset),
        // Discard (reset now), Cancel (disarm). Nothing else in the
        // shell is blocked: egui has no true modal in 0.36, and a
        // half-modal that blocks input would fight the dock — the
        // dialog is the honest v1 shape (the Perf HUD's Window
        // precedent).
        // The quit guard (C2-1): a close with unsaved edits is cancelled and
        // asks first, the File ▸ New confirm shape. Every close path
        // (the window's ✕, Alt+F4, the OS) arrives as `close_requested`.
        self.autosave_tick(ui.ctx());
        self.recovery_prompt(ui.ctx());
        let close_requested = ui.ctx().input(|i| i.viewport().close_requested());
        match quit_decision(
            close_requested,
            self.state.doc.is_dirty(),
            self.quit_confirmed,
        ) {
            QuitDecision::Allow => {
                if close_requested && !self.state.doc.is_dirty() {
                    // A clean close: nothing unsaved, nothing to recover.
                    recovery::discard(&gpu_startup::state_dir());
                }
            }
            QuitDecision::AskFirst => {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pending_quit = true;
            }
        }
        if self.pending_quit {
            let mut choice = None;
            egui::Window::new(tr("shell.new-confirm-title"))
                .id(egui::Id::new("quit-guard"))
                .collapsible(false)
                .resizable(false)
                .min_width(280.0)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ui.ctx(), |ui| {
                    ui.label(tr("shell.new-confirm-body"));
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button(tr("shell.new-confirm-save")).clicked() {
                            choice = Some(QuitChoice::Save);
                        }
                        if ui.button(tr("shell.new-confirm-discard")).clicked() {
                            choice = Some(QuitChoice::Discard);
                        }
                        if ui.button(tr("shell.new-confirm-cancel")).clicked() {
                            choice = Some(QuitChoice::Cancel);
                        }
                    });
                });
            match choice {
                Some(QuitChoice::Save) => {
                    // Ctrl+S semantics: in place if the project has a
                    // directory, else the dialog. Quit only if it saved.
                    self.save_project();
                    if !self.state.doc.is_dirty() {
                        self.quit_now(ui.ctx());
                    }
                }
                Some(QuitChoice::Discard) => self.quit_now(ui.ctx()),
                Some(QuitChoice::Cancel) => self.pending_quit = false,
                None => {}
            }
        }
        if self.pending_new.is_some() {
            use egui::Window;
            Window::new(tr("shell.new-confirm-title"))
                .collapsible(false)
                .resizable(false)
                .min_width(280.0)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ui.ctx(), |ui| {
                    ui.label(tr("shell.new-confirm-body"));
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button(tr("shell.new-confirm-save")).clicked() {
                            // Save-then-reset: the save dialog runs
                            // (rfd, modal at the OS level), then the
                            // document is on-disk current — the reset
                            // proceeds this frame.
                            self.save_project();
                            if !self.state.doc.is_dirty() {
                                self.confirm_new_project();
                            }
                        }
                        if ui.button(tr("shell.new-confirm-discard")).clicked() {
                            self.confirm_new_project();
                        }
                        if ui.button(tr("shell.new-confirm-cancel")).clicked() {
                            self.pending_new = None;
                        }
                    });
                });
        }
        // File ▸ Revert: reopen the saved project, discarding the edits —
        // through the same confirm-window shape File ▸ New uses.
        if self.pending_revert {
            let mut close = false;
            egui::Window::new(tr("menu.revert-confirm-title"))
                .collapsible(false)
                .resizable(false)
                .min_width(280.0)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ui.ctx(), |ui| {
                    ui.label(tr("menu.revert-confirm-body"));
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button(tr("menu.revert")).clicked() {
                            if let Some(dir) = self.state.project_dir.clone() {
                                self.open_project_at(dir);
                            }
                            close = true;
                        }
                        if ui.button(tr("shell.new-confirm-cancel")).clicked() {
                            close = true;
                        }
                    });
                });
            if close {
                self.pending_revert = false;
            }
        }
        if self.shortcuts_open {
            // The same rows `docs/user/keyboard.md` is generated from
            // (`actions::shortcut_rows`), in this platform's spelling.
            let is_mac = cfg!(target_os = "macos");
            let mut open = true;
            egui::Window::new(tr("menu.shortcuts"))
                .open(&mut open)
                .collapsible(false)
                .default_width(520.0)
                .show(ui.ctx(), |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(420.0)
                        .show(ui, |ui| {
                            egui::Grid::new("shortcuts-grid")
                                .striped(true)
                                .num_columns(3)
                                .show(ui, |ui| {
                                    for (key, text, scope) in actions::shortcut_rows(is_mac) {
                                        ui.monospace(key);
                                        ui.label(text);
                                        ui.weak(scope);
                                        ui.end_row();
                                    }
                                });
                        });
                });
            self.shortcuts_open = open;
        }
        if self.about_open {
            let info = self.gpu.adapter.get_info();
            let about = shell_menu::AboutInfo::new(info.name, format!("{:?}", info.backend));
            let mut open = true;
            let mut close = false;
            egui::Window::new(tr("menu.about"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    for line in about.lines() {
                        ui.monospace(line);
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button(tr("menu.about-copy")).clicked() {
                            ui.ctx().copy_text(about.lines().join("\n"));
                        }
                        if ui.button(tr("menu.about-close")).clicked() {
                            close = true;
                        }
                    });
                });
            self.about_open = open && !close;
        }
        let was_baking = self.state.prev_baking;
        let still_baking = self.state.bakes.poll_job();
        // Every landed outcome is queued at the drain itself, so a new bake
        // starting before this shell poll cannot erase the old job's row.
        for failed in self.state.bakes.take_job_history() {
            history_panel::record_job_result(
                &mut self.state.doc,
                history_panel::HistoryKind::Bake,
                failed,
            );
        }
        if still_baking {
            self.state.prev_baking = true;
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(100));
        }
        if history_panel::job_completed(was_baking, still_baking) {
            self.state.prev_baking = false;
            // Check if it was a high-poly bake with auto-cage.
            if let Some(cage) = self.state.bakes.last_cage() {
                if let Some(mesh) = self.state.mesh.as_ref() {
                    self.state
                        .viewport
                        .set_cage_wire(&self.gpu, mesh, &cage.offsets);
                }
            }
            self.state.prev_baking = false;
        }
        // The cavity mask's input (brush-wiring cavity half): each landed
        // Curvature bake loads into the paint session for its tile, once
        // per landing (`take_landed_curvature` drains). The PNG is sRGB-
        // encoded on disk; `curvature_png_to_linear` restores the bake's
        // linear `g`. A failed read or a size mismatch logs and leaves the
        // mask inert on that tile (the panel shows the bake hint).
        // `last_records()` is the panel's public record list (bakes_panel.rs
        // is another session's lock right now); `curvature_feed` keeps the
        // once-per-landing rule on this side, keyed by path + file mtime.
        let landed = self
            .curvature_feed
            .take_new(self.state.bakes.last_records());
        for (tile, path) in landed {
            let Some(paint) = self.state.paint.as_mut() else {
                break;
            };
            match umber_export::png::read_png_rgba8(&path) {
                Ok((w, h, mut rgba)) => {
                    umber_paint::paint_state::curvature_png_to_linear(&mut rgba);
                    if !paint.set_curvature_map(tile, w, h, rgba) {
                        log::warn!(
                            "cavity: curvature map {} ({w}x{h}) does not match tile {tile}'s paint size",
                            path.display()
                        );
                    }
                }
                Err(e) => log::warn!("cavity: cannot read {}: {e}", path.display()),
            }
        }
        // Mesh-map import drops (§7 P1 row): drain here, not only in the
        // Assets tab's `show` (egui_dock skips hidden tabs — same pattern
        // as the async bake poll above), so a folder dropped while Assets
        // is hidden still routes.
        // (Mesh files are filtered out there; `load_dropped_mesh` takes them.)
        self.state.mesh_import.poll_drops(ui.ctx());
        // PSD drops route the same frame (the state's scan filters .psd;
        // mesh files were taken above).
        self.state.psd_import.poll_drops(ui.ctx());
        self.state.spp_import.poll_drops(ui.ctx());
        self.load_dropped_mesh(ui.ctx());
        // g7-polish-batch: the held-key poll runs BEFORE the registry so
        // it sees the raw E / Space down-up pair (`poll_shortcuts`
        // consumes the events the hold resolved; this poll only peeks,
        // so nothing else loses an event). A returned tool rides the
        // same SelectTool dispatch the E registry binding uses.
        let mut actions = toolbar::poll_temp_keys(
            ui.ctx(),
            &mut self.state.temp_tools,
            toolbar::ToolKind::of(&self.brush_panel.tool),
        );
        // Shell shortcuts (`toolbar`'s key table): the overlay keys (W
        // wireframe, G grid — Wave-4 item 7), V lit ↔ unlit (§5's P0 row),
        // X / I quick mask (§2's P1 row), E eraser (§2's P0 row), plus the
        // Ctrl chords for undo/redo/save/open. Empty while a text edit has
        // focus (brush preset names, save-as dialog), so typing never
        // flips the viewport, the mask, or the tool. Dispatched with the
        // toolbar's clicks below, through the same `dispatch`.
        actions.extend(toolbar::poll_shortcuts(ui.ctx()));
        // Keys only a keymap override binds (the main poll pre-filters to
        // the default keys).
        actions.extend(crate::actions::poll_override_keys(
            ui.ctx(),
            &toolbar::SHORTCUT_KEYS,
        ));
        // Per-property shortcuts (g4-property-context-menu's Assign
        // Shortcut): a field's menu click parks its action id in temp
        // memory — start capturing; otherwise poll the persisted
        // prop_keymap and route a hit as a focus request to the owning
        // panel (delivered after the panels draw, near the end of `ui`).
        if let Some(id) = ui
            .ctx()
            .data(|d| d.get_temp::<&'static str>(crate::actions::prop_capture_id()))
        {
            ui.ctx()
                .data_mut(|d| d.remove::<&'static str>(crate::actions::prop_capture_id()));
            self.prop_shortcut_capture = Some(id);
            let label = crate::actions::prop_action(id).map_or(id, |a| a.label);
            self.notices.post(
                umber_gui::NoticeLevel::Info,
                crate::i18n::tr_args("propmenu.capture-hint", [("label", label.into())]),
            );
        }
        if let Some(id) = self.prop_shortcut_capture {
            let mut done: Option<Option<Vec<crate::actions::Binding>>> = None;
            ui.ctx().input_mut(|i| {
                i.events.retain(|event| {
                    let egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } = event
                    else {
                        return true;
                    };
                    match crate::actions::capture_shape(*key, *modifiers) {
                        crate::actions::Capture::Assign(b) => done = Some(Some(vec![b])),
                        crate::actions::Capture::Clear => done = Some(Some(Vec::new())),
                        crate::actions::Capture::Cancel => done = Some(None),
                        crate::actions::Capture::Ignore => return true,
                    }
                    false
                });
            });
            if let Some(result) = done {
                let action = crate::actions::prop_action(id).expect("capture id registered");
                match result {
                    Some(bindings) => {
                        let specs: Vec<String> = bindings
                            .iter()
                            .map(|b| crate::actions::binding_spec(*b))
                            .collect();
                        self.prefs.prop_keymap.set(action, bindings);
                        self.prefs.save(None);
                        let text = if specs.is_empty() {
                            crate::i18n::tr_args(
                                "propmenu.unbound",
                                [("label", action.label.into())],
                            )
                        } else {
                            crate::i18n::tr_args(
                                "propmenu.bound",
                                [
                                    ("label", action.label.into()),
                                    ("key", specs.join(", ").into()),
                                ],
                            )
                        };
                        self.notices.post(umber_gui::NoticeLevel::Info, text);
                    }
                    None => {
                        self.notices.post(
                            umber_gui::NoticeLevel::Info,
                            tr("propmenu.capture-cancelled"),
                        );
                    }
                }
                self.prop_shortcut_capture = None;
            }
        } else if let Some(action) =
            crate::actions::poll_prop_shortcuts(ui.ctx(), &self.prefs.prop_keymap)
        {
            self.prop_focus_request = Some(action.id);
            // Open the owning panel now so the field renders this frame
            // and can take focus below.
            if matches!(action.id, "brush.size" | "brush.alpha") {
                self.properties_rail.select(umber_gui::ContextKind::Brush);
                self.brush_panel.pending_focus = Some(action.id);
            }
        }
        if std::mem::take(&mut self.tab_hide_pending) {
            actions.push(toolbar::ShellAction::ToggleHideUi);
        }
        let hide_ui = self.focus.mode() == shell_menu::FocusMode::HideUi;
        // g7-keyboard-only: one Esc pass closes the app-owned overlays
        // (menus/popups/palette handle their own Esc; see the method).
        self.close_overlays_on_esc(ui.ctx());
        // Top bar: MenuBar container (egui 0.36 API).
        MenuBar::new().ui(ui, |ui| {
            // Every action row prints its registry shortcut (GUI plan G0:
            // the key shown is the key that fires) and greys out from the
            // registry's one enabled-check.
            let shell_state = self.shell_state();
            let is_mac = ui.ctx().os() == egui::os::OperatingSystem::Mac;
            let action_item = |ui: &mut Ui,
                               items: &mut Vec<toolbar::ShellAction>,
                               label: String,
                               action: toolbar::ShellAction| {
                let mut button = egui::Button::new(label);
                if let Some(shortcut) = actions::shortcut_label(action, is_mac) {
                    button = button.shortcut_text(shortcut);
                }
                let state = actions::availability(action, shell_state);
                if state.is_ok() {
                    items.push(action);
                }
                let response = ui.add_enabled(state.is_ok(), button);
                let response = match state {
                    Err(reason) => response.on_disabled_hover_text(tr(reason)),
                    Ok(()) => response,
                };
                response.clicked()
            };
            MenuButton::new(tr("menu.file")).ui(ui, |ui| {
                let mut items = Vec::new();
                if action_item(
                    ui,
                    &mut items,
                    tr("shell.new"),
                    toolbar::ShellAction::NewProject,
                ) {
                    actions.push(toolbar::ShellAction::NewProject);
                }
                if action_item(
                    ui,
                    &mut items,
                    tr("menu.open-mesh"),
                    toolbar::ShellAction::OpenMesh,
                ) {
                    actions.push(toolbar::ShellAction::OpenMesh);
                }
                if action_item(
                    ui,
                    &mut items,
                    tr("menu.open-project"),
                    toolbar::ShellAction::OpenProject,
                ) {
                    actions.push(toolbar::ShellAction::OpenProject);
                }
                if let Some(dir) = self.recent_menu(ui) {
                    ui.close();
                    self.open_project_at(dir);
                }
                if action_item(
                    ui,
                    &mut items,
                    tr("menu.save-project"),
                    toolbar::ShellAction::SaveProject,
                ) {
                    actions.push(toolbar::ShellAction::SaveProject);
                }
                if action_item(
                    ui,
                    &mut items,
                    tr("button.save-as"),
                    toolbar::ShellAction::SaveProjectAs,
                ) {
                    actions.push(toolbar::ShellAction::SaveProjectAs);
                }
                let revert = shell_menu::revert_availability(
                    self.state.project_dir.is_some(),
                    self.state.doc.is_dirty(),
                );
                let revert_row =
                    ui.add_enabled(revert.is_ok(), egui::Button::new(tr("menu.revert")));
                let revert_row = match revert {
                    Err(reason) => revert_row.on_disabled_hover_text(tr(reason)),
                    Ok(()) => revert_row,
                };
                if revert_row.clicked() {
                    self.pending_revert = true;
                    ui.close();
                }
                // Close = New: an empty session, through the same unsaved-
                // work confirm (never a silent discard).
                if ui.button(tr("menu.close-project")).clicked() {
                    ui.close();
                    actions.push(toolbar::ShellAction::NewProject);
                }
                let export_enabled = self.state.paint.is_some();
                if ui
                    .add_enabled(export_enabled, egui::Button::new(tr("menu.export-png")))
                    .clicked()
                {
                    self.export_paint_png();
                }
                if ui.button(tr("menu.load-environment")).clicked() {
                    self.load_environment();
                }
                toolbar::menu_digit_pick(ui, &items, &mut actions);
            });
            MenuButton::new(tr("menu.edit")).ui(ui, |ui| {
                let mut items = Vec::new();
                if action_item(ui, &mut items, tr("shell.undo"), toolbar::ShellAction::Undo) {
                    actions.push(toolbar::ShellAction::Undo);
                }
                if action_item(ui, &mut items, tr("shell.redo"), toolbar::ShellAction::Redo) {
                    actions.push(toolbar::ShellAction::Redo);
                }
                ui.separator();
                if action_item(
                    ui,
                    &mut items,
                    tr("prefs.title"),
                    toolbar::ShellAction::Preferences,
                ) {
                    actions.push(toolbar::ShellAction::Preferences);
                }
                toolbar::menu_digit_pick(ui, &items, &mut actions);
            });
            MenuButton::new(tr("menu.view")).ui(ui, |ui| {
                #[cfg(feature = "perf")]
                ui.checkbox(&mut self.show_perf_hud, tr("menu.perf-hud"));
                #[cfg(not(feature = "perf"))]
                ui.label(tr("menu.perf-hud-unavailable"));
                ui.checkbox(&mut self.view.wireframe, tr("menu.wireframe"));
                ui.checkbox(&mut self.view.grid, tr("menu.grid"));
                ui.checkbox(&mut self.show_gizmo, tr("menu.gizmo"));
                // R-B2 K4: the hide-excluded toggle (K5's session-only
                // viewport seam; never persisted, never read by export or
                // bake). The per-triangle input rides the Viewport tab's
                // per-frame `set_triangle_visibility` call.
                let mut hide_excluded = self.state.viewport.hide_excluded();
                if ui
                    .checkbox(&mut hide_excluded, tr("menu.hide-excluded"))
                    .changed()
                {
                    self.state.viewport.set_hide_excluded(hide_excluded);
                }
                if ui.button(tr("menu.frame-mesh")).clicked() {
                    self.state.viewport.frame_mesh();
                    ui.close();
                }
                ui.separator();
                viewport::view_mode_menu(ui, &mut self.view.view_mode);
            });
            MenuButton::new(tr("menu.window")).ui(ui, |ui| {
                let mut items = Vec::new();
                if action_item(
                    ui,
                    &mut items,
                    tr("shell.hide-ui"),
                    toolbar::ShellAction::ToggleHideUi,
                ) {
                    actions.push(toolbar::ShellAction::ToggleHideUi);
                }
                if action_item(
                    ui,
                    &mut items,
                    tr("shell.maximize"),
                    toolbar::ShellAction::ToggleMaximize,
                ) {
                    actions.push(toolbar::ShellAction::ToggleMaximize);
                }
                ui.separator();
                // Layout edits act on the real layout: leave a focus mode
                // first, or the edit would land on the one-tab stand-in.
                ui.menu_button(tr("menu.panels"), |ui| {
                    for panel in &shell_menu::ALL_PANELS {
                        let mut open = shell_menu::is_open(&self.dock, panel)
                            && self.focus.mode() == shell_menu::FocusMode::Normal;
                        if ui.checkbox(&mut open, panel_title(panel)).changed() {
                            self.focus.restore(&mut self.dock);
                            if shell_menu::is_open(&self.dock, panel) != open {
                                shell_menu::toggle_panel(&mut self.dock, panel);
                            }
                        }
                    }
                });
                for (label, action) in [
                    ("cmd-window-fold-left", toolbar::ShellAction::FoldLeft),
                    ("cmd-window-fold-right", toolbar::ShellAction::FoldRight),
                ] {
                    if action_item(ui, &mut items, tr(label), action) {
                        actions.push(action);
                    }
                }
                if ui.button(tr("menu.reset-layout")).clicked() {
                    self.focus.restore(&mut self.dock);
                    self.dock = self.workspaces.reset_active();
                    self.rails = dock_rail::Rails::default();
                    self.last_compact_width = None;
                    ui.close();
                }
                toolbar::menu_digit_pick(ui, &items, &mut actions);
            });
            MenuButton::new(tr("menu.help")).ui(ui, |ui| {
                if ui.button(tr("menu.shortcuts")).clicked() {
                    self.shortcuts_open = true;
                    ui.close();
                }
                // Quick Setup re-opens first-run choices (g5-first-run).
                if ui.button(tr("setup.title")).clicked() {
                    self.quick_setup.open();
                    ui.close();
                }
                if ui.button(tr("menu.show-log")).clicked() {
                    ui.close();
                    let path = logfile::log_path(&gpu_startup::state_dir());
                    if let Err(e) = logfile::open_in_system(&path) {
                        self.notices.post(
                            umber_gui::NoticeLevel::Error,
                            crate::i18n::tr_args(
                                "menu.show-log-failed",
                                [
                                    (
                                        "path",
                                        fluent::FluentValue::from(path.display().to_string()),
                                    ),
                                    ("error", fluent::FluentValue::from(e.to_string())),
                                ],
                            ),
                        );
                    }
                }
                if ui.button(tr("menu.about")).clicked() {
                    self.about_open = true;
                    ui.close();
                }
            });
            // The workspace tabs after the menus (Blender's top row).
            ui.separator();
            for workspace in workspaces::Workspace::ALL {
                let active = self.workspaces.active() == workspace;
                if ui
                    .selectable_label(active, tr(workspace.label_key()))
                    .clicked()
                    && !active
                {
                    self.switch_workspace(workspace);
                }
            }
        });

        // Shell chrome (GUI Phase 0b): the toolbar under the menu bar, the
        // status bar at the bottom. Both are egui panels, laid out before
        // the central dock area, which takes what remains (egui_dock has
        // no top/bottom slots of its own).
        let toolbar_view = toolbar::ToolbarView {
            tool: self.brush_panel.strip,
            can_undo: self.state.doc.history.can_undo(),
            can_redo: self.state.doc.history.can_redo(),
            view: self.view,
            paint_available: self.state.paint.is_some(),
            mask_editing: self
                .state
                .paint
                .as_ref()
                .is_some_and(|p| p.quick_mask().is_editing()),
        };
        let icons = &self.icons;
        if !hide_ui {
            egui::Panel::top("umber-toolbar").show(ui, |ui| {
                actions.extend(toolbar::show(ui, &toolbar_view, icons));
            });
        }
        for action in actions {
            self.dispatch(action);
        }
        // The Overlays popover's edit (g6-overlays-popover) drains into
        // the shell's own view state BEFORE the sync below, so the
        // popover's toggles become the source of truth the sync
        // propagates — not a value the sync overwrites next frame.
        if let Some(edit) = self.state.viewport.take_overlay_edit() {
            self.view.wireframe = edit.wireframe;
            self.view.grid = edit.grid;
        }
        self.state.viewport.set_show_wireframe(self.view.wireframe);
        self.state.viewport.set_show_grid(self.view.grid);
        self.state.viewport.set_show_gizmo(self.show_gizmo);
        self.state
            .viewport
            .set_show_cage(self.state.bakes.show_cage());
        self.state.viewport.set_view_mode(self.view.view_mode);
        self.state
            .viewport
            .set_front_face_falloff_deg(self.brush_panel.front_face_falloff);
        // The paint session adopts the panel's tool here too, not only in
        // the Properties tab (egui_dock skips hidden tabs — same pattern as
        // the bake poll), so a toolbar/E tool change reaches the session
        // while Assets is the visible tab of that node.
        if let Some(paint) = self.state.paint.as_mut() {
            paint.sync_tool(&mut self.brush_panel.tool);
        }
        // Stroke-commit drain: finished strokes queue their History-window
        // rows on the paint session (which owns the stroke journal), and
        // the rows live on the document — drained here, not only in the
        // History tab's `show` (egui_dock skips hidden tabs — same pattern
        // as the bake poll above), so strokes painted while History is
        // hidden still get rows.
        if let Some(paint) = self.state.paint.as_mut() {
            history_panel::drain_stroke_commits(&mut self.state.doc, paint);
            // Mask-edit drain (razul-quickmask-undo): each queued
            // MaskUndoEvent becomes one QuickMask history row + one undo
            // step on the shell's mask-op stack.
            let events = paint.take_mask_events();
            for ev in events {
                self.state
                    .doc
                    .session_history
                    .record_context(history_panel::HistoryKind::QuickMask);
                let op_id = self
                    .state
                    .doc
                    .session_history
                    .entries()
                    .last()
                    .map_or(0, |e| e.op_id);
                // The mask is already mutated on the paint side; the op only
                // restores bytes on undo/redo, so no publish here.
                self.state
                    .mask_undos
                    .push(op_id, quick_mask_undo::QuickMaskOp::from_event(ev));
            }
            // g2-history-panel entry thumbs: capture each new row's snapshot
            // in its record frame (entry thumbs freeze on capture, so a later
            // undo/paint must not rewrite a row's past), and drop snapshots
            // whose rows a truncation or clear removed.
            let live_ops: Vec<u64> = self
                .state
                .doc
                .session_history
                .entries()
                .iter()
                .map(|e| e.op_id)
                .collect();
            self.state.thumbnails.prune_entries(&live_ops);
            let mut thumb_budget = thumbnails::MAX_REBUILDS_PER_FRAME;
            for entry in self.state.doc.session_history.entries() {
                if let Some(layer) = entry.target_layer {
                    let _ = self.state.thumbnails.entry_get(
                        ui.ctx(),
                        paint,
                        entry.op_id,
                        layer,
                        &mut thumb_budget,
                    );
                }
            }
        }

        // Stylus (XI2) poll, once per frame BEFORE the paint arm reads
        // (the dock below): drains the tablet stream, holds the Erase
        // tool while the eraser end is active, and hands this frame's
        // pressure to the viewport via the viewer. Without a backend the
        // poll is a clock tick and the pressure is `None` (Touch rules).
        self.state.stylus.poll_frame();
        self.state.stylus.apply_tool_override(&mut self.brush_panel);
        let stylus_pressure = self.state.stylus.pressure_for_frame();
        let pen_source = self.state.stylus.pen_source();

        // The status bar reads the UV view's hover from the last frame
        // (taken, so a hidden UV tab reads none); see `status_bar`.
        let hover_before = self.state.uv_view.take_hover_uv();
        let tile = self.state.paint.as_ref().map(|p| p.active_tile());
        let status = status_bar::StatusSnapshot {
            cursor_uv: hover_before
                .map(|uv| status_bar::absolute_uv(tile.unwrap_or(umber_mesh::FIRST_TILE), uv)),
            tile,
            paint_bytes: self.state.paint.as_ref().map(|p| p.plane_bytes()),
            frame_dt: ui.input(|i| i.stable_dt),
            pen: pen_source,
            hints: if self.prefs.key_hints {
                status_bar::HintContext::of(
                    self.state.paint.is_some(),
                    self.brush_panel.strip,
                    ui.input(|i| i.modifiers),
                )
            } else {
                status_bar::HintContext::Hidden
            },
            nav: self.state.viewport.nav_preset(),
            show_fps: self.prefs.show_fps,
        };
        if hide_ui {
            // The visible way back (P:A4): a corner button over the
            // viewport, beside the menu bar that also stays.
            egui::Area::new(Id::new("umber-show-ui"))
                .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-8.0, 28.0))
                .show(ui.ctx(), |ui| {
                    let label = match actions::shortcut_label(
                        toolbar::ShellAction::ToggleHideUi,
                        ui.ctx().os() == egui::os::OperatingSystem::Mac,
                    ) {
                        Some(key) => format!("{} ({key})", tr("shell.show-ui")),
                        None => tr("shell.show-ui"),
                    };
                    if ui.button(label).clicked() {
                        self.dispatch(toolbar::ShellAction::ToggleHideUi);
                    }
                });
        } else {
            egui::Panel::bottom("umber-status-bar").show(ui, |ui| {
                status_bar::show(ui, &status);
            });
        }

        // The import Apply path needs the project's content-hash store;
        // it exists from the first Save/Open on (see `project_dir`).
        let store = self
            .state
            .project_dir
            .as_ref()
            .map(|dir| umber_core::AssetStore::new(dir));
        // The LUT-chain adaptation (§5 P1 row 85, `umber_gpu::hdr`): HDR
        // bypasses the SDR display LUT the same way a data view-mode
        // already does (`ViewMode::select_lut`) — composed here, once
        // per frame, rather than threaded through the render callbacks.
        let effective_lut = self
            .hdr_mode
            .effective(&self.gpu.hdr_probe)
            .select_lut(Some(&self.display_lut));
        // Per-layer pool stage 3 (§2.3): revalidate the stroke selection
        // once per frame, before panels run (the fill-adoption precedent
        // below re-resolves adopted params the same way). An explicit Base
        // never auto-moves; an auto Base resolves to the topmost paintable
        // layer or Base; a vanished id resolves to its former neighbour or
        // Base; the verdict is fresh for the next `begin_stroke`. The
        // explicit bookkeeping rides `sync_active_target` (same target =
        // keep, moved = auto).
        if let Some(paint) = self.state.paint.as_mut() {
            let sync = document::revalidate_active(
                &self.state.doc.stack,
                paint.active_target(),
                paint.active_explicit(),
                paint.active_index(),
            );
            paint.sync_active_target(sync.target, sync.verdict, sync.index);
        }
        // The home card's inputs (g5-home-screen), split out of the
        // closure: `self.recent` mutably here (the card's Remove/Clear),
        // `pending_recovery` immutably — computed against `state.mesh`
        // so a mesh loaded this frame already skips the card.
        let home_recent: Option<&mut recent::RecentProjects> = if self.state.mesh.is_none() {
            Some(&mut self.recent)
        } else {
            None
        };
        let home_recovery = if self.state.mesh.is_none() {
            self.pending_recovery.as_ref()
        } else {
            None
        };
        // U7 icon rails: a folded side column draws as a narrow strip
        // outside the dock; its icons open the panel as a flyout. Clicks
        // are collected here and applied after the frame's panels.
        self.rails.prune(&self.dock);
        let mut rail_clicks: Vec<(dock_rail::Side, umber_gui::IconRailOutcome)> = Vec::new();
        if !hide_ui {
            for side in [dock_rail::Side::Left, dock_rail::Side::Right] {
                let Some(column) = self.rails.column(side) else {
                    continue;
                };
                let titles: Vec<(&'static str, String)> = column
                    .tabs()
                    .map(|p| (p.rail_icon(), panel_title(p)))
                    .collect();
                let items: Vec<umber_gui::RailItem> = titles
                    .iter()
                    .map(|(icon, title)| umber_gui::RailItem {
                        icon,
                        tooltip: title.as_str(),
                    })
                    .collect();
                let open = self
                    .rails
                    .flyout
                    .and_then(|(s, i)| (s == side).then_some(i));
                let expand = tr("rail-expand");
                let id = match side {
                    dock_rail::Side::Left => "umber-rail-left",
                    dock_rail::Side::Right => "umber-rail-right",
                };
                let panel = match side {
                    dock_rail::Side::Left => egui::Panel::left(id),
                    dock_rail::Side::Right => egui::Panel::right(id),
                };
                let outcome = panel
                    .resizable(false)
                    .exact_size(umber_gui::widgets::RAIL_WIDTH)
                    .show(ui, |ui| {
                        umber_gui::IconRail::new(&items, "panel-left", &expand)
                            .open(open)
                            .ui(ui, &self.icons)
                    })
                    .inner;
                if outcome != umber_gui::IconRailOutcome::default() {
                    rail_clicks.push((side, outcome));
                }
            }
        }
        let flyout_panel = self.rails.flyout_tab().map(|(side, p)| (side, p.clone()));
        let (
            home_actions,
            pick_notices,
            env_loads,
            filter_loads,
            mesh_loads,
            flow_alpha,
            stamp_angle,
        ): DockDrain = CentralPanel::default()
            .show(ui, |ui| {
                let mut dock_style = Style::from_egui(ui.style());
                // g7-density-scale: the separators' grab width follows the
                // hit-zone preference (4 pt standard, 8 pt tablet). The
                // value only changes on a preference change, so this
                // per-frame write is exactly the apply-on-change pattern
                // the Preferences window's ruling pins.
                dock_style.separator.extra_interact_width = self
                    .prefs
                    .splitter_hit_zone
                    .hit_zone()
                    .extra_interact_width();
                let tab_font = egui::TextStyle::Button.resolve(ui.style());
                let mut viewer = PanelViewer {
                    ctx: ui.ctx().clone(),
                    tab_font: tab_font.clone(),
                    assets: &mut self.state.assets_panel,
                    viewport: &mut self.state.viewport,
                    uv_view: &mut self.state.uv_view,
                    home_recent,
                    home_recovery,
                    home_actions: Vec::new(),
                    pick_notices: Vec::new(),
                    env_loads: Vec::new(),
                    filter_loads: Vec::new(),
                    mesh_loads: Vec::new(),
                    bakes: &mut self.state.bakes,
                    export: &mut self.state.export,
                    graph: &mut self.state.graph,
                    mesh: self.state.mesh.as_ref(),
                    mesh_path: self.state.mesh_path.as_deref(),
                    gpu: &self.gpu,
                    paint: self.state.paint.as_mut(),
                    doc: &mut self.state.doc,
                    brush: &mut self.brush_panel,
                    pending_flow_alpha: &mut self.state.pending_flow_alpha,
                    pending_stamp_angle: &mut self.state.pending_stamp_angle,
                    properties_rail: &mut self.properties_rail,
                    icons: &self.icons,
                    polygon_fill: &mut self.state.polygon_fill,
                    path_tool: &mut self.state.path_tool,
                    vector_edit: &mut self.state.vector_edit,
                    material_defs: &mut self.state.material_defs,
                    material_badges: &self.state.material_badges,
                    material_status: self.state.material_status.as_deref(),
                    material_states: &mut self.state.material_states,
                    display: &mut self.state.display,
                    display_lut_state: &mut self.state.display_lut,
                    #[cfg(feature = "ocio")]
                    ocio_state: &mut self.state.ocio_state,
                    display_lut: effective_lut,
                    postfx: &mut self.state.postfx,
                    postfx_panel: &mut self.state.postfx_panel,
                    mesh_import: &mut self.state.mesh_import,
                    parked_texture_sets: &mut self.state.parked_texture_sets,
                    psd_import: &mut self.state.psd_import,
                    spp_import: &mut self.state.spp_import,
                    base_visible: &mut self.state.base_visible,
                    thumbnails: &mut self.state.thumbnails,
                    layer_gestures: &mut self.state.layer_gestures,
                    mesh_parts: self.state.mesh_parts.as_ref(),
                    geometry_clipboard: &mut self.state.geometry_clipboard,
                    pending_resize: &mut self.state.pending_resize,
                    fill_badges: &self.state.fill_badges,
                    import_badges: &self.state.import_badges,
                    dormant: &self.state.dormant,
                    stencil: &mut self.state.stencil,
                    projection: &mut self.state.projection,
                    projection_view_rect: &mut self.state.projection_view_rect,
                    store: store.as_ref(),
                    hdr_mode: &mut self.hdr_mode,
                    stylus_pressure,
                    group_tabs: self
                        .dock
                        .iter_leaves()
                        .map(|(path, leaf)| (path, leaf.tabs.clone()))
                        .collect(),
                    closed_panels: shell_menu::closed_panels(&self.dock),
                    group_pick: None,
                    show_brush_shelf: &self.prefs.brush_shelf,
                };
                // R-LAYOUT-1: no leaf narrower than its panel's floor while
                // the window can hold them (egui_dock lays splits out from
                // fractions alone). A fitting layout is left untouched.
                let compact_width = ui.available_rect_before_wrap().width();
                if workspaces::compact_width_changed(self.last_compact_width, compact_width) {
                    workspaces::compact_for_width_with_rails(
                        &mut self.dock,
                        &mut self.rails,
                        compact_width,
                    );
                    self.last_compact_width = Some(compact_width);
                }
                dock_floor::apply_floors(
                    &mut self.dock,
                    ui.available_rect_before_wrap(),
                    Panel::min_size,
                );
                DockArea::new(&mut self.dock)
                    .style(dock_style.clone())
                    // The panel-group menu (U2-3): the dock's add button,
                    // whose popup is `PanelViewer::add_popup`.
                    .show_add_buttons(true)
                    .show_add_popup(true)
                    // F3 (2026-11-10 round-3 audit): 40 pt of every tab
                    // and 48 pt of every strip were close chrome; hide
                    // per-tab close, close-all and collapse, keep the
                    // group menu. Tabs close via the group menu / rail.
                    .show_close_buttons(false)
                    .show_leaf_close_all_buttons(false)
                    .show_leaf_collapse_buttons(false)
                    .show_inside(ui, &mut viewer);
                // U7 flyout: the folded panel drawn by the same viewer
                // over the canvas edge beside its rail. Escape or the
                // rail icon closes it.
                if let Some((side, mut panel)) = flyout_panel.clone() {
                    let area = ui.max_rect();
                    let width = (area.width() * 0.32).clamp(260.0, 420.0);
                    let x = match side {
                        dock_rail::Side::Left => area.left(),
                        dock_rail::Side::Right => area.right() - width,
                    };
                    let frame = egui::Frame::popup(ui.style());
                    egui::Area::new(Id::new("umber-rail-flyout"))
                        .order(egui::Order::Foreground)
                        .fixed_pos(egui::pos2(x, area.top()))
                        .show(ui.ctx(), |ui| {
                            frame.show(ui, |ui| {
                                ui.set_width(width - 16.0);
                                ui.set_height(area.height() - 16.0);
                                ui.strong(panel_title(&panel));
                                ui.separator();
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    viewer.ui(ui, &mut panel);
                                });
                            })
                        });
                }
                if let Some(pick) = viewer.group_pick.take() {
                    if shell_menu::apply_group_pick(&mut self.dock, pick) {
                        ui.ctx().request_repaint();
                    }
                }
                // The selected tab stays visible (g5-tab-overflow): a leaf
                // whose active tab changed this frame (a click, a panel
                // toggled in, a restored layout) scrolls it into the strip.
                if scroll_active_tabs_into_view(
                    &mut self.dock,
                    &mut self.tab_active_seen,
                    ui.ctx(),
                    &tab_font,
                    &dock_style,
                ) {
                    ui.ctx().request_repaint();
                }

                let actions: Vec<crate::empty_state::HomeCardAction> =
                    viewer.home_actions.drain(..).collect();
                let notices: Vec<String> = viewer.pick_notices.drain(..).collect();
                let env_loads: Vec<std::path::PathBuf> = viewer.env_loads.drain(..).collect();
                let filter_loads: Vec<(std::path::PathBuf, u64)> =
                    viewer.filter_loads.drain(..).collect();
                let mesh_loads: Vec<std::path::PathBuf> = viewer.mesh_loads.drain(..).collect();
                let flow_alpha = viewer.viewport.live_flow_alpha.take();
                let stamp_angle = viewer.viewport.live_stamp_angle.take();
                (
                    actions,
                    notices,
                    env_loads,
                    filter_loads,
                    mesh_loads,
                    flow_alpha,
                    stamp_angle,
                )
            })
            .inner;
        // U7: the rail clicks and Escape, applied after the dock.
        if flyout_panel.is_some()
            && !stroke_ate_esc
            && ui.input(|i| i.key_pressed(egui::Key::Escape))
        {
            self.rails.flyout = None;
        }
        for (side, outcome) in rail_clicks {
            if outcome.expand {
                self.toggle_fold(side);
            } else if let Some(i) = outcome.picked {
                let open = self
                    .rails
                    .flyout
                    .and_then(|(s, j)| (s == side).then_some(j));
                self.rails.flyout = umber_gui::widgets::toggle_flyout(open, i).map(|i| (side, i));
            }
        }
        // The material pick's toasts (the home_actions rail's pattern):
        // returned by the dock closure, posted on the app's notices.
        for text in pick_notices {
            self.notices.post(umber_gui::NoticeLevel::Info, text);
        }
        // The Assets browser's env-map rows: applied through the exact
        // File▸Load Environment… path (K1).
        for path in env_loads {
            self.apply_env_file(&path);
        }
        // The Assets browser's filter rows: applied to the layer that was
        // active at the click, each as ONE undo step (`apply_filter_file`).
        for (path, layer) in filter_loads {
            self.apply_filter_file(&path, layer);
        }
        // The Assets browser's mesh rows: applied through the exact existing
        // import transaction, with the app owning the full state change.
        for path in mesh_loads {
            self.load_mesh_path(path);
        }
        // The Ctrl+LMB chord's live values: stashed here, adopted into the
        // active preset at the brush sync above (next frame at latest).
        self.state.pending_flow_alpha = flow_alpha;
        self.state.pending_stamp_angle = stamp_angle;
        // g0-notices' open tail: the import/export/bake panels' failure
        // toasts (same rail — the panels cannot post on the app's notices
        // themselves; their status lines stay in-panel too).
        for toast in [
            self.state.psd_import.toast.take(),
            self.state.export.toast.take(),
            self.state.bakes.toast.take(),
        ]
        .into_iter()
        .flatten()
        {
            self.notices.post(toast.0, toast.1);
        }
        // The status bar drew before the dock: one more frame when the
        // hover moved, so its readout catches up (converges — the next
        // frame records the same hover).
        // The home card's actions (g5-home-screen), drained AFTER the
        // dock closure: the same dispatch the File menu rows use, so the
        // card and the menu cannot drift. Recents open through the menu's
        // own opener + note; Recover clears the pending meta first (the
        // launch prompt's own order, else the offer re-fires).
        for action in home_actions {
            match action {
                crate::empty_state::HomeCardAction::NewProject => {
                    self.dispatch(toolbar::ShellAction::NewProject)
                }
                crate::empty_state::HomeCardAction::OpenProject => {
                    self.dispatch(toolbar::ShellAction::OpenProject)
                }
                crate::empty_state::HomeCardAction::OpenMesh => {
                    self.dispatch(toolbar::ShellAction::OpenMesh)
                }
                crate::empty_state::HomeCardAction::OpenRecent(path) => {
                    self.open_project_at(path.clone());
                    self.note_recent(&path);
                }
                crate::empty_state::HomeCardAction::RecoverSession => {
                    if let Some(meta) = self.pending_recovery.take() {
                        self.recover(&meta);
                    }
                }
                crate::empty_state::HomeCardAction::BrowseAssets => {
                    // K4: the home card's Browse starter materials button
                    // docks + activates the Assets panel (the palette's
                    // own show path), so the bundled starter library is
                    // one click from the empty viewport.
                    self.focus.restore(&mut self.dock);
                    shell_menu::show_panel(&mut self.dock, &Panel::Assets);
                }
            }
        }

        if self.state.uv_view.hover_uv() != hover_before {
            ui.ctx().request_repaint();
        }

        // A property shortcut fired this frame: if its panel has rendered
        // the field (id recorded last frame or this one), focus it and
        // clear the request. A closed panel opened above renders next
        // frame; the request survives until then.
        if let Some(id) = self.brush_panel.pending_focus {
            if let Some(field_id) = self.brush_panel.field_ids.get(id) {
                ui.ctx().memory_mut(|m| m.request_focus(*field_id));
                self.brush_panel.pending_focus = None;
                self.prop_focus_request = None;
            }
        }

        // The toast stack, drawn after the dock (GUI plan G0): everything
        // under it has laid out, and `show` schedules its own repaints.
        self.notices.show(ui.ctx());
        // The Layers panel's ✕ confirm (g2-layer-gestures), with the other
        // shell windows: drawn after the dock so it sits over the panel.
        let removed = self
            .state
            .layer_gestures
            .confirm_ui(ui.ctx(), &mut self.state.doc);
        if !removed.is_empty() {
            if let Some(paint) = self.state.paint.as_mut() {
                let outcome = layers_panel::gestures::GestureOutcome {
                    removed,
                    ..Default::default()
                };
                apply_layer_session_ops(paint, &layer_session_ops(&outcome));
            }
        }
        self.show_preferences(ui.ctx());
        // Quick Setup (g5-first-run): the window the first launch shows
        // (and Help re-opens). The choices apply through the same
        // setters the Preferences window uses — locale + prefs already
        // persisted by the picker/apply, theme via the context, nav +
        // keymap through their own sync paths.
        if self.quick_setup.is_open() {
            let before = self.prefs.clone();
            if let Some(done) = self
                .quick_setup
                .show(ui.ctx(), &self.state.stylus, &self.prefs)
            {
                self.prefs.nav = done.nav;
                // The keymap choice applies BEFORE the save (the save
                // persists it): Blender installs its table, Umber RESETS
                // any earlier override table.
                let keymap_overrides = if done.keymap_blender {
                    actions::KeymapPreset::Blender
                        .overrides()
                        .expect("Blender carries overrides")
                } else {
                    actions::KeymapPreset::Umber
                        .overrides()
                        .expect("Umber carries overrides")
                };
                self.prefs.keymap_overrides = keymap_overrides;
                actions::set_overrides(&self.prefs.keymap_overrides);
                self.prefs.save(preferences::prefs_path().as_deref());
                // The theme is a preference now (U4): the frame's theme
                // check applies it.
                if self.prefs.theme != done.theme.theme_pref() {
                    self.prefs.theme = done.theme.theme_pref();
                    self.prefs.save(preferences::prefs_path().as_deref());
                }
                // A nav change adopts immediately (the same call the
                // Preferences window's combo makes).
                if self.prefs.nav != before.nav {
                    let env = std::env::var("UMBER_NAV").ok();
                    self.state
                        .viewport
                        .set_nav_preset(self.prefs.effective_nav(env.as_deref()));
                    self.state
                        .viewport
                        .set_wheel_invert(self.prefs.nav_wheel_invert);
                    self.state.viewport.set_zoom_axis(self.prefs.nav_zoom_axis);
                }
            }
        }
        // The brush popup (Shift+Space, U3): the asset shelf's swatches in
        // a floating card at the pointer. A pick selects and closes; Esc
        // or a click outside closes.
        self.last_pointer = ui.ctx().input(|i| i.pointer.hover_pos());
        if let Some(at) = self.brush_popup {
            let area = egui::Area::new(Id::new("umber-brush-popup"))
                .order(egui::Order::Foreground)
                .pivot(egui::Align2::CENTER_BOTTOM)
                .fixed_pos(at)
                .constrain(true)
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style())
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(tr("cmd-tool-brush-popup")).strong());
                            ui.separator();
                            assets_panel::brush_grid_ui(
                                ui,
                                &mut self.state.assets_panel,
                                &self.brush_panel,
                            )
                        })
                        .inner
                });
            let escape = ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
            let clicked_out =
                ui.ctx().input(|i| i.pointer.any_pressed()) && !area.response.contains_pointer();
            if let Some(name) = area.inner {
                self.brush_panel.select_preset_by_name(&name);
                self.brush_popup = None;
            } else if (escape && !stroke_ate_esc) || clicked_out {
                self.brush_popup = None;
            }
        }

        // The command palette overlay (Ctrl+Shift+P / F3), drawn last so it
        // sits over everything; a chosen action runs through the same
        // dispatch as every key and menu row.
        let is_mac = ui.ctx().os() == egui::os::OperatingSystem::Mac;
        let picked = self.palette.show(
            ui.ctx(),
            tr,
            i18n::tr_en,
            |a| actions::shortcut_label(a, is_mac),
            &tr("palette.placeholder"),
        );
        if let Some(action) = picked {
            self.dispatch(action);
        }

        // Display LUT rebuild, after the panels (the Display panel's
        // edits this frame included): the upload is staged on the queue,
        // so it lands before egui submits this frame — the callbacks the
        // views just built (same texture, unchanged bind group) already
        // draw with the new table. One more frame refreshes the panel's
        // status line, which read "Rebuilding" while the LUT was dirty.
        // The adopted OCIO processor for the CURRENT selection (built if
        // stale — the same call the panel makes; None = fixed path).
        #[cfg(feature = "ocio")]
        let ocio_processor = self.state.ocio_state.processor_for(&self.state.display);
        #[cfg(feature = "ocio")]
        let bytes = self
            .state
            .display_lut
            .take_rebuild(&self.state.display, ocio_processor);
        #[cfg(not(feature = "ocio"))]
        let bytes = self.state.display_lut.take_rebuild(&self.state.display);
        if let Some(bytes) = bytes {
            self.display_lut.upload(&self.gpu, &bytes);
            ui.ctx().request_repaint();
        }

        // Drain the paint channel once per frame after all panels ran.
        if let Some(paint) = self.state.paint.as_mut() {
            if let Err(err) = paint.process_pending() {
                log::warn!("paint processing failed: {err:#}");
            }
        }

        // Fill-layer refresh: adopt every doc-side fill change, then
        // re-evaluate and publish the tiles of any layer the adoption pass
        // marked (panel edits, undo/redo and journal replays all land in
        // Layer::fill before this point in the frame — one adoption link
        // covers every producer of fill-param changes). Each refresh
        // REPLACES the layer's own planes (re-eval is idempotent, hides
        // un-publish — §5.1); the end-of-update flush composites them the
        // same frame ([M7]).
        if let Some(paint) = self.state.paint.as_mut() {
            let layers: Vec<_> = self
                .state
                .doc
                .layers()
                .iter()
                .filter(|l| l.kind == umber_core::LayerKind::Fill)
                .map(|l| {
                    (
                        l.id,
                        l.fill.clone().unwrap_or_default(),
                        l.blend_mode,
                        l.opacity,
                    )
                })
                .collect();
            for (id, params, blend, opacity) in &layers {
                self.state.fill_states.ensure(*id, params, *blend, *opacity);
            }
            let live: std::collections::HashSet<u64> =
                layers.iter().map(|(id, _, _, _)| *id).collect();
            for id in self.state.fill_states.retain_live(&live) {
                self.state.fill_badges.remove(&id);
                self.state.dormant.remove(&id);
            }
            let active_set = paint.active_set().to_string();
            let active_tiles = paint.tiles_of_set(&active_set);
            let symmetry = *paint.symmetry();
            let size = Some(paint.size_of_set(&active_set));
            let dormant = self.state.dormant.clone();
            self.state.fill_states.observe_frame(
                &symmetry,
                size,
                paint.channel_sizes(),
                &active_tiles,
                &dormant,
            );
            // Budget-blocked fills retry when bytes fell (a plane freed) or
            // the hard cap rose; param edits requeue through `ensure` above.
            self.state
                .fill_states
                .retry_budget_freed(paint.plane_bytes(), paint.plane_hard_cap_bytes());
            if !self.state.fill_states.dirty.is_empty() {
                if let Some(mesh) = self.state.mesh.clone() {
                    let dirty: Vec<u64> = self.state.fill_states.dirty.drain(..).collect();
                    // The ACTIVE set's tiles only (C2-9): the doc's live
                    // stack is that set's, and another set's tiles never
                    // composite these fills (the material drain's rule).
                    let tiles = active_tiles;
                    for layer in dirty {
                        // A layer deleted between queueing and the mesh's
                        // arrival must not ghost-publish.
                        if !self
                            .state
                            .doc
                            .layers()
                            .iter()
                            .any(|l| l.id == layer && l.kind == umber_core::LayerKind::Fill)
                        {
                            continue;
                        }
                        let Some(state) = self.state.fill_states.map.get_mut(&layer) else {
                            continue;
                        };
                        let staged =
                            fill_layer::refresh_fill_layer(state, &mesh, paint, &tiles, &symmetry);
                        // A refreshed dormant layer wakes: its old Base
                        // contribution stays, and the badge said so
                        // beforehand (§6.3).
                        self.state.dormant.remove(&layer);
                        if staged.is_empty() && state.budget_blocked().is_none() {
                            log::warn!("fill refresh for layer {layer} staged no tiles");
                        }
                        if let Some(bytes) = state.budget_blocked() {
                            self.state.fill_badges.insert(
                                layer,
                                crate::i18n::tr_args(
                                    "layers.budget-blocked",
                                    [("bytes", fluent::FluentValue::from(bytes as i64))],
                                ),
                            );
                        } else {
                            self.state.fill_badges.remove(&layer);
                        }
                    }
                }
                // No mesh loaded: LEAVE the queue — a fill layer first seen
                // without a mesh stages its tiles on the mesh's arrival
                // (ensure's dedup keeps the queue from growing meanwhile).
            }
        }

        // Vector-layer refresh (K2): adopt every doc-side shape, then
        // rasterize and publish dirty layers. Unlike Fill this needs no mesh;
        // the vector's tile-local UV is already the complete raster input.
        if let Some(paint) = self.state.paint.as_mut() {
            let layers: Vec<(u64, &umber_core::vector::VectorParams)> = self
                .state
                .doc
                .layers()
                .iter()
                .filter(|layer| matches!(layer.kind, umber_core::LayerKind::Vector))
                .filter_map(|layer| layer.vector.as_ref().map(|params| (layer.id, params)))
                .collect();
            let plane_rows = paint.planes_present();
            let active_set = paint.active_set().to_string();
            let active_tiles = paint.tiles_of_set(&active_set);
            for (id, params) in &layers {
                let complete = fill_layer::vector_planes_complete(&plane_rows, *id, &active_tiles);
                self.state
                    .vector_states
                    .ensure_seeded(*id, params, complete);
            }
            let live: std::collections::HashSet<u64> = layers.iter().map(|(id, _)| *id).collect();
            for id in self.state.vector_states.retain_live(&live) {
                self.state.fill_badges.remove(&id);
            }
            let symmetry = *paint.symmetry();
            let size = Some(paint.size_of_set(&active_set));
            self.state.vector_states.observe_frame(&symmetry, size);
            self.state
                .vector_states
                .retry_budget_freed(paint.plane_bytes());
            if !self.state.vector_states.dirty.is_empty() {
                let tiles = active_tiles;
                let dirty: Vec<u64> = self.state.vector_states.dirty.drain(..).collect();
                for layer in dirty {
                    if !self.state.doc.layers().iter().any(|candidate| {
                        candidate.id == layer
                            && matches!(candidate.kind, umber_core::LayerKind::Vector)
                    }) {
                        continue;
                    }
                    self.state.vector_states.touch(layer);
                    let Some(state) = self.state.vector_states.map.get_mut(&layer) else {
                        continue;
                    };
                    fill_layer::refresh_vector_layer(state, paint, &tiles, &symmetry);
                    self.state.dormant.remove(&layer);
                    if state.is_dirty()
                        && state.budget_blocked().is_none()
                        && state.refusal().is_none()
                    {
                        log::warn!("vector refresh for layer {layer} staged no tiles");
                    }
                    if let Some(error) = state.refusal().map(ToString::to_string) {
                        self.state.fill_badges.insert(
                            layer,
                            crate::i18n::tr_args(
                                "layers.vector-refused",
                                [("error", fluent::FluentValue::from(error))],
                            ),
                        );
                    } else if let Some(bytes) = state.budget_blocked() {
                        self.state.fill_badges.insert(
                            layer,
                            crate::i18n::tr_args(
                                "layers.budget-blocked",
                                [("bytes", fluent::FluentValue::from(bytes as i64))],
                            ),
                        );
                    } else {
                        self.state.fill_badges.remove(&layer);
                    }
                    if state.is_dirty()
                        && state.budget_blocked().is_none()
                        && state.refusal().is_none()
                        && !self.state.vector_states.dirty.contains(&layer)
                    {
                        self.state.vector_states.dirty.push(layer);
                    }
                    self.state
                        .vector_states
                        .enforce_global_budget_default(Some(layer));
                }
            }
        }

        // Dynamic-material refresh (Kill B, `docs/specs/dynamic-materials-
        // design.md` §2, stage-4 planes): adopt every doc-side material
        // change, then drain the dirty queue bottom-to-top through the
        // headless driver. Panel edits, undo/redo replays of `SetMaterial`,
        // "Save as material" definition writes and resizes all land in
        // `Layer::material` / `material_defs` before this point in the
        // frame — one adoption pass covers every producer. Each refresh
        // REPLACES the layer's own planes (re-eval is idempotent, hides
        // un-publish — §5.2); the end-of-update flush composites them the
        // same frame ([M7]). Evaluates at the set size, never a literal.
        if let Some(paint) = self.state.paint.as_mut() {
            let set_name = paint.active_set().to_string();
            let set_size = paint.size_of_set(&set_name);
            let set_channels: Vec<String> = self
                .state
                .mesh_import
                .session_set
                .channels
                .iter()
                .map(|channel| channel.name.clone())
                .collect();
            // Stack order is bottom-to-top — the drain's refresh order.
            let layers: Vec<umber_core::layers::Layer> = self.state.doc.stack.layers.clone();
            let live: Vec<u64> = layers.iter().map(|layer| layer.id).collect();
            for layer in layers
                .iter()
                .filter(|l| l.kind == umber_core::layers::LayerKind::Material)
            {
                // A `material: None` Material layer gets no state (nothing to
                // evaluate); the Layers panel badges it statically.
                if let Some(params) = layer.material.as_ref() {
                    let def = self
                        .state
                        .material_defs
                        .get(&params.material_id)
                        .cloned()
                        .unwrap_or_default();
                    self.state
                        .material_states
                        .ensure(layer.id, params, &def, set_size);
                }
            }
            // Channel-override census: `MaterialLayerState` tracks the set
            // size but not per-channel overrides, so an override resize
            // would otherwise never re-dirty (the design's "size changed
            // invalidates the caches"). Mesh-map revisions need no census:
            // the maps are flat placeholders in v1 and never bump.
            let census: Vec<(String, (u32, u32))> = set_channels
                .iter()
                .map(|channel| (channel.clone(), paint.size_of_channel(&set_name, channel)))
                .collect();
            if self.state.material_sizes.as_ref() != Some(&(set_size, census.clone())) {
                self.state.material_sizes = Some((set_size, census));
                for layer in layers
                    .iter()
                    .filter(|l| l.kind == umber_core::layers::LayerKind::Material)
                {
                    self.state.material_states.mark_dirty(layer.id);
                }
            }
            // Budget-blocked materials retry when bytes fell (a plane
            // freed); param edits requeue through `ensure` above.
            self.state
                .material_states
                .retry_budget_freed(paint.plane_bytes());
            if !self.state.material_states.dirty_ids().is_empty() {
                let registry = umber_graph::full_registry();
                // Anchor rows = the flush's rows (§5.3: "the same entry
                // builder the flush uses" — visibility and Base visibility
                // included, so an anchor reads what the stack shows through
                // that layer). `displayed` stays empty: the prefix
                // composites on the CPU and never touches [M8]'s gate.
                let snapshot = build_composite_snapshot(
                    &self.state.doc.stack,
                    &self.state.material_states,
                    self.state.base_visible,
                    Vec::new(),
                );
                let mut io = PaintMaterialIo {
                    paint,
                    set: set_name,
                    live_layers: live.clone(),
                    snapshot,
                };
                // The driver takes `HashMap`; the session keeps the
                // `BTreeMap` the project model sorts by — cloned on dirty
                // frames only (definitions are KB-scale).
                let definitions: std::collections::HashMap<String, String> = self
                    .state
                    .material_defs
                    .iter()
                    .map(|(id, def)| (id.clone(), def.clone()))
                    .collect();
                let reports = material_layer::refresh_dirty_materials(
                    &mut self.state.material_states,
                    &layers,
                    &definitions,
                    &set_channels,
                    &registry,
                    &mut io,
                );
                let mut status: Option<String> = None;
                for report in &reports {
                    let id = report.layer;
                    match &report.result {
                        material_layer::MaterialResult::Failed(err) => {
                            let msg = err.to_string();
                            log::warn!("material layer {id} refresh failed: {msg}");
                            self.state.material_badges.insert(id, msg.clone());
                            status = Some(format!("material layer {id}: {msg}"));
                        }
                        material_layer::MaterialResult::BudgetBlocked { bytes } => {
                            // The existing badge slot names the block (the
                            // fill precedent's row badge is `fill_badges` —
                            // materials reuse this one). The layer stays
                            // dirty and retries per §1.3, never every frame.
                            let line = crate::i18n::tr_args(
                                "layers.budget-blocked",
                                [("bytes", fluent::FluentValue::from(*bytes as i64))],
                            );
                            log::warn!("material layer {id} refresh blocked: {line}");
                            self.state.material_badges.insert(id, line.clone());
                            status = Some(format!("material layer {id}: {line}"));
                        }
                        material_layer::MaterialResult::Refreshed {
                            channels,
                            ignored_undeclared,
                        } => {
                            self.state.material_badges.remove(&id);
                            // A refreshed dormant layer wakes (§6.3).
                            self.state.dormant.remove(&id);
                            // Per-channel outcomes in declaration order — the
                            // doc's status-line contract. Skips (disabled/
                            // uniform) are named once per drain; publishes
                            // stay silent (the happy path is no noise).
                            let skipped: Vec<String> = channels
                                .iter()
                                .filter(|c| {
                                    !matches!(c.status, material_layer::ChannelStatus::Published)
                                })
                                .map(|c| format!("{} ({:?})", c.name, c.status))
                                .collect();
                            if !skipped.is_empty() {
                                let names = skipped.join(", ");
                                log::info!("material layer {id} channels skipped: {names}");
                                status =
                                    Some(format!("material layer {id} channels skipped: {names}"));
                            }
                            if !ignored_undeclared.is_empty() {
                                let names = ignored_undeclared.join(", ");
                                log::warn!(
                                    "material layer {id} ignores undeclared channels: {names}"
                                );
                                status = Some(format!(
                                    "material layer {id} ignores undeclared channels: {names}"
                                ));
                            }
                        }
                        material_layer::MaterialResult::SkippedInvisible => {}
                    }
                }
                self.state.material_status = status;
                let live_set: std::collections::HashSet<u64> = live.into_iter().collect();
                self.state
                    .material_badges
                    .retain(|id, _| live_set.contains(id));
            }
        }

        // Composite-on-read flush (§4.1 [M7]): at the END of the update,
        // AFTER the fill AND material refresh blocks — the producers
        // publish `WriteRegion`s into per-plane queues, and the composite
        // reads plane textures, so queued-but-unprocessed commands would
        // be invisible without the drain-first flush. Strokes show the
        // same frame they splat; fills and materials show the same frame
        // they refresh (never one frame late).
        if let Some(paint) = self.state.paint.as_mut() {
            // The displayed `(tile, channel)`s ([M8]'s coalescing): the
            // active tile's baseColor + height (the viewport's binds and
            // the UV canvas's — which shows the active baseColor too).
            let active = paint.active_tile();
            let displayed = vec![
                (active, paint_state::BASE_COLOR_CHANNEL.to_string()),
                (active, paint_state::HEIGHT_CHANNEL.to_string()),
            ];
            let mut snapshot = build_composite_snapshot(
                &self.state.doc.stack,
                &self.state.material_states,
                self.state.base_visible,
                displayed,
            );
            snapshot.hidden_sets = paint.hidden_sets().clone();
            // Per-set rows (C2-9): with more than one set, each tile
            // composites its own set's stack, and the inactive sets keep
            // their planes (the retire census reads the union).
            let sets = self.state.doc.all_sets();
            if sets.len() > 1 {
                for (name, stack) in sets {
                    let rows = build_composite_snapshot(
                        stack,
                        &self.state.material_states,
                        self.state.base_visible,
                        Vec::new(),
                    )
                    .layers;
                    snapshot.set_layers.insert(name.to_string(), rows);
                }
            }
            // Metadata edits surface through the snapshot diff (order,
            // visibility, opacity, blend, mask attach/detach/enable,
            // channel params, Base visibility): changed owners mark
            // `Full` (§4.2). Removed ids retire (paint) or drop (eval).
            if let Some(prev) = self.state.prev_snapshot.as_ref() {
                for owner in paint_state::CompositeSnapshot::full_owners(prev, &snapshot) {
                    paint.mark_owner_full(owner);
                }
                paint
                    .note_removed_layers(&paint_state::CompositeSnapshot::removed(prev, &snapshot));
                // A set's eye flip re-composites that set's tiles (§4.2 at
                // set granularity): rows_for returns no rows while hidden.
                for set in paint_state::CompositeSnapshot::hidden_flips(prev, &snapshot) {
                    paint.mark_set_full(&set);
                }
            }
            self.state.prev_snapshot = Some(snapshot.clone());
            // §5.6 import-as-producer: every applied import publishes its
            // decoded PNG into the new layer's own plane (or refuses
            // loudly, leaving the layer empty — the row badges it).
            let store = self
                .state
                .project_dir
                .as_ref()
                .map(|dir| umber_core::AssetStore::new(dir));
            let imports = std::mem::take(&mut self.state.mesh_import.to_publish);
            for applied in &imports {
                publish_import_plane(
                    paint,
                    store.as_ref(),
                    &mut self.state.import_badges,
                    applied,
                );
            }
            // § psd-publish (W-GUI-3): the same drain for flattened PSD
            // imports — layer creation already happened in the Assets
            // panel's apply; the flat pixels publish here into the new
            // layer's plane (or the row badge refuses loudly).
            let psd_imports = std::mem::take(&mut self.state.psd_import.to_publish);
            for applied in &psd_imports {
                publish_psd_plane(paint, &mut self.state.import_badges, applied);
            }
            paint.flush_composite(&snapshot);
            // Tombstone losses surface on the Layers rows (undo revives
            // EMPTY — the `layers.tombstone-lost` line).
            if let Some(lost) = paint.take_tombstone_notice() {
                self.state.import_badges.insert(
                    lost,
                    crate::i18n::tr_args(
                        "layers.tombstone-lost",
                        [("layer", fluent::FluentValue::from(lost as i64))],
                    ),
                );
            }
        }

        // Perf HUD (read-only overlay, `perf` feature only): frame ms from
        // egui's input-time delta, dab throughput from FrameStats deltas,
        // paint-target bytes, undo depth. No budget enforcement — display
        // only, per the instrumentation design.
        #[cfg(feature = "perf")]
        {
            let now = ui.input(|i| i.time);
            let frame_ms = self
                .last_frame_time
                .map(|t| (now - t) * 1000.0)
                .unwrap_or(0.0);
            self.last_frame_time = Some(now);
            if self.show_perf_hud {
                let dabs_total = self
                    .state
                    .paint
                    .as_ref()
                    .map(|p| p.last_stats().dabs_composited)
                    .unwrap_or(0);
                let dabs_delta = dabs_total.saturating_sub(self.last_dabs_composited);
                self.last_dabs_composited = dabs_total;
                let target_bytes = self
                    .state
                    .paint
                    .as_ref()
                    .map(|p| p.plane_bytes())
                    .unwrap_or(0);
                let undo_depth = self.state.doc.history.len();
                egui::Window::new("Perf HUD").show(ui.ctx(), |ui| {
                    ui.label(format!("frame: {frame_ms:.2} ms"));
                    ui.label(format!(
                        "dabs this frame: {dabs_delta} (total {dabs_total})"
                    ));
                    ui.label(format!("plane bytes: {target_bytes} bytes"));
                    ui.label(format!("undo depth: {undo_depth}"));
                });
            }
        }
        // After the dock: an asset drag that just ended outside every drop
        // target is a drag-out (save a copy); one the Layers panel consumed
        // is not.
        self.poll_asset_drag_out(ui.ctx());
    }
}

/// Minimal file picker (rfd; wrapped so the call site stays clean if we
/// swap pickers later).
fn rfd_pick_mesh() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(tr("shell.filter-meshes"), &empty_state::MESH_EXTENSIONS)
        .pick_file()
}

/// The notice stack a launch starts with: one sticky notice per crash
/// report the previous runs left (C2-2), each acknowledged once offered
/// (renamed `.seen`, kept on disk), so a report is shown exactly once.
fn pending_crash_notices() -> umber_gui::Notices {
    let mut notices = umber_gui::Notices::new();
    let state = gpu_startup::state_dir();
    for report in crash::pending(&state) {
        // Untranslated until the catalogs take a crash key.
        notices.post_sticky(
            umber_gui::NoticeLevel::Error,
            format!(
                "Umber crashed last time. The report is at\n{}\n(it holds no document data; attach it to an issue).",
                report.display()
            ),
        );
        if let Err(e) = crash::acknowledge(&report) {
            log::warn!("crash report {} not acknowledged: {e}", report.display());
        }
    }
    notices
}

/// What the quit guard does with this frame's close request (C2-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QuitDecision {
    /// Let it close (nothing pending, nothing unsaved, or already confirmed).
    Allow,
    /// Cancel the close and ask Save / Discard / Cancel.
    AskFirst,
}

/// The guard's rule: only a close request over unsaved edits that the user
/// has not already confirmed asks first. Pure, so it is unit-tested.
fn quit_decision(close_requested: bool, dirty: bool, confirmed: bool) -> QuitDecision {
    if close_requested && dirty && !confirmed {
        QuitDecision::AskFirst
    } else {
        QuitDecision::Allow
    }
}

/// The quit window's three answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QuitChoice {
    Save,
    Discard,
    Cancel,
}

/// Where a plain Save writes (C2-4): in place when the document already
/// lives in a directory, through the dialog when it never did.
#[derive(Debug, PartialEq, Eq)]
enum SaveTarget {
    /// Overwrite the open project.
    InPlace(PathBuf),
    /// Never saved: Save As.
    Ask,
}

fn save_target(project_dir: Option<&std::path::Path>) -> SaveTarget {
    project_dir.map_or(SaveTarget::Ask, |dir| {
        SaveTarget::InPlace(dir.to_path_buf())
    })
}

fn main() -> eframe::Result<()> {
    // The crash reporter first (C2-2): every later panic, startup included,
    // leaves a report under `<state>/crashes/` for the next launch to offer.
    crash::install(gpu_startup::state_dir());
    // Logs tee to `<state>/logs/umber.log` (Help ▸ Show log); stderr stays
    // the sink of record when the file cannot open.
    let log_tee = logfile::Tee {
        primary: std::io::stderr(),
        secondary: logfile::open_session_log(&gpu_startup::state_dir()),
    };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Pipe(Box::new(log_tee)))
        .init();
    log::info!("umber — starting (wave-2: paint core)");
    // UI strings: catalogs + locale on this (the UI) thread, before any
    // panel renders (docs/specs/i18n-design.md).
    i18n::init();

    // `umber gc <project> [--delete]`: the AssetStore GC (requirements
    // row 121), headless; it exits before any window or GPU work.
    if std::env::args().nth(1).as_deref() == Some("gc") {
        let args: Vec<String> = std::env::args().skip(2).collect();
        let code =
            umber_app::asset_gc::run_cli(&args, &mut std::io::stdout(), &mut std::io::stderr());
        std::process::exit(code);
    }

    // `umber --version` / `-V` (installers gap #1, queue row 240): print
    // and exit before any window or GPU work.
    if std::env::args()
        .nth(1)
        .is_some_and(|a| umber_core::control::is_version_arg(&a))
    {
        println!("umber v{}", env!("CARGO_PKG_VERSION"));
        std::process::exit(0);
    }

    // Which bundled data root won (installers-smoke gap #2 diagnosability:
    // a packaged binary must say where it reads assets/ from).
    log::info!(
        "bundled data root: {}",
        umber_core::bundled::data_root().display()
    );

    // Paint-compositor requirement (umber-gpu paint claw reviewer checklist
    // item #1): read_write storage textures need the adapter-specific format
    // features requested on the device, or the compute splat pass panics at
    // first real stroke. eframe owns the device, so the requirement must be
    // injected here — through the device descriptor closure.
    //
    // Crash-safe GPU startup (gpu_startup.rs): decide the backend from the
    // previous launch's marker (or WGPU_BACKEND / --safe-gpu), and write the
    // marker before eframe touches the driver.
    let safe_gpu = std::env::args().skip(1).any(|a| a == "--safe-gpu");
    // `--control <port>`: the app-side loopback control channel (queue row
    // 153). Bare port only — `control::parse_control_arg` refuses anything
    // with an interface; the channel is loopback-only, ever.
    let mut control_port: Option<u16> = None;
    let mut bridge_port: Option<u16> = None;
    // `umber <mesh>` (R-AGENT-1): a positional mesh path opens at startup,
    // the way every DCC opens a file from the shell or a file manager.
    let mut open_mesh: Option<PathBuf> = None;
    {
        let mut args = std::env::args().skip(1);
        while let Some(a) = args.next() {
            if !a.starts_with("--") && open_mesh.is_none() {
                open_mesh = Some(PathBuf::from(a));
                continue;
            }
            if a == "--control" || a == "--bridge" {
                let flag = a;
                match args.next().as_deref() {
                    Some(v) => match control::parse_control_arg(v) {
                        Ok(p) => {
                            if flag == "--control" {
                                control_port = Some(p);
                            } else {
                                bridge_port = Some(p);
                            }
                        }
                        Err(e) => {
                            eprintln!("umber: {flag} {e}");
                            std::process::exit(2);
                        }
                    },
                    None => {
                        eprintln!("umber: {flag} needs a port number");
                        std::process::exit(2);
                    }
                }
            }
        }
    }
    let gpu_decision = gpu_startup::prepare(safe_gpu);
    let mut wgpu_options = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(ref mut create_new) = wgpu_options.wgpu_setup {
        if let Some(backends) = gpu_decision.wgpu_backends() {
            create_new.instance_descriptor.backends = backends;
        }
        create_new.device_descriptor = std::sync::Arc::new(|adapter| {
            // egui-wgpu calls this right before request_device: the marker
            // names the adapter a driver crash would have died on.
            gpu_startup::note_adapter(&adapter.get_info());
            eframe::egui_wgpu::wgpu::DeviceDescriptor {
                required_features:
                    eframe::egui_wgpu::wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES,
                ..Default::default()
            }
        });
    }

    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_title("Umber"),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options,
        // Gives the egui renderer's render pass a depth attachment matching
        // umber-gpu's pipeline (review #1). Value sourced from umber-gpu so
        // this crate stays free of direct wgpu types.
        depth_buffer: umber_gpu::DEPTH_FORMAT_BITS,
        ..Default::default()
    };
    let result = eframe::run_native(
        "Umber",
        native,
        Box::new(move |cc| {
            // The device exists: a death from here is not a driver crash.
            gpu_startup::note_device();
            let egui_ctx = cc.egui_ctx.clone();
            match UmberApp::new(cc) {
                Ok(mut app) => {
                    let mut bridge_control = None;
                    if let Some(port) = control_port {
                        match control::start(port, egui_ctx) {
                            Ok(server) => {
                                bridge_control = Some(control::BridgeControl {
                                    port: server.port,
                                    token_file: server.token_file.clone(),
                                    token: server.token.clone(),
                                });
                                let where_token = match &server.token_file {
                                    Some(p) => format!("token file {}", p.display()),
                                    None => format!("token from ${}", control::TOKEN_ENV),
                                };
                                eprintln!(
                                    "umber: control channel on 127.0.0.1:{} ({where_token})",
                                    server.port
                                );
                                app.control = Some(server);
                            }
                            Err(e) => {
                                eprintln!("umber: --control {port} failed to start: {e}");
                                std::process::exit(1);
                            }
                        }
                    }
                    if let Some(port) = bridge_port {
                        match control::start_bridge(port, bridge_control) {
                            Ok(server) => {
                                let where_token = match &server.token_file {
                                    Some(p) => format!("token file {}", p.display()),
                                    None => format!("token from ${}", control::TOKEN_ENV),
                                };
                                eprintln!(
                                    "umber: bridge on 127.0.0.1:{} ({where_token})",
                                    server.port
                                );
                                app.bridge = Some(server);
                            }
                            Err(e) => {
                                eprintln!("umber: --bridge {port} failed to start: {e}");
                                std::process::exit(1);
                            }
                        }
                    }
                    app.load_default_env();
                    if let Some(path) = open_mesh {
                        if empty_state::is_mesh_file(&path) && path.is_file() {
                            app.load_mesh_path(path);
                        } else {
                            eprintln!(
                                "umber: {} is not a mesh file this build reads ({})",
                                path.display(),
                                empty_state::formats_line()
                            );
                        }
                    }
                    Ok(Box::new(app) as Box<dyn eframe::App>)
                }
                Err(err) => Err(format!("{err:#}").into()),
            }
        }),
    );
    // An Err (e.g. no device) keeps an unconfirmed marker so the next
    // launch steps the backend down; a clean exit clears it.
    gpu_startup::finish(result.is_ok());
    result
}

/// One paint-session step a layer gesture's outcome asks for
/// (g2-layer-gestures). The pure half of the shell's mirror: the gesture
/// state edits the document, these touch the paint session.
#[derive(Debug, Clone, PartialEq, Eq)]
enum LayerSessionOp {
    /// Copy every plane of `source` into its duplicate `copy`.
    CopyPlanes { source: u64, copy: u64 },
    /// Leave mask editing when the edited layer is among these removed
    /// layers (their planes stay: undo restores the layer).
    EndMaskEditIfRemoved(Vec<u64>),
    /// Select the layer for strokes (explicit).
    SetTarget(u64),
    /// Paint this layer's mask (after its `SetTarget`, the mask section's
    /// [m5] order: the target first, then the mask edit).
    EditMask(u64),
}

/// The paint-session steps for one gesture outcome, in apply order:
/// plane copies first (the copy must hold pixels before it is the
/// target), then the removed-layer mask check, then the target, then the
/// mask edit. The target before the mask edit matters when the target
/// MOVED to the mask's layer from another (`set_active_target` keeps a
/// mask edit only on the target's OWN layer — a foreign edit is cleared,
/// which is exactly what a select-then-paint gesture wants). A same-layer
/// target is a no-op for the edit either way. A solo change has no
/// session step (no render path reads it yet).
impl PanelViewer<'_> {
    /// Applies a smart material from the library — the ＋ button's path
    /// and the drag-to-stack drop's path are ONE flow: apply, bind the
    /// generators to the newest bakes, select the top layer as the paint
    /// target. Returns the new top layer id.
    fn apply_library_material(
        &mut self,
        material: &umber_core::smart::SmartMaterial,
    ) -> Option<u64> {
        let ids = document::apply_smart_material(self.doc, material);
        let missing = document::bind_smart_generators(self.doc, material, &ids, |name| {
            let path = self.bakes.latest_map(name)?;
            match umber_export::png::read_png_rgba8(path) {
                Ok(image) => Some(image),
                Err(e) => {
                    log::warn!("smart material: {}: {e}", path.display());
                    None
                }
            }
        });
        if !missing.is_empty() {
            log::info!(
                "smart material '{}': bake {} in the Bakes panel, then apply again to bind them",
                material.name,
                missing.join(", ")
            );
        }
        let top = ids.last().copied();
        if let Some(top) = top {
            let target = paint_state::PlaneOwner::Layer(top);
            if let Some(paint) = self.paint.as_deref_mut() {
                paint.set_active_target(target);
            }
            sync_gesture_selection(&mut *self.layer_gestures, target);
        }
        top
    }
}

/// The smart-mask compose flow (C2-10), extracted for BOTH panel arms:
/// the Layers panel's mask section and the Assets browser's mask rows
/// (R-C1) run the SAME path — the mask composed over the newest bakes
/// on every tile of the active set at the set's size, the anchors read
/// the named layers' own planes, the bakes' sRGB PNGs linearized first
/// (vector maps are already linear).
fn compose_mask_flow(
    paint: &mut paint_state::PaintState,
    doc: &document::Document,
    bakes: &BakesPanel,
    layer: u64,
    mask: &umber_core::smart::SmartMask,
) {
    let active_set = paint.active_set().to_string();
    let tiles: Vec<u16> = paint
        .tiles_present()
        .into_iter()
        .filter(|t| paint.set_of_tile(*t) == active_set)
        .collect();
    // Anchor stages resolve by layer NAME in the active set's stack
    // (the preset's template-local names).
    let by_name: std::collections::HashMap<String, u64> = doc
        .layers()
        .iter()
        .map(|l| (l.name.clone(), l.id))
        .collect();
    for tile in tiles {
        let (w, h) = paint.tile_size(tile);
        // Anchors read the named layer's OWN plane (premultiplied
        // linear bytes); read up front so the compose closures borrow
        // nothing mutably.
        let mut anchor_reads: AnchorReads = std::collections::HashMap::new();
        for stage in &mask.ops {
            if let umber_core::smart::MaskSource::Anchor { layer, channel } = &stage.source {
                let key = (layer.clone(), channel.clone());
                if anchor_reads.contains_key(&key) {
                    continue;
                }
                let read = by_name.get(layer).and_then(|id| {
                    paint
                        .read_plane(paint_state::PlaneOwner::Layer(*id), tile, channel)
                        .map(|b| (b.width, b.height, b.data))
                });
                anchor_reads.insert(key, read);
            }
        }
        let composed = document::compose_smart_mask(
            mask,
            w,
            h,
            |name| {
                let path = bakes.latest_map(name)?;
                let (mw, mh, mut rgba) = umber_export::png::read_png_rgba8(path).ok()?;
                let linear = matches!(
                    name.to_ascii_lowercase().as_str(),
                    "normal"
                        | "normal_base"
                        | "world_normal"
                        | "world_space_normal"
                        | "bent_normal"
                        | "height"
                );
                if !linear {
                    paint_state::curvature_png_to_linear(&mut rgba);
                }
                Some((mw, mh, rgba))
            },
            |layer, channel| {
                anchor_reads
                    .get(&(layer.to_string(), channel.to_string()))
                    .cloned()
                    .flatten()
            },
        );
        match composed {
            Ok((plane, missing)) => {
                if !missing.is_empty() {
                    log::info!(
                        "smart mask '{}': {} missing at {w}x{h} (unbaked maps read mid-grey, missing layers open)",
                        mask.name,
                        missing.join(", ")
                    );
                }
                if !paint.publish_layer_mask(layer, tile, plane) {
                    log::warn!("smart mask: tile {tile} refused the plane");
                }
            }
            Err(e) => log::warn!("smart mask '{}': {e}", mask.name),
        }
    }
}

/// The symmetry carry conversions (the symmetry-persistence kill,
/// 2026-10-24): free fns, not From impls — the orphan rule bars the
/// app from impling a trait between two foreign crates' types, and
/// umber-core stays GPU-free (it owns the serde MIRROR; the app owns
/// the mapping — the `postfx_panel::carry_from_chain` precedent).
fn symmetry_carry_from(
    s: &umber_brush::symmetry::SymmetrySettings,
) -> umber_core::project::ProjectSymmetry {
    use umber_brush::symmetry::MirrorAxis;
    umber_core::project::ProjectSymmetry {
        mirror: umber_core::project::ProjectMirror {
            enabled: s.mirror.enabled,
            axis: match s.mirror.axis {
                MirrorAxis::X => "x".to_owned(),
                MirrorAxis::Y => "y".to_owned(),
            },
            offset: s.mirror.offset,
        },
        radial: umber_core::project::ProjectRadial {
            enabled: s.radial.enabled,
            count: s.radial.count,
            flip_u: s.radial.flip_u,
            flip_v: s.radial.flip_v,
        },
    }
}

fn symmetry_from_carry(
    c: &umber_core::project::ProjectSymmetry,
) -> umber_brush::symmetry::SymmetrySettings {
    use umber_brush::symmetry::{MirrorAxis, MirrorSettings, RadialSettings, SymmetrySettings};
    SymmetrySettings {
        mirror: MirrorSettings {
            enabled: c.mirror.enabled,
            axis: if c.mirror.axis.eq_ignore_ascii_case("y") {
                MirrorAxis::Y
            } else {
                MirrorAxis::X
            },
            offset: c.mirror.offset,
        },
        radial: RadialSettings {
            enabled: c.radial.enabled,
            count: c.radial.count,
            flip_u: c.radial.flip_u,
            flip_v: c.radial.flip_v,
        },
    }
}

fn layer_session_ops(outcome: &layers_panel::gestures::GestureOutcome) -> Vec<LayerSessionOp> {
    let mut ops: Vec<LayerSessionOp> = outcome
        .duplicated
        .iter()
        .map(|&(source, copy)| LayerSessionOp::CopyPlanes { source, copy })
        .collect();
    if !outcome.removed.is_empty() {
        ops.push(LayerSessionOp::EndMaskEditIfRemoved(
            outcome.removed.clone(),
        ));
    }
    if let Some(id) = outcome.mask_edit.or(outcome.select) {
        ops.push(LayerSessionOp::SetTarget(id));
    }
    if let Some(id) = outcome.mask_edit {
        ops.push(LayerSessionOp::EditMask(id));
    }
    ops
}

/// One material-pick result, consumed by the shell for notices and by the
/// acceptance tests for exact channel/value behavior.
#[derive(Debug, PartialEq)]
enum MaterialPickOutcome {
    Active { color: [f32; 4] },
    All { ids: Vec<u64> },
    Ignored,
    Failed { channel: String },
}

/// Samples one premultiplied composite texel as straight linear RGBA.
/// Per-channel dimensions and the inspector's mirrored-row convention are
/// preserved; zero alpha always produces transparent black.
fn material_texel(buf: &umber_brush::retouch::RgbaBuffer, uv: [f32; 2]) -> [f32; 4] {
    let x = (uv[0].clamp(0.0, 1.0) * buf.width as f32) as u32;
    let y = (uv[1].clamp(0.0, 1.0) * buf.height as f32) as u32;
    let x = x.min(buf.width.saturating_sub(1));
    let y = y.min(buf.height.saturating_sub(1));
    let t = buf.texel(x, buf.height - 1 - y);
    let alpha = t[3] as f32 / 255.0;
    if alpha == 0.0 {
        return [0.0; 4];
    }
    [
        (t[0] as f32 / 255.0 / alpha).clamp(0.0, 1.0),
        (t[1] as f32 / 255.0 / alpha).clamp(0.0, 1.0),
        (t[2] as f32 / 255.0 / alpha).clamp(0.0, 1.0),
        alpha,
    ]
}

/// Applies one material pick. Active mode preserves v1; all-channel mode
/// enumerates every materialized channel on the tile before delegating to
/// the failure-atomic grouped creator.
fn apply_material_pick(
    doc: &mut document::Document,
    paint: &mut paint_state::PaintState,
    gestures: &mut layers_panel::gestures::GestureState,
    tile: u16,
    uv: [f32; 2],
    all_channels: bool,
) -> MaterialPickOutcome {
    if all_channels {
        let mut channels = std::collections::BTreeSet::new();
        for (_, picked_tile, channel) in paint.planes_present() {
            if picked_tile == tile {
                channels.insert(channel);
            }
        }
        let mut ordered = Vec::new();
        if channels.remove(paint_state::BASE_COLOR_CHANNEL) {
            ordered.push(paint_state::BASE_COLOR_CHANNEL.to_string());
        }
        ordered.extend(channels);
        let outcome = apply_all_channels_pick_with(doc, gestures, uv, &ordered, |channel| {
            paint.read_composite(tile, channel)
        });
        if let MaterialPickOutcome::All { ref ids } = outcome {
            if let Some(id) = ids.last() {
                paint.set_active_target(paint_state::PlaneOwner::Layer(*id));
            }
        }
        return outcome;
    }

    let channel = paint.active_channel().to_owned();
    let Some(buf) = paint.read_composite(tile, &channel) else {
        return MaterialPickOutcome::Ignored;
    };
    let color = material_texel(&buf, uv);
    let Some(id) = gestures.selection.primary() else {
        return MaterialPickOutcome::Ignored;
    };
    let Some(mut edited) = doc
        .layers()
        .iter()
        .find(|layer| layer.id == id)
        .filter(|layer| layer.kind == umber_core::LayerKind::Fill)
        .and_then(|layer| layer.fill.clone())
    else {
        log::info!("material pick ignored: layer {id} is not a fill layer");
        return MaterialPickOutcome::Ignored;
    };
    edited.source = umber_mesh::FillSource::Solid { color };
    doc.run(umber_core::LayerCommand::set_fill(id, edited));
    MaterialPickOutcome::Active { color }
}

/// Applies an all-channel pick through an injectable reader. Every read is
/// preflighted before any document mutation, so a failure is atomic.
fn apply_all_channels_pick_with(
    doc: &mut document::Document,
    gestures: &mut layers_panel::gestures::GestureState,
    uv: [f32; 2],
    channels: &[String],
    mut read: impl FnMut(&str) -> Option<umber_brush::retouch::RgbaBuffer>,
) -> MaterialPickOutcome {
    if channels.is_empty() {
        return MaterialPickOutcome::Ignored;
    }
    let mut samples = Vec::with_capacity(channels.len());
    for channel in channels {
        let Some(buf) = read(channel) else {
            return MaterialPickOutcome::Failed {
                channel: channel.clone(),
            };
        };
        samples.push((channel.clone(), material_texel(&buf, uv)));
    }
    let mut ids = Vec::with_capacity(samples.len());
    doc.run_grouped(history_panel::HistoryKind::AddFill, |doc| {
        for (channel, color) in &samples {
            let n = doc.layers().len() + 1;
            let name = document::NewLayer::Fill.default_name(n);
            doc.run(umber_core::LayerCommand::add(
                name,
                umber_core::LayerKind::Fill,
            ));
            let Some(id) = doc.layers().last().map(|layer| layer.id) else {
                continue;
            };
            doc.run(umber_core::LayerCommand::set_fill(
                id,
                umber_mesh::FillParams {
                    source: umber_mesh::FillSource::Solid { color: *color },
                    channel: channel.clone(),
                    ..Default::default()
                },
            ));
            ids.push(id);
        }
    });
    if let Some(id) = ids.last() {
        gestures.selection.set_single(*id);
    }
    MaterialPickOutcome::All { ids }
}

/// Runs [`layer_session_ops`]' steps on the paint session.
fn apply_layer_session_ops(paint: &mut paint_state::PaintState, ops: &[LayerSessionOp]) {
    for op in ops {
        match op {
            LayerSessionOp::CopyPlanes { source, copy } => {
                if let Err(refusal) = paint.copy_owner_planes(
                    paint_state::PlaneOwner::Layer(*source),
                    paint_state::PlaneOwner::Layer(*copy),
                ) {
                    log::warn!("duplicate: plane copy refused: {refusal:?}");
                }
            }
            LayerSessionOp::EndMaskEditIfRemoved(removed) => {
                if paint
                    .mask_edit_layer()
                    .is_some_and(|id| removed.contains(&id))
                {
                    paint.set_mask_edit_layer(None);
                }
            }
            LayerSessionOp::SetTarget(id) => {
                paint.set_active_target(paint_state::PlaneOwner::Layer(*id));
            }
            LayerSessionOp::EditMask(id) => paint.set_mask_edit_layer(Some(*id)),
        }
    }
}

/// Follows a selection made outside the gestures (an add button, the
/// smart shelf, the Base row) with the multi-selection: a layer becomes
/// the single selection, Base clears it.
fn sync_gesture_selection(
    gestures: &mut layers_panel::gestures::GestureState,
    target: paint_state::PlaneOwner,
) {
    match target {
        paint_state::PlaneOwner::Layer(id) => gestures.selection.set_single(id),
        paint_state::PlaneOwner::Base => gestures.selection.set_many(&[], None),
    }
}

/// g2-properties-context (the shell half): the decision fn pinned above,
/// the drawn rail pinned here.
#[cfg(test)]
mod properties_rail_tests {
    use super::properties_kinds;
    use umber_gui::ContextKind;

    #[test]
    fn a_fill_target_puts_fill_on_the_rail_a_paint_target_does_not() {
        // The brief's pinned decision: a fill layer shows Fill; Layer +
        // TextureSet show for every layer target; a paint layer has no
        // Fill; no selection leaves Brush + TextureSet.
        let fill = properties_kinds(Some(umber_core::LayerKind::Fill), false, false);
        assert_eq!(
            fill,
            vec![
                ContextKind::Brush,
                ContextKind::Layer,
                ContextKind::Fill,
                ContextKind::TextureSet
            ]
        );
        let paint = properties_kinds(Some(umber_core::LayerKind::Paint), false, false);
        assert!(
            !paint.contains(&ContextKind::Fill),
            "a paint layer has no fill context"
        );
        let none = properties_kinds(None, false, false);
        assert_eq!(none, vec![ContextKind::Brush, ContextKind::TextureSet]);
        let masked = properties_kinds(Some(umber_core::LayerKind::Paint), true, false);
        assert!(
            masked.contains(&ContextKind::Mask),
            "a layer mask shows Mask"
        );
        let focus = properties_kinds(None, false, true);
        assert!(focus.contains(&ContextKind::Mask), "a mask edit shows Mask");
    }

    #[test]
    fn a_vector_target_puts_vector_not_fill_on_the_rail() {
        let vector = properties_kinds(Some(umber_core::LayerKind::Vector), false, false);
        assert_eq!(
            vector,
            vec![
                ContextKind::Brush,
                ContextKind::Layer,
                ContextKind::Vector,
                ContextKind::TextureSet,
            ]
        );
        assert!(!vector.contains(&ContextKind::Fill));
        let paint = properties_kinds(Some(umber_core::LayerKind::Paint), false, false);
        assert!(!paint.contains(&ContextKind::Vector));
    }

    /// The plan row's kittest pin, drawn headless: a fill target's rail
    /// actually SHOWS the fill tab, a paint target's does not. The
    /// queries are what a screen reader sees (the tooltip label rides
    /// the widget_info). English tooltips in-fixture: the widget holds
    /// no strings; the shell's localized ones are the live path's.
    #[test]
    fn a_fill_layer_shows_the_fill_tab_on_the_drawn_rail() {
        use egui_kittest::kittest::Queryable;
        use egui_kittest::Harness;

        /// Draws the rail once (the harness's lifetime keeps the
        /// fixture's borrows, so the assertions run INSIDE) and checks
        /// which tabs are present / absent by label.
        fn assert_rail_tabs(kinds: &[ContextKind], present: &[&str], absent: &[&str]) {
            let mut rail = umber_gui::ContextRail::new("kit-rail", ContextKind::Brush);
            let _ = rail.set_applicable(kinds);
            let atlas = umber_gui::IconAtlas::empty();
            const TIPS: [&str; ContextKind::COUNT] =
                ["Brush", "Layer", "Fill", "Vector", "Mask", "Texture set"];
            let crumb = vec!["Set".to_owned(), "Sword".to_owned()];
            let ctx = umber_gui::ContextRailCtx {
                atlas: &atlas,
                tooltips: TIPS,
                breadcrumb: &crumb,
                search_hint: "Search",
            };
            let mut harness = Harness::<()>::builder()
                .with_size(egui::vec2(320.0, 240.0))
                .build_ui(|ui| {
                    let (_, ()) = rail.ui(ui, &ctx, |ui, _| {
                        ui.label("body");
                    });
                });
            assert!(harness.run_ok().is_some(), "the rail frame laid out");
            for tab in present {
                assert!(
                    harness.query_by_label(tab).is_some(),
                    "expected tab {tab:?} on the drawn rail"
                );
            }
            for tab in absent {
                assert!(
                    harness.query_by_label(tab).is_none(),
                    "tab {tab:?} must be absent from the drawn rail"
                );
            }
        }

        assert_rail_tabs(
            &properties_kinds(Some(umber_core::LayerKind::Fill), false, false),
            &["Fill", "Layer", "Brush", "Texture set"],
            &[],
        );
        assert_rail_tabs(
            &properties_kinds(Some(umber_core::LayerKind::Paint), false, false),
            &["Layer", "Brush", "Texture set"],
            &["Fill"],
        );
    }
}

/// The rail's row-label registry (`rail-row-labels`): each kind's search
/// vocabulary is its own body's label list, and the Properties arm
/// registers it before drawing.
#[cfg(test)]
mod properties_row_label_tests {
    use super::*;
    use umber_gui::{ContextKind, ContextRail};

    #[test]
    fn the_texture_set_row_labels_are_the_rows_the_panel_draws() {
        let src = include_str!("main.rs");
        let start = src
            .find("fn texture_sets_panel_ui(")
            .expect("the texture-set body");
        let end = start + src[start..].find("\n}").expect("its closing brace");
        crate::document::assert_row_label_keys(
            TEXTURE_SET_LABEL_KEYS,
            &texture_sets_row_labels(),
            &src[start..end],
        );
        assert_eq!(
            texture_sets_row_labels(),
            [
                "Texture set",
                "Paint target size",
                "Channels",
                "Per-channel sizes"
            ]
        );
    }

    #[test]
    fn each_kind_registers_its_own_bodys_labels() {
        assert_eq!(
            properties_row_labels(ContextKind::Brush),
            brush_panel::row_labels()
        );
        assert_eq!(
            properties_row_labels(ContextKind::Layer),
            document::layer_properties_row_labels()
        );
        let mut fill = fill_layer::row_labels();
        fill.extend(path_tool::row_labels());
        assert_eq!(properties_row_labels(ContextKind::Fill), fill);
        assert_eq!(
            properties_row_labels(ContextKind::Mask),
            document::layer_mask_row_labels()
        );
        assert_eq!(
            properties_row_labels(ContextKind::TextureSet),
            texture_sets_row_labels()
        );
        // Pairwise distinct, so two swapped arms cannot pass the pins
        // above; the Fill union (two modules' lists) stays unique too.
        let lists: Vec<Vec<String>> = ContextKind::ALL
            .into_iter()
            .map(properties_row_labels)
            .collect();
        for (i, a) in lists.iter().enumerate() {
            for b in &lists[i + 1..] {
                assert_ne!(a, b);
            }
        }
        let unique: std::collections::HashSet<&String> = fill.iter().collect();
        assert_eq!(unique.len(), fill.len(), "{fill:?}");
        assert_eq!(fill.len(), 20);
    }

    #[test]
    fn the_registered_labels_drive_the_rails_search() {
        let mut rail = ContextRail::new("row-labels", ContextKind::Brush);
        rail.set_labels(properties_row_labels(ContextKind::Brush));
        rail.set_query("jitter");
        // Size / Angle / Flow jitter; the position jitter reads "Scatter".
        assert_eq!(rail.matches(), [34, 35, 37]);
        assert_eq!(rail.next_hit(), Some(35));
        // Re-registering the same list (every frame) keeps the hit.
        rail.set_labels(properties_row_labels(ContextKind::Brush));
        assert_eq!(rail.current_hit(), Some(35));
        // A context switch registers a different list: the search
        // restarts at that list's first hit.
        assert!(rail.select(ContextKind::Layer));
        rail.set_labels(properties_row_labels(ContextKind::Layer));
        rail.set_query("blend");
        assert_eq!(rail.current_hit(), Some(1));
    }

    #[test]
    fn the_properties_arm_registers_the_labels_before_drawing_the_body() {
        // Source order in the arm: the kind is read, its labels are
        // registered, then the rail draws (the first occurrences sit in
        // the arm; this test's own copies come later in the file).
        let src = include_str!("main.rs");
        let kind = src.find("let body_kind = kind;").expect("the kind read");
        let register = src
            .find("set_labels(properties_row_labels(body_kind))")
            .expect("the registration");
        let draw = src.find(".ui(ui, &rail_ctx,").expect("the rail draw");
        assert!(
            kind < register && register < draw,
            "{kind} {register} {draw}"
        );
    }
}

/// The PSD publish binding's drain test: a matching flat publishes,
/// a size-mismatched flat refuses loudly (the kill report's pin).
#[cfg(test)]
mod psd_publish_tests {
    /// Requests a paint-capable device (graceful skip where no wgpu
    /// adapter exists — the same pattern as `paint_state`'s and
    /// `bake_sources`' GPU tests). Returns `None` when skipped.
    fn try_request_device() -> Option<(wgpu::Device, wgpu::Queue)> {
        let instance = wgpu::Instance::default();
        let Ok(adapter) =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
        else {
            eprintln!("skipping: no wgpu adapter available");
            return None;
        };
        if !adapter
            .features()
            .contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
        {
            eprintln!("skipping: adapter lacks TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES");
            return None;
        }
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES,
            ..Default::default()
        }))
        .ok()
    }

    use super::{psd_import, publish_psd_plane};
    use umber_paint::paint_state;

    #[test]
    fn the_psd_drain_publishes_a_matching_flat_and_refuses_a_mismatch_loudly() {
        let Some((device, queue)) = try_request_device() else {
            return;
        };
        let size = 4u32;
        let mut paint = paint_state::PaintState::with_target_size(device, queue, size)
            .expect("paint state builds");
        let flat = psd_import::PsdImport {
            set_name: "Sword".into(),
            width: size,
            height: size,
            pixels: [188, 188, 188, 255].repeat(4 * 4),
            report: psd_import::PsdImportReport::default(),
        };
        let mut badges = std::collections::HashMap::<u64, String>::new();
        publish_psd_plane(
            &mut paint,
            &mut badges,
            &psd_import::PsdPublish {
                layer_id: 7,
                flat: flat.clone(),
            },
        );
        assert!(
            badges.is_empty(),
            "a target-sized flat publishes with no badge"
        );
        let plane = paint
            .read_plane(
                paint_state::PlaneOwner::Layer(7),
                psd_import::PSD_PUBLISH_TILE,
                psd_import::PSD_TARGET_CHANNEL,
            )
            .expect("the publish materializes the layer's plane");
        assert_eq!((plane.width, plane.height), (size, size));
        assert_eq!(
            plane.data,
            psd_import::publish_psd_pixels(&flat),
            "the plane carries the curve's linearized premultiplied rows (the drain must not skip the curve)"
        );
        // A flat bigger than the target: the drain's gate badges instead
        // of trusting `publish_plane`'s silent drop; the layer stays
        // empty (the plane read above is untouched).
        let big = psd_import::PsdImport {
            set_name: "Scabbard".into(),
            width: 8,
            height: 8,
            pixels: [64, 64, 64, 255].repeat(8 * 8),
            report: psd_import::PsdImportReport::default(),
        };
        publish_psd_plane(
            &mut paint,
            &mut badges,
            &psd_import::PsdPublish {
                layer_id: 9,
                flat: big,
            },
        );
        assert_eq!(
            badges.get(&9).map(String::as_str),
            Some(crate::i18n::tr("import.size-mismatch").as_str()),
            "the mismatch is the row badge, not a silent drop"
        );
        assert!(
            paint
                .read_plane(
                    paint_state::PlaneOwner::Layer(9),
                    psd_import::PSD_PUBLISH_TILE,
                    psd_import::PSD_TARGET_CHANNEL
                )
                .is_none(),
            "the refused flat leaves the layer with no plane"
        );
    }
}

/// g2-gesture-integration: the gesture outcome → paint-session mapping
/// (headless; the `PaintState` half needs a GPU session — the kill
/// report names it unverified).
#[cfg(test)]
mod layer_gesture_shell_tests {
    use super::{layer_session_ops, sync_gesture_selection, LayerSessionOp};
    use crate::layers_panel::gestures::{GestureOutcome, GestureState};
    use crate::paint_state::PlaneOwner;

    #[test]
    fn an_empty_outcome_touches_nothing() {
        assert!(layer_session_ops(&GestureOutcome::default()).is_empty());
        // A solo change alone has no session step either.
        let solo = GestureOutcome {
            solo_changed: true,
            ..Default::default()
        };
        assert!(layer_session_ops(&solo).is_empty());
    }

    #[test]
    fn a_duplicate_copies_planes_before_selecting_the_copy() {
        let outcome = GestureOutcome {
            select: Some(11),
            duplicated: vec![(1, 10), (2, 11)],
            ..Default::default()
        };
        assert_eq!(
            layer_session_ops(&outcome),
            vec![
                LayerSessionOp::CopyPlanes {
                    source: 1,
                    copy: 10
                },
                LayerSessionOp::CopyPlanes {
                    source: 2,
                    copy: 11
                },
                LayerSessionOp::SetTarget(11),
            ]
        );
    }

    #[test]
    fn a_mask_edit_targets_the_layer_first_then_its_mask() {
        // [m5]: `set_active_target` clears a foreign mask edit, so the
        // target must land BEFORE the mask edit or the edit is wiped.
        let outcome = GestureOutcome {
            select: Some(4),
            mask_edit: Some(4),
            ..Default::default()
        };
        assert_eq!(
            layer_session_ops(&outcome),
            vec![LayerSessionOp::SetTarget(4), LayerSessionOp::EditMask(4)]
        );
    }

    #[test]
    fn a_removal_ends_its_mask_edit_and_retargets() {
        let outcome = GestureOutcome {
            select: Some(2),
            removed: vec![5, 6],
            ..Default::default()
        };
        assert_eq!(
            layer_session_ops(&outcome),
            vec![
                LayerSessionOp::EndMaskEditIfRemoved(vec![5, 6]),
                LayerSessionOp::SetTarget(2),
            ]
        );
        // Everything removed: no target step (the per-frame revalidation
        // resolves the vanished id to a neighbour or Base).
        let all = GestureOutcome {
            removed: vec![5],
            ..Default::default()
        };
        assert_eq!(
            layer_session_ops(&all),
            vec![LayerSessionOp::EndMaskEditIfRemoved(vec![5])]
        );
    }

    #[test]
    fn outside_selections_follow_into_the_gesture_selection() {
        let mut state = GestureState::default();
        state.selection.set_many(&[1, 2, 3], Some(2));
        sync_gesture_selection(&mut state, PlaneOwner::Layer(7));
        assert_eq!(state.selection.ids(), vec![7]);
        assert_eq!(state.selection.primary(), Some(7));
        sync_gesture_selection(&mut state, PlaneOwner::Base);
        assert!(state.selection.is_empty());
        assert_eq!(state.selection.primary(), None);
    }
}

/// File > New tests: the headless reset half (`AppState::reset_for_new` —
/// every field pinned to its exact boot-fresh value, not a range check).
/// The GPU half (the paint-session rebuild inside `new_project`) needs an
/// `eframe::CreationContext`, so it is unverified headless — see the kill
/// report.
#[cfg(test)]
mod new_project_tests {
    #[test]
    fn two_sets_round_trip_through_the_project_model() {
        // C2-9 stage 3b's file contract: the save writes one TextureSetLayers
        // per set (what `write_project_files` assembles from `all_sets`),
        // and the open's `load_sets` restores both, ids intact and unique.
        use crate::document::Document;
        use umber_core::layers::{LayerCommand, LayerKind};
        let mut doc = Document::default();
        doc.activate_set("Body");
        doc.run(LayerCommand::add("body", LayerKind::Paint));
        doc.activate_set("Hilt");
        doc.run(LayerCommand::add("hilt", LayerKind::Paint));
        let sets: Vec<(String, umber_core::LayerStack)> = doc
            .all_sets()
            .into_iter()
            .map(|(n, st)| (n.to_string(), st.clone()))
            .collect();
        let model = umber_core::project::ProjectModel::new(
            sets.iter()
                .map(|(n, _)| umber_core::TextureSet::new_default(n))
                .collect(),
            sets.iter()
                .map(|(n, st)| umber_core::project::TextureSetLayers {
                    texture_set: n.clone(),
                    stack: st.clone(),
                })
                .collect(),
            umber_core::project::ProjectSettings {
                active_texture_set: Some("Hilt".into()),
                ..Default::default()
            },
        );
        let dir = std::env::temp_dir().join(format!("umber-two-sets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        umber_core::project::save_to_dir(&model, &dir).expect("saves");
        let back = umber_core::project::load_from_dir(&dir).expect("opens");
        let mut reopened = Document::default();
        reopened.load_sets(
            back.layers
                .iter()
                .map(|l| (l.texture_set.clone(), l.stack.clone()))
                .collect(),
            back.settings.active_texture_set.as_deref().unwrap_or(""),
        );
        assert_eq!(reopened.active_set(), "Hilt");
        assert_eq!(reopened.layers()[0].name, "hilt");
        reopened.activate_set("Body");
        assert_eq!(reopened.layers()[0].name, "body");
        let ids: Vec<u64> = reopened
            .all_sets()
            .iter()
            .flat_map(|(_, st)| st.layers.iter().map(|l| l.id))
            .collect();
        let unique: std::collections::BTreeSet<u64> = ids.iter().copied().collect();
        assert_eq!(
            unique.len(),
            ids.len(),
            "ids unique across reopened sets: {ids:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_quit_guard_asks_only_for_unsaved_unconfirmed_closes() {
        use super::{quit_decision, QuitDecision::*};
        assert_eq!(
            quit_decision(true, true, false),
            AskFirst,
            "dirty close asks"
        );
        assert_eq!(
            quit_decision(true, false, false),
            Allow,
            "a clean close just closes"
        );
        assert_eq!(
            quit_decision(true, true, true),
            Allow,
            "Discard / Save confirmed it"
        );
        assert_eq!(
            quit_decision(false, true, false),
            Allow,
            "no close, nothing to guard"
        );
    }

    #[test]
    fn save_is_silent_once_the_project_has_a_directory() {
        use super::{save_target, SaveTarget};
        assert_eq!(
            save_target(None),
            SaveTarget::Ask,
            "never saved: the dialog"
        );
        let dir = std::path::Path::new("/projects/sword.umber");
        assert_eq!(
            save_target(Some(dir)),
            SaveTarget::InPlace(dir.to_path_buf())
        );
    }

    use super::*;

    #[test]
    fn reset_for_new_restores_the_boot_fresh_shape() {
        let mut state = AppState::default();
        // Dirty every reset field away from its default first, so the
        // asserts below cannot pass vacuously.
        state.doc.run(umber_core::layers::LayerCommand::add(
            "Paint 1".to_owned(),
            umber_core::layers::LayerKind::Paint,
        ));
        assert!(state.doc.history.can_undo());
        state.mesh_import.retarget_set("OldSet");
        state.mesh_import.applied = 7;
        state.psd_import.retarget_set("OldSet");
        state.psd_import.applied = 3;
        state.spp_import.pending.push(("a.spp".to_owned(), None));
        state.spp_import.status = "waiting".to_owned();
        state.display.exposure = 2.0;
        #[cfg(not(feature = "ocio"))]
        let built = state.display_lut.take_rebuild(&state.display);
        #[cfg(feature = "ocio")]
        let built = state.display_lut.take_rebuild(&state.display, None);
        assert!(
            built.is_some(),
            "a dirty LUT must offer a rebuild (else the live assert below is vacuous)"
        );
        assert!(state.display_lut.is_live(&state.display));
        state.postfx.push(umber_gpu::postfx::PostEffect::Vignette {
            strength: 0.5,
            softness: 0.5,
        });
        assert_eq!(state.postfx.effects.len(), 1);
        state.project_dir = Some(PathBuf::from("/tmp/umber-new-project-test"));
        // Stage-4 session pixel state, dirtied away from reset.
        state.base_visible = false;
        state.dormant.insert(3);
        state.fill_badges.insert(3, "blocked".to_string());
        state.import_badges.insert(5, "refused".to_string());
        state.layer_gestures.selection.set_single(3);
        state.layer_gestures.mask_solo.toggle(3);
        state.layer_gestures.pending_delete = Some(vec![3]);
        state.pending_resize = Some(PendingResize {
            set: "Old".to_string(),
            from: (512, 512),
            to: 4096,
        });

        state.reset_for_new();

        assert_eq!(
            state.pending_resize, None,
            "an armed resize must not fire on the new document"
        );

        assert!(
            state.doc.stack.layers.is_empty(),
            "a fresh document has no layers"
        );
        assert!(
            !state.doc.history.can_undo(),
            "a fresh document has no undo"
        );
        assert!(
            !state.doc.history.can_redo(),
            "a fresh document has no redo"
        );
        assert_eq!(
            state.doc.journal_seq(),
            0,
            "a fresh document journals nowhere"
        );
        assert_eq!(state.mesh_import.session_set.name, "TextureSet");
        assert_eq!(state.mesh_import.applied, 0);
        assert_eq!(state.psd_import.session_set_name, "TextureSet");
        assert_eq!(state.psd_import.applied, 0);
        assert!(state.spp_import.pending.is_empty());
        assert_eq!(state.spp_import.status, "");
        assert!(
            state.display.is_identity(),
            "display resets to the identity chain (Raw, 0 EV, gamma 1)"
        );
        assert!(
            !state.display_lut.is_live(&state.display),
            "the reset must dirty the LUT so the frame loop rebuilds it"
        );
        assert_eq!(state.postfx, umber_gpu::postfx::PostChain::new());
        assert!(state.project_dir.is_none(), "a new project is unsaved");
        assert!(state.base_visible, "Base shows again on a new document");
        assert!(state.dormant.is_empty(), "dormancy dies with its document");
        assert!(
            state.prev_snapshot.is_none(),
            "the snapshot baseline restarts"
        );
        assert!(
            state.fill_badges.is_empty(),
            "fill badges die with their document"
        );
        assert!(
            state.import_badges.is_empty(),
            "import badges die with their document"
        );
        assert!(
            state.layer_gestures.selection.is_empty()
                && state.layer_gestures.mask_solo.layer().is_none()
                && state.layer_gestures.pending_delete.is_none(),
            "the layer gestures die with their document (ids restart)"
        );
    }

    /// Stage-2 §8 T30 (`reset_for_new` half): document B's Fill 3 must not
    /// inherit document A's Fill 3 state — the fill states reset with the
    /// document. (The paint half — `clear_layer_planes` — is pinned beside
    /// the sidecar tests, where a GPU session exists.)
    #[test]
    fn reset_for_new_clears_fill_states() {
        let mut state = AppState::default();
        // Dirty the fill states away from default first, so the asserts
        // below cannot pass vacuously.
        state.fill_states.dirty.push(3);
        assert!(!state.fill_states.dirty.is_empty());

        state.reset_for_new();

        assert!(
            state.fill_states.map.is_empty(),
            "no fill state survives a new document"
        );
        assert!(
            state.fill_states.dirty.is_empty(),
            "no fill dirty queued survives a new document"
        );
    }

    #[test]
    fn reset_for_new_clears_vector_states() {
        let mut state = AppState::default();
        let params = umber_core::vector::VectorParams {
            shape: umber_core::vector::VectorShape::empty(),
        };
        state
            .vector_states
            .map
            .insert(3, fill_layer::VectorLayerState::new(3, params));
        state.vector_states.dirty.push(3);
        assert!(!state.vector_states.map.is_empty());

        state.reset_for_new();

        assert!(state.vector_states.map.is_empty());
        assert!(state.vector_states.dirty.is_empty());
    }
}

/// Per-layer pool stage-4 shell tests (§8 T18/T31 + snapshot): the
/// dormancy decision, the v2 manifest header, and the composite-snapshot
/// builder — all headless (no GPU session needed).
#[cfg(test)]
mod pool_stage4_tests {
    use super::*;
    use umber_paint::persistence::{format_paint_commit, parse_paint_commit};
    use umber_paint::snapshot::resolve_instance_source;

    #[test]
    fn a_material_evaluates_onto_its_own_sets_tiles_only() {
        // C2-9: the material IO lists the IO's set's tiles, so a parked
        // set's tiles are never written by the active set's materials.
        use material_layer::MaterialTileIo as _;
        let instance = wgpu::Instance::default();
        let Ok(adapter) =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
        else {
            return;
        };
        let Ok((device, queue)) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                required_features: wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES,
                ..Default::default()
            }))
        else {
            return;
        };
        let mut paint = paint_state::PaintState::with_target_size(device, queue, 64)
            .expect("paint state builds");
        paint.assign_tile_to_set(1001, "Body");
        paint.assign_tile_to_set(1002, "Hilt");
        paint.set_mesh(&paint_state::two_tile_strip());
        // Tile 1002 materializes on its first stroke (the paint_state
        // routing tests' shape).
        paint.begin_stroke(egui::pos2(1.2, 0.5));
        paint.end_stroke();
        assert_eq!(paint.tiles_present(), vec![1001, 1002]);
        let io = |paint: &mut paint_state::PaintState, set: &str| -> Vec<u16> {
            PaintMaterialIo {
                paint,
                set: set.to_string(),
                live_layers: Vec::new(),
                snapshot: paint_state::CompositeSnapshot::default(),
            }
            .tiles()
        };
        assert_eq!(io(&mut paint, "Body"), vec![1001]);
        assert_eq!(io(&mut paint, "Hilt"), vec![1002]);
    }

    #[test]
    fn load_handoff_wires_set_mesh_and_per_material_tiles() {
        let instance = wgpu::Instance::default();
        let Ok(adapter) =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
        else {
            return;
        };
        let Ok((device, queue)) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                required_features: wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES,
                ..Default::default()
            }))
        else {
            return;
        };
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../umber-mesh/tests/assets/cube_2mat_ascii7400.fbx");
        let (mesh, parts) = umber_mesh::load_with_parts(&path).expect("fixture loads");
        assert_eq!(
            umber_mesh::udim::present_tiles(&mesh),
            vec![1001, 1002],
            "the re-unwrapped fixture spans UDIM 1001 and 1002"
        );
        // The Body/Hilt 3D edges are UV cuts across the u=1 tile boundary:
        // the seam graph must contain a cross-tile edge, and a UV point just
        // inside the tile-1001 side must mirror into tile 1002 (the desktop
        // seam check's exact premise).
        let graph = umber_mesh::seam::build_seam_graph(&mesh);
        assert!(!graph.edges.is_empty(), "fixture has UV seams");
        let radius_uv = 24.0 * 1.5 / 1024.0; // BRUSH_RADIUS_TEXELS * SEAM_MIRROR_MARGIN / tpv
        let cross: Vec<&umber_mesh::seam::SeamEdge> = graph
            .edges
            .iter()
            .filter(|e| (e.uv_a[0][0] < 1.0) != (e.uv_b[0][0] < 1.0))
            .collect();
        assert!(!cross.is_empty(), "fixture has a seam edge across u=1");
        let mut proved = false;
        for e in &cross {
            let side = if e.uv_a[0][0] < 1.0 { e.uv_a } else { e.uv_b };
            let mid = [
                (side[0][0] + side[1][0]) * 0.5,
                (side[0][1] + side[1][1]) * 0.5,
            ];
            let mut q = mid;
            if q[0] < 1.0 {
                q[0] = (q[0] - 0.003).max(0.0);
            }
            let m = umber_mesh::seam_mirror::mirror_positions(&[q], &graph, radius_uv);
            eprintln!("SEAMPROBE q={q:?} -> {m:?}");
            if let Some(first) = m.first() {
                if first.mirrored[0] > 1.0 && first.mirrored[0] < 2.0 {
                    // The live app's fresh paint target is 4K, whose mirror
                    // gate is ~0.0088 UV. The same point must still cross.
                    let m4k = umber_mesh::seam_mirror::mirror_positions(
                        &[q],
                        &graph,
                        24.0 * 1.5 / 4096.0,
                    );
                    assert!(
                        m4k.first()
                            .is_some_and(|mm| mm.mirrored[0] > 1.0 && mm.mirrored[0] < 2.0),
                        "the 4K mirror gate also crosses into 1002: {m4k:?}"
                    );
                    proved = true;
                    break;
                }
            }
        }
        assert!(
            proved,
            "a near cross-tile seam point mirrors into tile 1002"
        );
        let far = umber_mesh::seam_mirror::mirror_positions(&[[0.50, 0.25]], &graph, radius_uv);
        assert!(
            far.is_empty() || far.iter().all(|m| m.mirrored[0] < 1.0),
            "mid-island point never mirrors across tiles: {far:?}"
        );
        let mut paint = paint_state::PaintState::with_target_size(device, queue, 32)
            .expect("paint state builds");
        UmberApp::hand_paint_mesh(&mut paint, &mesh, &parts, "cube_2mat_ascii7400");
        assert!(paint.seam_graph_loaded(), "set_mesh built the seam graph");
        assert!(paint.is_multi_tile(), "set_mesh armed multi-tile routing");
        assert_eq!(paint.set_of_tile(1001), "Body");
        assert_eq!(paint.set_of_tile(1002), "Hilt");
        assert_eq!(
            paint.size_of_set("Body"),
            (32, 32),
            "the material set adopts the existing target's size, not the 4K default"
        );
        assert_eq!(paint.tile_size(1001), (32, 32));
    }

    #[test]
    fn dormancy_keys_on_provenance_not_absence() {
        // §8 T18 [B2]: a v1 project (v1 manifest header) with a Fill
        // layer, a mesh and non-empty Base opens dormant — clean,
        // planeless, never re-evaluated (no double-count).
        assert_eq!(
            dormancy_for(false, false, false, true),
            LayerDormancy::Dormant
        );
        // ... and saving while still dormant writes the v2 header plus
        // `# dormant <id>`, so reopening is dormant again.
        let text = format_paint_commit(&[], &[7]);
        assert_eq!(text, "# Umber paint commit v2\n# dormant 7\n");
        let (is_v2, dormant) = parse_manifest_header(&text);
        assert!(is_v2);
        assert_eq!(dormant, vec![7]);
        assert_eq!(
            dormancy_for(false, true, true, true),
            LayerDormancy::Dormant,
            "the listed id reopens dormant"
        );
        // Loaded planes seed clean (their bytes hold the result).
        assert_eq!(dormancy_for(true, false, false, true), LayerDormancy::Clean);
        assert_eq!(dormancy_for(true, true, false, false), LayerDormancy::Clean);
        // A v1 project with an EMPTY Base baked nothing: dirty, so the
        // layer evaluates on mesh arrival (nothing to double-count).
        assert_eq!(
            dormancy_for(false, false, false, false),
            LayerDormancy::Dirty
        );
    }

    #[test]
    fn v2_planeless_fill_is_not_dormant() {
        // §8 T31 [M11]: a v2 header with a planeless Fill NOT listed
        // dormant (never evaluated, or every eval failed) opens dirty —
        // and its row shows no dormant badge.
        assert_eq!(dormancy_for(false, true, false, true), LayerDormancy::Dirty);
        assert_eq!(
            dormancy_for(false, true, false, false),
            LayerDormancy::Dirty
        );
    }

    #[test]
    fn manifest_header_parses_v2_and_dormant_ids() {
        assert_eq!(
            parse_manifest_header("# Umber paint commit v2\ntile-1001.png h png 1 t\n"),
            (true, vec![])
        );
        assert_eq!(
            parse_manifest_header("# Umber paint commit v2\n# dormant 3\n# dormant 9\n"),
            (true, vec![3, 9])
        );
        // Legacy: v1, absent, unreadable, or malformed dormant lines.
        assert_eq!(
            parse_manifest_header("# Umber paint commit v1\n"),
            (false, vec![])
        );
        assert_eq!(parse_manifest_header(""), (false, vec![]));
        assert_eq!(
            parse_manifest_header("# Umber paint commit v2\n# dormant x\n"),
            (true, vec![])
        );
        // `parse_paint_commit` still skips every `#` line for the artifact
        // table (the header is provenance, never artifacts).
        let text = format_paint_commit(&[], &[3, 9]);
        assert_eq!(parse_paint_commit(&text), Some(Vec::new()));
    }

    #[test]
    fn snapshot_orders_base_first_and_expands_materials() {
        use umber_core::layers::{LayerKind, LayerStack};
        let mut stack = LayerStack::new();
        let paint = stack.add_layer("P", LayerKind::Paint);
        stack.set_opacity(paint, 0.5);
        let fill = stack.add_layer("F", LayerKind::Fill);
        let material = stack.add_layer("M", LayerKind::Material);
        let _folder = stack.add_layer("G", LayerKind::Folder { passthrough: true });
        let instance = stack.add_layer("I", LayerKind::Instance { source_id: paint });
        stack.set_opacity(instance, 0.25);
        // Material plans: one contributing channel (Multiply 0.5).
        let mut states = material_layer::MaterialLayerStates::default();
        let params = umber_core::MaterialParams {
            material_id: "umber.m".into(),
            channels: vec![umber_core::layers::MaterialChannel {
                name: "baseColor".into(),
                blend: umber_core::BlendMode::Multiply,
                opacity: 0.5,
                enabled: true,
            }],
            params: vec![],
        };
        stack.set_material(material, params.clone());
        states.ensure(material, &params, "", (64, 64));
        // The builder reads whatever the states carry: empty before any
        // refresh (a never-evaluated material contributes no entries —
        // exactly like `pixels: None`).
        let snapshot =
            build_composite_snapshot(&stack, &states, true, vec![(1001, "baseColor".into())]);
        let owners: Vec<Option<u64>> = snapshot.layers.iter().map(|layer| layer.layer_id).collect();
        // Base first, then stack order; folders carry no entry (their
        // planes can never exist); the instance (stage 5) emits its own row.
        assert_eq!(
            owners,
            vec![
                None,
                Some(paint),
                Some(fill),
                Some(material),
                Some(instance)
            ]
        );
        // The instance row composites its SOURCE's planes with its OWN
        // opacity (§5.3): owner = the paint source, id = the instance.
        let instance_row = &snapshot.layers[4];
        assert_eq!(instance_row.owner, paint_state::PlaneOwner::Layer(paint));
        assert_eq!(instance_row.opacity, 0.25);
        assert_eq!(instance_row.kind, paint_state::SnapshotLayerKind::Paint);
        assert!(snapshot.base_visible);
        // The paint row carries the layer's own blend/opacity...
        let paint_row = &snapshot.layers[1];
        assert_eq!(paint_row.opacity, 0.5);
        // ... while the material row expands per channel (none yet — the
        // layer never refreshed, so nothing contributes).
        let material_row = &snapshot.layers[3];
        assert!(material_row.material_channels.as_ref().unwrap().is_empty());
        // Hidden Base flips the row's visibility (the flush marks Full).
        let hidden = build_composite_snapshot(&stack, &states, false, vec![]);
        assert!(!hidden.layers[0].visible);
        assert!(!hidden.base_visible);
    }

    #[test]
    fn instance_rows_resolve_chains_and_skip_dangling_sources() {
        // §5.3: an instance of an instance renders the ROOT source's planes;
        // a material source keeps its per-channel blend with the
        // instance's opacity folded in; a dangling source contributes
        // nothing (no row, never a panic).
        use umber_core::layers::{LayerKind, LayerStack};
        let mut stack = LayerStack::new();
        let material = stack.add_layer("M", LayerKind::Material);
        let first = stack.add_layer(
            "I1",
            LayerKind::Instance {
                source_id: material,
            },
        );
        let second = stack.add_layer("I2", LayerKind::Instance { source_id: first });
        stack.set_opacity(second, 0.5);
        let dangling = stack.add_layer("I3", LayerKind::Instance { source_id: 999 });
        let mut states = material_layer::MaterialLayerStates::default();
        let params = umber_core::MaterialParams {
            material_id: "umber.m".into(),
            channels: vec![umber_core::layers::MaterialChannel {
                name: "baseColor".into(),
                blend: umber_core::BlendMode::Multiply,
                opacity: 0.5,
                enabled: true,
            }],
            params: vec![],
        };
        stack.set_material(material, params.clone());
        states.ensure(material, &params, "", (64, 64));
        let snapshot = build_composite_snapshot(&stack, &states, true, vec![]);
        let ids: Vec<Option<u64>> = snapshot.layers.iter().map(|l| l.layer_id).collect();
        assert_eq!(ids, vec![None, Some(material), Some(first), Some(second)]);
        assert!(!ids.contains(&Some(dangling)));
        let row = &snapshot.layers[3];
        assert_eq!(row.owner, paint_state::PlaneOwner::Layer(material));
        assert_eq!(row.kind, paint_state::SnapshotLayerKind::Material);
        assert_eq!(row.opacity, 0.5);
        assert_eq!(
            resolve_instance_source(&stack, second).map(|l| l.id),
            Some(material)
        );
        assert!(resolve_instance_source(&stack, dangling).is_none());
    }
}

/// g5-tab-overflow dock wiring: the title galley the `TabViewer` returns,
/// egui_dock 0.21.1's tab-width arithmetic, and the post-show
/// scroll-into-view pass on a real `DockState` — all headless (fonts
/// only, no GPU, no rendered dock).
#[cfg(test)]
mod tab_overflow_dock_tests {
    use super::*;

    /// A context with fonts loaded (the first pass builds the atlas);
    /// the first frame's texture delta is cleared so its Drop bomb
    /// cannot fire (epaint 0.36 `textures.rs`).
    fn ctx() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        ctx
    }

    /// Galleys built after the first pass queue a font-texture delta;
    /// clear it before the test ends (same disarm as the widget's tests).
    fn disarm(ctx: &egui::Context) {
        ctx.tex_manager().write().take_delta().clear();
    }

    #[test]
    fn the_tab_title_is_a_pre_laid_elided_galley() {
        let ctx = ctx();
        let font = egui::TextStyle::Button.resolve(&ctx.global_style());
        let long = "Conjuntos de texturas e muito mais texto que nunca cabe";
        let WidgetText::Galley(cut) = tab_title_text(&ctx, long, font.clone()) else {
            panic!("the title must be a Galley: egui_dock re-wraps any other shape");
        };
        let WidgetText::Galley(short) = tab_title_text(&ctx, "Layers", font) else {
            panic!("the title must be a Galley");
        };
        disarm(&ctx);
        // What is DRAWN is the row's text; `Galley::text()` is the input.
        let drawn = cut.rows[0].text();
        assert!(cut.elided && drawn.ends_with('…'), "{drawn:?}");
        assert_eq!(cut.text(), long, "the full title survives for the hover");
        assert!(cut.size().x <= tab_overflow::TAB_TITLE_MAX + 0.5);
        assert!(!short.elided);
        assert_eq!(short.rows[0].text(), "Layers");
    }

    #[test]
    fn tab_widths_follow_egui_dock_layout() {
        // text + 2·8 padding + close, spacing after all but the last.
        assert_eq!(
            dock_tab_widths(&[50.0, 60.0, 10.0], 2.0, None, 24.0),
            [92.0, 102.0, 50.0]
        );
        // `minimum_width` is a floor, never a cap.
        assert_eq!(
            dock_tab_widths(&[10.0, 100.0], 0.0, Some(80.0), 0.0),
            [80.0, 116.0]
        );
        assert!(dock_tab_widths(&[], 2.0, None, 24.0).is_empty());
        // The bar loses the margin and the group-menu button only (F3 hid
        // close / close-all / collapse: 300 - 4 - 1·24).
        assert_eq!(dock_bar_width(300.0, 4.0), 272.0);
        assert_eq!(dock_bar_width(30.0, 0.0), 6.0); // 30 - 1·24, clamped at 0 below
    }

    /// R3-3 (F3 fix): at 1400 x 900 every leaf of every workspace preset
    /// fits its tab strip — dock_floor rects + real galley widths +
    /// `dock_tab_widths`(close hidden) + `dock_bar_width`(group menu only).
    #[test]
    fn r3_3_every_preset_leaf_fits_its_tab_strip_at_1400x900() {
        let ctx = ctx();
        let font = egui::TextStyle::Button.resolve(&ctx.global_style());
        let style = Style::from_egui(&ctx.global_style());
        let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0));
        for ws in [
            crate::workspaces::Workspace::Paint,
            crate::workspaces::Workspace::Bake,
            crate::workspaces::Workspace::Export,
            crate::workspaces::Workspace::Graph,
        ] {
            let dock = crate::workspaces::preset(ws);
            let sizes = crate::dock_floor::leaf_sizes(&dock, area);
            let leaves: Vec<_> = dock.iter_leaves().collect();
            assert_eq!(leaves.len(), sizes.len(), "{ws:?}: leaf census mismatch");
            for ((path, leaf), (_, size)) in leaves.iter().zip(sizes.iter()) {
                let w = size.x;
                let text: Vec<f32> = leaf
                    .tabs
                    .iter()
                    .map(|p| {
                        tab_overflow::elided_title(
                            &ctx,
                            &panel_title(p),
                            font.clone(),
                            tab_overflow::TAB_TITLE_MAX,
                        )
                        .size()
                        .x
                    })
                    .collect();
                let widths =
                    dock_tab_widths(&text, style.tab.spacing, style.tab.minimum_width, 0.0);
                let total: f32 = widths.iter().sum();
                let bar = dock_bar_width(w, style.tab_bar.inner_margin.sum().x);
                assert!(
                    total <= bar,
                    "{ws:?} leaf {path:?} overflows its strip: {total:.0} > {bar:.0} (leaf {w:.0} pt, {} tabs)",
                    text.len()
                );
            }
        }
    }

    /// Every panel in one leaf: eleven tabs, far wider than 300 pt.
    fn crowded_dock(width: f32) -> DockState<Panel> {
        let mut dock = DockState::new(vec![
            Panel::Viewport,
            Panel::UvView,
            Panel::LayerStack,
            Panel::Properties,
            Panel::Assets,
            Panel::History,
            Panel::TextureSets,
            Panel::Bakes,
            Panel::Export,
            Panel::Graph,
            Panel::Display,
        ]);
        if width > 0.0 {
            let (_, leaf) = dock.iter_leaves_mut().next().expect("one leaf");
            leaf.rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 200.0));
        }
        dock
    }

    #[test]
    fn a_newly_active_tab_is_scrolled_into_the_strip_once() {
        let ctx = ctx();
        let font = egui::TextStyle::Button.resolve(&ctx.global_style());
        let style = Style::from_egui(&ctx.global_style());
        let mut seen = std::collections::HashMap::new();
        let mut dock = crowded_dock(300.0);

        // First pass: tab 0 is active and already visible — recorded,
        // nothing moves.
        assert!(!scroll_active_tabs_into_view(
            &mut dock, &mut seen, &ctx, &font, &style
        ));
        assert_eq!(seen.len(), 1);

        // Activate the LAST tab (what a click or a panel toggle does):
        // the strip scrolls to egui_dock's own clamp end, -(total - bar).
        {
            let (_, leaf) = dock.iter_leaves_mut().next().unwrap();
            leaf.set_active_tab(10).unwrap();
        }
        assert!(scroll_active_tabs_into_view(
            &mut dock, &mut seen, &ctx, &font, &style
        ));
        let (_, leaf) = dock.iter_leaves_mut().next().unwrap();
        let close = 0.0; // F3: per-tab close buttons hidden
        let text: Vec<f32> = leaf
            .tabs
            .iter()
            .map(|p| {
                tab_overflow::elided_title(
                    &ctx,
                    &panel_title(p),
                    font.clone(),
                    tab_overflow::TAB_TITLE_MAX,
                )
                .size()
                .x
            })
            .collect();
        let widths = dock_tab_widths(&text, style.tab.spacing, style.tab.minimum_width, close);
        let total: f32 = widths.iter().sum();
        let bar = dock_bar_width(300.0, style.tab_bar.inner_margin.sum().x);
        assert!(total > bar, "the fixture must overflow: {total} vs {bar}");
        assert!(
            (leaf.scroll - (bar - total)).abs() < 0.01,
            "{}",
            leaf.scroll
        );

        // The user scrolls back by hand: the SAME active tab never
        // fights it.
        leaf.scroll = 0.0;
        assert!(!scroll_active_tabs_into_view(
            &mut dock, &mut seen, &ctx, &font, &style
        ));
        let (_, leaf) = dock.iter_leaves_mut().next().unwrap();
        assert_eq!(leaf.scroll, 0.0);
        disarm(&ctx);
    }

    #[test]
    fn a_leaf_not_laid_out_yet_is_retried_later() {
        // Before the first `DockArea::show` the leaf rect is NOTHING: the
        // pass must not record it, or the first real frame would skip it.
        let ctx = ctx();
        let font = egui::TextStyle::Button.resolve(&ctx.global_style());
        let style = Style::from_egui(&ctx.global_style());
        let mut seen = std::collections::HashMap::new();
        let mut dock = crowded_dock(0.0);
        {
            let (_, leaf) = dock.iter_leaves_mut().next().unwrap();
            leaf.set_active_tab(10).unwrap();
        }
        assert!(!scroll_active_tabs_into_view(
            &mut dock, &mut seen, &ctx, &font, &style
        ));
        assert!(seen.is_empty());
        {
            let (_, leaf) = dock.iter_leaves_mut().next().unwrap();
            leaf.rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(300.0, 200.0));
        }
        assert!(scroll_active_tabs_into_view(
            &mut dock, &mut seen, &ctx, &font, &style
        ));
        let (_, leaf) = dock.iter_leaves_mut().next().unwrap();
        assert!(leaf.scroll < 0.0);
        disarm(&ctx);
    }
}

/// Projection-fill row 281 (the shell half): the fit-view rule and the
/// opacity-default carry-over the panel's field leans on.
#[cfg(test)]
mod projection_section_tests {
    use super::{display_panel, projection, projection_fit_view};

    #[test]
    fn the_viewport_rect_wins_then_the_tile_then_the_image_then_zero() {
        // The drawn viewport's size beats every other source.
        assert_eq!(
            projection_fit_view(Some([800.0, 600.0]), Some((2048, 2048)), Some((64, 32))),
            [800.0, 600.0]
        );
        // No viewport yet: the stencil's rule — the active tile's dims.
        assert_eq!(
            projection_fit_view(None, Some((1024, 512)), Some((64, 32))),
            [1024.0, 512.0]
        );
        // No paint session: the image's own dims (scale 1).
        assert_eq!(
            projection_fit_view(None, None, Some((640, 320))),
            [640.0, 320.0]
        );
        assert_eq!(projection_fit_view(None, None, None), [0.0, 0.0]);
    }

    #[test]
    fn the_panel_opacity_reset_is_the_projection_default() {
        // The panel resets its field to the stencil default because it may
        // not name `crate::projection`; the two must stay equal.
        assert_eq!(
            projection::DEFAULT_PROJECTION_OPACITY,
            display_panel::DEFAULT_STENCIL_OPACITY
        );
        assert_eq!(
            projection::ProjectionState::default().opacity,
            display_panel::DEFAULT_STENCIL_OPACITY
        );
    }
}

/// The Channels manage section (R-B4 tail), drawn headless: remove arms a
/// confirm and only the confirm drops the declaration; add declares a
/// channel; a refused add shows its reason and changes nothing.
/// (`channel_manage_ui` takes no paint session, so this runs without a
/// GPU — the full panel needs one.)
#[cfg(test)]
mod channel_manage_tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    struct State {
        set: umber_core::TextureSet,
        changed: usize,
    }

    fn harness() -> Harness<'static, State> {
        i18n::init();
        Harness::<State>::builder()
            .with_size(egui::vec2(480.0, 400.0))
            .build_ui_state(
                |ui, s: &mut State| {
                    if channel_manage_ui(ui, &mut s.set, None) {
                        s.changed += 1;
                    }
                },
                State {
                    set: umber_core::TextureSet::new_default("Body"),
                    changed: 0,
                },
            )
    }

    fn names(s: &State) -> Vec<String> {
        s.set.channels.iter().map(|c| c.name.clone()).collect()
    }

    #[test]
    fn remove_needs_the_confirm_and_base_color_has_no_remove() {
        let mut h = harness();
        h.run();
        // baseColor is listed without a remove button: four removes for
        // the five default channels.
        let remove = tr("texturesets.channel-remove");
        {
            let removes: Vec<_> = h.query_all_by_label(&remove).collect();
            assert_eq!(removes.len(), 4);
            // Row order follows the declaration: index 1 is metallic.
            removes[1].click();
        }
        h.run();
        assert_eq!(h.state().set.channels.len(), 5, "the click only arms");
        assert_eq!(h.state().changed, 0);
        h.get_by_label(&tr("texturesets.channel-remove-apply"))
            .click();
        h.run();
        assert_eq!(
            names(h.state()),
            ["baseColor", "roughness", "normal", "height"]
        );
        assert_eq!(h.state().changed, 1);
        assert!(
            h.query_by_label(&tr("texturesets.channel-remove-apply"))
                .is_none(),
            "the confirm closes"
        );
    }

    #[test]
    fn cancel_disarms_the_remove() {
        let mut h = harness();
        h.run();
        h.query_all_by_label(&tr("texturesets.channel-remove"))
            .next()
            .unwrap()
            .click();
        h.run();
        h.get_by_label(&tr("texturesets.channel-remove-cancel"))
            .click();
        h.run();
        assert_eq!(h.state().set.channels.len(), 5);
        assert_eq!(h.state().changed, 0);
    }

    #[test]
    fn remove_stays_fully_visible_at_narrow_panel_width() {
        let mut h = Harness::<State>::builder()
            .with_size(egui::vec2(260.0, 400.0))
            .build_ui_state(
                |ui, s: &mut State| {
                    if channel_manage_ui(ui, &mut s.set, None) {
                        s.changed += 1;
                    }
                },
                State {
                    set: umber_core::TextureSet::new_default("Body"),
                    changed: 0,
                },
            );
        i18n::init();
        h.run();
        let remove = tr("texturesets.channel-remove");
        let removes: Vec<_> = h.query_all_by_label(&remove).collect();
        assert_eq!(removes.len(), 4);
        for widget in removes {
            let rect = widget.rect();
            assert!(
                rect.min.x >= 0.0
                    && rect.min.y >= 0.0
                    && rect.max.x <= 260.0
                    && rect.max.y <= 400.0,
                "Remove is clipped outside the 260-point panel: {rect:?}"
            );
        }
    }

    #[test]
    fn add_channel_button_stays_inside_narrow_panel() {
        let mut h = Harness::<State>::builder()
            .with_size(egui::vec2(260.0, 400.0))
            .build_ui_state(
                |ui, s: &mut State| {
                    if channel_manage_ui(ui, &mut s.set, None) {
                        s.changed += 1;
                    }
                },
                State {
                    set: umber_core::TextureSet::new_default("Body"),
                    changed: 0,
                },
            );
        i18n::init();
        h.run();
        let add_label = tr("texturesets.channel-add");
        let add = h.get_by_label(&add_label);
        let rect = add.rect();
        assert!(
            rect.min.x >= 0.0 && rect.min.y >= 0.0 && rect.max.x <= 260.0 && rect.max.y <= 400.0,
            "Add channel is clipped outside the 260-point panel: {rect:?}"
        );
    }

    #[test]
    fn add_channel_kind_has_room_for_full_label() {
        let mut h = Harness::<State>::builder()
            .with_size(egui::vec2(260.0, 400.0))
            .build_ui_state(
                |ui, s: &mut State| {
                    if channel_manage_ui(ui, &mut s.set, None) {
                        s.changed += 1;
                    }
                },
                State {
                    set: umber_core::TextureSet::new_default("Body"),
                    changed: 0,
                },
            );
        i18n::init();
        h.run();
        let kind = h
            .query_all_by_role(egui::accesskit::Role::ComboBox)
            .last()
            .expect("the add-row kind control renders");
        let rect = kind.rect();
        assert!(
            rect.min.x >= 0.0 && rect.min.y >= 0.0 && rect.max.x <= 260.0 && rect.max.y <= 400.0,
            "the add-row kind control is clipped outside the 260-point panel: {rect:?}"
        );
        assert!(
            rect.width() >= 100.0,
            "the add-row kind control is too narrow for its full label: {rect:?}"
        );
    }

    #[test]
    fn add_declares_and_a_duplicate_is_refused_with_its_reason() {
        let mut h = harness();
        let add_id = Id::new(("channel-manage-add", "Body"));
        h.ctx
            .data_mut(|d| d.insert_temp(add_id, "dirt_mask".to_string()));
        h.run();
        h.get_by_label(&tr("texturesets.channel-add")).click();
        h.run();
        assert_eq!(names(h.state()).last().unwrap(), "dirt_mask");
        assert_eq!(
            h.state().set.channels.last().unwrap().kind,
            umber_core::ChannelKind::Data
        );
        assert_eq!(h.state().changed, 1);
        // The field cleared on success; a duplicate (case-folded) refuses.
        h.ctx
            .data_mut(|d| d.insert_temp(add_id, "ROUGHNESS".to_string()));
        h.run();
        h.get_by_label(&tr("texturesets.channel-add")).click();
        h.run();
        assert_eq!(h.state().set.channels.len(), 6);
        assert_eq!(h.state().changed, 1);
        let reason = channel_error_text(&umber_core::ChannelError::Duplicate("ROUGHNESS".into()));
        assert!(h.query_by_label(&reason).is_some(), "the reason shows");
    }

    #[test]
    fn texture_set_summary_names_tile_count() {
        i18n::init();
        assert_eq!(
            texture_set_summary("TextureSet", 4096, 4096, 0),
            "TextureSet (4096×4096, 0 tiles)"
        );
        assert_eq!(
            texture_set_summary("TextureSet", 4096, 4096, 1),
            "TextureSet (4096×4096, 1 tile)"
        );
        assert_eq!(
            texture_set_summary("cube_2mat_ascii7400", 4096, 4096, 2),
            "cube_2mat_ascii7400 (4096×4096, 2 tiles)"
        );
    }

    #[test]
    fn pt_br_invert_stays_inside_narrow_panel() {
        let Some((device, queue)) = try_request_device() else {
            return;
        };
        i18n::init();
        let mut pt = i18n::I18n::builtin();
        pt.set_locale("pt-BR");
        i18n::install(pt);
        let mut paint = paint_state::PaintState::with_target_size(device, queue, 16)
            .expect("paint state builds");
        let mut set = umber_core::TextureSet::new_default(paint_state::DEFAULT_TEXTURE_SET);
        let mut pending = None;
        let mut h = Harness::<()>::builder()
            .with_size(egui::vec2(260.0, 400.0))
            .build_ui(|ui| {
                texture_sets_panel_ui(ui, Some(&mut paint), None, &mut set, &mut pending);
            });
        h.ctx.set_fonts(umber_gui::umber_fonts());
        for _ in 0..5 {
            h.step();
        }
        h.run();
        let invert_label = tr("texturesets.invert");
        let invert = h.get_by_label(&invert_label);
        let rect = invert.rect();
        i18n::install(i18n::I18n::builtin());
        assert!(
            rect.min.x >= 0.0 && rect.min.y >= 0.0 && rect.max.x <= 260.0 && rect.max.y <= 400.0,
            "Inverter is clipped outside the 260-point panel: {rect:?}"
        );
    }

    #[test]
    fn every_channel_error_has_a_localized_reason() {
        use umber_core::ChannelError as E;
        for err in [
            E::EmptyName,
            E::Duplicate("x".into()),
            E::InvalidName("x".into()),
            E::Unknown("x".into()),
            E::BaseColorProtected,
        ] {
            let text = channel_error_text(&err);
            assert!(
                !text.is_empty() && !text.starts_with("texturesets."),
                "{err:?}"
            );
        }
        use paint_state::ChannelRenameRefusal as R;
        for refusal in [
            R::StrokeInFlight,
            R::BaseColor,
            R::InvalidName("x".into()),
            R::PlaneExists("x".into()),
            R::CaseOnly("x".into()),
        ] {
            let text = channel_rename_refusal_text(&refusal);
            assert!(
                !text.is_empty() && !text.starts_with("texturesets."),
                "{refusal:?}"
            );
        }
    }

    /// Headless (no paint session): a committed rename field re-declares
    /// the channel; a duplicate is refused with its reason.
    #[test]
    fn rename_field_redeclares_and_a_duplicate_is_refused() {
        let mut h = harness();
        h.run();
        let mut s = h.state().set.clone();
        assert!(rename_declared_channel(&mut s, None, "roughness", " gloss ").is_ok());
        assert_eq!(s.channels[1].name, "gloss");
        let before = s.clone();
        let reason = rename_declared_channel(&mut s, None, "gloss", "METALLIC").unwrap_err();
        assert_eq!(
            reason,
            channel_error_text(&umber_core::ChannelError::Duplicate("METALLIC".into()))
        );
        assert_eq!(s, before, "a refused rename changes nothing");
    }

    fn try_request_device() -> Option<(wgpu::Device, wgpu::Queue)> {
        let instance = wgpu::Instance::default();
        let Ok(adapter) =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
        else {
            eprintln!("skipping: no wgpu adapter available");
            return None;
        };
        if !adapter
            .features()
            .contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
        {
            eprintln!("skipping: adapter lacks TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES");
            return None;
        }
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES,
            ..Default::default()
        }))
        .ok()
    }

    /// With a paint session (w5-channel-rename-planes, Target 4): the
    /// rename moves the declaration AND the planes; a paint refusal (a
    /// stranded plane folding onto the new name) leaves BOTH untouched,
    /// because core ran on a clone and the clone is committed last.
    #[test]
    fn material_pick_unpremultiplies_samples() {
        let buf = umber_brush::retouch::RgbaBuffer::new(1, 1, vec![64, 32, 16, 128]).unwrap();
        let got = super::material_texel(&buf, [0.5, 0.5]);
        assert!((got[0] - 0.5).abs() < 1e-5, "{got:?}");
        assert!((got[1] - 0.25).abs() < 1e-5, "{got:?}");
        assert!((got[2] - 0.125).abs() < 1e-5, "{got:?}");
        assert!((got[3] - 128.0 / 255.0).abs() < 1e-5, "{got:?}");
        let transparent =
            umber_brush::retouch::RgbaBuffer::new(1, 1, vec![255, 128, 64, 0]).unwrap();
        assert_eq!(super::material_texel(&transparent, [0.5, 0.5]), [0.0; 4]);
    }

    #[test]
    fn material_pick_failed_second_read_is_atomic() {
        let mut doc = document::Document::default();
        let mut gestures = layers_panel::gestures::GestureState::default();
        let channels = vec!["baseColor".to_string(), "roughness".to_string()];
        let outcome = super::apply_all_channels_pick_with(
            &mut doc,
            &mut gestures,
            [0.5, 0.5],
            &channels,
            |channel| {
                (channel == "baseColor").then(|| {
                    umber_brush::retouch::RgbaBuffer::new(1, 1, vec![255, 0, 0, 255]).unwrap()
                })
            },
        );
        assert_eq!(
            outcome,
            super::MaterialPickOutcome::Failed {
                channel: "roughness".to_string()
            }
        );
        assert!(doc.layers().is_empty());
        assert_eq!(doc.history.len(), 0);
        assert!(doc.session_history.is_empty());
        assert_eq!(gestures.selection.primary(), None);
    }

    #[test]
    fn material_pick_all_channels_groups_values_and_undo() {
        let mut doc = document::Document::default();
        let mut gestures = layers_panel::gestures::GestureState::default();
        let channels = vec![
            "baseColor".to_string(),
            "custom".to_string(),
            "roughness".to_string(),
        ];
        let outcome = super::apply_all_channels_pick_with(
            &mut doc,
            &mut gestures,
            [0.25, 0.75],
            &channels,
            |channel| match channel {
                "baseColor" => {
                    let mut data = vec![0u8; 4 * 4 * 4];
                    data[7] = 128;
                    data[8 * 4 + 2] = 255;
                    umber_brush::retouch::RgbaBuffer::new(4, 4, data)
                }
                "roughness" => {
                    let mut data = vec![0u8; 2 * 2 * 4];
                    data[1] = 96;
                    data[3] = 255;
                    umber_brush::retouch::RgbaBuffer::new(2, 2, data)
                }
                "custom" => umber_brush::retouch::RgbaBuffer::new(1, 1, vec![1, 2, 3, 4]),
                _ => None,
            },
        );
        let super::MaterialPickOutcome::All { ids } = outcome else {
            panic!("all-channel pick did not create layers: {outcome:?}");
        };
        assert_eq!(ids.len(), 3);
        assert_eq!(gestures.selection.primary(), ids.last().copied());
        let layers = doc.layers();
        assert_eq!(layers[0].fill.as_ref().unwrap().channel, "baseColor");
        assert_eq!(layers[1].fill.as_ref().unwrap().channel, "custom");
        assert_eq!(layers[2].fill.as_ref().unwrap().channel, "roughness");
        assert_eq!(
            layers[0].fill.as_ref().unwrap().projection,
            umber_mesh::FillProjection::Uv
        );
        assert!(layers
            .iter()
            .all(|l| l.fill.as_ref().unwrap().mask.is_none()));
        let color = |index: usize| match &layers[index].fill.as_ref().unwrap().source {
            umber_mesh::FillSource::Solid { color } => *color,
            other => panic!("picked layer {index} is not Solid: {other:?}"),
        };
        assert_eq!(color(0), [0.0, 0.0, 0.0, 128.0 / 255.0]);
        assert!((color(1)[0] - 0.25).abs() < 1e-5);
        assert!((color(1)[1] - 0.5).abs() < 1e-5);
        assert!((color(1)[2] - 0.75).abs() < 1e-5);
        assert_eq!(color(1)[3], 4.0 / 255.0);
        assert_eq!(color(2), [0.0, 96.0 / 255.0, 0.0, 1.0]);
        assert_eq!(doc.session_history.len(), 1, "one grouped history row");
        assert!(doc.undo(), "one undo removes the whole picked set");
        assert!(doc.layers().is_empty());
        assert!(doc.redo(), "one redo restores the whole picked set");
        let restored: Vec<u64> = doc.layers().iter().map(|l| l.id).collect();
        assert_eq!(restored, ids);
    }

    #[test]
    fn the_full_rename_moves_planes_and_a_paint_refusal_is_atomic() {
        let Some((device, queue)) = try_request_device() else {
            return;
        };
        i18n::init();
        let mut paint = paint_state::PaintState::with_target_size(device, queue, 16)
            .expect("paint state builds");
        let mut set = umber_core::TextureSet::new_default(paint_state::DEFAULT_TEXTURE_SET);
        assert!(paint.ensure_channel(1001, "roughness"));
        assert!(paint.ensure_channel(1001, "Sheen"));
        rename_declared_channel(&mut set, Some(&mut paint), "roughness", "gloss")
            .expect("the full rename lands");
        assert_eq!(set.channels[1].name, "gloss");
        assert_eq!(
            paint.channels_present(1001),
            vec!["Sheen".to_string(), "gloss".to_string()]
        );
        let before = set.clone();
        let reason = rename_declared_channel(&mut set, Some(&mut paint), "metallic", "sheen")
            .expect_err("a stranded plane folds onto the new name");
        assert_eq!(
            reason,
            channel_rename_refusal_text(&paint_state::ChannelRenameRefusal::PlaneExists(
                "Sheen".into()
            ))
        );
        assert_eq!(set, before, "the declaration did not move");
        assert_eq!(
            paint.channels_present(1001),
            vec!["Sheen".to_string(), "gloss".to_string()],
            "the planes did not move"
        );
    }
}

#[cfg(test)]
mod material_pick_tests {
    use super::*;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    struct State {
        uv: UvView,
        paint: paint_state::PaintState,
        doc: document::Document,
        gestures: layers_panel::gestures::GestureState,
        polygon: fill_layer::PolygonFillTool,
        path: path_tool::PaintPathTool,
        vector: vector_edit::VectorEditTool,
        mesh: umber_mesh::MeshData,
        gpu: umber_gpu::GpuContext,
        outcomes: Vec<MaterialPickOutcome>,
        base_expected: [f32; 4],
        custom_expected: [f32; 4],
    }

    fn try_request_gpu() -> Option<umber_gpu::GpuContext> {
        let instance = wgpu::Instance::default();
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .ok()?;
        let features = wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
        if !adapter.features().contains(features) {
            return None;
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: features,
            ..Default::default()
        }))
        .ok()?;
        Some(umber_gpu::GpuContext::new(
            adapter,
            device,
            queue,
            wgpu::TextureFormat::Rgba8Unorm,
            None,
        ))
    }

    fn source_snapshot(displayed: &[(u16, String)]) -> paint_state::CompositeSnapshot {
        paint_state::CompositeSnapshot {
            layers: vec![
                paint_state::SnapshotLayer {
                    geometry: Default::default(),
                    owner: paint_state::PlaneOwner::Base,
                    layer_id: None,
                    kind: paint_state::SnapshotLayerKind::Paint,
                    blend: umber_core::BlendMode::Normal,
                    opacity: 1.0,
                    visible: true,
                    mask_enabled: false,
                    material_channels: None,
                },
                paint_state::SnapshotLayer {
                    geometry: Default::default(),
                    owner: paint_state::PlaneOwner::Layer(0),
                    layer_id: Some(0),
                    kind: paint_state::SnapshotLayerKind::Paint,
                    blend: umber_core::BlendMode::Normal,
                    opacity: 1.0,
                    visible: true,
                    mask_enabled: false,
                    material_channels: None,
                },
            ],
            base_visible: true,
            displayed: displayed.to_vec(),
            set_layers: Default::default(),
            hidden_sets: Default::default(),
        }
    }

    impl State {
        fn new() -> Option<Self> {
            i18n::init();
            let gpu = try_request_gpu()?;
            let mut paint =
                paint_state::PaintState::with_target_size(gpu.device.clone(), gpu.queue.clone(), 4)
                    .expect("paint builds");
            let base_expected = material_texel(
                &paint
                    .read_composite(1001, paint_state::BASE_COLOR_CHANNEL)
                    .expect("base composite"),
                [0.5, 0.5],
            );
            let mut doc = document::Document::default();
            doc.run(umber_core::LayerCommand::add(
                "Source",
                umber_core::LayerKind::Paint,
            ));
            paint.resize_channel(paint_state::DEFAULT_TEXTURE_SET, "custom", 2, 2);
            paint
                .publish_plane(
                    paint_state::PlaneOwner::Layer(0),
                    1001,
                    "custom",
                    2,
                    2,
                    [[128, 64, 32, 255]; 4].concat(),
                )
                .expect("layer-owned custom plane");
            paint.flush_composite(&source_snapshot(&[(1001, "custom".to_string())]));
            let custom_expected = material_texel(
                &paint
                    .read_composite(1001, "custom")
                    .expect("custom composite"),
                [0.5, 0.5],
            );
            let mut polygon = fill_layer::PolygonFillTool::default();
            polygon.set_armed(true);
            let mut path = path_tool::PaintPathTool::default();
            path.set_armed(true);
            let mut vector = vector_edit::VectorEditTool::default();
            vector.adopt(Some((0, None)));
            let mut symmetry = umber_brush::SymmetrySettings::default();
            symmetry.mirror.enabled = true;
            paint.sync_symmetry(&mut symmetry);
            Some(Self {
                uv: UvView::default(),
                paint,
                doc,
                gestures: layers_panel::gestures::GestureState::default(),
                polygon,
                path,
                vector,
                mesh: umber_mesh::MeshData {
                    positions: vec![
                        [-1.0, -1.0, 0.0],
                        [1.0, -1.0, 0.0],
                        [1.0, 1.0, 0.0],
                        [-1.0, 1.0, 0.0],
                    ],
                    normals: vec![[0.0, 0.0, 1.0]; 4],
                    uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                    indices: vec![0, 1, 2, 0, 2, 3],
                    material_names: vec![],
                    triangle_materials: Vec::new(),
                },
                gpu,
                outcomes: Vec::new(),
                base_expected,
                custom_expected,
            })
        }
    }

    fn harness(state: State) -> Harness<'static, State> {
        Harness::<State>::builder()
            .with_size(egui::vec2(512.0, 512.0))
            .build_ui_state(
                |ui, s: &mut State| {
                    s.uv.ui(
                        ui,
                        Some(&s.mesh),
                        &s.gpu,
                        Some(&mut s.paint),
                        None,
                        Some(&mut s.polygon),
                        Some(&mut s.path),
                        Some(&mut s.vector),
                        &mut s.doc,
                    );
                    if let Some(pick) = s.uv.take_pick() {
                        let outcome = apply_material_pick(
                            &mut s.doc,
                            &mut s.paint,
                            &mut s.gestures,
                            pick.tile,
                            pick.uv,
                            pick.all_channels,
                        );
                        s.outcomes.push(outcome);
                    }
                },
                state,
            )
    }

    #[test]
    fn material_pick_footer_toggle_is_live() {
        let Some(mut state) = State::new() else {
            eprintln!("skipping: no suitable wgpu adapter");
            return;
        };
        state.path.set_armed(false);
        state.vector.clear();
        let mut symmetry = umber_brush::SymmetrySettings::default();
        state.paint.sync_symmetry(&mut symmetry);
        let mut h = harness(state);
        h.run();
        h.get_by_label(&tr("uv.all-channels")).click();
        h.run();
        assert!(h.state().uv.all_channels, "footer toggle is live");
    }

    #[test]
    fn material_pick_active_preserves_projection_mask_and_channel() {
        let Some(mut state) = State::new() else {
            eprintln!("skipping: no suitable wgpu adapter");
            return;
        };
        state.doc.run(umber_core::LayerCommand::add(
            "Existing fill",
            umber_core::LayerKind::Fill,
        ));
        let id = state.doc.layers().last().expect("fill added").id;
        let params = umber_mesh::FillParams {
            source: umber_mesh::FillSource::Solid {
                color: [0.1, 0.2, 0.3, 0.4],
            },
            projection: umber_mesh::FillProjection::Planar {
                axis: umber_mesh::ProjAxis::X,
            },
            mask: Some(umber_mesh::polygon_fill::FillMask::triangle(0)),
            channel: "custom".to_string(),
        };
        state
            .doc
            .run(umber_core::LayerCommand::set_fill(id, params.clone()));
        state.gestures.selection.set_single(id);
        let before_layers = state.doc.layers().len();
        let outcome = apply_material_pick(
            &mut state.doc,
            &mut state.paint,
            &mut state.gestures,
            1001,
            [0.5, 0.5],
            false,
        );
        assert_eq!(
            outcome,
            MaterialPickOutcome::Active {
                color: state.base_expected
            }
        );
        let after = state
            .doc
            .layers()
            .iter()
            .find(|layer| layer.id == id)
            .and_then(|layer| layer.fill.as_ref())
            .expect("selected fill remains");
        assert_eq!(after.projection, params.projection);
        assert_eq!(after.mask, params.mask);
        assert_eq!(after.channel, params.channel);
        let umber_mesh::FillSource::Solid { color } = after.source else {
            panic!("active pick did not produce a Solid")
        };
        assert_eq!(color, state.base_expected);
        assert_eq!(state.doc.layers().len(), before_layers);
    }

    #[test]
    fn material_pick_active_no_selection_and_non_fill_are_noops() {
        let Some(mut state) = State::new() else {
            eprintln!("skipping: no suitable wgpu adapter");
            return;
        };
        let before_layers = state.doc.layers().len();
        let before_history = state.doc.history.len();
        for select_paint in [false, true] {
            if select_paint {
                state.gestures.selection.set_single(0);
            }
            let outcome = apply_material_pick(
                &mut state.doc,
                &mut state.paint,
                &mut state.gestures,
                1001,
                [0.5, 0.5],
                false,
            );
            assert_eq!(outcome, MaterialPickOutcome::Ignored);
            assert_eq!(state.doc.layers().len(), before_layers);
            assert_eq!(state.doc.history.len(), before_history);
        }
    }

    #[test]
    fn material_pick_declared_but_unmaterialized_channel_is_not_allocated() {
        let Some(mut state) = State::new() else {
            eprintln!("skipping: no suitable wgpu adapter");
            return;
        };
        state
            .paint
            .resize_channel(paint_state::DEFAULT_TEXTURE_SET, "declared", 2, 2);
        let before = state.paint.planes_present();
        let outcome = apply_material_pick(
            &mut state.doc,
            &mut state.paint,
            &mut state.gestures,
            1001,
            [0.5, 0.5],
            true,
        );
        let MaterialPickOutcome::All { ids } = outcome else {
            panic!("materialized channels were not picked: {outcome:?}");
        };
        assert_eq!(ids.len(), 2, "baseColor + layer-owned custom only");
        assert_eq!(
            state.paint.planes_present(),
            before,
            "the picker allocates no channel planes"
        );
        let channels: Vec<String> = state
            .doc
            .layers()
            .iter()
            .filter_map(|layer| layer.fill.as_ref().map(|fill| fill.channel.clone()))
            .collect();
        assert_eq!(channels, ["baseColor", "custom"]);
        assert!(!channels.iter().any(|channel| channel == "declared"));
    }

    #[test]
    fn material_pick_uv_gesture_creates_grouped_fills_without_lasso_or_stroke() {
        let Some(mut state) = State::new() else {
            eprintln!("skipping: no suitable wgpu adapter");
            return;
        };
        state.uv.all_channels = true;
        let mut h = harness(state);
        h.run();
        assert!(h.state().uv.all_channels, "all-channel mode is active");
        h.state_mut().paint.begin_stroke(egui::pos2(0.5, 0.5));
        assert!(h.state().paint.is_stroking());

        let modifiers = egui::Modifiers::CTRL | egui::Modifiers::ALT;
        let at = egui::pos2(256.0, 256.0);
        h.event(egui::Event::ModifiersChanged(modifiers));
        h.event(egui::Event::PointerMoved(at));
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers,
        });
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers,
        });
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.run();

        let s = h.state();
        assert!(!s.paint.is_stroking(), "the pick ended the stroke");
        assert_eq!(s.polygon.point_count(), 0, "no lasso point leaked");
        assert_eq!(s.path.point_count(), 0, "no path point leaked");
        assert!(
            s.vector.shape().anchors.is_empty(),
            "no vector anchor leaked"
        );
        assert_eq!(s.outcomes.len(), 1, "one pick was applied");
        let [MaterialPickOutcome::All { ref ids }] = s.outcomes.as_slice() else {
            panic!("unexpected outcome: {:?}", s.outcomes);
        };
        assert_eq!(ids.len(), 2, "baseColor + layer-owned custom");
        assert_eq!(s.doc.layers().len(), 3, "source plus two new fills");
        assert_eq!(s.doc.layers()[0].kind, umber_core::LayerKind::Paint);
        assert_eq!(s.gestures.selection.primary(), ids.last().copied());
        assert_eq!(
            s.paint.active_target(),
            paint_state::PlaneOwner::Layer(*ids.last().unwrap())
        );
        let fills: Vec<&umber_mesh::FillParams> = s.doc.layers()[1..]
            .iter()
            .map(|layer| layer.fill.as_ref().expect("picked fill params"))
            .collect();
        assert_eq!(fills[0].channel, "baseColor");
        assert_eq!(fills[1].channel, "custom");
        assert!(fills.iter().all(|f| f.mask.is_none()));
        assert!(fills
            .iter()
            .all(|f| f.projection == umber_mesh::FillProjection::Uv));
        for (params, expected) in fills.iter().zip([s.base_expected, s.custom_expected]) {
            let umber_mesh::FillSource::Solid { color } = &params.source else {
                panic!("picked fill is not Solid");
            };
            assert_eq!(*color, expected);
        }

        let ids = ids.clone();
        let doc = &mut h.state_mut().doc;
        assert!(doc.undo(), "one undo removes the whole grouped pick");
        assert_eq!(doc.layers().len(), 1, "only the source remains");
        assert!(doc.redo(), "one redo restores both picked fills");
        let restored: Vec<u64> = doc.layers()[1..].iter().map(|layer| layer.id).collect();
        assert_eq!(restored, ids);
    }
}

#[cfg(test)]
mod screenshot_correlation_tests {
    use super::{
        screenshot_event_matches_pending, screenshot_retry_action, take_matching_screenshot,
        PendingScreenshot, ScreenshotRetryAction,
    };
    use std::time::{Duration, Instant};

    fn pending_slot(
        generation: u64,
        deadline: Instant,
    ) -> (
        PendingScreenshot,
        std::sync::mpsc::Receiver<Result<serde_json::Value, String>>,
    ) {
        let (reply, receiver) = std::sync::mpsc::channel();
        (
            PendingScreenshot {
                reply,
                deadline,
                generation,
                // Due at or before the caller's captured `now` by default:
                // these tests use deadlines of `now` or `now + 1s`. The
                // pacing test overwrites this with a future gate explicitly.
                next_retry: deadline - Duration::from_secs(1),
            },
            receiver,
        )
    }

    #[test]
    fn screenshot_event_accepts_live_generation() {
        assert!(screenshot_event_matches_pending(
            &egui::UserData::new(42_u64),
            Some(42)
        ));
    }

    #[test]
    fn screenshot_event_rejects_stale_generation() {
        assert!(!screenshot_event_matches_pending(
            &egui::UserData::new(41_u64),
            Some(42)
        ));
    }

    #[test]
    fn screenshot_event_rejects_missing_or_wrong_generation() {
        assert!(!screenshot_event_matches_pending(
            &egui::UserData::default(),
            Some(42)
        ));
        assert!(!screenshot_event_matches_pending(
            &egui::UserData::new("42"),
            Some(42)
        ));
        assert!(!screenshot_event_matches_pending(
            &egui::UserData::new(42_u64),
            None
        ));
        assert!(!screenshot_event_matches_pending(
            &egui::UserData::default(),
            None
        ));
    }

    #[test]
    fn screenshot_retry_skips_initial_duplicate_arm() {
        let now = Instant::now();
        let (pending, _receiver) = pending_slot(7, now + Duration::from_secs(1));
        assert_eq!(
            screenshot_retry_action(Some(&pending), now, true),
            ScreenshotRetryAction::Wait
        );
        assert_eq!(
            screenshot_retry_action(Some(&pending), now, false),
            ScreenshotRetryAction::Arm(7)
        );
        assert_eq!(
            screenshot_retry_action(None, now, false),
            ScreenshotRetryAction::Idle
        );
    }

    #[test]
    fn screenshot_retry_command_is_gated_by_next_retry() {
        let now = Instant::now();
        let (mut pending, _receiver) = pending_slot(11, now + Duration::from_secs(1));
        pending.next_retry = now + Duration::from_millis(50);
        assert_eq!(
            screenshot_retry_action(Some(&pending), now, false),
            ScreenshotRetryAction::Wait
        );
        assert_eq!(
            screenshot_retry_action(Some(&pending), now + Duration::from_millis(49), false),
            ScreenshotRetryAction::Wait
        );
        assert_eq!(
            screenshot_retry_action(Some(&pending), now + Duration::from_millis(50), false),
            ScreenshotRetryAction::Arm(11)
        );
    }

    #[test]
    fn screenshot_no_event_expires_and_stale_event_cannot_complete_next_request() {
        let now = Instant::now();
        let (expired, _expired_receiver) = pending_slot(8, now);
        assert_eq!(
            screenshot_retry_action(Some(&expired), now, false),
            ScreenshotRetryAction::Expire
        );

        let (next, _next_receiver) = pending_slot(9, now + Duration::from_secs(1));
        let mut slot = Some(next);
        assert_eq!(
            screenshot_retry_action(slot.as_ref(), now, false),
            ScreenshotRetryAction::Arm(9)
        );
        assert!(take_matching_screenshot(&mut slot, &egui::UserData::new(8_u64)).is_none());
        assert_eq!(slot.as_ref().map(|pending| pending.generation), Some(9));
        assert!(take_matching_screenshot(&mut slot, &egui::UserData::new(9_u64)).is_some());
        assert!(slot.is_none());
    }

    #[test]
    fn screenshot_duplicate_event_cannot_complete_twice() {
        let now = Instant::now();
        let (pending, _receiver) = pending_slot(10, now + Duration::from_secs(1));
        let mut slot = Some(pending);
        let event = egui::UserData::new(10_u64);
        assert!(take_matching_screenshot(&mut slot, &event).is_some());
        assert!(take_matching_screenshot(&mut slot, &event).is_none());
    }
}

#[cfg(test)]
mod rail_icon_tests {
    use super::Panel;

    /// R3-1: every fold-rail icon is distinct from every top-strip action.
    #[test]
    fn fold_rail_glyphs_do_not_collide_with_toolbar_actions() {
        const TOP_STRIP_GLYPHS: [&str; 10] = [
            "boxes",
            "folder-open",
            "save",
            "undo-2",
            "redo-2",
            "box",
            "grid-3x3",
            "sun",
            "pencil-line",
            "contrast",
        ];
        let rail = [
            Panel::LayerStack,
            Panel::Properties,
            Panel::Assets,
            Panel::History,
            Panel::TextureSets,
            Panel::Bakes,
            Panel::Export,
            Panel::Graph,
            Panel::Display,
        ];
        let mut all = TOP_STRIP_GLYPHS.to_vec();
        all.extend(rail.map(|panel| panel.rail_icon()));
        all.sort_unstable();
        for pair in all.windows(2) {
            assert_ne!(pair[0], pair[1], "rail/toolbar glyph collision");
        }
    }
}
