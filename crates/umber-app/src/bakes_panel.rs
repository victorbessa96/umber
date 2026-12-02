//! The Bakes panel: headless-driven mesh-map baking from the egui shell.
//!
//! Wave 3 scope: a Bake button over the real bake engine
//! (`umber-bake`'s mesh-fed entry points) plus the `umber-mesh`
//! `TextureSetName_map` output convention and the `umber-export` PNG
//! writer — the same composition `umber-cli`'s `bake-all` uses, surfaced
//! in the dock beside the layer stack.
//!
//! Async bake (wave 5): the click no longer blocks the frame. `bake_now`
//! snapshots everything the bake reads into an owned [`BakeRequest`]
//! (cloned `wgpu` device + queue — Arc-backed handles, `Send + Sync` on
//! native — a clone of the mesh, the scalar settings, and each job's
//! output path resolved up front) and moves it onto a `std::thread`
//! worker ([`BakeJobHandle`]). The worker runs [`run_bake`] — the old
//! synchronous driver, unchanged in body — and sends the one result back
//! over an `mpsc` channel. The panel drains it with [`BakesPanel::poll_job`]
//! each frame (`main.rs` polls even while the Bakes tab is hidden). Nothing
//! stays main-thread-only: wgpu's `Queue::submit`/`Device::poll` are
//! internally synchronized, so the worker's submissions and readback waits
//! interleave safely with eframe's frame submissions on the same queue.
//! While a job is in flight the Bake button is disabled ([`BakesPanel::can_bake`])
//! and `bake_now` is a no-op — one bake at a time.
//!
//! V1 has no progress events or cancellation (the job reports once, at
//! the end), and quitting mid-bake abandons the detached worker (a PNG
//! being written at exit can be left truncated). The Export dialog still
//! bakes synchronously through `bake_sources` — async export is the
//! follow-up slice. See `LANDING_NOTES_BAKES_PANEL.md`.
//!
//! GPU access follows the `viewport`/`paint_state` pattern: this module
//! never names a `wgpu` type, taking `umber_gpu::WgpuDevice`/`WgpuQueue`
//! (re-exported aliases) or `&umber_gpu::GpuContext` instead.
//!
//! The AO bake itself lives in [`crate::bake_sources`], shared with the
//! Export dialog (`export_dialog.rs`) so the two panels drive one GPU
//! call instead of two copies of the same params.
//!
//! UDIM (wave-5 slice 6): a tile selector ([`TileSelection`]) over the
//! mesh's present tiles ([`umber_mesh::present_tiles`]) picks which tiles
//! a Bake covers ([`plan_bake`]). A single-tile (all-`[0, 1]`) mesh keeps
//! the whole-mesh bakes and `<set>_<suffix>.png` names, byte-identical
//! to before. A multi-tile mesh bakes AO per selected tile
//! (`umber_bake::ao::bake_ao_tile`) to `<set>_<suffix>_<tile>.png` (the
//! export driver's `_$udim` placement; `parse_mesh_map` does not parse
//! the tile-suffixed stems). V1 has no per-tile entry point for
//! curvature/thickness/position: their whole-mesh bakes rasterize only
//! `[0, 1]` — tile 1001's window — so they bake for tile 1001 only and
//! are reported skipped for every other selected tile, never written
//! under the wrong tile's name. The per-tile × per-map checklist matrix
//! and the remaining per-tile bakers are wave-6 work.
//!
//! Bake mode (§6:57–59): skew correction, auto-rebake, and the bake log.
//! - Skew (§6:57): the `bake_skew` checkbox bakes the paintable skew
//!   deviation channel (`umber_bake::skew`, emitted per
//!   `umber_gpu::bake_shaders::SKEW_BAKE_SHADER`'s contract) under
//!   `<set>_skew.png`; the threshold slider drives the edge-protection
//!   guard the worker applies to the AO arm, and the clamped texel count
//!   lands in the bake log's warnings column. V1 skew files are FLAT
//!   (zero measured deviation — the GPU emission wiring is the named
//!   follow-up); the paint-combine, guard, and log columns are fully live
//!   and headless-tested.
//! - Auto-rebake (§6:58): every frame [`BakesPanel::sync_param_tracking`]
//!   diffs the sliders against the last applied snapshot and marks
//!   [`umber_bake::skew::AutoRebake`] + the [`umber_core::AffectedRegion`]
//!   tile set; 500 ms after the last change [`BakesPanel::poll_autorebake`]
//!   fires ONLY the affected (map ∩ checked, tile ∩ selected, set ∩
//!   enabled) jobs through the same async queue as a manual Bake.
//! - Bake log + cage (§6:59): [`BakeLog`] lists one entry per baked map
//!   (timestamp, set, map, tile, duration, skew-clamped warnings); clicking
//!   a row jumps to (highlights) the responsible settings row. The cage
//!   toggle is panel state synced to the viewport's cage wireframe overlay
//!   by the app shell, mirroring the wireframe/grid toggles.
//!
//! GUI Phase 1 chrome, kill 4 (docs/specs/gui-audit-and-roadmap.md
//! Phase 1, the panel-migration wave): this panel's sections render as
//! [`umber_gui::ParamGroup`] collapsibles and the rays / dilation /
//! skew-threshold sliders are [`umber_gui::ValueField`]s (drag-scrub,
//! wheel-step, tabular numerals) over the same ranges and backing state
//! as the stock sliders they replaced. Chrome only: no state struct,
//! default, range, validation, plan, worker, log, or status path changed,
//! and every test below is untouched.
//!
//! Deliberately NOT migrated (v1 boundaries of this pass):
//! - Resolution stays the shared [`crate::size_presets::size_combo`]
//!   preset picker (the empty-combo-label row form, so the row label
//!   carries the visible text), not a free [`umber_gui::ValueField`]: a
//!   scrubbing field would accept sizes [`BakesPanel::set_resolution`]
//!   and the tests reject — the same call the export dialog's kill
//!   documents for its own size picker.
//! - No hand-rolled colors exist in this file (no `RichText::color`, no
//!   custom strokes), so scope item (3) changes nothing; the groups and
//!   fields paint from `umber-gui`'s theme tokens internally. The `▶`
//!   jump glyph stays hardcoded (the history panel's `↺`/`↻` precedent,
//!   already documented on [`BakesPanel::row_label`]).
//! - No `umber_style`/fonts call at panel level (the `brush_panel.rs`
//!   rationale): `main.rs` applies no Umber style today, and a
//!   panel-local style would diverge from the still-unmigrated panels.
//!   [`umber_gui::ValueField`] only needs `FontId::monospace`, which
//!   works on stock fonts.
//! - Group titles reuse existing catalog keys where one exists
//!   (`bakes.sets`, `bakes.log`); only the settings and maps groups
//!   needed new keys (`bakes.settings-group`, `bakes.maps-group`, in
//!   both catalogs).
//! - [`umber_gui::ParamGroup`]'s header count covers top-level
//!   [`umber_gui::widgets::ParamGroupUi::row`] calls only: the settings
//!   group counts its four numeric rows (the auto-rebake/cage checkboxes
//!   and the out-dir row draw on `group.ui` verbatim, uncounted), and
//!   the maps / sets / log groups draw entirely on `group.ui` (their
//!   checkboxes and the tile selector live outside counted rows), so
//!   their headers show no count — the same wart class `brush_panel.rs`
//!   documents.
//! - The tile selector lives in the maps group (coverage is maps ×
//!   tiles) and the out-dir row in the settings group; the Bake-button
//!   warnings, the buttons, the param-tracking block, and the status
//!   line stay on the plain panel `Ui` as actions, not parameters.
//!
//! Baker sync + linked bake groups (R-D1, census D1): [`BakeSync`] holds
//! per-set [`BakeSettingsBlock`]s (baker kind -> `ParamValue` map + the
//! out dir), the linked [`BakeGroup`]s (one shared block per group), and
//! the session clipboard. The panel's sliders stay the one edit surface:
//! picking a set in the sync group's "Settings for" combo loads that set's
//! block (its group's, when linked) into the sliders, and every frame the
//! sliders are written back to it ([`BakesPanel::commit_focus_settings`]),
//! so editing any member writes the group block. With no set picked (the
//! default) nothing is read or written: the pre-R-D1 panel exactly.
//! - Copy/paste: [`BakesPanel::copy_settings`] copies the picked set's
//!   block; [`BakesPanel::paste_settings`] applies it to the checked sets,
//!   all or nothing: a target missing a carried baker refuses the whole
//!   paste with the missing kind named ([`BakeSyncError::MissingBaker`]).
//! - Groups: [`BakesPanel::link_sets`] links the checked sets under the
//!   picked set's block; "Bake group" fans one `BakeJob` per member per
//!   planned map out through the existing multi-set dispatch
//!   ([`BakesPanel::group_plan`]); [`BakesPanel::unlink_set`] copies the
//!   group block into the member as its own block, so later edits
//!   diverge (a group left with one member dissolves the same way).
//! - Persistence: [`BakesPanel::sync_carry`] / [`BakesPanel::load_sync_carry`]
//!   convert to `umber_core::project::BakeSyncCarry`, the optional
//!   `bake_sync` block of `project.json`. Manual Bake, Bake all and the
//!   auto-rebake fire gate are unchanged.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use fluent::FluentValue;
use umber_bake::margin::MarginType;
use umber_bake::{IdBlendMode, IdSource, IdSourceParams};
use umber_gui::{ParamGroup, ValueField};
use umber_mesh::FIRST_TILE;

use crate::i18n::{tr, tr_args};
use crate::tile_selection::{MeshTilesCache, TileSelection};

/// Opacity source for the opacity baker (D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OpacitySource {
    /// Bake AO on the fly and use 1.0 - AO (occlusion) as opacity.
    #[default]
    Cavity,
    /// Sample an existing ID map's coverage.
    IdMap,
    /// Uniform value.
    Manual,
}

/// Bake resolutions offered by the panel (square targets): the shared
/// 512..8K presets ([`crate::size_presets::SIZE_PRESETS`]). The pre-8K list
/// was 128..2048; the sub-512 preview sizes left with the switch to the
/// shared list (the CLI's `--size` still takes any size).
pub const SUPPORTED_RESOLUTIONS: &[u32] = &crate::size_presets::SIZE_PRESETS;
/// The default bake resolution (square texels).
pub const DEFAULT_RESOLUTION: u32 = crate::size_presets::DEFAULT_SIZE;
/// The default hemisphere ray count for the raycast bakers (AO, thickness).
pub const DEFAULT_RAYS: u32 = 16;
/// Minimum hemisphere rays the slider allows.
pub const MIN_RAYS: u32 = 4;
/// Maximum hemisphere rays the slider allows.
pub const MAX_RAYS: u32 = 64;
/// The default UV-padding dilation width in texels.
pub const DEFAULT_DILATION_ITERATIONS: u32 = 16;
/// Maximum dilation iterations the slider allows (`0` = no post-pass).
pub const MAX_DILATION_ITERATIONS: u32 = 64;
/// Fallback texture-set name when the mesh came from nowhere on disk
/// (mirrors `umber_mesh::texture_set_name`'s own fallback).
pub const FALLBACK_TEXTURE_SET: &str = "TextureSet";
/// The skew map's file suffix (`<set>_skew.png`): kept as a local const
/// (not `umber_mesh::MeshMapKind` — that enum feeds the viewport preview
/// ids 1:1, so it cannot grow a tenth kind without a shader + test
/// ripple; see the module docs). Must equal
/// `umber_bake::BakeMap::Skew::file_stem_suffix` (pinned by test).
pub const SKEW_SUFFIX: &str = crate::bake_sources::SKEW_CHANNEL_NAME;
/// The default skew edge-protection threshold in degrees (see
/// `umber_bake::skew::DEFAULT_SKEW_THRESHOLD_DEG`).
pub const DEFAULT_SKEW_THRESHOLD_DEG: f32 = umber_bake::skew::DEFAULT_SKEW_THRESHOLD_DEG;
/// Minimum/maximum skew thresholds the slider allows.
pub const MIN_SKEW_THRESHOLD_DEG: f32 = umber_bake::skew::MIN_SKEW_THRESHOLD_DEG;
/// Maximum skew threshold (90° = protection effectively off).
pub const MAX_SKEW_THRESHOLD_DEG: f32 = umber_bake::skew::MAX_SKEW_THRESHOLD_DEG;

/// Which mesh map the panel can bake (the `umber-bake` entry points
/// the panel drives; a subset of [`umber_mesh::MeshMapKind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BakeSelection {
    /// Ambient occlusion (`umber_bake::ao::bake_ao_mesh`).
    Ao,
    /// Signed screen-space curvature (`umber_bake::curvature`).
    Curvature,
    /// Local thickness (`umber_bake::thickness`).
    Thickness,
    /// World-space position (`umber_bake::position`, re-encoded to RGBA8).
    Position,
    /// Tangent-space normal (`umber_bake::normal_map`, OpenGL Y), the map
    /// an export's normal slot needs (C2-29). Written LINEAR.
    Normal,
    /// World-space normal (`umber_bake::position`), each axis `[-1, 1]`
    /// mapped to `[0, 255]`. Written LINEAR.
    WorldNormal,
    /// Per-triangle ID (`umber_bake::id`, the FNV-hashed triangle flavor):
    /// a colour per mesh region for masking.
    Id,
    /// Multi-source ID bake (D4): composite ID from Triangle, Material,
    /// ID map, and Manual sources with weights, masks, and blend modes.
    IdMulti,
    /// Bent normal (`umber_bake::ao::bake_ao_and_bent_mesh`): the average
    /// unoccluded direction, at the panel's ray count. Written LINEAR.
    BentNormal,
    /// Height transferred from a HIGH-poly mesh (`umber_bake::transfer`,
    /// C2-29). Only the High-poly group bakes it, so it is NOT in
    /// [`Self::ALL`] (a low-only mesh has no height to bake).
    Height,
    /// Per-texel opacity mask from cavity (AO), ID map, or uniform value (D3).
    /// Low-mesh self-bake, single-tile only in v1 (like curvature/position).
    Opacity,
    /// Ground plane bake (D5): AO, height, and ID baked onto a generated
    /// ground plane mesh beneath the scene. Single-tile only in v1.
    GroundPlane,
}

impl BakeSelection {
    /// Every selectable map, in bake order.
    pub const ALL: [Self; 11] = [
        Self::Ao,
        Self::Curvature,
        Self::Thickness,
        Self::Position,
        Self::Normal,
        Self::WorldNormal,
        Self::Id,
        Self::IdMulti,
        Self::BentNormal,
        Self::Opacity,
        Self::GroundPlane,
    ];

    /// What a fresh panel checks: the four original maps plus the normal
    /// (an export's normal slot needs it). World normal, ID, IdMulti, bent normal,
    /// and opacity are opt-in: niche, and bent normal is a second AO bake.
    pub const DEFAULT_ON: [Self; 5] = [
        Self::Ao,
        Self::Curvature,
        Self::Thickness,
        Self::Position,
        Self::Normal,
    ];

    /// Whether this map holds vectors (written with the Linear transfer:
    /// the sRGB curve would bend the directions).
    pub fn is_vector(self) -> bool {
        matches!(
            self,
            Self::Normal | Self::WorldNormal | Self::BentNormal | Self::Height
        )
    }

    /// The checkbox / record label.
    pub fn label(self) -> String {
        match self {
            Self::Ao => tr("bakes.map-ao"),
            Self::Curvature => tr("bakes.map-curvature"),
            Self::Thickness => tr("bakes.map-thickness"),
            Self::Position => tr("bakes.map-position"),
            Self::Normal => tr("viewmode.normal"),
            Self::WorldNormal => tr("bakes.map-world-normal"),
            Self::Id => tr("bakes.map-id"),
            Self::IdMulti => tr("bakes.map-id-multi"),
            Self::BentNormal => tr("bakes.map-bent-normal"),
            // The High-poly group's height is the TRANSFER output, so it
            // names the transfer, not the paintable height channel.
            Self::Height => tr("bakes.map-height-transfer"),
            Self::Opacity => tr("bakes.map-opacity"),
            Self::GroundPlane => tr("bakes.ground-plane"),
        }
    }

    /// The [`umber_mesh::MeshMapKind`] used for output naming.
    pub fn mesh_map_kind(self) -> umber_mesh::MeshMapKind {
        match self {
            Self::Ao => umber_mesh::MeshMapKind::AmbientOcclusion,
            Self::Curvature => umber_mesh::MeshMapKind::Curvature,
            Self::Thickness => umber_mesh::MeshMapKind::Thickness,
            Self::Position => umber_mesh::MeshMapKind::Position,
            Self::Normal => umber_mesh::MeshMapKind::NormalBase,
            Self::WorldNormal => umber_mesh::MeshMapKind::WorldSpaceNormal,
            Self::Id => umber_mesh::MeshMapKind::Id,
            Self::IdMulti => umber_mesh::MeshMapKind::Id,
            Self::BentNormal => umber_mesh::MeshMapKind::BentNormal,
            Self::Height => umber_mesh::MeshMapKind::Height,
            Self::Opacity => umber_mesh::MeshMapKind::Opacity,
            Self::GroundPlane => umber_mesh::MeshMapKind::GroundPlane,
        }
    }

    /// The panel's output suffix. IdMulti shares ID's `MeshMapKind` for
    /// import purposes, but its bake artifact must never overwrite the
    /// ordinary ID map.
    fn output_suffix(self) -> &'static str {
        match self {
            Self::IdMulti => "id_multi",
            _ => self.mesh_map_kind().suffix(),
        }
    }
}

/// One finished map write (what the status line summarizes).
#[derive(Debug, Clone)]
pub struct BakeRecord {
    /// Which map was written (`None` = the skew deviation channel —
    /// the skew map is not a [`BakeSelection`]: it is a correction mask,
    /// not a color bake, and it must not join `BakeSelection::ALL` or the
    /// pre-skew plan tests change meaning).
    pub selection: Option<BakeSelection>,
    /// The texture set this write belongs to (the per-set checklist).
    pub set: String,
    /// The UDIM tile this write belongs to.
    pub tile: u16,
    /// Where it was written.
    pub path: PathBuf,
    /// Wall time for bake + dilate + PNG encode of this map.
    pub elapsed_ms: u128,
    /// Texels the edge-protection guard clamped (the bake log's warnings
    /// column; 0 for unguarded maps and for skew maps themselves).
    pub skew_clamped: usize,
}

/// Which mesh one bake job rasterizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BakeSource {
    /// The whole mesh through the map's original entry point (rasterizes
    /// UV `[0, 1]`, i.e. tile 1001).
    WholeMesh,
    /// The job's tile window (`umber_bake::ao::bake_ao_tile`; AO only in v1).
    Tile,
}

/// One map bake for one tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BakeJob {
    /// Which map.
    pub selection: BakeSelection,
    /// Which UDIM tile the output belongs to.
    pub tile: u16,
    /// How it is baked.
    pub source: BakeSource,
}

/// What a Bake click runs: the jobs in order, whether outputs carry the
/// tile in their names, and the (tile, map) pairs v1 cannot bake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BakePlan {
    /// The bakes to run, tile-major then map order.
    pub jobs: Vec<BakeJob>,
    /// Multi-tile mesh: outputs are named `<set>_<suffix>_<tile>.png`.
    pub tiled: bool,
    /// Selected (tile, map) pairs with no v1 per-tile baker.
    pub skipped: Vec<(u16, BakeSelection)>,
}

/// Plans a Bake over the checked `maps` (pure logic). `present` is the
/// mesh's present tiles; `tiles` the selected list
/// ([`TileSelection::resolve`]).
/// - Single-tile mesh (`present` is `[1001]`, or empty): every map bakes
///   whole-mesh, untiled names — the pre-UDIM behavior exactly
///   (`tiles` is necessarily `[1001]` or empty there and is ignored).
/// - Otherwise, per selected tile: AO bakes over the tile's window; the
///   other maps bake whole-mesh for tile 1001 (their `[0, 1]` raster IS
///   tile 1001) and are skipped for any other tile. Opacity and IdMulti (like
///   curvature/position) are single-tile only in v1.
pub fn plan_bake(maps: &[BakeSelection], present: &[u16], tiles: &[u16]) -> BakePlan {
    let single = present.is_empty() || present == [FIRST_TILE];
    if single {
        return BakePlan {
            jobs: maps
                .iter()
                .map(|selection| BakeJob {
                    selection: *selection,
                    tile: FIRST_TILE,
                    source: BakeSource::WholeMesh,
                })
                .collect(),
            tiled: false,
            skipped: Vec::new(),
        };
    }
    let mut jobs = Vec::new();
    let mut skipped = Vec::new();
    for tile in tiles {
        for selection in maps {
            let source = match selection {
                BakeSelection::Ao => BakeSource::Tile,
                _ if *tile == FIRST_TILE => BakeSource::WholeMesh,
                _ => {
                    skipped.push((*tile, *selection));
                    continue;
                }
            };
            // GroundPlane is single-tile only (like curvature/position/opacity/IdMulti)
            if *selection == BakeSelection::GroundPlane && *tile != FIRST_TILE {
                skipped.push((*tile, *selection));
                continue;
            }
            jobs.push(BakeJob {
                selection: *selection,
                tile: *tile,
                source,
            });
        }
    }
    BakePlan {
        jobs,
        tiled: true,
        skipped,
    }
}

/// The status-line note for [`BakePlan::skipped`] (`None` when nothing
/// was skipped).
pub fn skipped_note(skipped: &[(u16, BakeSelection)]) -> Option<String> {
    if skipped.is_empty() {
        return None;
    }
    let parts: Vec<String> = skipped
        .iter()
        .map(|(tile, selection)| format!("{} {tile}", selection.label()))
        .collect();
    let args = [("pairs", FluentValue::from(parts.join(", ")))];
    Some(tr_args("bakes.skipped-note", args))
}

/// A settings row the bake log can jump to (§6:59): clicking a log entry
/// highlights the row responsible for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BakeSettingId {
    /// Output resolution.
    Resolution,
    /// Hemisphere ray count.
    Rays,
    /// UV-padding dilation width.
    Dilation,
    /// Skew edge-protection threshold.
    SkewThreshold,
    /// The occluder scope (L5b): whole-mesh vs the set's own triangles.
    OccluderScope,
    /// Cage visualization toggle.
    Cage,
    /// Opacity source combo (Cavity / ID map / Manual).
    OpacitySource,
    /// ID Multi sources list.
    IdSources,
    /// ID Multi source weights.
    IdSourceWeights,
    /// ID Multi source masks.
    IdSourceMasks,
    /// Ground plane size.
    GroundPlaneSize,
    /// Ground plane height offset.
    GroundPlaneHeight,
    /// Ground plane subdivisions.
    GroundPlaneSubdivs,
    /// Ground plane maps checkbox group.
    GroundPlaneMaps,
}

/// One bake-log entry (§6:59): timestamp, map, set, duration, warnings
/// (the skew-clamped texel counts).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BakeLogEntry {
    /// Monotonic id (click identity for jump-to-setting).
    pub id: u64,
    /// Unix seconds when the bake finished.
    pub timestamp_secs: u64,
    /// The texture set baked.
    pub set: String,
    /// Which map (`None` = the skew deviation channel).
    pub selection: Option<BakeSelection>,
    /// The UDIM tile baked.
    pub tile: u16,
    /// Wall time for bake + dilate + PNG encode of this map.
    pub duration_ms: u128,
    /// Texels the edge-protection guard clamped.
    pub skew_clamped: usize,
}

impl BakeLogEntry {
    /// The map label shown in the log row (the checkbox label, so the log
    /// and the checklist can never disagree about names).
    pub fn map_label(&self) -> String {
        match self.selection {
            Some(selection) => selection.label(),
            None => tr("bakes.map-skew"),
        }
    }

    /// The one-line log row (the dragon's format probe target):
    /// `[<time>] <set> <map> (tile <tile>): <ms> ms[ — <n> skew-clamped]`.
    pub fn summary(&self) -> String {
        // Fluent trims leading whitespace from variant patterns, so the
        // "ms — N" separator cannot live inside the .ftl variant. The
        // variants carry the bare tail; the Rust side owns the join —
        // and when nothing was clamped, `warnings` is empty and the
        // entry ends at "ms" (no dangling separator).
        let warnings = if self.skew_clamped == 0 {
            String::new()
        } else {
            let args = [("count", FluentValue::from(self.skew_clamped))];
            format!(" — {}", tr_args("bakes.log-warnings", args))
        };
        let args = [
            ("time", FluentValue::from(self.timestamp_secs)),
            ("set", FluentValue::from(self.set.clone())),
            ("map", FluentValue::from(self.map_label())),
            ("tile", FluentValue::from(self.tile)),
            ("ms", FluentValue::from(self.duration_ms.to_string())),
            ("warnings", FluentValue::from(warnings)),
        ];
        tr_args("bakes.log-entry", args)
    }

    /// The settings row this entry jumps to: skew-clamped entries point
    /// at the threshold that clamped them; skew-map entries at the same
    /// threshold; AO/thickness (the raycast bakers) at the ray count;
    /// position (whose only panel lever is the target size) at resolution;
    /// curvature (whose strength is not a panel param) at dilation, the
    /// post-pass every map shares; opacity at the source combo; IdMulti at sources.
    pub fn setting_hint(&self) -> BakeSettingId {
        if self.skew_clamped > 0 || self.selection.is_none() {
            BakeSettingId::SkewThreshold
        } else if matches!(
            self.selection,
            Some(BakeSelection::Ao)
                | Some(BakeSelection::Thickness)
                | Some(BakeSelection::BentNormal)
        ) {
            BakeSettingId::Rays
        } else if matches!(self.selection, Some(BakeSelection::Position)) {
            BakeSettingId::Resolution
        } else if matches!(self.selection, Some(BakeSelection::Opacity)) {
            BakeSettingId::OpacitySource
        } else if matches!(self.selection, Some(BakeSelection::IdMulti)) {
            BakeSettingId::IdSources
        } else {
            BakeSettingId::Dilation
        }
    }
}

/// The per-bake entry list (§6:59): one [`BakeLogEntry`] per written map,
/// oldest first.
#[derive(Debug, Clone, Default)]
pub struct BakeLog {
    entries: Vec<BakeLogEntry>,
    next_id: u64,
}

impl BakeLog {
    /// Empty log.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends one entry; returns its id (the jump-to-setting handle).
    pub fn push(
        &mut self,
        timestamp_secs: u64,
        set: String,
        selection: Option<BakeSelection>,
        tile: u16,
        duration_ms: u128,
        skew_clamped: usize,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.entries.push(BakeLogEntry {
            id,
            timestamp_secs,
            set,
            selection,
            tile,
            duration_ms,
            skew_clamped,
        });
        id
    }

    /// Every entry, oldest first.
    pub fn entries(&self) -> &[BakeLogEntry] {
        &self.entries
    }

    /// Entry count.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no bake has been logged yet.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Finds an entry by id (the log row click target).
    pub fn entry(&self, id: u64) -> Option<&BakeLogEntry> {
        self.entries.iter().find(|e| e.id == id)
    }
}

/// One per-set checklist row (§6:59): the texture-set name plus whether it
/// bakes. Synced from the mesh each frame (like the tile selector);
/// manual Bakes start from the mesh's single set until the first sync.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetCheck {
    /// Texture-set name (material name, or the file-stem fallback).
    pub name: String,
    /// Whether this set bakes (manual + auto-rebake alike).
    pub enabled: bool,
}

/// What one auto-rebake firing covers (§6:58): the affected maps (plus
/// whether the dirty skew tiles ride along), tiles, and sets — the
/// per-map/per-set checklist intersected with the dirty sets. The caller
/// hands it to the same async queue as a manual Bake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoRebakeFire {
    /// Affected + still-checked maps, in bake order.
    pub maps: Vec<BakeSelection>,
    /// Whether the skew tiles bake too (dirty + checked).
    pub skew: bool,
    /// Affected + still-selected tiles.
    pub tiles: Vec<u16>,
    /// Enabled sets.
    pub sets: Vec<String>,
}

/// The [`umber_bake::BakeMap`] behind a panel checkbox (the auto-rebake
/// dirty set speaks `BakeMap`; the checklist speaks `BakeSelection`).
pub fn bake_map_of(selection: BakeSelection) -> umber_bake::BakeMap {
    match selection {
        BakeSelection::Ao => umber_bake::BakeMap::AmbientOcclusion,
        BakeSelection::Curvature => umber_bake::BakeMap::Curvature,
        BakeSelection::Thickness => umber_bake::BakeMap::Thickness,
        BakeSelection::Position => umber_bake::BakeMap::Position,
        BakeSelection::Normal => umber_bake::BakeMap::Normal,
        BakeSelection::WorldNormal => umber_bake::BakeMap::WorldSpaceNormal,
        BakeSelection::Id => umber_bake::BakeMap::Id,
        BakeSelection::IdMulti => umber_bake::BakeMap::IdMulti,
        BakeSelection::BentNormal => umber_bake::BakeMap::BentNormal,
        BakeSelection::Height => umber_bake::BakeMap::Height,
        BakeSelection::Opacity => umber_bake::BakeMap::Opacity,
        BakeSelection::GroundPlane => umber_bake::BakeMap::GroundPlane,
    }
}

/// The status-line note for skew tiles v1 cannot bake (`None` when every
/// selected tile is 1001 / the skew channel is off).
pub fn skipped_skew_note(skipped: &[u16]) -> Option<String> {
    if skipped.is_empty() {
        return None;
    }
    let tiles: Vec<String> = skipped.iter().map(|t| t.to_string()).collect();
    let args = [("tiles", FluentValue::from(tiles.join(", ")))];
    Some(tr_args("bakes.skipped-skew-note", args))
}

/// The parameter keys a [`BakeSettingsBlock`] carries per baker (R-D1).
/// Stable wire names: they land in `project.json`'s `bake_sync` block.
pub mod bake_param {
    /// Square bake resolution (`Int`).
    pub const RESOLUTION: &str = "resolution";
    /// UV-padding dilation width (`Int`).
    pub const DILATION: &str = "dilation";
    /// Margin fill strategy (`Int`: 0 = Extend, 1 = Adjacent faces).
    pub const MARGIN: &str = "margin";
    /// Hemisphere ray count (`Int`; the raycast bakers).
    pub const RAYS: &str = "rays";
    /// Occluder scope (`Bool`: the baked set's own triangles only).
    pub const OCCLUDER_OWN_SET: &str = "occluder_own_set";
    /// Skew edge-protection threshold in degrees (`Float`; the AO guard).
    pub const SKEW_THRESHOLD: &str = "skew_threshold";
    /// Opacity source (`Int`: 0 = Cavity, 1 = ID Map, 2 = Manual).
    pub const OPACITY_SOURCE: &str = "opacity_source";
    /// Opacity strength multiplier (`Float`; 0.0..=1.0).
    pub const OPACITY_STRENGTH: &str = "opacity_strength";
    /// Opacity invert (`Bool`).
    pub const OPACITY_INVERT: &str = "opacity_invert";
    /// IdMulti source count (`Int`, 0..=8): the flat-key encoding written
    /// since 2026-11-18 (D4 persistence kill).
    pub const ID_MULTI_COUNT: &str = "id_multi_count";
    /// Legacy IdMulti sources key (`Stops` packing [source, weight, blend]).
    /// Written before 2026-11-18, read-only fallback now.
    pub const ID_MULTI_SOURCES: &str = "id_multi_sources";
    /// IdMulti blend mode (`Int`: 0 = Additive, 1 = Max, 2 = Replace).
    pub const ID_MULTI_BLEND_MODE: &str = "id_multi_blend_mode";
    /// Ground plane size (`Float`).
    pub const GROUND_PLANE_SIZE: &str = "ground_plane_size";
    /// Ground plane height offset (`Float`).
    pub const GROUND_PLANE_HEIGHT: &str = "ground_plane_height";
    /// Ground plane subdivisions (`Int`).
    pub const GROUND_PLANE_SUBDIVS: &str = "ground_plane_subdivs";
    /// Ground plane maps bitmask (`Int`).
    pub const GROUND_PLANE_MAPS: &str = "ground_plane_maps";
    /// Ground plane rays (`Int`).
    pub const GROUND_PLANE_RAYS: &str = "ground_plane_rays";
    /// Ground plane max distance (`Float`).
    pub const GROUND_PLANE_MAX_DISTANCE: &str = "ground_plane_max_distance";
    /// Ground plane bias (`Float`).
    pub const GROUND_PLANE_BIAS: &str = "ground_plane_bias";

    /// Flat per-source key of the 2026-11-18 IdMulti encoding, e.g.
    /// `id_multi_src_2_mask` for source index 2's mask path.
    pub fn id_multi_src_key(i: usize, field: &str) -> String {
        format!("id_multi_src_{i}_{field}")
    }
}

impl BakeSelection {
    /// The stable baker-kind key (R-D1's persisted settings blocks).
    pub fn kind_key(self) -> &'static str {
        match self {
            Self::Ao => "ao",
            Self::Curvature => "curvature",
            Self::Thickness => "thickness",
            Self::Position => "position",
            Self::Normal => "normal",
            Self::WorldNormal => "world_normal",
            Self::Id => "id",
            Self::IdMulti => "id_multi",
            Self::BentNormal => "bent_normal",
            Self::Height => "height",
            Self::Opacity => "opacity",
            Self::GroundPlane => "ground_plane",
        }
    }

    /// The inverse of [`Self::kind_key`] (`None` for an unknown key).
    pub fn from_kind_key(key: &str) -> Option<Self> {
        BakeSelection::ALL
            .into_iter()
            .chain([Self::Height])
            .find(|s| s.kind_key() == key)
    }

    /// Whether this baker reads the ray count + occluder scope.
    fn is_raycast(self) -> bool {
        matches!(self, Self::Ao | Self::Thickness | Self::BentNormal)
    }
}

/// One texture set's bake settings (R-D1): baker kind -> its parameters,
/// plus the output directory. The key set IS the set's baker set (the
/// checked maps), which copy/paste checks against.
#[derive(Debug, Clone, PartialEq)]
pub struct BakeSettingsBlock {
    /// Per-baker parameters ([`bake_param`] keys).
    pub bakers: BTreeMap<BakeSelection, BTreeMap<String, umber_graph::ParamValue>>,
    /// Where the bake writes.
    pub out_dir: PathBuf,
}

/// A named group of texture sets sharing ONE settings block (R-D1).
#[derive(Debug, Clone, PartialEq)]
pub struct BakeGroup {
    /// Display name (unique within the panel).
    pub name: String,
    /// Member set names, in link order.
    pub members: Vec<String>,
    /// The shared block every member reads and writes.
    pub settings: BakeSettingsBlock,
}

/// Why a baker-sync action refused (R-D1). A refusal changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BakeSyncError {
    /// Paste with an empty clipboard.
    NothingCopied,
    /// A paste target has no baker of a carried kind (no silent drops:
    /// the whole paste refuses).
    MissingBaker {
        /// The target set.
        set: String,
        /// The carried baker it lacks.
        kind: BakeSelection,
    },
    /// Linking needs at least two distinct sets.
    TooFewSets,
    /// A set is already in a group (one group per set).
    AlreadyLinked {
        /// The set.
        set: String,
        /// The group holding it.
        group: String,
    },
    /// Unlink on a set that is not in a group.
    NotLinked {
        /// The set.
        set: String,
    },
}

impl BakeSyncError {
    /// The localized one-line refusal shown in the sync group.
    pub fn message(&self) -> String {
        match self {
            Self::NothingCopied => tr("bakes.paste-empty"),
            Self::MissingBaker { set, kind } => tr_args(
                "bakes.paste-refused",
                [
                    ("set", FluentValue::from(set.clone())),
                    ("kind", FluentValue::from(kind.label())),
                ],
            ),
            Self::TooFewSets => tr("bakes.link-refused-few"),
            Self::AlreadyLinked { set, group } => tr_args(
                "bakes.link-refused-member",
                [
                    ("set", FluentValue::from(set.clone())),
                    ("group", FluentValue::from(group.clone())),
                ],
            ),
            Self::NotLinked { set } => tr_args(
                "bakes.not-linked",
                [("set", FluentValue::from(set.clone()))],
            ),
        }
    }
}

/// The baker-sync state (R-D1): per-set blocks for unlinked sets, the
/// linked groups, and the session clipboard (never persisted).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BakeSync {
    sets: BTreeMap<String, BakeSettingsBlock>,
    groups: Vec<BakeGroup>,
    clipboard: Option<BakeSettingsBlock>,
}

impl BakeSync {
    /// The group holding `set`, if any.
    pub fn group_of(&self, set: &str) -> Option<&BakeGroup> {
        self.groups
            .iter()
            .find(|g| g.members.iter().any(|m| m == set))
    }

    /// The linked groups, in creation order.
    pub fn groups(&self) -> &[BakeGroup] {
        &self.groups
    }

    /// The block `set` bakes with: its group's when linked, else its own
    /// (`None` = never stored).
    pub fn settings_for(&self, set: &str) -> Option<&BakeSettingsBlock> {
        match self.group_of(set) {
            Some(group) => Some(&group.settings),
            None => self.sets.get(set),
        }
    }

    /// Writes `set`'s block: the GROUP block when `set` is linked (every
    /// member sees it), else the set's own.
    pub fn write_settings(&mut self, set: &str, block: BakeSettingsBlock) {
        if let Some(group) = self
            .groups
            .iter_mut()
            .find(|g| g.members.iter().any(|m| m == set))
        {
            group.settings = block;
        } else {
            self.sets.insert(set.to_owned(), block);
        }
    }

    /// Puts `block` on the clipboard.
    pub fn copy(&mut self, block: BakeSettingsBlock) {
        self.clipboard = Some(block);
    }

    /// The clipboard, if anything was copied.
    pub fn clipboard(&self) -> Option<&BakeSettingsBlock> {
        self.clipboard.as_ref()
    }

    /// Pastes the clipboard onto `targets` (a target with no stored block
    /// starts from `fallback`): every carried baker's parameters and the
    /// out dir overwrite the target's. All or nothing: any target missing
    /// a carried baker refuses the whole paste, naming it. Returns how
    /// many targets took the paste.
    pub fn paste(
        &mut self,
        targets: &[String],
        fallback: &BakeSettingsBlock,
    ) -> Result<usize, BakeSyncError> {
        let clip = self.clipboard.clone().ok_or(BakeSyncError::NothingCopied)?;
        let mut staged = Vec::with_capacity(targets.len());
        for set in targets {
            let mut block = self
                .settings_for(set)
                .cloned()
                .unwrap_or_else(|| fallback.clone());
            for (kind, params) in &clip.bakers {
                let Some(slot) = block.bakers.get_mut(kind) else {
                    return Err(BakeSyncError::MissingBaker {
                        set: set.clone(),
                        kind: *kind,
                    });
                };
                *slot = params.clone();
            }
            block.out_dir = clip.out_dir.clone();
            staged.push((set, block));
        }
        let count = staged.len();
        for (set, block) in staged {
            self.write_settings(set, block);
        }
        Ok(count)
    }

    /// Links `members` into a new group sharing `source` (the members'
    /// own blocks are dropped: the group block replaces them). Returns
    /// the group's name.
    pub fn link(
        &mut self,
        members: &[String],
        source: BakeSettingsBlock,
    ) -> Result<String, BakeSyncError> {
        let mut distinct: Vec<String> = Vec::new();
        for m in members {
            if !distinct.contains(m) {
                distinct.push(m.clone());
            }
        }
        if distinct.len() < 2 {
            return Err(BakeSyncError::TooFewSets);
        }
        for m in &distinct {
            if let Some(group) = self.group_of(m) {
                return Err(BakeSyncError::AlreadyLinked {
                    set: m.clone(),
                    group: group.name.clone(),
                });
            }
        }
        let mut n = self.groups.len() + 1;
        let name = loop {
            let candidate = tr_args("bakes.group-default-name", [("n", FluentValue::from(n))]);
            if !self.groups.iter().any(|g| g.name == candidate) {
                break candidate;
            }
            n += 1;
        };
        for m in &distinct {
            self.sets.remove(m);
        }
        self.groups.push(BakeGroup {
            name: name.clone(),
            members: distinct,
            settings: source,
        });
        Ok(name)
    }

    /// Unlinks `set`: the group block is materialized as the set's own
    /// block (later edits diverge). A group left with one member
    /// dissolves the same way.
    pub fn unlink(&mut self, set: &str) -> Result<(), BakeSyncError> {
        let index = self
            .groups
            .iter()
            .position(|g| g.members.iter().any(|m| m == set))
            .ok_or_else(|| BakeSyncError::NotLinked {
                set: set.to_owned(),
            })?;
        let group = &mut self.groups[index];
        group.members.retain(|m| m != set);
        let block = group.settings.clone();
        self.sets.insert(set.to_owned(), block.clone());
        if group.members.len() < 2 {
            let group = self.groups.remove(index);
            for m in group.members {
                self.sets.insert(m, block.clone());
            }
        }
        Ok(())
    }

    /// The sets one bake of `set` covers: its group's members when
    /// linked, else `set` alone.
    pub fn bake_sets(&self, set: &str) -> Vec<String> {
        match self.group_of(set) {
            Some(group) => group.members.clone(),
            None => vec![set.to_owned()],
        }
    }

    /// The persisted shape (`project.json`'s optional `bake_sync`).
    pub fn to_carry(&self) -> umber_core::project::BakeSyncCarry {
        umber_core::project::BakeSyncCarry {
            sets: self
                .sets
                .iter()
                .map(|(name, block)| (name.clone(), block_to_carry(block)))
                .collect(),
            groups: self
                .groups
                .iter()
                .map(|g| umber_core::project::BakeGroupCarry {
                    name: g.name.clone(),
                    members: g.members.clone(),
                    settings: block_to_carry(&g.settings),
                })
                .collect(),
        }
    }

    /// Rebuilds from the persisted shape (the clipboard is session-only
    /// and starts empty). Hand-edited files get mercy, never a panic:
    /// unknown baker keys drop, a set claimed by two groups stays in the
    /// first, a group left with fewer than two members dissolves into
    /// per-set blocks, and a per-set block for a linked set drops (the
    /// group block wins). A missing out dir falls back to `out_dir`.
    pub fn from_carry(carry: &umber_core::project::BakeSyncCarry, out_dir: &Path) -> Self {
        let mut sync = Self::default();
        for g in &carry.groups {
            let settings = block_from_carry(&g.settings, out_dir);
            let mut members: Vec<String> = Vec::new();
            for m in &g.members {
                if !members.contains(m) && sync.group_of(m).is_none() {
                    members.push(m.clone());
                }
            }
            if members.len() < 2 {
                for m in members {
                    sync.sets.insert(m, settings.clone());
                }
                continue;
            }
            sync.groups.push(BakeGroup {
                name: g.name.clone(),
                members,
                settings,
            });
        }
        for (name, block) in &carry.sets {
            if sync.group_of(name).is_none() && !sync.sets.contains_key(name) {
                sync.sets
                    .insert(name.clone(), block_from_carry(block, out_dir));
            }
        }
        sync
    }
}

fn param_to_carry(value: &umber_graph::ParamValue) -> Option<umber_core::project::BakeParamCarry> {
    use umber_core::project::BakeParamCarry;
    match value {
        umber_graph::ParamValue::Float(v) => Some(BakeParamCarry::Float(*v)),
        umber_graph::ParamValue::Int(v) => Some(BakeParamCarry::Int(*v)),
        umber_graph::ParamValue::Bool(v) => Some(BakeParamCarry::Bool(*v)),
        umber_graph::ParamValue::Asset(s) => Some(BakeParamCarry::Text(s.clone())),
        // Bake settings are scalars or asset paths; nothing else is stored.
        _ => None,
    }
}

fn param_from_carry(value: umber_core::project::BakeParamCarry) -> umber_graph::ParamValue {
    use umber_core::project::BakeParamCarry;
    match value {
        BakeParamCarry::Float(v) => umber_graph::ParamValue::Float(v),
        BakeParamCarry::Int(v) => umber_graph::ParamValue::Int(v),
        BakeParamCarry::Bool(v) => umber_graph::ParamValue::Bool(v),
        BakeParamCarry::Text(s) => umber_graph::ParamValue::Asset(s),
    }
}

fn block_to_carry(block: &BakeSettingsBlock) -> umber_core::project::BakeSettingsBlockCarry {
    umber_core::project::BakeSettingsBlockCarry {
        bakers: block
            .bakers
            .iter()
            .map(|(kind, params)| {
                (
                    kind.kind_key().to_owned(),
                    params
                        .iter()
                        .filter_map(|(k, v)| param_to_carry(v).map(|v| (k.clone(), v)))
                        .collect(),
                )
            })
            .collect(),
        out_dir: Some(block.out_dir.display().to_string()),
    }
}

fn block_from_carry(
    carry: &umber_core::project::BakeSettingsBlockCarry,
    out_dir: &Path,
) -> BakeSettingsBlock {
    BakeSettingsBlock {
        bakers: carry
            .bakers
            .iter()
            .filter_map(|(key, params)| {
                let kind = BakeSelection::from_kind_key(key)?;
                let params = params
                    .iter()
                    .map(|(k, v)| (k.clone(), param_from_carry(v.clone())))
                    .collect();
                Some((kind, params))
            })
            .collect(),
        out_dir: carry
            .out_dir
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| out_dir.to_path_buf()),
    }
}

/// What [`BakesPanel::show`] needs from the app each frame.
///
/// `gpu`/`mesh` are `Option` so the panel can gate itself: `None` mesh
/// means "No mesh loaded", `None` gpu means no device — either disables
/// the Bake button (the panel never panics on missing context).
pub struct BakesContext<'a> {
    /// The app's GPU context (carries device + queue).
    pub gpu: Option<&'a umber_gpu::GpuContext>,
    /// The loaded mesh to bake against.
    pub mesh: Option<&'a umber_mesh::MeshData>,
    /// The mesh's source path (for the texture-set name); `None` falls
    /// back to [`FALLBACK_TEXTURE_SET`].
    pub mesh_path: Option<&'a Path>,
}

/// What a bake worker sends back: every written map, or the first failure.
type BakeOutcome = anyhow::Result<Vec<BakeRecord>>;

/// The bake dispatch bundle (mesh + plan + the skew/sets fan-out) — keeps
/// [`BakesPanel::bake_jobs`] under clippy's 7-argument floor.
struct BakeDispatch<'a> {
    mesh: &'a umber_mesh::MeshData,
    plan: BakePlan,
    skew_tiles: Vec<u16>,
    skew_skipped: Vec<u16>,
    sets: Vec<String>,
    /// The HIGH mesh + cage for a Bake-from-high (C2-29); `None` = a
    /// low-only bake.
    transfer: Option<(TransferSource, Option<umber_mesh::Cage>)>,
}

/// D3–D5 settings owned alongside the generic bake request. Keeping these
/// together prevents the worker from silently falling back to defaults.
#[derive(Clone)]
struct SpecialBakeParams {
    ground_plane: umber_bake::ground_plane::GroundPlaneParams,
    opacity: umber_bake::opacity::OpacityParams,
    id_multi: umber_bake::IdMultiParams,
    /// Whether ordinary output names carry a UDIM suffix.
    tiled: bool,
}

/// Everything one Bake reads, owned so it can move onto the worker thread
/// (the `Send + 'static` bound on [`BakeJobHandle::spawn`] pins that at
/// compile time — a non-`Send` GPU handle here would fail to build).
struct BakeRequest {
    device: umber_gpu::WgpuDevice,
    queue: umber_gpu::WgpuQueue,
    mesh: umber_mesh::MeshData,
    /// Square bake resolution in texels.
    size: u32,
    rays: u32,
    /// The occluder scope row (L5b): `true` = only the baked set's own
    /// triangles occlude (Marmoset's Ignore Groups) — the occluder mesh
    /// resolves per-job to the set's own RASTER submesh; `false` (the
    /// default) = the whole mesh, today's behavior byte for byte.
    occluder_own_set: bool,
    dilation_iterations: u32,
    /// The margin fill strategy ahead of the dilation post-pass
    /// ([`pad_map`]).
    margin: MarginType,
    /// Skew edge-protection threshold in degrees (the AO guard).
    skew_threshold_deg: f32,
    /// The planned jobs, each with its output path (resolved on the main
    /// thread from the panel's output dir + texture-set name), the set
    /// it belongs to (the per-set checklist fan-out), and the set's
    /// RASTER submesh (per-set masked bakes §3: `None` = whole mesh —
    /// unmapped meshes and ray maps keep today's behavior).
    jobs: Vec<(BakeJob, PathBuf, String, Option<umber_mesh::MeshData>)>,
    /// The skew-map tiles to emit, each with its output path and set
    /// (the whole-mesh path only rasterizes `[0, 1]`, so skew — like
    /// curvature — bakes for tile 1001 only; see
    /// [`BakesPanel::skew_tiles`]).
    skew_jobs: Vec<(u16, PathBuf, String)>,
    /// A high-to-low transfer (C2-29): when set, the Normal and Height jobs
    /// bake from this HIGH mesh onto `mesh`'s UVs instead of from `mesh`.
    transfer: Option<(TransferSource, Option<umber_mesh::Cage>)>,
    special: SpecialBakeParams,
}

/// The HIGH side of a transfer bake (owned, for the worker thread).
struct TransferSource {
    high: umber_mesh::MeshData,
    front: f32,
    back: f32,
    cage: Option<umber_mesh::Cage>,
}

/// One in-flight bake on a worker thread: the receiving end of its
/// one-shot result channel, plus what the status line needs afterward.
pub struct BakeJobHandle {
    receiver: mpsc::Receiver<BakeOutcome>,
    /// The plan's skipped (tile, map) pairs, appended to the done status.
    skipped: Vec<(u16, BakeSelection)>,
    /// The skew tiles v1 cannot bake (whole-mesh path = tile 1001 only),
    /// appended to the done status after [`skipped_note`].
    skipped_skew: Vec<u16>,
}

impl BakeJobHandle {
    /// Runs `work` on a fresh named thread; its result arrives through
    /// [`Self::try_finish`]. The thread is detached (its `JoinHandle` is
    /// dropped): completion is observed through the channel alone.
    fn spawn<F>(
        skipped: Vec<(u16, BakeSelection)>,
        skipped_skew: Vec<u16>,
        work: F,
    ) -> std::io::Result<Self>
    where
        F: FnOnce() -> BakeOutcome + Send + 'static,
    {
        let (sender, receiver) = mpsc::channel();
        std::thread::Builder::new()
            .name("umber-bake".into())
            .spawn(move || {
                // The panel may be gone (app quit); a dead receiver is fine.
                let _ = sender.send(work());
            })?;
        Ok(Self {
            receiver,
            skipped,
            skipped_skew,
        })
    }

    /// The job's result once the worker has finished, `None` while it is
    /// still running. A worker that died without sending (a panic — e.g.
    /// wgpu's uncaptured-error handler fires on the submitting thread)
    /// reports as a failure, never as "still baking" forever.
    fn try_finish(&self) -> Option<BakeOutcome> {
        match self.receiver.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(anyhow::anyhow!(
                "bake worker exited without a result (it panicked; see the log)"
            ))),
        }
    }
}

/// The Bakes panel state: bake settings + the last bake's status.
///
/// The egui drawing itself (`show`) is untested by construction; every
/// other method is pure logic with no GPU or UI dependency.
pub struct BakesPanel {
    /// g0-notices' open tail: a failure toast queued for the app shell
    /// (drained after the dock into the app's notice stack).
    pub toast: Option<(umber_gui::NoticeLevel, String)>,
    /// One-shot Open Mesh request from the shared no-mesh empty state.
    open_mesh_requested: bool,
    resolution: u32,
    /// The checked maps (C2-29: eight selectable, so a set, not one bool
    /// per map).
    maps: std::collections::BTreeSet<BakeSelection>,
    /// Whether the skew deviation channel bakes (default off, like the
    /// bent-normal toggle: a correction mask, opt-in per bake).
    bake_skew: bool,
    rays: u32,
    dilation_iterations: u32,
    /// Blender's Margin Type (Extend = the dilation alone, the pre-margin
    /// default; Adjacent Faces = the cross-seam fill first).
    margin: MarginType,
    /// Skew edge-protection threshold in degrees (the guard + the log's
    /// warnings column).
    skew_threshold_deg: f32,
    /// The occluder scope (L5b): `false` = the whole mesh occludes
    /// (today's behavior, byte for byte); `true` = the baked set's own
    /// triangles only (Marmoset's Ignore Groups). Applies to AO,
    /// thickness and bent normals.
    occluder_own_set: bool,
    /// Opacity source (Cavity / ID Map / Manual).
    opacity_source: OpacitySource,
    /// Opacity strength multiplier (0.0..=1.0).
    opacity_strength: f32,
    /// Opacity invert flag.
    opacity_invert: bool,
    /// IdMulti blend mode.
    id_multi_blend_mode: IdBlendMode,
    /// IdMulti sources (serialized via settings snapshot).
    id_multi_sources: Vec<IdSourceParams>,
    /// Ground plane size (world units, square).
    ground_plane_size: f32,
    /// Ground plane height offset below scene (world units).
    ground_plane_height_offset: f32,
    /// Ground plane subdivisions (tessellation).
    ground_plane_subdivs: u32,
    /// Ground plane maps bitmask (bit 0=AO, bit 1=Height, bit 2=Id).
    ground_plane_maps_bitmask: u32,
    /// Ground plane rays (AO only).
    ground_plane_rays: u32,
    /// Ground plane max distance.
    ground_plane_max_distance: f32,
    /// Ground plane bias.
    ground_plane_bias: f32,
    /// Auto-rebake on parameter change (§6:58; default off — background
    /// bakes are opt-in).
    auto_rebake: bool,
    /// The debounce dirty set (§6:58).
    auto_state: umber_bake::skew::AutoRebake,
    /// The dirty tiles (§6:58's WHERE; the WHAT is `auto_state`).
    affected_tiles: umber_core::AffectedRegion,
    /// The slider snapshot `sync_param_tracking` last consumed (param
    /// changes are diffed per frame, so slider drags mark exactly once
    /// per changed value without touching the setters' purity).
    applied_resolution: u32,
    applied_rays: u32,
    applied_dilation: u32,
    applied_margin: MarginType,
    applied_skew_threshold_deg: f32,
    applied_occluder_own_set: bool,
    #[cfg(test)]
    last_request_scope: Option<(bool, u32, u32)>,
    applied_opacity_source: OpacitySource,
    applied_opacity_strength: f32,
    applied_opacity_invert: bool,
    applied_ground_plane_size: f32,
    applied_ground_plane_height_offset: f32,
    applied_ground_plane_subdivs: u32,
    applied_ground_plane_maps_bitmask: u32,
    applied_ground_plane_rays: u32,
    applied_ground_plane_max_distance: f32,
    applied_ground_plane_bias: f32,
    /// The per-set checklist (§6:59), synced from the mesh each frame.
    sets: Vec<SetCheck>,
    /// Whether the cage wireframe overlay shows (synced to the viewport
    /// by the app shell, like wireframe/grid).
    show_cage: bool,
    /// The row the last log click jumped to (highlighted in `show`).
    highlighted_setting: Option<BakeSettingId>,
    /// The per-bake entry list (§6:59).
    log: BakeLog,
    output_dir: PathBuf,
    status: String,
    last_records: Vec<BakeRecord>,
    /// The latest landed job failed. `last_records` deliberately keeps the
    /// last SUCCESSFUL bake (the curvature feed and the export's baked
    /// normal read it), so `job.status` needs this to avoid reporting that
    /// older bake's files as the failed job's outputs.
    last_failed: bool,
    /// Completed job outcomes awaiting the shell's history drain. This is
    /// independent of the CURRENT worker, so a new bake cannot erase the
    /// previous job's landing before the shell sees it.
    job_history: Vec<bool>,
    /// Which present tiles a Bake covers (default: all present).
    tiles: TileSelection,
    /// The loaded mesh's present tiles, cached across frames.
    mesh_tiles: MeshTilesCache,
    /// The in-flight bake, if any (at most one at a time).
    job: Option<BakeJobHandle>,
    /// Landed bake jobs (see [`Self::completed_jobs`]).
    completed_jobs: u64,
    /// The high-to-low transfer source (C2-29): the picked HIGH mesh and
    /// its cage + map choices.
    high: HighPoly,
    /// The last cage generated by auto-cage (for viewport overlay).
    /// `None` if the last bake was not a high-poly bake with auto-cage.
    last_cage: Option<umber_mesh::Cage>,
    /// The newest tangent normal this panel wrote (a low or high bake):
    /// the Export dialog's normal source (C2-29), until a newer one lands.
    baked_normal: Option<PathBuf>,
    /// The newest tile-1001 file per map (C2-10: a smart material's
    /// mesh-map generators bind to these when applied).
    latest: std::collections::BTreeMap<BakeSelection, PathBuf>,
    /// Baker sync + linked groups (R-D1).
    sync: BakeSync,
    /// The set whose block the sliders edit (R-D1); `None` = the plain
    /// panel (nothing read or written).
    settings_focus: Option<String>,
    /// The last sync action's one-line result (shown in the sync group).
    sync_note: Option<String>,
}

/// The High-poly group's state (C2-29): the HIGH mesh a transfer bakes
/// from, the cage distances, and which transfer maps run.
#[derive(Debug, Clone)]
pub struct HighPoly {
    /// The picked HIGH mesh's path and its loaded data.
    pub mesh: Option<(PathBuf, umber_mesh::MeshData)>,
    /// Max hit distance in front of the LOW surface (world units).
    pub front: f32,
    /// Max hit distance behind the LOW surface (world units).
    pub back: f32,
    /// Whether to auto-generate a cage from the high/low mesh pair.
    pub auto_cage: bool,
    /// The cage generation method (Inflate, Shrinkwrap, Manual).
    pub cage_method: umber_mesh::CageMethod,
    /// Bake the transferred tangent normal (the export's normal slot).
    pub normal: bool,
    /// Bake the transferred height.
    pub height: bool,
    /// The last pick's load error, shown under the picker.
    pub error: Option<String>,
}

impl Default for HighPoly {
    /// `umber-cli bake-transfer`'s defaults: a symmetric 0.1-unit cage,
    /// both maps on.
    fn default() -> Self {
        Self {
            mesh: None,
            front: DEFAULT_CAGE_DISTANCE,
            back: DEFAULT_CAGE_DISTANCE,
            auto_cage: false,
            cage_method: umber_mesh::CageMethod::default(),
            normal: true,
            height: true,
            error: None,
        }
    }
}

impl HighPoly {
    /// The transfer maps a Bake-from-high runs, in order.
    pub fn maps(&self) -> Vec<BakeSelection> {
        let mut out = Vec::new();
        if self.normal {
            out.push(BakeSelection::Normal);
        }
        if self.height {
            out.push(BakeSelection::Height);
        }
        out
    }

    /// Loads `path` as the HIGH mesh. A failure keeps the previous mesh and
    /// records the error for the panel.
    pub fn load(&mut self, path: &Path) {
        match umber_mesh::load(path) {
            Ok(mesh) => {
                self.mesh = Some((path.to_path_buf(), mesh));
                self.error = None;
            }
            Err(err) => self.error = Some(format!("{err}")),
        }
    }
}

/// The default cage half-width (world units): `umber-cli`'s 0.1, a tight
/// fit for meter-scale props.
pub const DEFAULT_CAGE_DISTANCE: f32 = 0.1;
/// The cage distance ceiling (world units).
pub const MAX_CAGE_DISTANCE: f32 = 10.0;

impl BakesPanel {
    /// Creates the panel writing to `output_dir` with default settings
    /// (512², all four maps, 16 rays, 16 dilation iterations, every
    /// present tile).
    pub fn new(output_dir: PathBuf) -> Self {
        Self {
            toast: None,
            resolution: DEFAULT_RESOLUTION,
            maps: BakeSelection::DEFAULT_ON.into_iter().collect(),
            bake_skew: false,
            rays: DEFAULT_RAYS,
            dilation_iterations: DEFAULT_DILATION_ITERATIONS,
            margin: MarginType::Extend,
            skew_threshold_deg: DEFAULT_SKEW_THRESHOLD_DEG,
            // The occluder scope row (L5b): `false` = the whole mesh
            // occludes — today's behavior, byte for byte.
            occluder_own_set: false,
            opacity_source: OpacitySource::default(),
            opacity_strength: 1.0,
            opacity_invert: false,
            id_multi_blend_mode: IdBlendMode::default(),
            id_multi_sources: vec![IdSourceParams {
                source: IdSource::Triangle,
                weight: 1.0,
                mask_path: None,
                color: [255, 255, 255],
            }],
            // Ground plane defaults (matching umber_mesh::GroundPlaneDesc::default)
            ground_plane_size: 10.0,
            ground_plane_height_offset: 0.1,
            ground_plane_subdivs: 32,
            ground_plane_maps_bitmask: 1, // AO only by default
            ground_plane_rays: 16,
            ground_plane_max_distance: 100.0,
            ground_plane_bias: 0.001,
            auto_rebake: false,
            auto_state: umber_bake::skew::AutoRebake::new(),
            affected_tiles: umber_core::AffectedRegion::new(),
            applied_resolution: DEFAULT_RESOLUTION,
            applied_rays: DEFAULT_RAYS,
            applied_dilation: DEFAULT_DILATION_ITERATIONS,
            applied_margin: MarginType::Extend,
            applied_skew_threshold_deg: DEFAULT_SKEW_THRESHOLD_DEG,
            applied_occluder_own_set: false,
            #[cfg(test)]
            last_request_scope: None,
            applied_opacity_source: OpacitySource::default(),
            applied_opacity_strength: 1.0,
            applied_opacity_invert: false,
            applied_ground_plane_size: 10.0,
            applied_ground_plane_height_offset: 0.1,
            applied_ground_plane_subdivs: 32,
            applied_ground_plane_maps_bitmask: 1,
            applied_ground_plane_rays: 16,
            applied_ground_plane_max_distance: 100.0,
            applied_ground_plane_bias: 0.001,
            sets: Vec::new(),
            show_cage: false,
            highlighted_setting: None,
            log: BakeLog::new(),
            output_dir,
            status: tr("bakes.no-bake-yet"),
            last_records: Vec::new(),
            last_failed: false,
            job_history: Vec::new(),
            tiles: TileSelection::new(),
            mesh_tiles: MeshTilesCache::default(),
            job: None,
            completed_jobs: 0,
            high: HighPoly::default(),
            last_cage: None,
            baked_normal: None,
            latest: std::collections::BTreeMap::new(),
            sync: BakeSync::default(),
            settings_focus: None,
            sync_note: None,
            open_mesh_requested: false,
        }
    }

    /// The sliders + checked maps + out dir as a settings block (R-D1):
    /// one entry per checked map with the parameters that baker reads.
    pub fn settings_snapshot(&self) -> BakeSettingsBlock {
        use umber_graph::ParamValue;
        let margin = match self.margin {
            MarginType::Extend => 0,
            MarginType::AdjacentFaces => 1,
        };
        let int = |v: u32| ParamValue::Int(i32::try_from(v).unwrap_or(i32::MAX));
        let mut bakers = BTreeMap::new();
        for kind in self.selected_maps() {
            let mut params = BTreeMap::new();
            params.insert(bake_param::RESOLUTION.to_owned(), int(self.resolution));
            params.insert(
                bake_param::DILATION.to_owned(),
                int(self.dilation_iterations),
            );
            params.insert(bake_param::MARGIN.to_owned(), ParamValue::Int(margin));
            if kind.is_raycast() {
                params.insert(bake_param::RAYS.to_owned(), int(self.rays));
                params.insert(
                    bake_param::OCCLUDER_OWN_SET.to_owned(),
                    ParamValue::Bool(self.occluder_own_set),
                );
            }
            if kind == BakeSelection::Ao {
                params.insert(
                    bake_param::SKEW_THRESHOLD.to_owned(),
                    ParamValue::Float(self.skew_threshold_deg),
                );
            }
            if kind == BakeSelection::Opacity {
                params.insert(
                    bake_param::OPACITY_SOURCE.to_owned(),
                    ParamValue::Int(self.opacity_source as i32),
                );
                params.insert(
                    bake_param::OPACITY_STRENGTH.to_owned(),
                    ParamValue::Float(self.opacity_strength),
                );
                params.insert(
                    bake_param::OPACITY_INVERT.to_owned(),
                    ParamValue::Bool(self.opacity_invert),
                );
            }
            if kind == BakeSelection::IdMulti {
                // Flat scalar keys (2026-11-18 D4 persistence): every value is
                // an Int/Float/Asset, so all of them survive the BakeParamCarry
                // mirror into project.json (mask_path included).
                params.insert(
                    bake_param::ID_MULTI_COUNT.to_owned(),
                    ParamValue::Int(self.id_multi_sources.len() as i32),
                );
                for (i, src) in self.id_multi_sources.iter().enumerate() {
                    params.insert(
                        bake_param::id_multi_src_key(i, "source"),
                        ParamValue::Int(src.source as i32),
                    );
                    params.insert(
                        bake_param::id_multi_src_key(i, "weight"),
                        ParamValue::Float(src.weight),
                    );
                    if let Some(mask) = &src.mask_path {
                        params.insert(
                            bake_param::id_multi_src_key(i, "mask"),
                            ParamValue::Asset(mask.clone()),
                        );
                    }
                    for (ch, v) in ["r", "g", "b"].into_iter().zip(src.color.iter()) {
                        params.insert(
                            bake_param::id_multi_src_key(i, &format!("color_{ch}")),
                            ParamValue::Int(i32::from(*v)),
                        );
                    }
                }
                params.insert(
                    bake_param::ID_MULTI_BLEND_MODE.to_owned(),
                    ParamValue::Int(self.id_multi_blend_mode as i32),
                );
            }
            if kind == BakeSelection::GroundPlane {
                params.insert(
                    bake_param::GROUND_PLANE_SIZE.to_owned(),
                    ParamValue::Float(self.ground_plane_size),
                );
                params.insert(
                    bake_param::GROUND_PLANE_HEIGHT.to_owned(),
                    ParamValue::Float(self.ground_plane_height_offset),
                );
                params.insert(
                    bake_param::GROUND_PLANE_SUBDIVS.to_owned(),
                    ParamValue::Int(i32::try_from(self.ground_plane_subdivs).unwrap_or(i32::MAX)),
                );
                params.insert(
                    bake_param::GROUND_PLANE_MAPS.to_owned(),
                    ParamValue::Int(self.ground_plane_maps_bitmask as i32),
                );
                params.insert(
                    bake_param::GROUND_PLANE_RAYS.to_owned(),
                    ParamValue::Int(i32::try_from(self.ground_plane_rays).unwrap_or(i32::MAX)),
                );
                params.insert(
                    bake_param::GROUND_PLANE_MAX_DISTANCE.to_owned(),
                    ParamValue::Float(self.ground_plane_max_distance),
                );
                params.insert(
                    bake_param::GROUND_PLANE_BIAS.to_owned(),
                    ParamValue::Float(self.ground_plane_bias),
                );
            }
            bakers.insert(kind, params);
        }
        BakeSettingsBlock {
            bakers,
            out_dir: self.output_dir.clone(),
        }
    }

    /// Loads `block` into the sliders (R-D1): the checked maps become the
    /// block's bakers; each scalar takes the first baker's value that
    /// carries it (through the clamping setters); absent scalars keep
    /// the slider's current value.
    pub fn apply_settings(&mut self, block: &BakeSettingsBlock) {
        use umber_graph::ParamValue;
        self.maps = block
            .bakers
            .keys()
            .copied()
            .filter(|k| BakeSelection::ALL.contains(k))
            .collect();
        let find = |key: &str| block.bakers.values().find_map(|p| p.get(key).cloned());
        let uint = |v: i32| u32::try_from(v).unwrap_or(0);
        if let Some(ParamValue::Int(v)) = find(bake_param::RESOLUTION) {
            self.set_resolution(uint(v));
        }
        if let Some(ParamValue::Int(v)) = find(bake_param::DILATION) {
            self.set_dilation_iterations(uint(v));
        }
        if let Some(ParamValue::Int(v)) = find(bake_param::MARGIN) {
            self.margin = if v == 1 {
                MarginType::AdjacentFaces
            } else {
                MarginType::Extend
            };
        }
        if let Some(ParamValue::Int(v)) = find(bake_param::RAYS) {
            self.set_rays(uint(v));
        }
        if let Some(ParamValue::Bool(v)) = find(bake_param::OCCLUDER_OWN_SET) {
            self.occluder_own_set = v;
        }
        if let Some(ParamValue::Float(v)) = find(bake_param::SKEW_THRESHOLD) {
            self.set_skew_threshold_deg(v);
        }
        if let Some(ParamValue::Int(v)) = find(bake_param::OPACITY_SOURCE) {
            self.opacity_source = match v {
                1 => OpacitySource::IdMap,
                2 => OpacitySource::Manual,
                _ => OpacitySource::Cavity,
            };
        }
        if let Some(ParamValue::Float(v)) = find(bake_param::OPACITY_STRENGTH) {
            self.opacity_strength = v.clamp(0.0, 1.0);
        }
        if let Some(ParamValue::Bool(v)) = find(bake_param::OPACITY_INVERT) {
            self.opacity_invert = v;
        }
        if let Some(ParamValue::Int(v)) = find(bake_param::ID_MULTI_BLEND_MODE) {
            self.id_multi_blend_mode = match v {
                1 => IdBlendMode::Max,
                2 => IdBlendMode::Replace,
                _ => IdBlendMode::Additive,
            };
        }
        let flat_count = match find(bake_param::ID_MULTI_COUNT) {
            Some(ParamValue::Int(n)) => Some(n),
            _ => None,
        };
        if let Some(count) = flat_count {
            // 2026-11-18 flat encoding: the full source config (kind, weight,
            // mask path, manual color) survives the project-file carry.
            let n = usize::try_from(count.clamp(0, 8)).unwrap_or(0);
            let mut sources = Vec::with_capacity(n);
            for i in 0..n {
                let src_i = |field: &str| find(&bake_param::id_multi_src_key(i, field));
                let source = match src_i("source") {
                    Some(ParamValue::Int(v)) => match v {
                        1 => {
                            log::warn!(
                                "project contains IdSource::Material; material-ID hashing is unimplemented and this bake will be refused"
                            );
                            IdSource::Material
                        }
                        2 => IdSource::IdMap,
                        3 => IdSource::Manual,
                        _ => IdSource::Triangle,
                    },
                    _ => IdSource::Triangle,
                };
                let weight = match src_i("weight") {
                    Some(ParamValue::Float(w)) => w.clamp(0.0, 1.0),
                    _ => 1.0,
                };
                let mask_path = match src_i("mask") {
                    Some(ParamValue::Asset(p)) => Some(p),
                    _ => None,
                };
                let chan = |c: &str| match src_i(&format!("color_{c}")) {
                    Some(ParamValue::Int(v)) => u8::try_from(v.clamp(0, 255)).unwrap_or(255),
                    _ => 255,
                };
                sources.push(IdSourceParams {
                    source,
                    weight,
                    mask_path,
                    color: [chan("r"), chan("g"), chan("b")],
                });
            }
            self.id_multi_sources = if sources.is_empty() {
                vec![IdSourceParams::default()]
            } else {
                sources
            };
        } else if let Some(ParamValue::Stops(sources)) = find(bake_param::ID_MULTI_SOURCES) {
            // Legacy pre-2026-11-18 encoding: source kind + weight only, no
            // mask path or manual color survived it.
            self.id_multi_sources = sources
                .into_iter()
                .filter_map(|(_, color_arr)| {
                    if color_arr.len() >= 3 {
                        let source_idx = color_arr[0] as u8;
                        let source = match source_idx {
                            1 => {
                            log::warn!(
                                "project contains IdSource::Material; material-ID hashing is unimplemented and this bake will be refused"
                            );
                            IdSource::Material
                        },
                            2 => IdSource::IdMap,
                            3 => IdSource::Manual,
                            _ => IdSource::Triangle,
                        };
                        let weight = color_arr[1];
                        Some(IdSourceParams {
                            source,
                            weight,
                            mask_path: None,
                            color: [255, 255, 255],
                        })
                    } else {
                        None
                    }
                })
                .collect();
            if self.id_multi_sources.is_empty() {
                self.id_multi_sources = vec![IdSourceParams {
                    source: IdSource::Triangle,
                    weight: 1.0,
                    mask_path: None,
                    color: [255, 255, 255],
                }];
            }
        }
        if let Some(ParamValue::Float(v)) = find(bake_param::GROUND_PLANE_SIZE) {
            self.ground_plane_size = v.max(0.1);
        }
        if let Some(ParamValue::Float(v)) = find(bake_param::GROUND_PLANE_HEIGHT) {
            self.ground_plane_height_offset = v.max(0.0);
        }
        if let Some(ParamValue::Int(v)) = find(bake_param::GROUND_PLANE_SUBDIVS) {
            self.ground_plane_subdivs = v.max(1) as u32;
        }
        if let Some(ParamValue::Int(v)) = find(bake_param::GROUND_PLANE_MAPS) {
            self.ground_plane_maps_bitmask = v.max(1) as u32;
        }
        if let Some(ParamValue::Int(v)) = find(bake_param::GROUND_PLANE_RAYS) {
            self.ground_plane_rays = v.max(1) as u32;
        }
        if let Some(ParamValue::Float(v)) = find(bake_param::GROUND_PLANE_MAX_DISTANCE) {
            self.ground_plane_max_distance = v.max(0.001);
        }
        if let Some(ParamValue::Float(v)) = find(bake_param::GROUND_PLANE_BIAS) {
            self.ground_plane_bias = v.max(0.0);
        }
        self.output_dir = block.out_dir.clone();
    }

    /// The baker-sync state (R-D1).
    pub fn sync(&self) -> &BakeSync {
        &self.sync
    }

    /// The set whose block the sliders edit (`None` = the plain panel).
    pub fn settings_focus(&self) -> Option<&str> {
        self.settings_focus.as_deref()
    }

    /// Points the sliders at `set`'s block (its group's when linked):
    /// the current edits land on the old focus first, then the new
    /// focus's stored block loads (a set with no block yet takes the
    /// current sliders as its own). `None` detaches the sliders.
    pub fn set_settings_focus(&mut self, set: Option<String>) {
        self.commit_focus_settings();
        self.settings_focus = set;
        if let Some(set) = self.settings_focus.clone() {
            match self.sync.settings_for(&set).cloned() {
                Some(block) => self.apply_settings(&block),
                None => {
                    let snapshot = self.settings_snapshot();
                    self.sync.write_settings(&set, snapshot);
                }
            }
        }
    }

    /// Writes the sliders into the focus set's block (the GROUP block when
    /// linked, so every member sees the edit). A no-op with no focus or
    /// nothing changed. `show` calls it every frame after the controls.
    pub fn commit_focus_settings(&mut self) {
        let Some(set) = self.settings_focus.clone() else {
            return;
        };
        let snapshot = self.settings_snapshot();
        if self.sync.settings_for(&set) != Some(&snapshot) {
            self.sync.write_settings(&set, snapshot);
        }
    }

    /// Copies the focus set's block (or the plain sliders with no focus)
    /// onto the session clipboard.
    pub fn copy_settings(&mut self) {
        self.commit_focus_settings();
        let block = self
            .settings_focus
            .as_deref()
            .and_then(|set| self.sync.settings_for(set).cloned())
            .unwrap_or_else(|| self.settings_snapshot());
        self.sync.copy(block);
    }

    /// Pastes the clipboard onto `targets` (all or nothing, see
    /// [`BakeSync::paste`]); a target with no block yet starts from the
    /// sliders. The sliders reload when the focus set took the paste.
    pub fn paste_settings(&mut self, targets: &[String]) -> Result<usize, BakeSyncError> {
        self.commit_focus_settings();
        let fallback = self.settings_snapshot();
        let count = self.sync.paste(targets, &fallback)?;
        self.reload_focus();
        Ok(count)
    }

    /// Links `members` into a group (R-D1). The shared block is the focus
    /// set's when the focus is a member, else the first member's stored
    /// block, else the sliders.
    pub fn link_sets(&mut self, members: &[String]) -> Result<String, BakeSyncError> {
        self.commit_focus_settings();
        let source_set = self
            .settings_focus
            .clone()
            .filter(|f| members.contains(f))
            .or_else(|| members.first().cloned());
        let source = source_set
            .as_deref()
            .and_then(|set| self.sync.settings_for(set).cloned())
            .unwrap_or_else(|| self.settings_snapshot());
        let name = self.sync.link(members, source)?;
        self.reload_focus();
        Ok(name)
    }

    /// Unlinks `set`: it keeps the group block as its own copy.
    pub fn unlink_set(&mut self, set: &str) -> Result<(), BakeSyncError> {
        self.commit_focus_settings();
        self.sync.unlink(set)
    }

    /// One linked bake of `set` (pure): its block's bakers planned over
    /// the selected tiles of `present`, fanned out one job per member set
    /// (one per planned map), each carrying the shared block. An
    /// unlinked set fans out to itself; a set with no block uses the
    /// sliders.
    pub fn group_plan(
        &self,
        set: &str,
        present: &[u16],
    ) -> Vec<(String, BakeJob, BakeSettingsBlock)> {
        let block = self
            .sync
            .settings_for(set)
            .cloned()
            .unwrap_or_else(|| self.settings_snapshot());
        let maps: Vec<BakeSelection> = BakeSelection::ALL
            .into_iter()
            .filter(|k| block.bakers.contains_key(k))
            .collect();
        let plan = plan_bake(&maps, present, &self.tiles.resolve(present));
        let mut out = Vec::new();
        for member in self.sync.bake_sets(set) {
            for job in &plan.jobs {
                out.push((member.clone(), *job, block.clone()));
            }
        }
        out
    }

    /// The persisted baker-sync block (empty = no key in `project.json`).
    pub fn sync_carry(&self) -> umber_core::project::BakeSyncCarry {
        self.sync.to_carry()
    }

    /// Restores a loaded project's baker-sync block (the focus resets to
    /// the plain panel; the clipboard empties).
    pub fn load_sync_carry(&mut self, carry: &umber_core::project::BakeSyncCarry) {
        self.sync = BakeSync::from_carry(carry, &self.output_dir);
        self.settings_focus = None;
        self.sync_note = None;
    }

    /// Re-applies the focus set's stored block to the sliders.
    fn reload_focus(&mut self) {
        if let Some(block) = self
            .settings_focus
            .as_deref()
            .and_then(|set| self.sync.settings_for(set).cloned())
        {
            self.apply_settings(&block);
        }
    }

    /// Bakes the focus set's group (or the set alone): its block loaded
    /// into the sliders, then one dispatch over the members that are on
    /// the mesh, through the same multi-set fan-out as a manual Bake.
    fn bake_group(
        &mut self,
        device: &umber_gpu::WgpuDevice,
        queue: &umber_gpu::WgpuQueue,
        mesh: &umber_mesh::MeshData,
        mesh_path: Option<&Path>,
    ) {
        if self.is_baking() {
            return;
        }
        let Some(focus) = self.settings_focus.clone() else {
            return;
        };
        if let Some(block) = self.sync.settings_for(&focus).cloned() {
            self.apply_settings(&block);
        }
        let on_mesh = Self::set_names_for(mesh, mesh_path);
        let sets: Vec<String> = self
            .sync
            .bake_sets(&focus)
            .into_iter()
            .filter(|s| on_mesh.contains(s))
            .collect();
        if sets.is_empty() {
            return;
        }
        let present = self.mesh_tiles.get(mesh).to_vec();
        let selected = self.tiles.resolve(&present);
        let plan = plan_bake(&self.selected_maps(), &present, &selected);
        let (skew_tiles, skew_skipped) = self.skew_tiles(&present, &selected);
        self.bake_jobs(
            device,
            queue,
            &mut BakeDispatch {
                mesh,
                plan,
                skew_tiles,
                skew_skipped,
                sets,
                transfer: None,
            },
        );
    }

    /// The tile selector's state (test hook: the UI's checkboxes drive
    /// the same `sync`/`set_selected` calls).
    #[cfg(test)]
    pub(crate) fn tiles_mut(&mut self) -> &mut TileSelection {
        &mut self.tiles
    }

    /// What a Bake click would run over a mesh whose present tiles are
    /// `present`: the checked maps × the selected tiles ([`plan_bake`]).
    pub fn bake_plan(&self, present: &[u16]) -> BakePlan {
        plan_bake(&self.selected_maps(), present, &self.tiles.resolve(present))
    }

    /// The tile-suffixed output path a multi-tile bake writes:
    /// `<dir>/<set>_<suffix>_<tile>.png` (the export driver's `_$udim`
    /// placement before the extension).
    pub fn tiled_output_path_for(
        &self,
        texture_set: &str,
        selection: BakeSelection,
        tile: u16,
    ) -> PathBuf {
        self.output_dir.join(format!(
            "{texture_set}_{}_{tile}.png",
            selection.output_suffix()
        ))
    }

    /// The output directory baked PNGs are written to.
    pub fn output_dir(&self) -> &Path {
        &self.output_dir
    }

    /// Retargets the output directory.
    pub fn set_output_dir(&mut self, dir: PathBuf) {
        self.output_dir = dir;
    }

    /// The square bake resolution in texels.
    pub fn resolution(&self) -> u32 {
        self.resolution
    }

    /// Whether `resolution` is one of [`SUPPORTED_RESOLUTIONS`].
    pub fn is_supported_resolution(resolution: u32) -> bool {
        SUPPORTED_RESOLUTIONS.contains(&resolution)
    }

    /// Sets the bake resolution; returns `false` (keeping the old value)
    /// for anything outside [`SUPPORTED_RESOLUTIONS`].
    pub fn set_resolution(&mut self, resolution: u32) -> bool {
        if Self::is_supported_resolution(resolution) {
            self.resolution = resolution;
            true
        } else {
            false
        }
    }

    /// The hemisphere ray count for the raycast bakers.
    pub fn rays(&self) -> u32 {
        self.rays
    }

    /// Sets the ray count, clamping to `MIN_RAYS..=MAX_RAYS`.
    pub fn set_rays(&mut self, rays: u32) {
        self.rays = rays.clamp(MIN_RAYS, MAX_RAYS);
    }

    /// The dilation post-pass width in texels (`0` = skip).
    pub fn dilation_iterations(&self) -> u32 {
        self.dilation_iterations
    }

    /// Sets the dilation width, clamping to `0..=MAX_DILATION_ITERATIONS`.
    pub fn set_dilation_iterations(&mut self, iterations: u32) {
        self.dilation_iterations = iterations.min(MAX_DILATION_ITERATIONS);
    }

    /// The margin fill strategy (default [`MarginType::Extend`]).
    pub fn margin(&self) -> MarginType {
        self.margin
    }

    /// Sets the margin fill strategy. Its width is the dilation width:
    /// with dilation `0` neither strategy pads anything.
    pub fn set_margin(&mut self, margin: MarginType) {
        self.margin = margin;
    }

    /// Enables or disables one map's checkbox.
    pub fn set_map_enabled(&mut self, selection: BakeSelection, enabled: bool) {
        if enabled {
            self.maps.insert(selection);
        } else {
            self.maps.remove(&selection);
        }
    }

    /// Whether one map's checkbox is on.
    pub fn is_map_enabled(&self, selection: BakeSelection) -> bool {
        self.maps.contains(&selection)
    }

    /// The currently-checked maps, in bake order.
    pub fn selected_maps(&self) -> Vec<BakeSelection> {
        BakeSelection::ALL
            .into_iter()
            .filter(|s| self.is_map_enabled(*s))
            .collect()
    }

    /// Whether at least one map is checked (the skew channel counts: a
    /// skew-only bake writes just the correction mask).
    pub fn any_selected(&self) -> bool {
        !self.maps.is_empty() || self.bake_skew
    }

    /// Whether the skew deviation channel bakes.
    pub fn skew_enabled(&self) -> bool {
        self.bake_skew
    }

    /// Enables or disables the skew channel's checkbox.
    pub fn set_skew_enabled(&mut self, enabled: bool) {
        self.bake_skew = enabled;
    }

    /// The skew edge-protection threshold in degrees.
    pub fn skew_threshold_deg(&self) -> f32 {
        self.skew_threshold_deg
    }

    /// Sets the skew threshold, clamping to
    /// `MIN_SKEW_THRESHOLD_DEG..=MAX_SKEW_THRESHOLD_DEG`.
    pub fn set_skew_threshold_deg(&mut self, threshold_deg: f32) {
        self.skew_threshold_deg =
            threshold_deg.clamp(MIN_SKEW_THRESHOLD_DEG, MAX_SKEW_THRESHOLD_DEG);
    }

    /// Whether auto-rebake fires on parameter change (§6:58).
    pub fn auto_rebake(&self) -> bool {
        self.auto_rebake
    }

    /// Enables or disables auto-rebake.
    pub fn set_auto_rebake(&mut self, enabled: bool) {
        self.auto_rebake = enabled;
    }

    /// Whether the cage wireframe overlay shows (the app shell syncs the
    /// viewport from this each frame).
    pub fn show_cage(&self) -> bool {
        self.show_cage
    }

    /// Shows or hides the cage overlay.
    pub fn set_show_cage(&mut self, on: bool) {
        self.show_cage = on;
    }

    /// The row the last log click jumped to, if any (highlighted in `show`).
    pub fn highlighted_setting(&self) -> Option<BakeSettingId> {
        self.highlighted_setting
    }

    /// The bake log (§6:59).
    pub fn bake_log(&self) -> &BakeLog {
        &self.log
    }

    /// The skew-map tiles a bake covers: `(baked, skipped)`. The
    /// whole-mesh path only rasterizes `[0, 1]` (tile 1001), so — like
    /// curvature/thickness/position in [`plan_bake`] — skew bakes for tile
    /// 1001 only and is reported skipped for every other selected tile.
    /// A skew file is never written under the wrong tile's name.
    pub fn skew_tiles(&self, present: &[u16], selected: &[u16]) -> (Vec<u16>, Vec<u16>) {
        if !self.bake_skew {
            return (Vec::new(), Vec::new());
        }
        let single = present.is_empty() || present == [FIRST_TILE];
        if single {
            return (vec![FIRST_TILE], Vec::new());
        }
        let mut baked = Vec::new();
        let mut skipped = Vec::new();
        for tile in selected {
            if *tile == FIRST_TILE {
                baked.push(*tile);
            } else {
                skipped.push(*tile);
            }
        }
        (baked, skipped)
    }

    /// The skew channel's output path: `<dir>/<set>_skew.png` (the
    /// `TextureSetName_map` convention with [`SKEW_SUFFIX`]).
    pub fn skew_output_path_for(&self, texture_set: &str) -> PathBuf {
        self.output_dir
            .join(format!("{texture_set}_{SKEW_SUFFIX}.png"))
    }

    /// The tile-suffixed skew output path: `<dir>/<set>_skew_<tile>.png`.
    pub fn skew_tiled_output_path_for(&self, texture_set: &str, tile: u16) -> PathBuf {
        self.output_dir
            .join(format!("{texture_set}_{SKEW_SUFFIX}_{tile}.png"))
    }

    /// The per-set checklist names for `mesh`: one row per material, or
    /// the single texture-set name when the mesh carries no materials
    /// (mirrors `umber_mesh::texture_set_name`'s fallback chain).
    pub fn set_names_for(mesh: &umber_mesh::MeshData, mesh_path: Option<&Path>) -> Vec<String> {
        if mesh.material_names.is_empty() {
            let fallback = PathBuf::from(FALLBACK_TEXTURE_SET);
            vec![umber_mesh::texture_set_name(
                mesh_path.unwrap_or(&fallback),
                mesh,
            )]
        } else {
            let mut names = mesh.material_names.clone();
            names.sort();
            names.dedup();
            names
        }
    }

    /// Syncs the per-set checklist from the mesh (new sets arrive enabled
    /// — Painter checks all sets by default; unchecked-away sets stay
    /// unchecked while present; vanished sets drop).
    pub fn sync_sets(&mut self, names: &[String]) {
        let mut next = Vec::with_capacity(names.len());
        for name in names {
            // Absent sets arrive ENABLED (Painter checks all sets by
            // default). `is_none_or` keeps the absent-arm `true` — an
            // `is_some_and` sweep here once flipped this default and
            // starved every auto-rebake fire (the 7-failure class).
            let enabled = self
                .sets
                .iter()
                .find(|s| &s.name == name)
                .is_none_or(|s| s.enabled);
            next.push(SetCheck {
                name: name.clone(),
                enabled,
            });
        }
        self.sets = next;
    }

    /// The checklist rows (test hook for the UI's checkboxes).
    pub fn sets(&self) -> &[SetCheck] {
        &self.sets
    }

    /// Enables or disables one set's checkbox; `false` for an unknown name.
    pub fn set_set_enabled(&mut self, name: &str, enabled: bool) -> bool {
        match self.sets.iter_mut().find(|s| s.name == name) {
            Some(row) => {
                row.enabled = enabled;
                true
            }
            None => false,
        }
    }

    /// The enabled sets' names (what manual + auto bakes cover).
    pub fn enabled_sets(&self) -> Vec<String> {
        self.sets
            .iter()
            .filter(|s| s.enabled)
            .map(|s| s.name.clone())
            .collect()
    }

    /// Checks every set and every map (the Bake-all button: one click
    /// from "nothing selected" to a full bake).
    pub fn bake_all_sets(&mut self) {
        for row in &mut self.sets {
            row.enabled = true;
        }
        self.maps = BakeSelection::ALL.into_iter().collect();
        self.bake_skew = true;
    }

    /// Diffs the sliders against the last consumed snapshot and marks the
    /// dirty maps + tiles (§6:58). Called once per frame from `show` (and
    /// directly by tests with manual `Instant`s). Slider drags re-arm the
    /// 500 ms debounce on every change, so a drag fires once, after it ends.
    pub fn sync_param_tracking(&mut self, now: Instant, selected_tiles: &[u16]) {
        let mut changed = Vec::new();
        if self.resolution != self.applied_resolution {
            changed.push(umber_bake::skew::BakeParam::Resolution);
            self.applied_resolution = self.resolution;
        }
        if self.rays != self.applied_rays {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_rays = self.rays;
        }
        // The occluder scope narrows what the rays SEE — the same dirty
        // class as a ray-length change (every AO-class output changes).
        if self.occluder_own_set != self.applied_occluder_own_set {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_occluder_own_set = self.occluder_own_set;
        }
        if self.dilation_iterations != self.applied_dilation {
            changed.push(umber_bake::skew::BakeParam::Dilation);
            self.applied_dilation = self.dilation_iterations;
        }
        // The margin type changes the same post-pass every map shares, so
        // it dirties exactly what a dilation change dirties.
        if self.margin != self.applied_margin {
            changed.push(umber_bake::skew::BakeParam::Dilation);
            self.applied_margin = self.margin;
        }
        if (self.skew_threshold_deg - self.applied_skew_threshold_deg).abs() > f32::EPSILON {
            changed.push(umber_bake::skew::BakeParam::SkewThreshold);
            self.applied_skew_threshold_deg = self.skew_threshold_deg;
        }
        if self.opacity_source != self.applied_opacity_source {
            changed.push(umber_bake::skew::BakeParam::RayLength); // Opacity (cavity) uses AO-style raycast
            self.applied_opacity_source = self.opacity_source;
        }
        if (self.opacity_strength - self.applied_opacity_strength).abs() > f32::EPSILON {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_opacity_strength = self.opacity_strength;
        }
        if self.opacity_invert != self.applied_opacity_invert {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_opacity_invert = self.opacity_invert;
        }
        if (self.ground_plane_size - self.applied_ground_plane_size).abs() > f32::EPSILON {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_ground_plane_size = self.ground_plane_size;
        }
        if (self.ground_plane_height_offset - self.applied_ground_plane_height_offset).abs()
            > f32::EPSILON
        {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_ground_plane_height_offset = self.ground_plane_height_offset;
        }
        if self.ground_plane_subdivs != self.applied_ground_plane_subdivs {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_ground_plane_subdivs = self.ground_plane_subdivs;
        }
        if self.ground_plane_maps_bitmask != self.applied_ground_plane_maps_bitmask {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_ground_plane_maps_bitmask = self.ground_plane_maps_bitmask;
        }
        if self.ground_plane_rays != self.applied_ground_plane_rays {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_ground_plane_rays = self.ground_plane_rays;
        }
        if (self.ground_plane_max_distance - self.applied_ground_plane_max_distance).abs()
            > f32::EPSILON
        {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_ground_plane_max_distance = self.ground_plane_max_distance;
        }
        if (self.ground_plane_bias - self.applied_ground_plane_bias).abs() > f32::EPSILON {
            changed.push(umber_bake::skew::BakeParam::RayLength);
            self.applied_ground_plane_bias = self.ground_plane_bias;
        }
        for param in changed {
            self.auto_state.mark_param_change(param, now);
            self.affected_tiles.mark_tiles(selected_tiles);
        }
    }

    /// The pending auto-rebake (§6:58): the affected maps ∩ checked maps
    /// (plus the skew tiles when the skew map is both dirty and checked),
    /// over the affected tiles ∩ selected tiles, for the enabled sets.
    /// `None` unless auto-rebake is on, the 500 ms window has elapsed, and
    /// something affected is still checked — the existing async queue
    /// absorbs the returned fire (one bake at a time: `None` while a job
    /// is in flight). Firing takes (clears) both dirty sets.
    pub fn poll_autorebake(
        &mut self,
        now: Instant,
        selected_tiles: &[u16],
    ) -> Option<AutoRebakeFire> {
        if !self.auto_rebake || self.is_baking() || !self.auto_state.rebake_due(now) {
            return None;
        }
        let dirty = self.auto_state.take_dirty()?;
        let affected_tiles = self.affected_tiles.take();
        let tiles: Vec<u16> = selected_tiles
            .iter()
            .copied()
            .filter(|t| affected_tiles.contains(t))
            .collect();
        let mut maps = Vec::new();
        for selection in BakeSelection::ALL {
            if self.is_map_enabled(selection) && dirty.contains(&bake_map_of(selection)) {
                maps.push(selection);
            }
        }
        let skew = self.bake_skew && dirty.contains(&umber_bake::BakeMap::Skew);
        let sets = self.enabled_sets();
        if (maps.is_empty() && !skew) || tiles.is_empty() || sets.is_empty() {
            return None;
        }
        Some(AutoRebakeFire {
            maps,
            skew,
            tiles,
            sets,
        })
    }

    /// Clicks a log row: highlights the responsible settings row (§6:59's
    /// jump-to-setting). Returns `false` for an unknown entry id.
    pub fn jump_to_setting(&mut self, entry_id: u64) -> bool {
        match self.log.entry(entry_id) {
            Some(entry) => {
                self.highlighted_setting = Some(entry.setting_hint());
                true
            }
            None => false,
        }
    }

    /// Prefixes the highlighted settings row with the jump marker (the
    /// `▶` glyph is hardcoded, like the history panel's `↺`/`↻`).
    pub fn row_label(&self, id: BakeSettingId, text: String) -> String {
        if self.highlighted_setting == Some(id) {
            format!("▶ {text}")
        } else {
            text
        }
    }

    /// Unix seconds now (bake-log timestamps; `0` when the clock is
    /// unavailable — never a panic).
    pub fn now_unix_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    /// Whether the Bake button is enabled: mesh + GPU present, at least
    /// one map checked, and no bake already in flight.
    pub fn can_bake(&self, mesh_loaded: bool, gpu_ready: bool) -> bool {
        mesh_loaded && gpu_ready && self.any_selected() && !self.is_baking()
    }

    /// Whether a bake job is running on its worker thread.
    pub fn is_baking(&self) -> bool {
        self.job.is_some()
    }

    /// How many bake jobs have landed (success or failure) since the
    /// panel was built. A control client reads it before `bake.run` and
    /// waits for it to grow (`job.status`), so a fast bake that finished
    /// between two polls is never missed and an old result never reads
    /// as the new one.
    pub fn completed_jobs(&self) -> u64 {
        self.completed_jobs
    }

    /// The Bake button's sync + gate for a caller that is not the drawn
    /// panel (`bake.run`, A2-4 tail): syncs the tile and set checklists
    /// from `mesh` exactly as [`Self::show`] does each frame, then names
    /// the first reason the button would be greyed, as an i18n key.
    pub fn prepare_bake(
        &mut self,
        mesh: &umber_mesh::MeshData,
        mesh_path: Option<&Path>,
    ) -> Result<(), &'static str> {
        self.tiles.sync(self.mesh_tiles.get(mesh));
        self.sync_sets(&Self::set_names_for(mesh, mesh_path));
        if self.is_baking() {
            return Err("action.unavailable-bake-running");
        }
        if !self.any_selected() {
            return Err("bakes.select-map");
        }
        if self.tiles.nothing_selected() {
            return Err("bakes.select-tile");
        }
        if !self.sets.is_empty() && self.enabled_sets().is_empty() {
            return Err("bakes.select-set");
        }
        Ok(())
    }

    /// `bake.run`: the Bake button with the panel's current settings —
    /// [`Self::prepare_bake`], then the same [`Self::bake_now`] the button
    /// calls (a background job; [`Self::poll_job`] lands it).
    pub fn bake_current(
        &mut self,
        device: &umber_gpu::WgpuDevice,
        queue: &umber_gpu::WgpuQueue,
        mesh: &umber_mesh::MeshData,
        mesh_path: Option<&Path>,
    ) -> Result<(), &'static str> {
        self.prepare_bake(mesh, mesh_path)?;
        self.bake_now(device, queue, mesh, mesh_path);
        Ok(())
    }

    /// Takes the shared no-mesh Open Mesh click exactly once.
    pub fn take_open_mesh_request(&mut self) -> bool {
        std::mem::take(&mut self.open_mesh_requested)
    }

    /// Drains a finished bake job into `status`/`last_records` (call once
    /// per frame). Returns whether a job is still in flight afterward —
    /// the caller keeps repainting while it is.
    pub fn poll_job(&mut self) -> bool {
        let Some(job) = &self.job else {
            return false;
        };
        let Some(outcome) = job.try_finish() else {
            return true;
        };
        let (skipped, skipped_skew) = self
            .job
            .take()
            .map(|job| (job.skipped, job.skipped_skew))
            .unwrap_or_default();
        self.apply_outcome(outcome, &skipped, &skipped_skew);
        self.job_history.push(self.last_failed);
        self.completed_jobs += 1;
        false
    }

    /// The output path for one map under the panel's output dir, via the
    /// [`umber_mesh::format_mesh_map`] convention
    /// (`<dir>/<set>_<suffix>.png`).
    pub fn output_path_for(&self, texture_set: &str, selection: BakeSelection) -> PathBuf {
        self.output_dir
            .join(format!("{texture_set}_{}.png", selection.output_suffix()))
    }

    /// The last bake's one-line summary (outputs + timings).
    pub fn status(&self) -> &str {
        &self.status
    }

    /// The last bake's per-map records.
    pub fn last_records(&self) -> &[BakeRecord] {
        &self.last_records
    }

    /// Whether the latest landed bake job failed (its outputs are none;
    /// [`Self::last_records`] still holds the last successful bake's).
    pub fn last_job_failed(&self) -> bool {
        self.last_failed
    }

    /// Takes every completed job's failure flag, oldest first. Each landing
    /// appears once even if another bake started before the shell drained it.
    pub fn take_job_history(&mut self) -> Vec<bool> {
        std::mem::take(&mut self.job_history)
    }

    /// Draws the panel: the settings / maps / sets [`umber_gui::ParamGroup`]
    /// sections (resolution picker, per-map checkboxes, rays / dilation /
    /// skew-threshold [`umber_gui::ValueField`]s, output-dir row), the Bake
    /// buttons (start a background job), the bake log group, and the status
    /// line.
    ///
    /// Gated: with no mesh (or no GPU) a reason line replaces the bake
    /// controls' effect — the Bake button is disabled either way, and
    /// while a bake is in flight.
    pub fn show(&mut self, ui: &mut egui::Ui, ctx: BakesContext<'_>) {
        self.poll_job();
        let mesh_loaded = ctx.mesh.is_some();
        let gpu_ready = ctx.gpu.is_some();
        if !mesh_loaded {
            self.open_mesh_requested |=
                crate::empty_state::no_mesh_action(ui, &tr("bakes.no-mesh"));
        } else if !gpu_ready {
            ui.label(tr("bakes.no-gpu"));
        }

        // Settings group: the resolution picker, the three numeric
        // fields (rays / dilation / skew threshold as `ValueField`s over
        // the same ranges the stock sliders used), the auto-rebake + cage
        // toggles, and the out-dir row.
        let settings_title = tr("bakes.settings-group");
        ParamGroup::new("bakes-settings", settings_title.as_str()).show(ui, |group| {
            // Resolution row (jump-highlightable via the marker prefix):
            // the shared preset combo, not a `ValueField` (see the module
            // docs). The row label carries the visible text, so the combo
            // itself takes an empty label.
            if self.highlighted_setting == Some(BakeSettingId::Resolution) {
                group.ui.horizontal(|ui| {
                    ui.label("▶");
                    let resolution = tr("bakes.resolution");
                    crate::size_presets::size_combo(
                        ui,
                        &resolution,
                        &resolution,
                        &mut self.resolution,
                    );
                });
            } else {
                let resolution_label = tr("bakes.resolution");
                group.row(resolution_label.as_str(), |ui| {
                    crate::size_presets::size_combo(
                        ui,
                        "",
                        &resolution_label,
                        &mut self.resolution,
                    );
                });
            }

            let rays_label = self.row_label(BakeSettingId::Rays, tr("bakes.rays"));
            group.row(rays_label.as_str(), |ui| {
                ui.add(
                    ValueField::new(&mut self.rays)
                        .context_menu(crate::i18n::prop_menu_labels())
                        .default_value(DEFAULT_RAYS)
                        .range(MIN_RAYS..=MAX_RAYS),
                );
            });
            let dilation_label = self.row_label(BakeSettingId::Dilation, tr("bakes.dilation"));
            group.row(dilation_label.as_str(), |ui| {
                ui.add(
                    ValueField::new(&mut self.dilation_iterations)
                        .context_menu(crate::i18n::prop_menu_labels())
                        .default_value(DEFAULT_DILATION_ITERATIONS)
                        .range(0..=MAX_DILATION_ITERATIONS),
                );
            });
            let margin_label = tr("bakes.margin");
            group.row(margin_label.as_str(), |ui| {
                margin_combo(ui, &mut self.margin);
            });
            let skew_label =
                self.row_label(BakeSettingId::SkewThreshold, tr("bakes.skew-threshold"));
            group.row(skew_label.as_str(), |ui| {
                ui.add(
                    ValueField::new(&mut self.skew_threshold_deg)
                        .context_menu(crate::i18n::prop_menu_labels())
                        .default_value(DEFAULT_SKEW_THRESHOLD_DEG)
                        .range(MIN_SKEW_THRESHOLD_DEG..=MAX_SKEW_THRESHOLD_DEG)
                        .step(0.5)
                        .decimals(1)
                        .unit("°"),
                );
            });

            // The occluder scope row (L5b): what the rays see — the whole
            // mesh (today's behavior) or the baked set's own triangles
            // (Marmoset's Ignore Groups). Applies to AO, thickness and
            // bent normals.
            let scope_label = self.row_label(BakeSettingId::OccluderScope, tr("bakes.occluder"));
            group.row(scope_label.as_str(), |ui| {
                let whole = tr("bakes.occluder-whole");
                let own = tr("bakes.occluder-own");
                let selected = if self.occluder_own_set { &own } else { &whole };
                egui::ComboBox::from_id_salt("bakes-occluder-scope")
                    .selected_text(selected.as_str())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.occluder_own_set, false, whole);
                        ui.selectable_value(&mut self.occluder_own_set, true, own);
                    });
            });

            // Opacity settings (D3): shown when Opacity map is checked.
            if self.is_map_enabled(BakeSelection::Opacity) {
                let source_label =
                    self.row_label(BakeSettingId::OpacitySource, tr("bakes.opacity-source"));
                group.row(source_label.as_str(), |ui| {
                    let cavity = tr("bakes.opacity-source-cavity");
                    let id_map = tr("bakes.opacity-source-id");
                    let manual = tr("bakes.opacity-source-manual");
                    let selected = match self.opacity_source {
                        OpacitySource::Cavity => &cavity,
                        OpacitySource::IdMap => &id_map,
                        OpacitySource::Manual => &manual,
                    };
                    egui::ComboBox::from_id_salt("bakes-opacity-source")
                        .selected_text(selected.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.opacity_source,
                                OpacitySource::Cavity,
                                cavity,
                            );
                            ui.selectable_value(
                                &mut self.opacity_source,
                                OpacitySource::IdMap,
                                id_map,
                            );
                            ui.selectable_value(
                                &mut self.opacity_source,
                                OpacitySource::Manual,
                                manual,
                            );
                        });
                });

                let strength_label = tr("bakes.opacity-strength");
                group.row(strength_label.as_str(), |ui| {
                    ui.add(
                        ValueField::new(&mut self.opacity_strength)
                            .context_menu(crate::i18n::prop_menu_labels())
                            .default_value(1.0)
                            .range(0.0..=1.0)
                            .step(0.01)
                            .decimals(2),
                    );
                });

                let invert_label = tr("bakes.opacity-invert");
                group.ui.checkbox(&mut self.opacity_invert, invert_label);
            }

            // IdMulti settings (D4): shown when IdMulti map is checked.
            if self.is_map_enabled(BakeSelection::IdMulti) {
                let sources_label =
                    self.row_label(BakeSettingId::IdSources, tr("bakes.id-sources"));
                group.row(sources_label.as_str(), |ui| {
                    ui.label(tr("bakes.id-sources"));
                    // Source list editor: add/remove/reorder sources (max 8).
                    egui::ScrollArea::vertical()
                        .max_height(200.0)
                        .show(ui, |ui| {
                            let mut remove_idx = None;
                            for (idx, src) in self.id_multi_sources.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    // Source type combo
                                    let source_label = match src.source {
                                        IdSource::Triangle => tr("bakes.id-source-triangle"),
                                        IdSource::Material => tr("bakes.id-source-material"),
                                        IdSource::IdMap => tr("bakes.id-source-id-map"),
                                        IdSource::Manual => tr("bakes.id-source-manual"),
                                    };
                                    egui::ComboBox::from_id_salt(("id-source-type", idx))
                                        .selected_text(source_label)
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut src.source,
                                                IdSource::Triangle,
                                                tr("bakes.id-source-triangle"),
                                            );
                                            ui.selectable_value(
                                                &mut src.source,
                                                IdSource::IdMap,
                                                tr("bakes.id-source-id-map"),
                                            );
                                            ui.selectable_value(
                                                &mut src.source,
                                                IdSource::Manual,
                                                tr("bakes.id-source-manual"),
                                            );
                                        });
                                    // Weight slider
                                    let weight_label = tr("bakes.id-source-weight");
                                    ui.add(
                                        ValueField::new(&mut src.weight)
                                            .context_menu(crate::i18n::prop_menu_labels())
                                            .default_value(1.0)
                                            .range(0.0..=1.0)
                                            .step(0.01)
                                            .decimals(2)
                                            .unit(weight_label.as_str()),
                                    );
                                    // Mask texture picker (optional)
                                    let mask_label = tr("bakes.id-source-mask");
                                    if ui
                                        .button(mask_label)
                                        .on_hover_text("Pick mask texture")
                                        .clicked()
                                    {
                                        if let Some(path) = rfd::FileDialog::new()
                                            // Masks are exact-value data. Keep the picker to the lossless
                                            // format the worker decodes; do not advertise JPG/EXR/TGA.
                                            .add_filter(tr("bakes.id-source-mask"), &["png"])
                                            .pick_file()
                                        {
                                            src.mask_path =
                                                Some(path.to_string_lossy().into_owned());
                                        }
                                    }
                                    if let Some(mask_path) = &src.mask_path {
                                        ui.label(mask_path);
                                    }
                                    // Color picker for Manual source
                                    if src.source == IdSource::Manual {
                                        let mut color = [
                                            src.color[0] as f32 / 255.0,
                                            src.color[1] as f32 / 255.0,
                                            src.color[2] as f32 / 255.0,
                                        ];
                                        if ui.color_edit_button_rgb(&mut color).changed() {
                                            src.color = [
                                                (color[0] * 255.0).round() as u8,
                                                (color[1] * 255.0).round() as u8,
                                                (color[2] * 255.0).round() as u8,
                                            ];
                                        }
                                    }
                                    // Remove button
                                    let remove = ui.button("✕");
                                    remove.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::WidgetType::Button,
                                            true,
                                            tr("bakes.id-source-remove"),
                                        )
                                    });
                                    if remove.clicked() {
                                        remove_idx = Some(idx);
                                    }
                                });
                            }
                            if let Some(idx) = remove_idx {
                                self.id_multi_sources.remove(idx);
                            }
                            // Add source button (max 8)
                            if self.id_multi_sources.len() < 8 {
                                if ui.button(tr("button.add")).clicked() {
                                    self.id_multi_sources.push(IdSourceParams::default());
                                }
                            } else {
                                ui.label(tr("bakes.id-max-sources"));
                            }
                        });
                });

                // Blend mode combo
                let blend_label = self.row_label(
                    BakeSettingId::IdSourceWeights, // reusing for blend mode row
                    tr("bakes.id-blend-mode"),
                );
                group.row(blend_label.as_str(), |ui| {
                    let additive = tr("bakes.id-blend-mode-additive");
                    let max = tr("bakes.id-blend-mode-max");
                    let replace = tr("bakes.id-blend-mode-replace");
                    let selected = match self.id_multi_blend_mode {
                        IdBlendMode::Additive => &additive,
                        IdBlendMode::Max => &max,
                        IdBlendMode::Replace => &replace,
                    };
                    egui::ComboBox::from_id_salt("id-multi-blend-mode")
                        .selected_text(selected.as_str())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.id_multi_blend_mode,
                                IdBlendMode::Additive,
                                additive,
                            );
                            ui.selectable_value(
                                &mut self.id_multi_blend_mode,
                                IdBlendMode::Max,
                                max,
                            );
                            ui.selectable_value(
                                &mut self.id_multi_blend_mode,
                                IdBlendMode::Replace,
                                replace,
                            );
                        });
                });
            }

            // Ground plane settings (D5): shown when GroundPlane map is checked.
            if self.is_map_enabled(BakeSelection::GroundPlane) {
                let size_label = self.row_label(
                    BakeSettingId::GroundPlaneSize,
                    tr("bakes.ground-plane-size"),
                );
                group.row(size_label.as_str(), |ui| {
                    ui.add(
                        ValueField::new(&mut self.ground_plane_size)
                            .context_menu(crate::i18n::prop_menu_labels())
                            .default_value(10.0)
                            .range(0.1..=100.0)
                            .step(0.1)
                            .decimals(1),
                    );
                });
                let height_label = self.row_label(
                    BakeSettingId::GroundPlaneHeight,
                    tr("bakes.ground-plane-height"),
                );
                group.row(height_label.as_str(), |ui| {
                    ui.add(
                        ValueField::new(&mut self.ground_plane_height_offset)
                            .context_menu(crate::i18n::prop_menu_labels())
                            .default_value(0.1)
                            .range(0.0..=10.0)
                            .step(0.01)
                            .decimals(2),
                    );
                });
                let subdivs_label = self.row_label(
                    BakeSettingId::GroundPlaneSubdivs,
                    tr("bakes.ground-plane-subdivs"),
                );
                group.row(subdivs_label.as_str(), |ui| {
                    ui.add(
                        ValueField::new(&mut self.ground_plane_subdivs)
                            .context_menu(crate::i18n::prop_menu_labels())
                            .default_value(32)
                            .range(1..=128)
                            .step(1.0),
                    );
                });
                let maps_label = self.row_label(
                    BakeSettingId::GroundPlaneMaps,
                    tr("bakes.ground-plane-maps"),
                );
                group.row(maps_label.as_str(), |ui| {
                    ui.horizontal(|ui| {
                        let mut ao_on = (self.ground_plane_maps_bitmask & 1) != 0;
                        if ui
                            .checkbox(&mut ao_on, tr("bakes.ground-plane-map-ao"))
                            .changed()
                        {
                            if ao_on {
                                self.ground_plane_maps_bitmask |= 1;
                            } else {
                                self.ground_plane_maps_bitmask &= !1;
                            }
                        }
                        let mut height_on = (self.ground_plane_maps_bitmask & 2) != 0;
                        if ui
                            .checkbox(&mut height_on, tr("bakes.ground-plane-map-height"))
                            .changed()
                        {
                            if height_on {
                                self.ground_plane_maps_bitmask |= 2;
                            } else {
                                self.ground_plane_maps_bitmask &= !2;
                            }
                        }
                        let mut id_on = (self.ground_plane_maps_bitmask & 4) != 0;
                        if ui
                            .checkbox(&mut id_on, tr("bakes.ground-plane-map-id"))
                            .changed()
                        {
                            if id_on {
                                self.ground_plane_maps_bitmask |= 4;
                            } else {
                                self.ground_plane_maps_bitmask &= !4;
                            }
                        }
                    });
                });
            }

            group
                .ui
                .checkbox(&mut self.auto_rebake, tr("bakes.auto-rebake"));
            let cage_label = self.row_label(BakeSettingId::Cage, tr("bakes.show-cage"));
            group.ui.checkbox(&mut self.show_cage, cage_label);

            group.ui.horizontal(|ui| {
                let dir = self.output_dir.display().to_string();
                ui.label(tr_args("common.out-dir", [("dir", FluentValue::from(dir))]));
                if ui.button(tr("button.choose")).clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.output_dir = dir;
                    }
                }
            });
        });

        // Maps group: the per-map checklist (§6:59) + the paintable skew
        // channel (§6:57) + the UDIM tile selector (coverage is maps ×
        // tiles, so the selector lives here rather than in its own group).
        let maps_title = tr("bakes.maps-group");
        ParamGroup::new("bakes-maps", maps_title.as_str()).show(ui, |group| {
            for selection in BakeSelection::ALL {
                let mut on = self.maps.contains(&selection);
                if group.ui.checkbox(&mut on, selection.label()).changed() {
                    self.set_map_enabled(selection, on);
                }
            }
            group.ui.checkbox(&mut self.bake_skew, tr("bakes.map-skew"));

            if let Some(mesh) = ctx.mesh {
                self.tiles.sync(self.mesh_tiles.get(mesh));
            }
            let ui: &mut egui::Ui = &mut *group.ui;
            self.tiles.show(ui);
        });

        // Sets group: the per-set checklist (§6:59), synced from the mesh
        // each frame (like the tile selector above).
        if let Some(mesh) = ctx.mesh {
            self.sync_sets(&Self::set_names_for(mesh, ctx.mesh_path));
        }
        let sets_title = tr("bakes.sets");
        ParamGroup::new("bakes-sets", sets_title.as_str()).show(ui, |group| {
            for row in &mut self.sets {
                group.ui.checkbox(&mut row.enabled, &row.name);
            }
        });

        // Sync group (R-D1): which set the sliders edit, copy/paste of its
        // block onto the checked sets, and linked groups.
        let bake_group = self.show_sync_group(ui, mesh_loaded, gpu_ready);
        if bake_group {
            if let (Some(gpu), Some(mesh)) = (ctx.gpu, ctx.mesh) {
                self.bake_group(&gpu.device, &gpu.queue, mesh, ctx.mesh_path);
            }
        }

        if !self.any_selected() {
            ui.label(tr("bakes.select-map"));
        }
        if self.tiles.nothing_selected() {
            ui.label(tr("bakes.select-tile"));
        }
        let sets_ok = self.sets.is_empty() || !self.enabled_sets().is_empty();
        if !sets_ok {
            ui.label(tr("bakes.select-set"));
        }
        // High-poly group (C2-29): the transfer source, cage and maps, with
        // its own Bake button (a transfer bakes normal + height FROM the
        // high mesh; the checklist above bakes from the low one).
        let high_title = tr("bakes.high-group");
        let mut bake_high = false;
        ParamGroup::new("bakes-high", high_title.as_str()).show(ui, |group| {
            group.ui.horizontal(|ui| {
                let name = self
                    .high
                    .mesh
                    .as_ref()
                    .and_then(|(p, _)| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| tr("bakes.high-none"));
                ui.label(name);
                if ui.button(tr("button.choose")).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter(
                            tr("shell.filter-meshes"),
                            &crate::empty_state::MESH_EXTENSIONS,
                        )
                        .pick_file()
                    {
                        self.high.load(&path);
                    }
                }
            });
            if let Some(err) = &self.high.error {
                group
                    .ui
                    .colored_label(group.ui.visuals().error_fg_color, err.clone());
            }
            for (label, value) in [
                (tr("bakes.cage-front"), &mut self.high.front),
                (tr("bakes.cage-back"), &mut self.high.back),
            ] {
                group.row(label.as_str(), |ui| {
                    ui.add(
                        ValueField::new(value)
                            .context_menu(crate::i18n::prop_menu_labels())
                            .default_value(DEFAULT_CAGE_DISTANCE)
                            .range(0.0..=MAX_CAGE_DISTANCE)
                            .step(0.01)
                            .decimals(3),
                    );
                });
            }
            group
                .ui
                .checkbox(&mut self.high.auto_cage, tr("bakes.auto-cage"))
                .on_hover_text(tr("bakes.auto-cage-hint"));
            group.row(tr("bakes.cage-method").as_str(), |ui| {
                let combo = egui::ComboBox::from_id_salt("bakes-cage-method")
                    .selected_text(match self.high.cage_method {
                        umber_mesh::CageMethod::Inflate => tr("bakes.cage-method-inflate"),
                        umber_mesh::CageMethod::Shrinkwrap => tr("bakes.cage-method-shrinkwrap"),
                        umber_mesh::CageMethod::Manual => tr("bakes.cage-method-manual"),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.high.cage_method,
                            umber_mesh::CageMethod::Inflate,
                            tr("bakes.cage-method-inflate"),
                        );
                        ui.selectable_value(
                            &mut self.high.cage_method,
                            umber_mesh::CageMethod::Shrinkwrap,
                            tr("bakes.cage-method-shrinkwrap"),
                        );
                        ui.selectable_value(
                            &mut self.high.cage_method,
                            umber_mesh::CageMethod::Manual,
                            tr("bakes.cage-method-manual"),
                        );
                    });
                combo.response.on_hover_text(tr("bakes.cage-method-hint"));
            });
            group
                .ui
                .checkbox(&mut self.high.normal, tr("bakes.transfer-normal"));
            group
                .ui
                .checkbox(&mut self.high.height, tr("bakes.transfer-height"));
            let ready = mesh_loaded
                && gpu_ready
                && !self.is_baking()
                && self.high.mesh.is_some()
                && !self.high.maps().is_empty();
            bake_high = group
                .ui
                .add_enabled(ready, egui::Button::new(tr("bakes.bake-from-high")))
                .clicked();
        });
        if bake_high {
            if let (Some(gpu), Some(mesh)) = (ctx.gpu, ctx.mesh) {
                self.bake_from_high(&gpu.device, &gpu.queue, mesh, ctx.mesh_path);
            }
        }

        let enabled =
            self.can_bake(mesh_loaded, gpu_ready) && !self.tiles.nothing_selected() && sets_ok;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(enabled, egui::Button::new(tr("button.bake")))
                .clicked()
            {
                if let (Some(gpu), Some(mesh)) = (ctx.gpu, ctx.mesh) {
                    self.bake_now(&gpu.device, &gpu.queue, mesh, ctx.mesh_path);
                }
            }
            if ui
                .add_enabled(enabled, egui::Button::new(tr("bakes.bake-all")))
                .clicked()
            {
                self.bake_all_sets();
                if let (Some(gpu), Some(mesh)) = (ctx.gpu, ctx.mesh) {
                    self.bake_now(&gpu.device, &gpu.queue, mesh, ctx.mesh_path);
                }
            }
        });

        // Param tracking + auto-rebake (§6:58): diff the sliders, then fire
        // through the same async queue when the debounce elapsed. Runs
        // after the controls above so this frame's checkbox state applies.
        if let Some(mesh) = ctx.mesh {
            let present = self.mesh_tiles.get(mesh).to_vec();
            let selected = self.tiles.resolve(&present);
            self.sync_param_tracking(Instant::now(), &selected);
            if let (Some(gpu), true) = (ctx.gpu, self.auto_rebake) {
                let now = Instant::now();
                if let Some(fire) = self.poll_autorebake(now, &selected) {
                    self.bake_filtered(&gpu.device, &gpu.queue, mesh, ctx.mesh_path, &fire);
                }
            }
        }

        // Bake log (§6:59): one row per baked map; a click jumps to the
        // responsible settings row (highlighted above). Collapsed by
        // default, like the old `ui.collapsing`.
        let log_title = tr("bakes.log");
        ParamGroup::new("bakes-log", log_title.as_str())
            .default_open(false)
            .show(ui, |group| {
                let ui: &mut egui::Ui = &mut *group.ui;
                if self.log.is_empty() {
                    ui.label(tr("bakes.log-empty"));
                } else {
                    let rows: Vec<(u64, String)> = self
                        .log
                        .entries()
                        .iter()
                        .map(|e| (e.id, e.summary()))
                        .collect();
                    for (id, summary) in rows {
                        if ui.selectable_label(false, &summary).clicked() {
                            self.jump_to_setting(id);
                        }
                    }
                }
            });

        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if self.is_baking() {
                ui.spinner();
            }
            ui.label(self.status.clone());
        });
    }

    /// Draws the sync group (R-D1); returns whether "Bake group" was
    /// clicked. Commits the sliders to the focus set first, so this
    /// frame's edits land before any action reads them.
    fn show_sync_group(&mut self, ui: &mut egui::Ui, mesh_loaded: bool, gpu_ready: bool) -> bool {
        self.commit_focus_settings();
        let names: Vec<String> = self.sets.iter().map(|s| s.name.clone()).collect();
        if let Some(focus) = &self.settings_focus {
            if !names.is_empty() && !names.contains(focus) {
                self.set_settings_focus(None);
            }
        }
        let label_for = |sync: &BakeSync, set: &str| match sync.group_of(set) {
            Some(group) => tr_args(
                "bakes.group-member",
                [
                    ("set", FluentValue::from(set.to_owned())),
                    ("group", FluentValue::from(group.name.clone())),
                ],
            ),
            None => set.to_owned(),
        };
        let mut bake_group = false;
        let title = tr("bakes.sync-group");
        ParamGroup::new("bakes-sync", title.as_str()).show(ui, |group| {
            let mut choice = self.settings_focus.clone();
            let shown = match &choice {
                Some(set) => label_for(&self.sync, set),
                None => tr("bakes.sync-target-panel"),
            };
            let target_label = tr("bakes.sync-target");
            group.row(target_label.as_str(), |ui| {
                egui::ComboBox::from_id_salt("bakes-sync-target")
                    .selected_text(shown)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut choice, None, tr("bakes.sync-target-panel"));
                        for name in &names {
                            let label = label_for(&self.sync, name);
                            ui.selectable_value(&mut choice, Some(name.clone()), label);
                        }
                    });
            });
            if choice != self.settings_focus {
                self.set_settings_focus(choice);
            }
            let checked = self.enabled_sets();
            let focus_linked = self
                .settings_focus
                .as_deref()
                .is_some_and(|f| self.sync.group_of(f).is_some());
            group.ui.horizontal_wrapped(|ui| {
                if ui.button(tr("bakes.copy-settings")).clicked() {
                    self.copy_settings();
                    let source = self
                        .settings_focus
                        .clone()
                        .unwrap_or_else(|| tr("bakes.sync-target-panel"));
                    self.sync_note = Some(tr_args(
                        "bakes.copied",
                        [("set", FluentValue::from(source))],
                    ));
                }
                let can_paste = self.sync.clipboard().is_some() && !checked.is_empty();
                if ui
                    .add_enabled(can_paste, egui::Button::new(tr("bakes.paste-settings")))
                    .clicked()
                {
                    self.sync_note = Some(match self.paste_settings(&checked) {
                        Ok(count) => tr_args("bakes.pasted", [("count", FluentValue::from(count))]),
                        Err(err) => err.message(),
                    });
                }
                if ui
                    .add_enabled(checked.len() >= 2, egui::Button::new(tr("bakes.link-sets")))
                    .clicked()
                {
                    self.sync_note = Some(match self.link_sets(&checked) {
                        Ok(name) => tr_args(
                            "bakes.linked",
                            [
                                ("count", FluentValue::from(checked.len())),
                                ("group", FluentValue::from(name)),
                            ],
                        ),
                        Err(err) => err.message(),
                    });
                }
                if ui
                    .add_enabled(focus_linked, egui::Button::new(tr("bakes.unlink")))
                    .clicked()
                {
                    if let Some(set) = self.settings_focus.clone() {
                        self.sync_note = Some(match self.unlink_set(&set) {
                            Ok(()) => tr_args("bakes.unlinked", [("set", FluentValue::from(set))]),
                            Err(err) => err.message(),
                        });
                    }
                }
                let can_bake_group = focus_linked
                    && self.can_bake(mesh_loaded, gpu_ready)
                    && !self.tiles.nothing_selected();
                bake_group = ui
                    .add_enabled(can_bake_group, egui::Button::new(tr("bakes.bake-group")))
                    .clicked();
            });
            if let Some(note) = &self.sync_note {
                group.ui.label(note.clone());
            }
        });
        bake_group
    }

    /// Starts every checked bake over the selected tiles as a background
    /// job ([`BakeJobHandle`]); [`Self::poll_job`] records the outcome in
    /// `status`/`last_records` when it lands (never propagates: the panel
    /// reports failures as a status line, not a crash). A no-op while a
    /// bake is already in flight.
    fn bake_now(
        &mut self,
        device: &umber_gpu::WgpuDevice,
        queue: &umber_gpu::WgpuQueue,
        mesh: &umber_mesh::MeshData,
        mesh_path: Option<&Path>,
    ) {
        if self.is_baking() {
            return;
        }
        let present = self.mesh_tiles.get(mesh).to_vec();
        let selected = self.tiles.resolve(&present);
        let plan = plan_bake(&self.selected_maps(), &present, &selected);
        let (skew_tiles, skew_skipped) = self.skew_tiles(&present, &selected);
        let sets = self.sets_for_bake(mesh, mesh_path);
        self.bake_jobs(
            device,
            queue,
            &mut BakeDispatch {
                mesh,
                plan,
                skew_tiles,
                skew_skipped,
                sets,
                transfer: None,
            },
        );
    }

    /// Bakes the High-poly group's maps (normal and/or height) from the
    /// picked HIGH mesh onto `mesh`'s UVs (C2-29), through the same worker,
    /// naming, margin and log as a low-only bake. Whole mesh only (tile
    /// 1001 naming), like every non-AO map. A no-op without a HIGH mesh or
    /// with no transfer map checked.
    fn bake_from_high(
        &mut self,
        device: &umber_gpu::WgpuDevice,
        queue: &umber_gpu::WgpuQueue,
        mesh: &umber_mesh::MeshData,
        mesh_path: Option<&Path>,
    ) {
        if self.is_baking() {
            return;
        }
        let maps = self.high.maps();
        let Some((_, high)) = self.high.mesh.clone() else {
            return;
        };
        if maps.is_empty() {
            return;
        }
        let plan = plan_bake(&maps, &[], &[FIRST_TILE]);
        let sets = self.sets_for_bake(mesh, mesh_path);
        let (front, back) = (self.high.front, self.high.back);

        // Generate cage if auto_cage is enabled.
        let cage = if self.high.auto_cage {
            let generated =
                umber_mesh::Cage::from_high_low(&high, mesh, self.high.cage_method, front, back);
            self.last_cage = Some(generated.clone());
            Some(generated)
        } else {
            self.last_cage = None;
            None
        };

        self.bake_jobs(
            device,
            queue,
            &mut BakeDispatch {
                mesh,
                plan,
                skew_tiles: Vec::new(),
                skew_skipped: Vec::new(),
                sets,
                transfer: Some((
                    TransferSource {
                        high: high.clone(),
                        front,
                        back,
                        cage: cage.clone(),
                    },
                    cage,
                )),
            },
        );
    }

    /// The newest baked tangent normal's path (the Export dialog's normal
    /// source, C2-29). Tile 1001 only: the whole-mesh bake.
    pub fn baked_normal(&self) -> Option<&Path> {
        self.baked_normal.as_deref()
    }

    /// The newest tile-1001 file for a generator's `map_name` (C2-10):
    /// `AO`, `curvature`, `thickness`, `position`, `normal`, `world_normal`,
    /// `id`, `bent_normal`, `height` (case-insensitive). `None` = never
    /// baked this session, or an unknown name.
    pub fn latest_map(&self, map_name: &str) -> Option<&Path> {
        let selection = match map_name.to_ascii_lowercase().as_str() {
            "ao" | "ambient_occlusion" => BakeSelection::Ao,
            "curvature" => BakeSelection::Curvature,
            "thickness" => BakeSelection::Thickness,
            "position" => BakeSelection::Position,
            "normal" | "normal_base" => BakeSelection::Normal,
            "world_normal" | "world_space_normal" => BakeSelection::WorldNormal,
            "id" => BakeSelection::Id,
            "bent_normal" => BakeSelection::BentNormal,
            "height" => BakeSelection::Height,
            _ => return None,
        };
        self.latest.get(&selection).map(PathBuf::as_path)
    }

    /// The High-poly group's state (tests and the shell read it).
    pub fn high_poly(&self) -> &HighPoly {
        &self.high
    }

    /// The last cage generated by auto-cage (for viewport overlay).
    pub fn last_cage(&self) -> Option<&umber_mesh::Cage> {
        self.last_cage.as_ref()
    }

    /// Mutable High-poly state (tests drive the pick without a dialog).
    pub fn high_poly_mut(&mut self) -> &mut HighPoly {
        &mut self.high
    }

    /// The sets one bake writes: the enabled checklist sets, or the
    /// mesh's single set when the checklist never synced (the pre-§6
    /// single-set path, byte-identical to before).
    fn sets_for_bake(&self, mesh: &umber_mesh::MeshData, mesh_path: Option<&Path>) -> Vec<String> {
        if self.sets.is_empty() {
            return Self::set_names_for(mesh, mesh_path);
        }
        self.enabled_sets()
    }

    /// Starts a filtered bake (the auto-rebake fire path): only `fire`'s
    /// maps over its tiles for its sets. A no-op while a bake is already
    /// in flight (the pending dirty set was already taken — the next
    /// frame's tracking re-marks what is still stale).
    fn bake_filtered(
        &mut self,
        device: &umber_gpu::WgpuDevice,
        queue: &umber_gpu::WgpuQueue,
        mesh: &umber_mesh::MeshData,
        mesh_path: Option<&Path>,
        fire: &AutoRebakeFire,
    ) {
        if self.is_baking() {
            return;
        }
        let present = self.mesh_tiles.get(mesh).to_vec();
        let plan = plan_bake(&fire.maps, &present, &fire.tiles);
        let (skew_tiles, skew_skipped) = if fire.skew {
            self.skew_tiles(&present, &fire.tiles)
        } else {
            (Vec::new(), Vec::new())
        };
        // The auto fire resolves its own sets (already checklist-filtered);
        // fall back to the mesh's single set when the checklist is empty.
        let fallback = PathBuf::from(FALLBACK_TEXTURE_SET);
        let single_set = umber_mesh::texture_set_name(mesh_path.unwrap_or(&fallback), mesh);
        let sets = if fire.sets.is_empty() {
            vec![single_set]
        } else {
            fire.sets.clone()
        };
        // Naming follows the plan (tiled iff the MESH is multi-tile —
        // plan_bake derives it from `present`, not from the fire's tile
        // subset — so a single-tile auto fire keeps the tiled names).
        self.bake_jobs(
            device,
            queue,
            &mut BakeDispatch {
                mesh,
                plan,
                skew_tiles,
                skew_skipped,
                sets,
                transfer: None,
            },
        );
    }

    /// Whether one planned (set × tile) job has any raster geometry.
    /// Unmapped meshes keep the historical whole-mesh behavior; a mapped
    /// set whose submesh owns no triangle in the job's tile must SKIP the
    /// job instead of failing the whole bake with an empty position map.
    fn raster_job_has_geometry(raster: Option<&umber_mesh::MeshData>, job: &BakeJob) -> bool {
        match raster {
            None => true,
            Some(mesh) => !umber_mesh::triangles_for_tile(mesh, job.tile).is_empty(),
        }
    }

    /// Resolves output paths per set and spawns the worker: one job per
    /// (set × planned job) plus one skew file per (set × skew tile). The
    /// per-set fan-out writes the shared bake under each enabled set's
    /// name (per-material masked bakes are the named follow-up — v1
    /// establishes the checklist + naming, not the masking).
    fn bake_jobs(
        &mut self,
        device: &umber_gpu::WgpuDevice,
        queue: &umber_gpu::WgpuQueue,
        dispatch: &mut BakeDispatch<'_>,
    ) {
        // No field re-binds: `dispatch` is `&BakeDispatch`, so `dispatch.x`
        // is already the borrowed field — re-binding with `&` made `&&Vec`s.
        let mut jobs = Vec::new();
        let mut skew_jobs = Vec::new();
        // Per-set masked bakes §3: the raster mesh per enabled set. A
        // mesh with the triangle→material map bakes each set from its
        // OWN submesh (the whole-mesh `None` keeps today's byte-for-byte
        // behavior — the v1 no-regression contract). The set→slot
        // resolution mirrors `set_names_for`'s material_names source;
        // the sort there is display-only, `material_names` order is the
        // map's index space.
        let set_raster_meshes: Vec<Option<umber_mesh::MeshData>> = dispatch
            .sets
            .iter()
            .map(|set| {
                if dispatch.mesh.triangle_materials.is_empty() {
                    None
                } else {
                    dispatch
                        .mesh
                        .material_names
                        .iter()
                        .position(|name| name == set)
                        .map(|slot| dispatch.mesh.submesh_for_material(slot))
                }
            })
            .collect();
        for (set_index, set) in dispatch.sets.iter().enumerate() {
            for job in &dispatch.plan.jobs {
                let path = if dispatch.plan.tiled {
                    self.tiled_output_path_for(set, job.selection, job.tile)
                } else {
                    self.output_path_for(set, job.selection)
                };
                let raster = set_raster_meshes[set_index].as_ref();
                if !Self::raster_job_has_geometry(raster, job) {
                    // A two-material UDIM prop normally has Body on one tile
                    // and Hilt on another. Baking every enabled set over every
                    // selected tile must not turn the empty cross pairs into
                    // a failed "mesh has no triangles to rasterize" bake.
                    log::info!("bake skip: set {set} has no triangles in tile {}", job.tile);
                    continue;
                }
                jobs.push((*job, path, set.clone(), raster.cloned()));
            }
            for tile in &dispatch.skew_tiles {
                let path = if dispatch.plan.tiled {
                    self.skew_tiled_output_path_for(set, *tile)
                } else {
                    self.skew_output_path_for(set)
                };
                skew_jobs.push((*tile, path, set.clone()));
            }
        }
        let count = jobs.len() + skew_jobs.len();
        let skipped = dispatch.plan.skipped.clone();
        let transfer = std::mem::take(&mut dispatch.transfer);
        let special = SpecialBakeParams {
            ground_plane: umber_bake::ground_plane::GroundPlaneParams {
                desc: umber_mesh::GroundPlaneDesc {
                    size: self.ground_plane_size,
                    height_offset: self.ground_plane_height_offset,
                    subdivisions: self.ground_plane_subdivs,
                },
                maps_bitmask: self.ground_plane_maps_bitmask,
                rays: self.ground_plane_rays,
                max_distance: self.ground_plane_max_distance,
                bias: self.ground_plane_bias,
            },
            opacity: umber_bake::opacity::OpacityParams {
                source: match self.opacity_source {
                    OpacitySource::Cavity => umber_bake::opacity::OpacitySource::Cavity,
                    OpacitySource::IdMap => umber_bake::opacity::OpacitySource::IdMap,
                    OpacitySource::Manual => umber_bake::opacity::OpacitySource::Manual,
                },
                strength: self.opacity_strength,
                invert: self.opacity_invert,
                rays: self.rays,
                ..umber_bake::opacity::OpacityParams::new()
            },
            id_multi: umber_bake::IdMultiParams {
                sources: self.id_multi_sources.clone(),
                blend_mode: self.id_multi_blend_mode,
                width: self.resolution,
                height: self.resolution,
            },
            tiled: dispatch.plan.tiled,
        };
        let request = BakeRequest {
            device: device.clone(),
            queue: queue.clone(),
            mesh: dispatch.mesh.clone(),
            size: self.resolution,
            rays: self.rays,
            occluder_own_set: self.occluder_own_set,
            dilation_iterations: self.dilation_iterations,
            margin: self.margin,
            skew_threshold_deg: self.skew_threshold_deg,
            jobs,
            skew_jobs,
            transfer: transfer.map(|(src, cage)| {
                let cage_clone = cage.clone();
                (
                    TransferSource {
                        high: src.high,
                        front: src.front,
                        back: src.back,
                        cage: cage_clone,
                    },
                    cage,
                )
            }),
            special,
        };
        #[cfg(test)]
        {
            self.last_request_scope = Some((request.occluder_own_set, request.size, request.rays));
        }
        self.start_job(count, skipped, dispatch.skew_skipped.clone(), move || {
            run_bake(request)
        });
    }

    /// Spawns `work` as the panel's bake job and shows the in-flight
    /// status; returns `false` (and does nothing) when a job is already
    /// running. `bake_now`'s only path onto a worker — the plumbing tests
    /// drive it directly with GPU-free closures.
    fn start_job<F>(
        &mut self,
        job_count: usize,
        skipped: Vec<(u16, BakeSelection)>,
        skipped_skew: Vec<u16>,
        work: F,
    ) -> bool
    where
        F: FnOnce() -> BakeOutcome + Send + 'static,
    {
        if self.is_baking() {
            return false;
        }
        match BakeJobHandle::spawn(skipped, skipped_skew, work) {
            Ok(job) => {
                self.status = tr_args("status.baking", [("count", FluentValue::from(job_count))]);
                self.job = Some(job);
                true
            }
            Err(err) => {
                log::error!("bake worker failed to start: {err}");
                let args = [("error", FluentValue::from(err.to_string()))];
                self.status = tr_args("bakes.worker-failed", args);
                self.toast = Some((umber_gui::NoticeLevel::Error, self.status.clone()));
                false
            }
        }
    }

    /// Records a finished job's outcome in `status`/`last_records` — the
    /// same status lines the synchronous Bake wrote — plus one bake-log
    /// entry per written map (§6:59).
    fn apply_outcome(
        &mut self,
        outcome: BakeOutcome,
        skipped: &[(u16, BakeSelection)],
        skipped_skew: &[u16],
    ) {
        match outcome {
            Ok(records) => {
                let total: u128 = records.iter().map(|r| r.elapsed_ms).sum();
                let parts: Vec<String> = records
                    .iter()
                    .map(|r| {
                        let name = r
                            .path
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_else(|| r.path.display().to_string());
                        format!("{name} ({} ms)", r.elapsed_ms)
                    })
                    .collect();
                let args = [
                    ("count", FluentValue::from(records.len())),
                    ("ms", FluentValue::from(total.to_string())),
                    ("files", FluentValue::from(parts.join(", "))),
                ];
                let mut status = tr_args("bakes.done", args);
                if let Some(note) = skipped_note(skipped) {
                    status.push_str(&format!(" — {note}"));
                }
                if let Some(note) = skipped_skew_note(skipped_skew) {
                    status.push_str(&format!(" — {note}"));
                }
                self.status = status;
                let now = Self::now_unix_secs();
                for record in &records {
                    self.log.push(
                        now,
                        record.set.clone(),
                        record.selection,
                        record.tile,
                        record.elapsed_ms,
                        record.skew_clamped,
                    );
                }
                if let Some(normal) = records
                    .iter()
                    .rev()
                    .find(|r| r.selection == Some(BakeSelection::Normal) && r.tile == FIRST_TILE)
                {
                    self.baked_normal = Some(normal.path.clone());
                }
                for r in records.iter().filter(|r| r.tile == FIRST_TILE) {
                    if let Some(selection) = r.selection {
                        self.latest.insert(selection, r.path.clone());
                    }
                }
                self.last_records = records;
                self.last_failed = false;
            }
            Err(err) => {
                log::error!("bake failed: {err:#}");
                let args = [("error", FluentValue::from(format!("{err:#}")))];
                self.status = tr_args("bakes.failed", args);
                self.toast = Some((umber_gui::NoticeLevel::Error, self.status.clone()));
                self.last_failed = true;
            }
        }
    }
}

/// The bake driver (runs on the job's worker thread): one mesh-fed bake
/// per planned job ([`plan_bake`]), each followed by the dilation
/// post-pass, written as PNG to the job's pre-resolved path (the mesh-map
/// convention, tile-suffixed when the plan is tiled). `Result`-typed so
/// failures carry context instead of unwrapping; the first failure ends
/// the bake (maps already written stay on disk, as before).
///
/// Skew (§6:57) rides along: skew jobs emit first (v1: the flat CPU-model
/// map — zero measured deviation — per the module docs; the GPU
/// `SKEW_BAKE_SHADER` wiring replaces this emission without touching the
/// guard), and the AO arm — the skew-guarded baker — runs the
/// edge-protection guard over its dilated bytes under this run's skew map
/// for the same tile (no skew bytes for the tile = uncovered guard = no
/// clamp, never a misaligned guard). The clamped count lands in the
/// record (the bake log's warnings column).
/// The margin for a RASTER map's fill (per-set masked bakes §3):
/// whole-mesh rasters share the whole-mesh seam graph (today's
/// cache); a set's submesh builds its own seam graph — same shape as
/// the AO tile cache (`tile_seams`), keyed by the mesh identity so a
/// multi-set bake does not rebuild per job. The seam graph follows the
/// mesh the map was RASTERIZED from (the existing margin contract).
fn raster_margin(
    pad: &Padding,
    whole_seams: &mut Option<Option<umber_mesh::seam::SeamGraph>>,
    set_seams: &mut HashMap<*const umber_mesh::MeshData, Option<umber_mesh::seam::SeamGraph>>,
    raster_source: &umber_mesh::MeshData,
    raster_is_submesh: bool,
    whole_mesh: &umber_mesh::MeshData,
    raw: Vec<u8>,
) -> anyhow::Result<Vec<u8>> {
    if !raster_is_submesh {
        let seams = whole_seams.get_or_insert_with(|| pad.seams(whole_mesh));
        return Ok(pad.fill(whole_mesh, seams.as_ref(), raw)?);
    }
    let seams = set_seams
        .entry(raster_source as *const _)
        .or_insert_with(|| pad.seams(raster_source));
    Ok(pad.fill(raster_source, seams.as_ref(), raw)?)
}

/// Output path for one GroundPlane result kind. The plane owns a separate
/// namespace from the source mesh: its AO/height/ID must never overwrite
/// the ordinary mesh maps selected in the same run.
fn special_output_path(
    base: &Path,
    set: &str,
    tile: u16,
    kind: umber_mesh::MeshMapKind,
    tiled: bool,
) -> PathBuf {
    let suffix = format!("ground_plane_{}", kind.suffix());
    let dir = base.parent().unwrap_or_else(|| Path::new(""));
    if tiled {
        dir.join(format!("{set}_{suffix}_{tile}.png"))
    } else {
        dir.join(format!("{set}_{suffix}.png"))
    }
}

/// Upload one RGBA8 image as a sampled texture. The returned owner must
/// outlive every view passed into the bake.
fn rgba_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    width: u32,
    height: u32,
    bytes: &[u8],
) -> wgpu::Texture {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    texture
}

fn run_bake(request: BakeRequest) -> BakeOutcome {
    use anyhow::Context as _;

    let BakeRequest {
        device,
        queue,
        mesh,
        size,
        rays,
        occluder_own_set,
        dilation_iterations,
        margin,
        skew_threshold_deg,
        jobs,
        skew_jobs,
        transfer,
        special,
    } = request;
    let (device, queue, mesh) = (&device, &queue, &mesh);
    // The occluder scope row (L5b): `true` = the baked set's own RASTER
    // submesh occludes (Marmoset's Ignore Groups); `false` = the whole
    // mesh, today's behavior byte for byte. Resolved inline at each
    // `_with_occluder` call site (the submesh is the job's own; the
    // closure shape mixes the two borrows' lifetimes).
    let dilate = umber_bake::DilateParams::new(dilation_iterations);
    let pad = Padding {
        margin,
        iterations: dilation_iterations,
        size,
    };
    // Adjacent Faces' seam graphs, built at most once per bake: the
    // whole mesh's for whole-mesh jobs, and per tile for the AO tile
    // jobs (those bake a filtered, UV-rebased mesh, and the margin reads
    // the mesh the map was rasterized from).
    let mut whole_seams: Option<Option<umber_mesh::seam::SeamGraph>> = None;
    let mut set_seams: HashMap<*const umber_mesh::MeshData, Option<umber_mesh::seam::SeamGraph>> =
        HashMap::new();
    let mut tile_seams: HashMap<
        (u16, bool),
        (umber_mesh::MeshData, Option<umber_mesh::seam::SeamGraph>),
    > = HashMap::new();
    let mut records = Vec::new();
    let mut skew_by_tile: HashMap<u16, Vec<u8>> = HashMap::new();

    for (tile, path, set) in skew_jobs {
        let started = Instant::now();
        let texels = (size as usize) * (size as usize);
        // V1 flat emission (see this function's doc comment).
        let baked = umber_bake::skew::skew_map_from_deviations(
            &vec![0.0f32; texels],
            &vec![true; texels],
            size,
            size,
        );
        let combined = crate::bake_sources::combine_skew_with_paint(&baked, None);
        umber_export::png::write_png(
            &path,
            size,
            size,
            &combined,
            umber_export::png::Transfer::Srgb,
        )
        .with_context(|| format!("writing {}", path.display()))?;
        skew_by_tile.insert(tile, combined);
        records.push(BakeRecord {
            selection: None,
            set,
            tile,
            path,
            elapsed_ms: started.elapsed().as_millis(),
            skew_clamped: 0,
        });
    }

    for (job, path, set, raster_mesh) in jobs {
        let selection = job.selection;
        let started = Instant::now();
        // Per-set masked bakes §3: RASTER maps read the set's submesh
        // when the mesh carries the map (the raster mesh drives UV
        // coverage); RAY maps (AO/thickness/bent) raster the set's
        // SUBMESH against the WHOLE-mesh occluder — rays cross
        // materials, coverage is the set's. Transfer keeps the whole
        // mesh entirely (its rays come from the high-poly group).
        let raster_mesh = raster_mesh.as_ref();
        let raster_source = raster_mesh.unwrap_or(mesh);
        let raster_is_submesh = raster_mesh.is_some();
        // `plan_bake` routes only AO to `BakeSource::Tile`; every
        // other map's job is a whole-mesh bake.
        let mut skew_clamped = 0usize;

        if selection == BakeSelection::Opacity {
            let id_bytes = if special.opacity.source == umber_bake::opacity::OpacitySource::IdMap {
                Some(
                    umber_bake::id::bake_id_mesh(
                        device,
                        queue,
                        raster_source,
                        &umber_bake::IdBakeParams {
                            flavor: umber_bake::IdFlavor::Triangle,
                            width: size,
                            height: size,
                        },
                    )
                    .context("opacity ID-map bake")?,
                )
            } else {
                None
            };
            let opacity_occluder = if occluder_own_set {
                raster_source
            } else {
                mesh
            };
            let raw = umber_bake::opacity::bake_opacity_mesh_with_occluder(
                device,
                queue,
                raster_source,
                opacity_occluder,
                &special.opacity,
                size,
                size,
                id_bytes.as_deref(),
            )
            .context("opacity bake")?;
            let filled = raster_margin(
                &pad,
                &mut whole_seams,
                &mut set_seams,
                raster_source,
                raster_is_submesh,
                mesh,
                raw,
            )
            .context("opacity margin")?;
            let bytes =
                umber_bake::dilation::dilate_map(device, queue, &filled, size, size, &dilate)
                    .context("opacity dilation")?;
            // IDs, weights, and opacity strengths are data, not display colour.
            umber_export::png::write_png(
                &path,
                size,
                size,
                &bytes,
                umber_export::png::Transfer::Linear,
            )
            .with_context(|| format!("writing {}", path.display()))?;
            records.push(BakeRecord {
                selection: Some(selection),
                set,
                tile: job.tile,
                path,
                elapsed_ms: started.elapsed().as_millis(),
                skew_clamped,
            });
            continue;
        }

        if selection == BakeSelection::IdMulti {
            let id_map_texture = if special
                .id_multi
                .sources
                .iter()
                .any(|src| src.source == umber_bake::IdSource::IdMap)
            {
                let bytes = umber_bake::id::bake_id_mesh(
                    device,
                    queue,
                    raster_source,
                    &umber_bake::IdBakeParams {
                        flavor: umber_bake::IdFlavor::Triangle,
                        width: size,
                        height: size,
                    },
                )
                .context("IdMulti ID-map bake")?;
                Some(rgba_texture(
                    device,
                    queue,
                    "umber_bake_id_multi_id_map",
                    size,
                    size,
                    &bytes,
                ))
            } else {
                None
            };
            let id_map_view = id_map_texture
                .as_ref()
                .map(|texture| texture.create_view(&wgpu::TextureViewDescriptor::default()));

            // Materialize every configured mask at the bake resolution;
            // absent masks remain unbound and keep their source indices.
            let mut mask_textures = Vec::new();
            for src in &special.id_multi.sources {
                if let Some(mask_path) = &src.mask_path {
                    let (width, height, bytes) =
                        umber_export::png::read_png_rgba8(std::path::Path::new(mask_path))
                            .with_context(|| format!("reading IdMulti mask {mask_path}"))?;
                    if width != size || height != size {
                        anyhow::bail!(
                            "IdMulti mask {mask_path} is {width}x{height}, expected {size}x{size}"
                        );
                    }
                    mask_textures.push(rgba_texture(
                        device,
                        queue,
                        "umber_bake_id_multi_mask",
                        size,
                        size,
                        &bytes,
                    ));
                }
            }
            let mut mask_iter = mask_textures.iter();
            let mask_views: Vec<_> = special
                .id_multi
                .sources
                .iter()
                .map(|src| {
                    src.mask_path.as_ref().map(|_| {
                        mask_iter
                            .next()
                            .expect("one texture per configured mask")
                            .create_view(&wgpu::TextureViewDescriptor::default())
                    })
                })
                .collect();
            let mask_refs: Vec<_> = mask_views.iter().map(|view| view.as_ref()).collect();
            let raw = umber_bake::id::bake_id_multi_mesh(
                device,
                queue,
                raster_source,
                &special.id_multi,
                id_map_view.as_ref(),
                &mask_refs,
            )
            .context("IdMulti bake")?;
            let filled = raster_margin(
                &pad,
                &mut whole_seams,
                &mut set_seams,
                raster_source,
                raster_is_submesh,
                mesh,
                raw,
            )
            .context("IdMulti margin")?;
            let bytes =
                umber_bake::dilation::dilate_map(device, queue, &filled, size, size, &dilate)
                    .context("IdMulti dilation")?;
            // IDs, weights, and opacity strengths are data, not display colour.
            umber_export::png::write_png(
                &path,
                size,
                size,
                &bytes,
                umber_export::png::Transfer::Linear,
            )
            .with_context(|| format!("writing {}", path.display()))?;
            records.push(BakeRecord {
                selection: Some(selection),
                set,
                tile: job.tile,
                path,
                elapsed_ms: started.elapsed().as_millis(),
                skew_clamped,
            });
            continue;
        }

        if selection == BakeSelection::GroundPlane {
            let ground_occluder = if occluder_own_set {
                raster_source
            } else {
                mesh
            };
            let outputs = umber_bake::ground_plane::bake_ground_plane_mesh(
                device,
                queue,
                ground_occluder,
                &special.ground_plane,
                size,
                size,
            )
            .context("ground plane bake")?;
            let plane_mesh = umber_mesh::generate_ground_plane(&special.ground_plane.desc)
                .context("ground plane margin mesh")?;
            for (kind, raw) in [
                (umber_mesh::MeshMapKind::AmbientOcclusion, outputs.ao),
                (umber_mesh::MeshMapKind::Height, outputs.height),
                (umber_mesh::MeshMapKind::Id, outputs.id),
            ] {
                let Some(raw) = raw else { continue };
                let out_path = special_output_path(&path, &set, job.tile, kind, special.tiled);
                let filled = raster_margin(
                    &pad,
                    &mut whole_seams,
                    &mut set_seams,
                    &plane_mesh,
                    true,
                    &plane_mesh,
                    raw,
                )
                .with_context(|| format!("GroundPlane {kind:?} margin"))?;
                let bytes =
                    umber_bake::dilation::dilate_map(device, queue, &filled, size, size, &dilate)
                        .with_context(|| format!("GroundPlane {kind:?} dilation"))?;
                umber_export::png::write_png(
                    &out_path,
                    size,
                    size,
                    &bytes,
                    umber_export::png::Transfer::Linear,
                )
                .with_context(|| format!("writing {}", out_path.display()))?;
                records.push(BakeRecord {
                    selection: Some(selection),
                    set: set.clone(),
                    tile: job.tile,
                    path: out_path,
                    elapsed_ms: started.elapsed().as_millis(),
                    skew_clamped,
                });
            }
            continue;
        }

        let bytes: Vec<u8> = match (selection, transfer.as_ref()) {
            // C2-29: a transfer bake's maps come from the HIGH mesh, the
            // same entry point and params as `umber-cli bake-transfer`.
            (BakeSelection::Normal | BakeSelection::Height, Some((src, _cage))) => {
                let map = if selection == BakeSelection::Height {
                    umber_bake::TransferMap::Height
                } else {
                    umber_bake::TransferMap::TangentNormal
                };
                // Rays start AT the cage (`front_offset = front`): the ray
                // runs inward from `surface + n * offset`, so with offset 0
                // HIGH detail outside the LOW surface sits behind the
                // origin and is never hit (the cage-front distance would do
                // nothing).
                let params =
                    umber_bake::TransferParams::new(src.front, src.back, src.front, size, size)
                        .with_map(map);
                let raw = umber_bake::bake_transfer_mesh(
                    device,
                    queue,
                    mesh,
                    &src.high,
                    &params,
                    src.cage.as_ref(),
                )
                .with_context(|| format!("{selection:?} transfer"))?;
                let seams = whole_seams.get_or_insert_with(|| pad.seams(mesh));
                let filled = pad
                    .fill(mesh, seams.as_ref(), raw)
                    .with_context(|| format!("{selection:?} transfer margin"))?;
                umber_bake::dilation::dilate_map(device, queue, &filled, size, size, &dilate)
                    .with_context(|| format!("{selection:?} transfer dilation"))?
            }
            (BakeSelection::Height, None) => {
                anyhow::bail!("height bakes only from a high-poly mesh")
            }
            (selection, _) => match selection {
                BakeSelection::Ao => {
                    // Shared with the Export dialog (`bake_sources::bake_ao`)
                    // — this panel dilates afterward; the export path uses
                    // the raw bake directly (see `bake_sources` docs).
                    let raw = match (job.source, raster_is_submesh) {
                        // Per-set masked bakes §3, the ray half: a mapped
                        // set rasters its own submesh (tile-filtered for
                        // tile jobs) against the occluder the SCOPE row
                        // picks (L5b: whole-mesh by default, the set's
                        // own triangles when OwnSet) — rays cross
                        // materials, coverage is the set's.
                        (BakeSource::WholeMesh, true) => {
                            crate::bake_sources::bake_ao_with_occluder(
                                device,
                                queue,
                                raster_source,
                                if occluder_own_set {
                                    raster_source
                                } else {
                                    mesh
                                },
                                size,
                                rays,
                            )?
                        }
                        (BakeSource::WholeMesh, false) => {
                            crate::bake_sources::bake_ao(device, queue, mesh, size, rays)?
                        }
                        (BakeSource::Tile, true) => {
                            crate::bake_sources::bake_ao_tile_with_occluder(
                                device,
                                queue,
                                raster_source,
                                if occluder_own_set {
                                    raster_source
                                } else {
                                    mesh
                                },
                                size,
                                rays,
                                job.tile,
                            )?
                        }
                        (BakeSource::Tile, false) => crate::bake_sources::bake_ao_tile(
                            device, queue, mesh, size, rays, job.tile,
                        )?,
                    };
                    let filled = match (job.source, raster_is_submesh) {
                        (BakeSource::WholeMesh, true) => raster_margin(
                            &pad,
                            &mut whole_seams,
                            &mut set_seams,
                            raster_source,
                            true,
                            mesh,
                            raw,
                        ),
                        (BakeSource::WholeMesh, false) => {
                            let seams = whole_seams.get_or_insert_with(|| pad.seams(mesh));
                            pad.fill(mesh, seams.as_ref(), raw)
                                .map_err(anyhow::Error::from)
                        }
                        (BakeSource::Tile, true) => {
                            let (tile_mesh, seams) =
                                tile_seams.entry((job.tile, true)).or_insert_with(|| {
                                    let tile_mesh = umber_bake::ao::filter_mesh_for_tile(
                                        raster_source,
                                        job.tile,
                                    );
                                    let seams = pad.seams(&tile_mesh);
                                    (tile_mesh, seams)
                                });
                            pad.fill(tile_mesh, seams.as_ref(), raw)
                                .map_err(anyhow::Error::from)
                        }
                        (BakeSource::Tile, false) => {
                            let (tile_mesh, seams) =
                                tile_seams.entry((job.tile, false)).or_insert_with(|| {
                                    let tile_mesh =
                                        umber_bake::ao::filter_mesh_for_tile(mesh, job.tile);
                                    let seams = pad.seams(&tile_mesh);
                                    (tile_mesh, seams)
                                });
                            pad.fill(tile_mesh, seams.as_ref(), raw)
                                .map_err(anyhow::Error::from)
                        }
                    }
                    .context("ao margin")?;
                    let mut dilated = umber_bake::dilation::dilate_map(
                        device, queue, &filled, size, size, &dilate,
                    )
                    .context("ao dilation")?;
                    // Edge protection (§6:57): the guard in the bake pass,
                    // over the DILATED bytes (the guard sees what ships).
                    if let Some(skew) = skew_by_tile.get(&job.tile) {
                        skew_clamped = crate::bake_sources::apply_skew_edge_protection(
                            &mut dilated,
                            skew,
                            skew_threshold_deg,
                        );
                    }
                    dilated
                }
                BakeSelection::Curvature => {
                    let raw = umber_bake::curvature::bake_curvature_mesh(
                        device,
                        queue,
                        raster_source,
                        size,
                        size,
                        &umber_bake::CurvatureParams::default(),
                    )
                    .context("curvature bake")?;
                    let filled = raster_margin(
                        &pad,
                        &mut whole_seams,
                        &mut set_seams,
                        raster_source,
                        raster_is_submesh,
                        mesh,
                        raw,
                    )
                    .context("curvature margin")?;
                    umber_bake::dilation::dilate_map(device, queue, &filled, size, size, &dilate)
                        .context("curvature dilation")?
                }
                BakeSelection::Thickness => {
                    let params = umber_bake::ThicknessParams {
                        rays,
                        ..umber_bake::ThicknessParams::default()
                    };
                    // Per-set masked bakes §3, the ray half: a mapped set
                    // rasters its submesh against the occluder the SCOPE
                    // row picks (L5b).
                    let raw = if raster_is_submesh {
                        umber_bake::thickness::bake_thickness_mesh_with_occluder(
                            device,
                            queue,
                            raster_source,
                            if occluder_own_set {
                                raster_source
                            } else {
                                mesh
                            },
                            size,
                            size,
                            &params,
                        )
                    } else {
                        umber_bake::thickness::bake_thickness_mesh(
                            device, queue, mesh, size, size, &params,
                        )
                    }
                    .context("thickness bake")?;
                    let filled = if raster_is_submesh {
                        raster_margin(
                            &pad,
                            &mut whole_seams,
                            &mut set_seams,
                            raster_source,
                            true,
                            mesh,
                            raw,
                        )
                    } else {
                        let seams = whole_seams.get_or_insert_with(|| pad.seams(mesh));
                        pad.fill(mesh, seams.as_ref(), raw)
                            .map_err(anyhow::Error::from)
                    }
                    .context("thickness margin")?;
                    umber_bake::dilation::dilate_map(device, queue, &filled, size, size, &dilate)
                        .context("thickness dilation")?
                }
                BakeSelection::Position => {
                    let params = umber_bake::position::PositionMapParams {
                        width: size,
                        height: size,
                    };
                    let f32map = umber_bake::position::bake_position_map(
                        device,
                        queue,
                        raster_source,
                        &params,
                    )
                    .context("position bake")?;
                    let raw = encode_position_rgba8(&f32map);
                    let filled = raster_margin(
                        &pad,
                        &mut whole_seams,
                        &mut set_seams,
                        raster_source,
                        raster_is_submesh,
                        mesh,
                        raw,
                    )
                    .context("position margin")?;
                    umber_bake::dilation::dilate_map(device, queue, &filled, size, size, &dilate)
                        .context("position dilation")?
                }
                other => {
                    // C2-29: the four maps the panel did not bake before, the
                    // same bakers and encodings `umber-cli bake-all` uses.
                    // Per-set masked bakes §3: Normal/WorldNormal/Id are
                    // RASTER maps and BentNormal is a RAY map — all four
                    // read the set's submesh; BentNormal's occluder stays
                    // the WHOLE mesh (the ray half of the split).
                    let mapped = raster_is_submesh
                        && matches!(
                            other,
                            BakeSelection::Normal
                                | BakeSelection::WorldNormal
                                | BakeSelection::Id
                                | BakeSelection::BentNormal
                        );
                    let raw = if mapped {
                        bake_extra_map(
                            device,
                            queue,
                            raster_source,
                            size,
                            rays,
                            other,
                            Some(if occluder_own_set {
                                raster_source
                            } else {
                                mesh
                            }),
                        )?
                    } else {
                        bake_extra_map(device, queue, mesh, size, rays, other, None)?
                    };
                    let filled = if mapped {
                        raster_margin(
                            &pad,
                            &mut whole_seams,
                            &mut set_seams,
                            raster_source,
                            raster_is_submesh,
                            mesh,
                            raw,
                        )
                        .with_context(|| format!("{other:?} margin"))?
                    } else {
                        let seams = whole_seams.get_or_insert_with(|| pad.seams(mesh));
                        pad.fill(mesh, seams.as_ref(), raw)
                            .with_context(|| format!("{other:?} margin"))?
                    };
                    umber_bake::dilation::dilate_map(device, queue, &filled, size, size, &dilate)
                        .with_context(|| format!("{other:?} dilation"))?
                }
            },
        };
        // Vectors are data: the sRGB curve would bend the directions.
        let transfer = if selection.is_vector() {
            umber_export::png::Transfer::Linear
        } else {
            umber_export::png::Transfer::Srgb
        };
        umber_export::png::write_png(&path, size, size, &bytes, transfer)
            .with_context(|| format!("writing {}", path.display()))?;
        records.push(BakeRecord {
            selection: Some(selection),
            set,
            tile: job.tile,
            path,
            elapsed_ms: started.elapsed().as_millis(),
            skew_clamped,
        });
    }
    Ok(records)
}

/// One whole-mesh bake for the maps C2-29 added (raw RGBA8, before the
/// margin + dilation post-pass). Normal, world normal, ID and bent normal
/// go through the same `umber_bake` entry points and encodings as
/// `umber-cli bake-all`, so a map baked here and one baked headless match.
fn bake_extra_map(
    device: &umber_gpu::WgpuDevice,
    queue: &umber_gpu::WgpuQueue,
    mesh: &umber_mesh::MeshData,
    size: u32,
    rays: u32,
    selection: BakeSelection,
    occluder: Option<&umber_mesh::MeshData>,
) -> anyhow::Result<Vec<u8>> {
    use anyhow::Context as _;
    Ok(match selection {
        BakeSelection::Normal => umber_bake::normal_map::bake_tangent_normal_mesh(
            device,
            queue,
            mesh,
            size,
            size,
            &umber_bake::normal_map::TangentNormalParams::default(),
        )
        .context("normal bake")?,
        BakeSelection::WorldNormal => {
            let params = umber_bake::position::PositionMapParams {
                width: size,
                height: size,
            };
            let f32map = umber_bake::position::bake_world_normal_map(device, queue, mesh, &params)
                .context("world normal bake")?;
            encode_unit_vectors_rgba8(&f32map)
        }
        BakeSelection::Id => umber_bake::id::bake_id_mesh(
            device,
            queue,
            mesh,
            &umber_bake::IdBakeParams {
                flavor: umber_bake::IdFlavor::Triangle,
                width: size,
                height: size,
            },
        )
        .context("id bake")?,
        BakeSelection::BentNormal => {
            let params = crate::bake_sources::ao_params_for(rays).with_bent_normals(true);
            // The ray half (per-set masked bakes §3): with an occluder, the
            // set's submesh rasters against it — rays cross materials.
            // `None` is today's single-mesh call, byte-identical.
            let baked = match occluder {
                Some(occluder) => umber_bake::ao::bake_ao_and_bent_mesh_with_occluder(
                    device, queue, mesh, occluder, size, size, &params,
                ),
                None => {
                    umber_bake::ao::bake_ao_and_bent_mesh(device, queue, mesh, size, size, &params)
                }
            };
            baked.context("bent normal bake")?.bent
        }
        other => anyhow::bail!("{other:?} is baked by its own arm"),
    })
}

/// World-space unit normals (RGBA32F, `w` = coverage) as RGBA8: each axis
/// `[-1, 1]` → `[0, 255]`, covered texels opaque, uncovered ones zero
/// (the `umber-cli` encoding).
pub fn encode_unit_vectors_rgba8(f32map: &[f32]) -> Vec<u8> {
    let mut out = vec![0u8; f32map.len()];
    for (texel, px) in f32map.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        if texel[3] > 0.5 {
            for axis in 0..3 {
                let v = (texel[axis] + 1.0) * 0.5;
                px[axis] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            px[3] = 255;
        }
    }
    out
}

/// The CPU half of the UV-padding post-pass: the margin strategy and its
/// width. [`run_bake`] runs [`Padding::fill`] and then the GPU dilation
/// (Extend) over the result — the same order as `umber-cli`'s `pad_map`:
/// adjacency FIRST, or Extend covers the seam strip and leaves Adjacent
/// Faces nothing to fill.
struct Padding {
    margin: MarginType,
    /// The margin width in texels (the dilation width).
    iterations: u32,
    /// Square map size in texels.
    size: u32,
}

impl Padding {
    /// The seam graph Adjacent Faces needs; `None` when it will not be
    /// used (Extend, or a zero-width margin), so Extend never builds it.
    fn seams(&self, mesh: &umber_mesh::MeshData) -> Option<umber_mesh::seam::SeamGraph> {
        (self.margin == MarginType::AdjacentFaces && self.iterations > 0)
            .then(|| umber_mesh::seam::build_seam_graph(mesh))
    }

    /// Fills the margin texels within `iterations` texels of a UV seam
    /// from the face across it ([`umber_bake::margin::adjacent_faces_margin`]).
    /// Without `seams` the map returns untouched, byte-identical — the
    /// pre-margin Extend path.
    fn fill(
        &self,
        mesh: &umber_mesh::MeshData,
        seams: Option<&umber_mesh::seam::SeamGraph>,
        raw: Vec<u8>,
    ) -> Result<Vec<u8>, umber_bake::margin::MarginError> {
        match seams {
            Some(graph) => umber_bake::margin::adjacent_faces_margin(
                &raw,
                self.size,
                self.size,
                mesh,
                graph,
                self.iterations,
            ),
            None => Ok(raw),
        }
    }
}

/// The catalog key naming a margin type in the combo.
fn margin_key(margin: MarginType) -> &'static str {
    match margin {
        MarginType::Extend => "bakes.margin-extend",
        MarginType::AdjacentFaces => "bakes.margin-adjacent",
    }
}

/// The Margin Type combo (Blender's two strategies).
fn margin_combo(ui: &mut egui::Ui, margin: &mut MarginType) {
    egui::ComboBox::from_id_salt("bakes_margin_combo")
        .selected_text(tr(margin_key(*margin)))
        .show_ui(ui, |ui| {
            for candidate in [MarginType::Extend, MarginType::AdjacentFaces] {
                ui.selectable_value(margin, candidate, tr(margin_key(candidate)));
            }
        })
        .response
        .on_hover_text(tr("bakes.margin-hint"));
}

impl Default for BakesPanel {
    fn default() -> Self {
        Self::new(PathBuf::from("bakes"))
    }
}

/// Re-encodes an f32 position map (rgba32f: xyz = world position,
/// w = coverage) to RGBA8: each axis normalized over the covered texels'
/// own bounds to 0..255, alpha carrying coverage. Same normalization
/// `umber-cli`'s `bake-all` uses, so panel and CLI outputs match.
///
/// Uncovered texels (and fully-uncovered maps) encode as zero bytes —
/// never NaN, never a divide-by-zero.
fn encode_position_rgba8(position_f32: &[f32]) -> Vec<u8> {
    let texels = position_f32.len() / 4;
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for t in 0..texels {
        if position_f32.get(t * 4 + 3).copied().unwrap_or(0.0) > 0.5 {
            for axis in 0..3 {
                let v = position_f32[t * 4 + axis];
                min[axis] = min[axis].min(v);
                max[axis] = max[axis].max(v);
            }
        }
    }
    let span = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    let mut out = vec![0u8; texels * 4];
    for t in 0..texels {
        if position_f32[t * 4 + 3] > 0.5 {
            for axis in 0..3 {
                let v = if span[axis] > f32::EPSILON {
                    (position_f32[t * 4 + axis] - min[axis]) / span[axis]
                } else {
                    0.5
                };
                out[t * 4 + axis] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            out[t * 4 + 3] = 255;
        }
    }
    out
}

#[cfg(test)]
mod tests {

    /// kittest (C2-28): the panel's map checkboxes are wired to the state
    /// the bake plan reads. Clicking "ID" (default off) adds it to the
    /// selection; clicking the normal's box (default on) removes it.
    #[test]
    fn clicking_a_map_checkbox_changes_what_bakes() {
        use egui_kittest::kittest::Queryable;
        crate::i18n::install(crate::i18n::I18n::builtin());
        let mut harness = egui_kittest::Harness::new_ui_state(
            |ui, p: &mut BakesPanel| {
                p.show(
                    ui,
                    BakesContext {
                        gpu: None,
                        mesh: None,
                        mesh_path: None,
                    },
                );
            },
            panel(),
        );
        harness.run();
        assert!(!harness.state().is_map_enabled(BakeSelection::Id));
        harness.get_by_label(&BakeSelection::Id.label()).click();
        harness.run();
        assert!(
            harness.state().is_map_enabled(BakeSelection::Id),
            "ID now bakes"
        );
        let normal = BakeSelection::Normal.label();
        assert!(harness.state().is_map_enabled(BakeSelection::Normal));
        harness.get_by_label(&normal).click();
        harness.run();
        assert!(
            !harness.state().is_map_enabled(BakeSelection::Normal),
            "normal now skipped"
        );
        let maps = harness.state().selected_maps();
        assert!(
            maps.contains(&BakeSelection::Id) && !maps.contains(&BakeSelection::Normal),
            "{maps:?}"
        );
    }

    #[test]
    fn unit_vectors_encode_like_the_cli() {
        let f = [0.0, 0.0, 1.0, 1.0, -1.0, 1.0, 0.0, 1.0, 0.3, 0.3, 0.3, 0.0];
        assert_eq!(
            encode_unit_vectors_rgba8(&f),
            vec![128, 128, 255, 255, 0, 255, 128, 255, 0, 0, 0, 0],
            "+Z up, -X/+Y, and an uncovered texel stays clear"
        );
    }

    #[test]
    fn vector_maps_are_written_linear_and_the_rest_srgb() {
        for selection in BakeSelection::ALL {
            let vector = matches!(
                selection,
                BakeSelection::Normal | BakeSelection::WorldNormal | BakeSelection::BentNormal
            );
            assert_eq!(selection.is_vector(), vector, "{selection:?}");
        }
        // Every DEFAULT_ON entry is in ALL, and the normal is on by default.
        assert!(BakeSelection::DEFAULT_ON
            .iter()
            .all(|s| BakeSelection::ALL.contains(s)));
        assert!(BakeSelection::DEFAULT_ON.contains(&BakeSelection::Normal));
    }

    #[test]
    fn high_poly_maps_and_a_bad_pick_keep_the_previous_mesh() {
        let mut high = HighPoly::default();
        assert_eq!(
            high.maps(),
            vec![BakeSelection::Normal, BakeSelection::Height]
        );
        high.height = false;
        assert_eq!(high.maps(), vec![BakeSelection::Normal]);
        high.normal = false;
        assert!(high.maps().is_empty());
        high.load(Path::new("/nonexistent/high.obj"));
        assert!(high.mesh.is_none());
        assert!(high.error.is_some(), "a failed pick reports");
        // Height is a vector-free data map but written Linear (data), named
        // `<set>_height.png`, and is not in the low-only checklist.
        assert!(BakeSelection::Height.is_vector());
        assert!(!BakeSelection::ALL.contains(&BakeSelection::Height));
        assert_eq!(BakeSelection::Height.mesh_map_kind().suffix(), "height");
    }

    #[test]
    fn bake_from_high_transfers_height_and_normal_from_the_high_mesh() {
        // GPU end to end: LOW = the flat +Z quad, HIGH = the same quad lifted
        // 0.05 OUTSIDE it (inside the 0.1 cage front). The transfer's height
        // is the hit distance along the inward ray over the cage span, so
        // outward detail reads BELOW the surface value (0.5 → 128 for a
        // symmetric cage): t = 0.05 of 0.2 → 64. The transferred normal is
        // "up" like the high plane's.
        let Some((device, queue)) = try_request_device() else {
            return;
        };
        let quad = |z: f32| umber_mesh::MeshData {
            positions: vec![
                [-1.0, -1.0, z],
                [1.0, -1.0, z],
                [1.0, 1.0, z],
                [-1.0, 1.0, z],
            ],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            indices: vec![0, 1, 2, 0, 2, 3],
            material_names: vec![],
            triangle_materials: Vec::new(),
        };
        let dir = std::env::temp_dir().join(format!("umber-high-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = BakesPanel::new(dir.clone());
        assert!(p.set_resolution(512));
        // No dilation: the post-pass is not what this pins, and on Windows'
        // WARP software adapter it doubled an already-slow bake.
        p.set_dilation_iterations(0);
        p.high_poly_mut().mesh = Some((dir.join("high.obj"), quad(0.05)));
        p.bake_from_high(&device, &queue, &quad(0.0), Some(Path::new("Quad.obj")));
        assert!(p.is_baking());
        // WARP (Windows CI) runs the brute-force transfer ~30x slower than
        // lavapipe: 60 s timed out there (run 38804748176).
        await_job_within(&mut p, 600);
        assert_eq!(p.last_records().len(), 2, "{}", p.status());
        // The written PNGs, decoded (RGBA8, 512²; the transfer writes
        // Linear, so the bytes are the baker's).
        let read = |name: &str| -> Vec<u8> {
            umber_export::png::read_png_rgba8(&dir.join(name))
                .unwrap_or_else(|e| panic!("{name}: {e} ({})", p.status()))
                .2
        };
        let centre = ((256 * 512) + 256) * 4;
        let height = read("Quad_height.png");
        let normal = read("Quad_normal_base.png");
        let h = &height[centre..centre + 4];
        assert_eq!(h[3], 255, "the outward high plane is hit: {h:?}");
        assert!(
            (60..=68).contains(&h[0]),
            "t 0.05 of a 0.2 span ≈ 64: {h:?}"
        );
        let n = &normal[centre..centre + 4];
        assert!(n[2] > 200, "transferred normal up: {n:?}");
        assert_eq!(p.bake_log().entries().len(), 2, "two log rows");
        // The export's normal source is now this transfer's normal.
        assert_eq!(
            p.baked_normal(),
            Some(dir.join("Quad_normal_base.png").as_path())
        );
        // ...and the generator lookup finds both by name (C2-10).
        assert_eq!(
            p.latest_map("height"),
            Some(dir.join("Quad_height.png").as_path())
        );
        assert_eq!(p.latest_map("Normal"), p.baked_normal());
        assert!(p.latest_map("AO").is_none(), "AO was not baked");
        assert!(p.latest_map("nonsense").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_four_new_maps_bake_on_the_gpu_and_cover_the_quad() {
        let Some((device, queue)) = try_request_device() else {
            return;
        };
        let quad = umber_mesh::MeshData {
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
        };
        let size = 64;
        for selection in [
            BakeSelection::Normal,
            BakeSelection::WorldNormal,
            BakeSelection::Id,
            BakeSelection::BentNormal,
        ] {
            let bytes = bake_extra_map(&device, &queue, &quad, size, 8, selection, None)
                .unwrap_or_else(|e| panic!("{selection:?}: {e:#}"));
            assert_eq!(bytes.len(), (size * size * 4) as usize, "{selection:?}");
            let covered = bytes.chunks_exact(4).filter(|px| px[3] > 0).count();
            assert!(
                covered > (size * size / 2) as usize,
                "{selection:?} covers the quad: {covered}"
            );
            // The centre texel of a flat +Z quad: the tangent normal is
            // "up" (B high), and the world normal is +Z (B = 255).
            let centre = ((size / 2) * size + size / 2) as usize * 4;
            let px = &bytes[centre..centre + 4];
            match selection {
                BakeSelection::Normal => assert!(px[2] > 200, "tangent normal up: {px:?}"),
                BakeSelection::WorldNormal => assert_eq!(px[2], 255, "world +Z: {px:?}"),
                _ => {}
            }
        }
        assert!(bake_extra_map(&device, &queue, &quad, size, 8, BakeSelection::Ao, None).is_err());
    }

    #[test]
    fn mapped_ray_maps_raster_the_submesh_but_occlude_cross_material() {
        // Per-set masked bakes §3, the ray half's load-bearing property: a
        // ground quad (material 0) with a floating slab (material 1)
        // hovering over half of it. The ground's AO — rasterized from its
        // OWN submesh — still darkens under the slab when the occluder is
        // the whole mesh (rays cross materials: the property a
        // submesh-only bake would lose), while a ground-only occluder
        // stays fully lit (the control). Coverage is identical in both
        // (the raster submesh is the same).
        let Some((device, queue)) = try_request_device() else {
            return;
        };
        let quad = |z: f32, y0: f32, y1: f32| umber_mesh::MeshData {
            positions: vec![[-1.0, y0, z], [1.0, y0, z], [1.0, y1, z], [-1.0, y1, z]],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            indices: vec![0, 1, 2, 0, 2, 3],
            material_names: vec![],
            triangle_materials: Vec::new(),
        };
        let ground = quad(0.0, 0.0, 2.0);
        let slab = quad(0.5, 0.0, 1.0);
        let whole = umber_mesh::MeshData {
            positions: [ground.positions.clone(), slab.positions.clone()].concat(),
            normals: [ground.normals.clone(), slab.normals.clone()].concat(),
            uvs: [ground.uvs.clone(), slab.uvs.clone()].concat(),
            // The slab's 4 verts re-index the ground's 4.
            indices: [ground.indices.clone(), vec![4, 5, 6, 4, 6, 7]].concat(),
            material_names: vec!["Ground".into(), "Slab".into()],
            // Ground's 2 triangles = material 0; the slab's = material 1.
            triangle_materials: vec![0, 0, 1, 1],
        };
        let ground_sub = whole.submesh_for_material(0);
        let size = 64;
        let with_slab = crate::bake_sources::bake_ao_with_occluder(
            &device,
            &queue,
            &ground_sub,
            &whole,
            size,
            16,
        )
        .unwrap_or_else(|e| panic!("with-slab bake: {e:#}"));
        let ground_only = crate::bake_sources::bake_ao_with_occluder(
            &device,
            &queue,
            &ground_sub,
            &ground_sub,
            size,
            16,
        )
        .unwrap_or_else(|e| panic!("ground-only bake: {e:#}"));
        let covered = |bytes: &[u8]| bytes.chunks_exact(4).filter(|px| px[3] > 0).count();
        assert_eq!(
            covered(&with_slab),
            covered(&ground_only),
            "same raster submesh"
        );
        let min_lit = |bytes: &[u8]| {
            bytes
                .chunks_exact(4)
                .filter(|px| px[3] > 0)
                .map(|px| px[0])
                .min()
                .expect("covered texels exist")
        };
        // The slab darkens the ground under it: something < fully lit.
        assert!(
            min_lit(&with_slab) < 255,
            "the whole-mesh occluder must darken under the slab (got {})",
            min_lit(&with_slab)
        );
        // The control: nothing above the ground's own submesh — fully lit.
        assert_eq!(
            min_lit(&ground_only),
            255,
            "the ground alone cannot occlude itself"
        );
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

    fn wait_for_bake(h: &mut egui_kittest::Harness<'_, BakesPanel>) {
        // WARP needs the same 600 s allowance as this file's other bake
        // tests. The old 6 s budget expired before the worker landed.
        for _ in 0..60_000 {
            let running = h.state_mut().poll_job();
            h.run();
            if !running {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("bake did not finish within the bounded poll window");
    }

    fn ground_ao_min_lit(panel: &BakesPanel) -> u8 {
        let record = panel
            .last_records()
            .iter()
            .find(|r| r.set == "Ground" && r.selection == Some(BakeSelection::Ao))
            .expect("the Ground AO record exists");
        let (_w, _h, bytes) = umber_export::png::read_png_rgba8(&record.path)
            .unwrap_or_else(|e| panic!("Ground AO PNG decode: {e}"));
        bytes
            .chunks_exact(4)
            .filter(|px| px[3] > 0)
            .map(|px| px[0])
            .min()
            .expect("covered AO texels exist")
    }

    #[test]
    fn no_mesh_offers_open_mesh_once() {
        let mut harness = egui_kittest::Harness::new_ui_state(
            |ui, p: &mut BakesPanel| {
                p.show(
                    ui,
                    BakesContext {
                        gpu: None,
                        mesh: None,
                        mesh_path: None,
                    },
                );
            },
            panel(),
        );
        crate::i18n::install(crate::i18n::I18n::builtin());
        harness.run();
        use egui_kittest::kittest::Queryable;
        harness.get_by_label(&tr("menu.open-mesh")).click();
        harness.run();
        assert!(harness.state_mut().take_open_mesh_request());
        assert!(!harness.state_mut().take_open_mesh_request());
    }

    #[test]
    fn occluder_scope_combo_drives_request_and_resolution() {
        use egui_kittest::kittest::Queryable;
        crate::i18n::install(crate::i18n::I18n::builtin());
        let gpu = try_request_gpu().expect("real GPU adapter required for the occluder kittest");
        let quad = |z: f32, y0: f32, y1: f32| umber_mesh::MeshData {
            positions: vec![[-1.0, y0, z], [1.0, y0, z], [1.0, y1, z], [-1.0, y1, z]],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            indices: vec![0, 1, 2, 0, 2, 3],
            material_names: vec![],
            triangle_materials: Vec::new(),
        };
        let ground = quad(0.0, 0.0, 2.0);
        let slab = quad(0.5, 0.0, 1.0);
        let mesh = umber_mesh::MeshData {
            positions: [ground.positions.clone(), slab.positions.clone()].concat(),
            normals: [ground.normals.clone(), slab.normals.clone()].concat(),
            uvs: [ground.uvs.clone(), slab.uvs.clone()].concat(),
            indices: [ground.indices.clone(), vec![4, 5, 6, 4, 6, 7]].concat(),
            material_names: vec!["Ground".into(), "Slab".into()],
            triangle_materials: vec![0, 0, 1, 1],
        };
        let mut panel = BakesPanel::new(
            std::env::temp_dir().join(format!("umber-occluder-kittest-{}", std::process::id())),
        );
        assert!(panel.set_resolution(DEFAULT_RESOLUTION));
        let mut h = egui_kittest::Harness::new_ui_state(
            |ui, p: &mut BakesPanel| {
                p.show(
                    ui,
                    BakesContext {
                        gpu: Some(&gpu),
                        mesh: Some(&mesh),
                        mesh_path: None,
                    },
                );
            },
            panel,
        );
        h.run();
        assert!(h.state_mut().set_set_enabled("Slab", false));

        // Whole mesh is the default. Select Baked set only through the
        // actual combo, then bake through the real worker and poll path.
        h.get_by_value(&tr("bakes.occluder-whole")).click();
        h.run();
        h.get_by_label(&tr("bakes.occluder-own")).click();
        h.run();
        assert!(h.state().occluder_own_set);
        h.state_mut()
            .bake_current(&gpu.device, &gpu.queue, &mesh, None)
            .expect("OwnSet bake starts");
        wait_for_bake(&mut h);
        assert_eq!(h.state().completed_jobs(), 1);
        assert!(!h.state().last_job_failed());
        assert_eq!(
            ground_ao_min_lit(h.state()),
            255,
            "OwnSet excludes the slab"
        );
        assert_eq!(
            h.state().last_request_scope,
            Some((true, DEFAULT_RESOLUTION, DEFAULT_RAYS)),
            "the combo reaches the actual BakeRequest"
        );

        // Whole mesh restores the other branch: the slab now darkens the
        // Ground AO. The second job uses the same real worker and PNG path.
        h.get_by_value(&tr("bakes.occluder-own")).click();
        h.run();
        h.get_by_label(&tr("bakes.occluder-whole")).click();
        h.run();
        assert!(!h.state().occluder_own_set);
        h.state_mut()
            .bake_current(&gpu.device, &gpu.queue, &mesh, None)
            .expect("WholeMesh bake starts");
        wait_for_bake(&mut h);
        assert_eq!(h.state().completed_jobs(), 2);
        assert!(!h.state().last_job_failed());
        assert!(
            ground_ao_min_lit(h.state()) < 255,
            "WholeMesh includes the slab and darkens Ground AO"
        );
        assert_eq!(
            h.state().last_request_scope,
            Some((false, DEFAULT_RESOLUTION, DEFAULT_RAYS)),
            "WholeMesh reaches the actual BakeRequest too"
        );
        let _ = std::fs::remove_dir_all(h.state().output_dir());
    }

    /// `read_png_rgba8` flips the file's rows into GPU order. Direct bake
    /// oracles are GPU-order, so flip them once for the decoded-file compare.
    fn gpu_order_to_file_order(bytes: &[u8], size: u32) -> Vec<u8> {
        let stride = size as usize * 4;
        let mut out = vec![0u8; bytes.len()];
        for (dst, src) in (0..size as usize).zip((0..size as usize).rev()) {
            out[dst * stride..(dst + 1) * stride]
                .copy_from_slice(&bytes[src * stride..(src + 1) * stride]);
        }
        out
    }

    #[test]
    fn special_output_names_never_collide_with_mesh_maps() {
        let panel = BakesPanel::new(PathBuf::from("bakes"));
        assert_eq!(
            panel.output_path_for("Quad", BakeSelection::IdMulti),
            PathBuf::from("bakes/Quad_id_multi.png")
        );
        assert_eq!(
            panel.tiled_output_path_for("Quad", BakeSelection::IdMulti, 1002),
            PathBuf::from("bakes/Quad_id_multi_1002.png")
        );
        assert_ne!(
            panel.output_path_for("Quad", BakeSelection::IdMulti),
            panel.output_path_for("Quad", BakeSelection::Id)
        );

        let base = Path::new("bakes/Quad_ground_plane.png");
        for tiled in [false, true] {
            let paths = [
                umber_mesh::MeshMapKind::AmbientOcclusion,
                umber_mesh::MeshMapKind::Height,
                umber_mesh::MeshMapKind::Id,
            ]
            .map(|kind| special_output_path(base, "Quad", 1001, kind, tiled));
            let unique: std::collections::BTreeSet<_> = paths.iter().collect();
            assert_eq!(unique.len(), 3);
            for (path, kind) in paths.iter().zip([
                umber_mesh::MeshMapKind::AmbientOcclusion,
                umber_mesh::MeshMapKind::Height,
                umber_mesh::MeshMapKind::Id,
            ]) {
                assert_ne!(
                    *path,
                    umber_mesh::format_mesh_map(Path::new("bakes"), "Quad", kind, "png")
                );
                assert!(path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("Quad_ground_plane_"));
            }
        }
    }

    fn d3d5_flat_quad() -> umber_mesh::MeshData {
        umber_mesh::MeshData {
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
        }
    }

    fn d3d5_ground_params() -> umber_bake::ground_plane::GroundPlaneParams {
        umber_bake::ground_plane::GroundPlaneParams {
            desc: umber_mesh::GroundPlaneDesc {
                size: 10.0,
                height_offset: 0.1,
                subdivisions: 32,
            },
            maps_bitmask: 1,
            rays: 16,
            max_distance: 100.0,
            bias: 0.001,
        }
    }

    fn d3d5_special() -> SpecialBakeParams {
        SpecialBakeParams {
            ground_plane: d3d5_ground_params(),
            opacity: umber_bake::opacity::OpacityParams {
                source: umber_bake::opacity::OpacitySource::Manual,
                strength: 1.0,
                invert: false,
                ..umber_bake::opacity::OpacityParams::new()
            },
            id_multi: umber_bake::IdMultiParams {
                sources: vec![IdSourceParams {
                    source: IdSource::IdMap,
                    weight: 1.0,
                    mask_path: None,
                    color: [255, 255, 255],
                }],
                blend_mode: IdBlendMode::Replace,
                width: 64,
                height: 64,
            },
            tiled: false,
        }
    }

    fn run_d3d5_single(selection: BakeSelection, special: SpecialBakeParams) -> Vec<BakeRecord> {
        let gpu = try_request_gpu().expect("real GPU adapter required for D3-D5 worker isolation");
        let out = std::env::temp_dir().join(format!(
            "umber-d3d5-single-{selection:?}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        let path = out.join("map.png");
        let records = run_bake(BakeRequest {
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
            mesh: d3d5_flat_quad(),
            size: 64,
            rays: 16,
            occluder_own_set: false,
            dilation_iterations: 0,
            margin: MarginType::Extend,
            skew_threshold_deg: DEFAULT_SKEW_THRESHOLD_DEG,
            jobs: vec![(
                BakeJob {
                    selection,
                    tile: FIRST_TILE,
                    source: BakeSource::WholeMesh,
                },
                path,
                "Quad".to_string(),
                None,
            )],
            skew_jobs: Vec::new(),
            transfer: None,
            special,
        })
        .expect("single D3-D5 worker branch must execute");
        assert_eq!(records.len(), 1, "one selected output");
        let (_w, _h, decoded) = umber_export::png::read_png_rgba8(&records[0].path)
            .expect("the worker output must decode");
        assert!(!decoded.is_empty(), "decoded output must not be empty");
        let _ = std::fs::remove_dir_all(out);
        records
    }

    #[test]
    fn worker_ground_plane_only_smoke() {
        run_d3d5_single(BakeSelection::GroundPlane, d3d5_special());
    }

    #[test]
    fn worker_opacity_only_smoke() {
        let mut special = d3d5_special();
        special.opacity.strength = 0.25;
        run_d3d5_single(BakeSelection::Opacity, special);
    }

    #[test]
    fn worker_id_multi_only_smoke() {
        run_d3d5_single(BakeSelection::IdMulti, d3d5_special());
    }

    #[test]
    fn d3_d5_maps_execute_through_app_worker() {
        let gpu = try_request_gpu().expect("real GPU adapter required for D3-D5 worker coverage");
        let mesh = umber_mesh::MeshData {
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
        };
        let out = std::env::temp_dir().join(format!("umber-d3-d5-worker-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        let panel = BakesPanel::new(out.clone());
        let selections = [
            BakeSelection::Opacity,
            BakeSelection::IdMulti,
            BakeSelection::Ao,
            BakeSelection::Id,
            BakeSelection::GroundPlane,
        ];
        let jobs = selections
            .into_iter()
            .map(|selection| {
                (
                    BakeJob {
                        selection,
                        tile: FIRST_TILE,
                        source: BakeSource::WholeMesh,
                    },
                    panel.output_path_for("Quad", selection),
                    "Quad".to_string(),
                    None,
                )
            })
            .collect();
        let mut special = SpecialBakeParams {
            ground_plane: umber_bake::ground_plane::GroundPlaneParams {
                desc: umber_mesh::GroundPlaneDesc {
                    size: 10.0,
                    height_offset: 0.1,
                    subdivisions: 32,
                },
                maps_bitmask: 1 | 2 | 4,
                rays: 16,
                max_distance: 100.0,
                bias: 0.001,
            },
            opacity: umber_bake::opacity::OpacityParams {
                source: umber_bake::opacity::OpacitySource::Manual,
                strength: 0.25,
                invert: false,
                rays: 16,
                ..umber_bake::opacity::OpacityParams::new()
            },
            id_multi: umber_bake::IdMultiParams {
                sources: vec![IdSourceParams {
                    source: IdSource::IdMap,
                    weight: 1.0,
                    mask_path: None,
                    color: [255, 255, 255],
                }],
                blend_mode: IdBlendMode::Replace,
                width: 64,
                height: 64,
            },
            tiled: false,
        };
        let request = BakeRequest {
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
            mesh: mesh.clone(),
            size: 64,
            rays: 16,
            occluder_own_set: false,
            dilation_iterations: 0,
            margin: MarginType::Extend,
            skew_threshold_deg: DEFAULT_SKEW_THRESHOLD_DEG,
            jobs,
            skew_jobs: Vec::new(),
            transfer: None,
            special: special.clone(),
        };
        let expected_ground = umber_bake::ground_plane::bake_ground_plane_mesh(
            &gpu.device,
            &gpu.queue,
            &mesh,
            &special.ground_plane,
            64,
            64,
        )
        .expect("direct GroundPlane oracle");
        let records = run_bake(request).expect("D3-D5 selections execute through the worker");
        assert_eq!(
            records.len(),
            7,
            "Opacity + IdMulti + ordinary AO/ID + Ground AO/Height/ID"
        );
        let unique_paths: std::collections::BTreeSet<_> =
            records.iter().map(|record| &record.path).collect();
        assert_eq!(
            unique_paths.len(),
            records.len(),
            "no map may overwrite another map's output: {records:?}"
        );
        for (name, raw) in [
            ("ambient_occlusion", expected_ground.ao),
            ("height", expected_ground.height),
            ("id", expected_ground.id),
        ] {
            let path = out.join(format!("Quad_ground_plane_{name}.png"));
            let (_w, _h, decoded) = umber_export::png::read_png_rgba8(&path)
                .unwrap_or_else(|e| panic!("GroundPlane {name} missing at {path:?}: {e}"));
            let raw = gpu_order_to_file_order(&raw.expect("selected GroundPlane output"), 64);
            if let Some(index) = decoded
                .iter()
                .zip(&raw)
                .position(|(actual, expected)| actual != expected)
            {
                panic!(
                    "{name} first mismatch at byte {index}: decoded {} expected {} (decoded len {}, raw len {})",
                    decoded[index],
                    raw[index],
                    decoded.len(),
                    raw.len()
                );
            }
            assert_eq!(decoded.len(), raw.len(), "{name} output length");
        }

        let opacity_path = &records
            .iter()
            .find(|record| record.selection == Some(BakeSelection::Opacity))
            .expect("opacity record")
            .path;
        let (_w, _h, opacity) = umber_export::png::read_png_rgba8(opacity_path).unwrap();
        let expected_opacity = umber_bake::opacity::bake_opacity_mesh(
            &gpu.device,
            &gpu.queue,
            &mesh,
            &special.opacity,
            64,
            64,
            None,
        )
        .expect("direct opacity oracle");
        assert_eq!(
            opacity,
            gpu_order_to_file_order(&expected_opacity, 64),
            "25% opacity stays linear"
        );

        let id_multi_path = &records
            .iter()
            .find(|record| record.selection == Some(BakeSelection::IdMulti))
            .expect("IdMulti record")
            .path;
        let (_w, _h, id_multi) = umber_export::png::read_png_rgba8(id_multi_path).unwrap();
        let expected_id = umber_bake::id::bake_id_mesh(
            &gpu.device,
            &gpu.queue,
            &mesh,
            &umber_bake::IdBakeParams {
                flavor: umber_bake::IdFlavor::Triangle,
                width: 64,
                height: 64,
            },
        )
        .expect("direct ID-map oracle");
        assert_eq!(
            id_multi,
            gpu_order_to_file_order(&expected_id, 64),
            "IdMap source uses the actual ID texture"
        );
        special.opacity.source = umber_bake::opacity::OpacitySource::IdMap;
        special.opacity.strength = 1.0;
        let id_opacity = run_bake(BakeRequest {
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
            mesh: mesh.clone(),
            size: 64,
            rays: 16,
            occluder_own_set: false,
            dilation_iterations: 0,
            margin: MarginType::Extend,
            skew_threshold_deg: DEFAULT_SKEW_THRESHOLD_DEG,
            jobs: vec![(
                BakeJob {
                    selection: BakeSelection::Opacity,
                    tile: FIRST_TILE,
                    source: BakeSource::WholeMesh,
                },
                out.join("id_map_opacity.png"),
                "Quad".to_string(),
                None,
            )],
            skew_jobs: Vec::new(),
            transfer: None,
            special: special.clone(),
        })
        .expect("Opacity IdMap composes its own ID bake in the worker");
        assert_eq!(id_opacity.len(), 1);
        let (_w, _h, rgba) = umber_export::png::read_png_rgba8(&id_opacity[0].path).unwrap();
        assert!(
            rgba.chunks_exact(4).all(|px| px[0] == 255 && px[3] == 255),
            "a fully covered ID map makes every opacity texel opaque"
        );

        let mask_path = out.join("rejecting-mask.png");
        umber_export::png::write_png(
            &mask_path,
            64,
            64,
            &vec![0u8; 64 * 64 * 4],
            umber_export::png::Transfer::Linear,
        )
        .unwrap();
        special.id_multi.sources = vec![
            IdSourceParams {
                source: IdSource::Manual,
                weight: 1.0,
                mask_path: Some(mask_path.to_string_lossy().into_owned()),
                color: [255, 0, 0],
            },
            IdSourceParams {
                source: IdSource::Manual,
                weight: 1.0,
                mask_path: None,
                color: [0, 0, 0],
            },
            IdSourceParams {
                source: IdSource::Manual,
                weight: 1.0,
                mask_path: None,
                color: [0, 255, 0],
            },
        ];
        special.id_multi.blend_mode = IdBlendMode::Replace;
        let masked = run_bake(BakeRequest {
            device: gpu.device.clone(),
            queue: gpu.queue.clone(),
            mesh,
            size: 64,
            rays: 16,
            occluder_own_set: false,
            dilation_iterations: 0,
            margin: MarginType::Extend,
            skew_threshold_deg: DEFAULT_SKEW_THRESHOLD_DEG,
            jobs: vec![(
                BakeJob {
                    selection: BakeSelection::IdMulti,
                    tile: FIRST_TILE,
                    source: BakeSource::WholeMesh,
                },
                out.join("id_multi_masked.png"),
                "Quad".to_string(),
                None,
            )],
            skew_jobs: Vec::new(),
            transfer: None,
            special,
        })
        .expect("IdMulti loads masks in the worker");
        assert_eq!(masked.len(), 1);
        let (_w, _h, rgba) = umber_export::png::read_png_rgba8(&masked[0].path).unwrap();
        assert_eq!(
            &rgba[..4],
            &[0, 0, 0, 255],
            "the masked red falls through and the covered black source wins"
        );
        let _ = std::fs::remove_dir_all(out);
    }

    #[test]
    fn whole_mesh_occlusion_reaches_cavity_and_ground_plane() {
        let gpu = try_request_gpu().expect("real GPU adapter required for occlusion coverage");
        let mesh = umber_mesh::MeshData {
            positions: vec![
                // Material A: raised, partly overlapping B and extending beyond it.
                [0.0, 0.5, -1.0],
                [0.0, 0.5, 1.0],
                [2.0, 0.5, 1.0],
                [2.0, 0.5, -1.0],
                // Material B: the raster target.
                [1.0, 0.0, -1.0],
                [1.0, 0.0, 1.0],
                [3.0, 0.0, 1.0],
                [3.0, 0.0, -1.0],
            ],
            normals: vec![[0.0, 1.0, 0.0]; 8],
            uvs: vec![
                [0.0, 0.0],
                [0.0, 1.0],
                [1.0, 1.0],
                [1.0, 0.0],
                [0.0, 0.0],
                [0.0, 1.0],
                [1.0, 1.0],
                [1.0, 0.0],
            ],
            indices: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
            material_names: vec!["A".into(), "B".into()],
            triangle_materials: vec![0, 0, 1, 1],
        };
        let raster_b = mesh.submesh_for_material(1);
        let ground_params = umber_bake::ground_plane::GroundPlaneParams {
            desc: umber_mesh::GroundPlaneDesc {
                size: 10.0,
                height_offset: 0.1,
                subdivisions: 2,
            },
            maps_bitmask: 1,
            rays: 16,
            max_distance: 100.0,
            bias: 0.001,
        };
        let opacity_params = umber_bake::opacity::OpacityParams {
            source: umber_bake::opacity::OpacitySource::Cavity,
            strength: 1.0,
            invert: false,
            rays: 16,
            ..umber_bake::opacity::OpacityParams::new()
        };
        let ground_whole = umber_bake::ground_plane::bake_ground_plane_mesh(
            &gpu.device,
            &gpu.queue,
            &mesh,
            &ground_params,
            64,
            64,
        )
        .expect("WholeMesh ground oracle")
        .ao
        .expect("AO selected");
        let ground_own = umber_bake::ground_plane::bake_ground_plane_mesh(
            &gpu.device,
            &gpu.queue,
            &raster_b,
            &ground_params,
            64,
            64,
        )
        .expect("OwnSet ground oracle")
        .ao
        .expect("AO selected");
        assert_ne!(
            ground_whole, ground_own,
            "the fixture must distinguish occlusion scopes"
        );
        let opacity_whole = umber_bake::opacity::bake_opacity_mesh_with_occluder(
            &gpu.device,
            &gpu.queue,
            &raster_b,
            &mesh,
            &opacity_params,
            64,
            64,
            None,
        )
        .expect("WholeMesh opacity oracle");
        let opacity_own = umber_bake::opacity::bake_opacity_mesh_with_occluder(
            &gpu.device,
            &gpu.queue,
            &raster_b,
            &raster_b,
            &opacity_params,
            64,
            64,
            None,
        )
        .expect("OwnSet opacity oracle");
        assert_ne!(
            opacity_whole, opacity_own,
            "Cavity must see the other material"
        );

        let out = std::env::temp_dir().join(format!("umber-d3d5-occlusion-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        for own_set in [false, true] {
            let dir = out.join(if own_set { "own" } else { "whole" });
            let jobs = vec![
                (
                    BakeJob {
                        selection: BakeSelection::Opacity,
                        tile: FIRST_TILE,
                        source: BakeSource::WholeMesh,
                    },
                    dir.join("opacity.png"),
                    "B".to_string(),
                    Some(raster_b.clone()),
                ),
                (
                    BakeJob {
                        selection: BakeSelection::GroundPlane,
                        tile: FIRST_TILE,
                        source: BakeSource::WholeMesh,
                    },
                    dir.join("ground.png"),
                    "B".to_string(),
                    Some(raster_b.clone()),
                ),
            ];
            let records = run_bake(BakeRequest {
                device: gpu.device.clone(),
                queue: gpu.queue.clone(),
                mesh: mesh.clone(),
                size: 64,
                rays: 16,
                occluder_own_set: own_set,
                dilation_iterations: 0,
                margin: MarginType::Extend,
                skew_threshold_deg: DEFAULT_SKEW_THRESHOLD_DEG,
                jobs,
                skew_jobs: Vec::new(),
                transfer: None,
                special: SpecialBakeParams {
                    ground_plane: ground_params,
                    opacity: opacity_params,
                    id_multi: umber_bake::IdMultiParams::default(),
                    tiled: false,
                },
            })
            .expect("occlusion-scoped worker bake");
            assert_eq!(records.len(), 2);
            let (_w, _h, ground) = umber_export::png::read_png_rgba8(
                &dir.join("B_ground_plane_ambient_occlusion.png"),
            )
            .expect("ground output");
            assert_eq!(
                ground,
                gpu_order_to_file_order(if own_set { &ground_own } else { &ground_whole }, 64),
                "GroundPlane scope must match the request (own_set={own_set})"
            );
            let (_w, _h, opacity) = umber_export::png::read_png_rgba8(&dir.join("opacity.png"))
                .expect("opacity output");
            assert_eq!(
                opacity,
                gpu_order_to_file_order(
                    if own_set {
                        &opacity_own
                    } else {
                        &opacity_whole
                    },
                    64
                ),
                "Cavity scope must match the request (own_set={own_set})"
            );
        }
        let _ = std::fs::remove_dir_all(out);
    }

    use super::*;

    #[test]
    fn a_failed_bake_is_flagged_and_keeps_the_last_good_records() {
        // job.status must tell a failed job from the last good one: the
        // records stay (consumers read them), the flag says it failed.
        let mut p = panel();
        let record = BakeRecord {
            selection: Some(BakeSelection::Ao),
            set: "Cube".into(),
            tile: FIRST_TILE,
            path: PathBuf::from("/tmp/umber-bakes-test/cube_ao.png"),
            elapsed_ms: 1,
            skew_clamped: 0,
        };
        p.apply_outcome(Ok(vec![record]), &[], &[]);
        assert_eq!(p.last_records().len(), 1);
        assert!(!p.last_job_failed());
        p.apply_outcome(Err(anyhow::anyhow!("gpu lost")), &[], &[]);
        assert!(p.last_job_failed(), "the failure is visible to job.status");
        // The last good bake's records stay (the curvature feed's contract,
        // failed_job_reaches_the_status_line_and_keeps_old_records).
        assert_eq!(p.last_records().len(), 1);
        assert!(p.status.contains("gpu lost"), "{}", p.status);
    }

    fn panel() -> BakesPanel {
        BakesPanel::new(PathBuf::from("/tmp/umber-bakes-test"))
    }

    #[test]
    fn defaults_match_documented_constants() {
        let p = panel();
        assert_eq!(p.resolution(), DEFAULT_RESOLUTION);
        assert_eq!(p.resolution(), 512);
        assert_eq!(p.rays(), DEFAULT_RAYS);
        assert_eq!(p.rays(), 16);
        assert_eq!(p.dilation_iterations(), DEFAULT_DILATION_ITERATIONS);
        assert_eq!(p.dilation_iterations(), 16);
        assert_eq!(p.selected_maps(), BakeSelection::DEFAULT_ON.to_vec());
        assert!(p.any_selected());
        assert_eq!(p.status(), "No bake yet.");
        assert!(p.last_records().is_empty());
    }

    #[test]
    fn supported_resolutions_accepted_others_rejected() {
        // The shared 512..8K presets — 4096 and 8192 were rejected before
        // the 8K slice (the list stopped at 2048).
        for accepted in [512, 1024, 2048, 4096, 8192] {
            assert!(BakesPanel::is_supported_resolution(accepted));
            let mut p = panel();
            assert!(p.set_resolution(accepted));
            assert_eq!(p.resolution(), accepted);
        }
        for rejected in [0, 100, 128, 256, 300, 513, 8193, u32::MAX] {
            assert!(!BakesPanel::is_supported_resolution(rejected));
            let mut p = panel();
            assert!(!p.set_resolution(rejected));
            assert_eq!(p.resolution(), DEFAULT_RESOLUTION);
        }
    }

    #[test]
    fn selection_toggling_drives_any_selected() {
        let mut p = panel();
        for selection in BakeSelection::ALL {
            assert_eq!(
                p.is_map_enabled(selection),
                BakeSelection::DEFAULT_ON.contains(&selection),
                "{selection:?}"
            );
        }
        for selection in BakeSelection::ALL {
            p.set_map_enabled(selection, false);
        }
        assert!(!p.any_selected());
        assert!(p.selected_maps().is_empty());
        p.set_map_enabled(BakeSelection::Curvature, true);
        assert!(p.any_selected());
        assert_eq!(p.selected_maps(), vec![BakeSelection::Curvature]);
    }

    #[test]
    fn can_bake_gates_on_mesh_gpu_and_selection() {
        let mut p = panel();
        assert!(p.can_bake(true, true));
        assert!(!p.can_bake(false, true));
        assert!(!p.can_bake(true, false));
        assert!(!p.can_bake(false, false));
        for selection in BakeSelection::ALL {
            p.set_map_enabled(selection, false);
        }
        assert!(!p.can_bake(true, true));
    }

    #[test]
    fn rays_and_dilation_setters_clamp() {
        let mut p = panel();
        p.set_rays(3);
        assert_eq!(p.rays(), MIN_RAYS);
        p.set_rays(65);
        assert_eq!(p.rays(), MAX_RAYS);
        p.set_rays(32);
        assert_eq!(p.rays(), 32);

        p.set_dilation_iterations(u32::MAX);
        assert_eq!(p.dilation_iterations(), MAX_DILATION_ITERATIONS);
        p.set_dilation_iterations(0);
        assert_eq!(p.dilation_iterations(), 0);
    }

    #[test]
    fn output_paths_follow_mesh_map_convention() {
        let p = panel();
        let dir = Path::new("/tmp/umber-bakes-test");
        for (selection, suffix) in [
            (BakeSelection::Ao, "ambient_occlusion"),
            (BakeSelection::Curvature, "curvature"),
            (BakeSelection::Thickness, "thickness"),
            (BakeSelection::Position, "position"),
            (BakeSelection::Normal, "normal_base"),
            (BakeSelection::WorldNormal, "world_space_normal"),
            (BakeSelection::Id, "id"),
            (BakeSelection::BentNormal, "bent_normal"),
        ] {
            let path = p.output_path_for("Sword", selection);
            assert_eq!(
                path,
                dir.join(format!("Sword_{suffix}.png")),
                "{selection:?}"
            );
            // The mesh-map parser recovers the same set + kind.
            let parsed =
                umber_mesh::parse_mesh_map(&path).expect("panel output parses as a mesh map");
            assert_eq!(parsed.texture_set, "Sword");
            assert_eq!(parsed.kind, selection.mesh_map_kind());
        }
    }

    #[test]
    fn selection_labels_and_kinds_cover_all_maps() {
        for selection in BakeSelection::ALL {
            assert!(!selection.label().is_empty());
            // Suffix is non-empty so the formatted filename always has
            // a `<set>_<suffix>.png` shape.
            assert!(!selection.mesh_map_kind().suffix().is_empty());
        }
    }

    #[test]
    fn position_encode_normalizes_covered_texels_over_own_bounds() {
        // 2x2 map: x spans 0..10, y/z constant (degenerate span), one
        // texel uncovered.
        let f32map: Vec<f32> = vec![
            0.0, 5.0, -3.0, 1.0, // covered: x=min
            10.0, 5.0, -3.0, 1.0, // covered: x=max
            99.0, 99.0, 99.0, 0.0, // uncovered: ignored for bounds
            5.0, 5.0, -3.0, 1.0, // covered: x=mid
        ];
        let out = encode_position_rgba8(&f32map);
        assert_eq!(out.len(), 16);
        // x: 0 -> 0, 10 -> 255, 5 -> 128 (rounded).
        assert_eq!(out[0], 0);
        assert_eq!(out[4], 255);
        assert_eq!(out[12], 128);
        // Degenerate y/z spans map to mid-gray.
        assert_eq!(out[1], 128);
        assert_eq!(out[2], 128);
        // Covered alpha is opaque, uncovered texel is all zeros.
        assert_eq!(out[3], 255);
        assert_eq!(&out[8..12], &[0, 0, 0, 0]);
        assert_eq!(out[15], 255);
    }

    /// The udim.rs two-tile fixture: triangle 0 -> 1001, triangle 1 -> 1002.
    fn two_tile_mesh() -> umber_mesh::MeshData {
        umber_mesh::MeshData {
            positions: vec![[0.0; 3]; 4],
            normals: vec![[0.0; 3]; 4],
            uvs: vec![[0.5, 0.5], [0.7, 0.5], [0.5, 0.7], [1.5, 0.5]],
            indices: vec![0, 1, 2, 3, 1, 2],
            material_names: vec!["m".into()],
            triangle_materials: Vec::new(),
        }
    }

    fn job(selection: BakeSelection, tile: u16, source: BakeSource) -> BakeJob {
        BakeJob {
            selection,
            tile,
            source,
        }
    }

    #[test]
    fn fresh_panel_selects_every_present_tile() {
        let present = umber_mesh::present_tiles(&two_tile_mesh());
        assert_eq!(present, vec![1001, 1002]);
        let mut p = panel();
        // `show` syncs the selector from the mesh each frame.
        p.tiles_mut().sync(&present);
        assert_eq!(
            p.tiles_mut().selected(),
            &present
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<u16>>()
        );
        let plan = p.bake_plan(&present);
        let tiles: Vec<u16> = plan.jobs.iter().map(|j| j.tile).collect();
        // AO covers both tiles; curvature/thickness/position/normal bake
        // whole-mesh for 1001 and are skipped (named) for 1002.
        assert_eq!(tiles, vec![1001, 1001, 1001, 1001, 1001, 1002]);
        assert!(plan.tiled);
    }

    #[test]
    fn deselecting_a_tile_shrinks_the_bake_list() {
        let present = [1001, 1002];
        let mut p = panel();
        p.tiles_mut().sync(&present);
        p.tiles_mut().set_selected(1001, false);
        let plan = p.bake_plan(&present);
        // Only tile 1002 remains: AO per tile; the four whole-mesh maps
        // have no 1002 baker in v1 and are reported, not mis-written.
        assert_eq!(
            plan.jobs,
            vec![job(BakeSelection::Ao, 1002, BakeSource::Tile)]
        );
        assert_eq!(
            plan.skipped,
            vec![
                (1002, BakeSelection::Curvature),
                (1002, BakeSelection::Thickness),
                (1002, BakeSelection::Position),
                (1002, BakeSelection::Normal),
            ]
        );
        assert!(plan.tiled);
    }

    #[test]
    fn empty_set_tile_jobs_are_not_bakeable() {
        // Two materials in different UDIM tiles: Body owns tile 1001,
        // Hilt owns tile 1002. The per-set fan-out must skip the empty
        // cross pairs instead of failing the whole bake.
        let mesh = umber_mesh::MeshData {
            positions: vec![[0.0; 3]; 4],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            uvs: vec![[0.5, 0.5], [0.7, 0.5], [0.5, 0.7], [1.5, 0.5]],
            indices: vec![0, 1, 2, 3, 1, 2],
            material_names: vec!["Body".into(), "Hilt".into()],
            triangle_materials: vec![0, 1],
        };
        let body = mesh.submesh_for_material(0);
        let hilt = mesh.submesh_for_material(1);
        let ao = |tile| BakeJob {
            selection: BakeSelection::Ao,
            tile,
            source: BakeSource::Tile,
        };
        assert!(BakesPanel::raster_job_has_geometry(Some(&body), &ao(1001)));
        assert!(!BakesPanel::raster_job_has_geometry(Some(&body), &ao(1002)));
        assert!(!BakesPanel::raster_job_has_geometry(Some(&hilt), &ao(1001)));
        assert!(BakesPanel::raster_job_has_geometry(Some(&hilt), &ao(1002)));
        // Unmapped meshes keep the old whole-mesh behavior everywhere.
        assert!(BakesPanel::raster_job_has_geometry(None, &ao(1001)));
        assert!(BakesPanel::raster_job_has_geometry(None, &ao(1002)));
    }

    #[test]
    fn multi_tile_plan_is_tile_major_with_ao_per_tile() {
        let maps = [BakeSelection::Ao, BakeSelection::Curvature];
        let plan = plan_bake(&maps, &[1001, 1002], &[1001, 1002]);
        assert_eq!(
            plan.jobs,
            vec![
                // Tile 1001 AO goes through the tile window too (multi-
                // tile mesh: the whole-mesh AO would also see 1002's
                // triangles clipped at the [0, 1] edge).
                job(BakeSelection::Ao, 1001, BakeSource::Tile),
                job(BakeSelection::Curvature, 1001, BakeSource::WholeMesh),
                job(BakeSelection::Ao, 1002, BakeSource::Tile),
            ]
        );
        assert_eq!(plan.skipped, vec![(1002, BakeSelection::Curvature)]);
        // A mesh living only in 1002 is "multi-tile" for naming: its
        // outputs must never carry the untiled (= 1001) name.
        let lone = plan_bake(&maps, &[1002], &[1002]);
        assert!(lone.tiled);
        assert_eq!(
            lone.jobs,
            vec![job(BakeSelection::Ao, 1002, BakeSource::Tile)]
        );
        // Nothing selected: nothing baked.
        assert!(plan_bake(&maps, &[1001, 1002], &[]).jobs.is_empty());
    }

    #[test]
    fn single_tile_mesh_plan_is_the_pre_udim_bake() {
        // Regression: an all-[0, 1] mesh bakes every checked map whole-
        // mesh with untiled names — exactly the pre-selector behavior.
        let single = umber_mesh::MeshData {
            positions: vec![[0.0; 3]; 3],
            normals: vec![[0.0; 3]; 3],
            uvs: vec![[0.1, 0.1], [0.9, 0.1], [0.1, 0.9]],
            indices: vec![0, 1, 2],
            material_names: vec!["m".into()],
            triangle_materials: Vec::new(),
        };
        let present = umber_mesh::present_tiles(&single);
        assert_eq!(present, vec![1001]);
        let mut p = panel();
        p.tiles_mut().sync(&present);
        // The selector renders one tile, and it can't be unchecked away.
        assert_eq!(p.tiles_mut().known(), &[1001]);
        p.tiles_mut().set_selected(1001, false);
        assert!(!p.tiles_mut().nothing_selected());
        assert_eq!(p.tiles_mut().tiles(), vec![1001]);
        let plan = p.bake_plan(&present);
        let expected: Vec<BakeJob> = BakeSelection::DEFAULT_ON
            .into_iter()
            .map(|s| job(s, 1001, BakeSource::WholeMesh))
            .collect();
        assert_eq!(plan.jobs, expected);
        assert!(!plan.tiled);
        assert!(plan.skipped.is_empty());
        // An empty mesh (no tiles) takes the same path: the bake core
        // reports the empty mesh, as before.
        assert_eq!(p.bake_plan(&[]).jobs, expected);
    }

    #[test]
    fn tiled_output_paths_suffix_the_tile() {
        let p = panel();
        assert_eq!(
            p.tiled_output_path_for("Sword", BakeSelection::Ao, 1002),
            Path::new("/tmp/umber-bakes-test").join("Sword_ambient_occlusion_1002.png")
        );
        assert_eq!(
            p.tiled_output_path_for("Sword", BakeSelection::Curvature, 1001),
            Path::new("/tmp/umber-bakes-test").join("Sword_curvature_1001.png")
        );
    }

    #[test]
    fn skipped_note_names_each_tile_and_map() {
        assert_eq!(skipped_note(&[]), None);
        assert_eq!(
            skipped_note(&[(1002, BakeSelection::Curvature), (1011, BakeSelection::Position)])
                .as_deref(),
            Some("skipped (v1 bakes only AO per tile; other maps tile 1001 only): Curvature 1002, Position 1011")
        );
    }

    #[test]
    fn position_encode_all_uncovered_is_all_zeros() {
        let f32map = vec![1.0f32, 2.0, 3.0, 0.0];
        assert_eq!(encode_position_rgba8(&f32map), vec![0, 0, 0, 0]);
        assert!(encode_position_rgba8(&[]).is_empty());
    }

    // --- Async bake job plumbing (wave 5) -------------------------------

    /// Drives the real per-frame `poll_job` until the job lands; fails
    /// after 5 s so a hung (or never-spawned) worker fails the test
    /// instead of hanging it.
    fn await_job(p: &mut BakesPanel) {
        await_job_within(p, 5);
    }

    /// [`await_job`] with a custom deadline — the GPU-gated tests allow a
    /// cold shader compile on a software adapter.
    fn await_job_within(p: &mut BakesPanel, secs: u64) {
        let deadline = Instant::now() + std::time::Duration::from_secs(secs);
        while p.poll_job() {
            assert!(Instant::now() < deadline, "bake job never finished");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// A job body that parks on a gate until the test releases it, then
    /// yields `outcome` — makes the "still baking" window deterministic.
    fn gated(outcome: BakeOutcome) -> (mpsc::Sender<()>, Box<dyn FnOnce() -> BakeOutcome + Send>) {
        let (release, gate) = mpsc::channel::<()>();
        let work = move || {
            let _ = gate.recv();
            outcome
        };
        (release, Box::new(work))
    }

    fn record(name: &str, elapsed_ms: u128) -> BakeRecord {
        BakeRecord {
            selection: Some(BakeSelection::Ao),
            set: "Sword".to_string(),
            tile: FIRST_TILE,
            path: Path::new("/tmp/umber-bakes-test").join(name),
            elapsed_ms,
            skew_clamped: 0,
        }
    }

    #[test]
    fn bake_job_lands_through_poll_only_after_the_worker_finishes() {
        // THE CAN-FAIL CORE: the result reaches `status`/`last_records`
        // only through `poll_job` after the worker sends — a bake that
        // ran inline (or a poll that never drains) fails here.
        let mut p = panel();
        let (release, work) = gated(Ok(vec![record("Sword_ambient_occlusion.png", 7)]));
        assert!(p.start_job(1, vec![(1002, BakeSelection::Curvature)], Vec::new(), work));
        assert!(p.is_baking());
        // Worker parked on the gate: polling reports in-flight, and the
        // panel shows the baking status with no records yet.
        assert!(p.poll_job());
        assert!(p.is_baking());
        assert_eq!(p.status(), "Baking 1 map…");
        assert!(p.last_records().is_empty());

        release.send(()).expect("worker is waiting on the gate");
        await_job(&mut p);
        assert!(!p.is_baking());
        assert_eq!(p.last_records().len(), 1);
        assert_eq!(
            p.status(),
            "Baked 1 map in 7 ms: Sword_ambient_occlusion.png (7 ms) — skipped (v1 bakes \
             only AO per tile; other maps tile 1001 only): Curvature 1002"
        );
        // Drained: further polls are idle and keep the result.
        assert!(!p.poll_job());
        assert_eq!(p.last_records().len(), 1);
    }

    #[test]
    fn in_flight_job_disables_bake_and_refuses_a_second_start() {
        let mut p = panel();
        assert!(p.can_bake(true, true));
        let (release, work) = gated(Ok(vec![record("first.png", 1)]));
        assert!(p.start_job(1, Vec::new(), Vec::new(), work));
        // The button's enabled logic: off while baking, whatever else holds.
        assert!(!p.can_bake(true, true));
        // A second click is a no-op: the in-flight job stays the one that
        // lands (the second body would report "second.png").
        let (_second_release, second) = gated(Ok(vec![record("second.png", 2)]));
        assert!(!p.start_job(1, Vec::new(), Vec::new(), second));
        assert_eq!(p.status(), "Baking 1 map…");

        release.send(()).expect("worker is waiting on the gate");
        await_job(&mut p);
        assert_eq!(p.last_records()[0].path.file_name().unwrap(), "first.png");
        // Done: the button re-enables.
        assert!(p.can_bake(true, true));
    }

    #[test]
    fn completed_job_history_survives_a_restart_before_the_shell_drains() {
        let mut p = panel();
        let (first_release, first) = gated(Ok(vec![record("first.png", 1)]));
        assert!(p.start_job(1, Vec::new(), Vec::new(), first));
        first_release.send(()).expect("first worker is waiting");
        await_job(&mut p);
        assert!(!p.is_baking(), "the first job landed");

        // Start the next job BEFORE the shell takes the old landing. The
        // old row must survive even though the current worker is in flight.
        let (second_release, second) = gated(Ok(vec![record("second.png", 2)]));
        assert!(p.start_job(1, Vec::new(), Vec::new(), second));
        assert!(p.is_baking(), "the second job is in flight");
        assert_eq!(p.take_job_history(), vec![false]);
        assert!(
            p.take_job_history().is_empty(),
            "the first landing drains once"
        );

        second_release.send(()).expect("second worker is waiting");
        await_job(&mut p);
        assert_eq!(p.take_job_history(), vec![false]);

        let (third_release, third) = gated(Err(anyhow::anyhow!("third failed")));
        assert!(p.start_job(1, Vec::new(), Vec::new(), third));
        third_release.send(()).expect("third worker is waiting");
        await_job(&mut p);
        assert_eq!(p.take_job_history(), vec![true]);
        assert!(
            p.take_job_history().is_empty(),
            "the failure also drains once"
        );
    }

    #[test]
    fn failed_job_reaches_the_status_line_and_keeps_old_records() {
        let mut p = panel();
        let (release, work) = gated(Ok(vec![record("old.png", 3)]));
        p.start_job(1, Vec::new(), Vec::new(), work);
        release.send(()).unwrap();
        await_job(&mut p);

        let (release, work) = gated(Err(anyhow::anyhow!("empty mesh").context("ao bake")));
        assert!(p.start_job(4, Vec::new(), Vec::new(), work));
        assert_eq!(p.status(), "Baking 4 maps…");
        release.send(()).unwrap();
        await_job(&mut p);
        assert!(!p.is_baking());
        // `{err:#}` keeps the whole context chain, as the sync path did.
        assert_eq!(p.status(), "Bake failed: ao bake: empty mesh");
        // A failure doesn't wipe the last successful bake's records.
        assert_eq!(p.last_records()[0].path.file_name().unwrap(), "old.png");
        assert!(p.can_bake(true, true));
    }

    #[test]
    fn panicked_worker_reports_failure_instead_of_baking_forever() {
        // A worker that dies without sending drops the channel: the poll
        // must turn `Disconnected` into a failure and re-enable the button
        // (treating it like `Empty` would show "Baking…" forever).
        let mut p = panel();
        assert!(p.start_job(1, Vec::new(), Vec::new(), || panic!(
            "simulated wgpu validation panic"
        )));
        await_job(&mut p);
        assert!(!p.is_baking());
        assert!(
            p.status()
                .starts_with("Bake failed: bake worker exited without a result"),
            "{}",
            p.status()
        );
        assert!(p.can_bake(true, true));
    }

    /// A plain device (graceful skip where no wgpu adapter exists — the
    /// `umber-bake` GPU tests' pattern; the bakers need no extra features).
    fn try_request_device() -> Option<(wgpu::Device, wgpu::Queue)> {
        let instance = wgpu::Instance::default();
        let Ok(adapter) =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
        else {
            eprintln!("skipping: no wgpu adapter available");
            return None;
        };
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
    }

    #[test]
    fn bake_now_runs_on_a_worker_and_writes_the_map() {
        // GPU-gated end to end: the real `bake_now` hands a cloned device,
        // queue, and mesh to the worker; the map only lands via `poll_job`.
        let Some((device, queue)) = try_request_device() else {
            return;
        };
        let quad = umber_mesh::MeshData {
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
        };
        let dir = std::env::temp_dir().join(format!("umber-bake-job-{}", std::process::id()));
        let mut p = BakesPanel::new(dir.clone());
        // The smallest preset (sub-512 sizes left the list with 8K).
        assert!(p.set_resolution(512));
        p.set_rays(MIN_RAYS);
        for selection in [
            BakeSelection::Curvature,
            BakeSelection::Thickness,
            BakeSelection::Position,
            BakeSelection::Normal,
        ] {
            p.set_map_enabled(selection, false);
        }
        p.bake_now(&device, &queue, &quad, Some(Path::new("Quad.obj")));
        // Only `poll_job` clears the job, so this holds even if the
        // worker already finished — a synchronous bake_now fails here.
        assert!(p.is_baking());
        assert!(p.last_records().is_empty());
        // WARP (Windows CI) ran this 512² AO bake past 60 s once (run on
        // b474395, a docs-only commit; green on the runs either side):
        // the same software-adapter deadline as the high-poly transfer.
        await_job_within(&mut p, 600);
        assert!(p.status().starts_with("Baked 1 map"), "{}", p.status());
        let written = &p.last_records()[0].path;
        assert_eq!(written, &dir.join("Quad_ambient_occlusion.png"));
        assert!(written.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A2-4 tail: `bake.run`'s gate names the same reasons the panel's
    /// greyed Bake button shows, as i18n keys (no GPU needed).
    #[test]
    fn prepare_bake_names_the_greyed_button_reason() {
        let quad = umber_mesh::MeshData {
            positions: vec![[0.0; 3]; 4],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            indices: vec![0, 1, 2, 0, 2, 3],
            material_names: vec![],
            triangle_materials: Vec::new(),
        };
        let mut p = BakesPanel::new(PathBuf::from("/tmp/umber-prepare-bake"));
        assert_eq!(p.prepare_bake(&quad, None), Ok(()));
        for selection in BakeSelection::ALL {
            p.set_map_enabled(selection, false);
        }
        assert_eq!(p.prepare_bake(&quad, None), Err("bakes.select-map"));
        assert_eq!(p.completed_jobs(), 0);
    }

    /// A2-4 tail: `bake.run` dispatches through the button's own
    /// `bake_now` (a background job), and the landing bumps the counter
    /// `job.status` reports. GPU-gated like the button test above.
    #[test]
    fn bake_current_starts_the_buttons_job_and_counts_the_landing() {
        let Some((device, queue)) = try_request_device() else {
            return;
        };
        let quad = umber_mesh::MeshData {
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
        };
        let dir = std::env::temp_dir().join(format!("umber-bake-run-{}", std::process::id()));
        let mut p = BakesPanel::new(dir.clone());
        assert!(p.set_resolution(512));
        p.set_rays(MIN_RAYS);
        for selection in [
            BakeSelection::Curvature,
            BakeSelection::Thickness,
            BakeSelection::Position,
            BakeSelection::Normal,
        ] {
            p.set_map_enabled(selection, false);
        }
        let mesh_path = Some(Path::new("Quad.obj"));
        assert_eq!(p.bake_current(&device, &queue, &quad, mesh_path), Ok(()));
        assert!(p.is_baking());
        // A second run while the first is in flight is refused, not queued.
        assert_eq!(
            p.bake_current(&device, &queue, &quad, mesh_path),
            Err("action.unavailable-bake-running")
        );
        await_job_within(&mut p, 600);
        assert_eq!(p.completed_jobs(), 1);
        assert!(p.status().starts_with("Baked 1 map"), "{}", p.status());
        assert!(dir.join("Quad_ambient_occlusion.png").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bake_now_error_from_the_worker_reaches_the_status_line() {
        // GPU-gated: an empty mesh fails inside the worker (the bake core
        // rejects it); the error crosses the channel into the status line.
        let Some((device, queue)) = try_request_device() else {
            return;
        };
        let mut p = panel();
        p.bake_now(&device, &queue, &umber_mesh::MeshData::default(), None);
        assert!(p.is_baking());
        await_job_within(&mut p, 60);
        assert!(
            p.status().starts_with("Bake failed: ao bake"),
            "{}",
            p.status()
        );
        assert!(p.last_records().is_empty());
        assert!(p.can_bake(true, true));
    }

    // --- Bake mode (§6:57–59) -------------------------------------------

    #[test]
    fn skew_channel_defaults_off_and_threshold_clamps() {
        let mut p = panel();
        assert!(!p.skew_enabled());
        assert_eq!(p.skew_threshold_deg(), DEFAULT_SKEW_THRESHOLD_DEG);
        assert_eq!(p.skew_threshold_deg(), 15.0);
        // The local suffix pins the bake-engine convention.
        assert_eq!(SKEW_SUFFIX, umber_bake::BakeMap::Skew.file_stem_suffix());
        assert_eq!(SKEW_SUFFIX, "skew");
        assert!(!crate::bake_sources::SKEW_CHANNEL_NAME.is_empty());

        p.set_skew_threshold_deg(-5.0);
        assert_eq!(p.skew_threshold_deg(), MIN_SKEW_THRESHOLD_DEG);
        p.set_skew_threshold_deg(500.0);
        assert_eq!(p.skew_threshold_deg(), MAX_SKEW_THRESHOLD_DEG);
        p.set_skew_threshold_deg(20.0);
        assert_eq!(p.skew_threshold_deg(), 20.0);

        p.set_skew_enabled(true);
        assert!(p.skew_enabled());
        assert!(p.any_selected());
        // Skew-only selection still bakes (the mask alone is a valid bake).
        for selection in BakeSelection::ALL {
            p.set_map_enabled(selection, false);
        }
        assert!(p.any_selected());
        assert!(p.can_bake(true, true));
        p.set_skew_enabled(false);
        assert!(!p.any_selected());

        // Skew output paths follow the TextureSetName_map convention.
        let dir = Path::new("/tmp/umber-bakes-test");
        assert_eq!(p.skew_output_path_for("Sword"), dir.join("Sword_skew.png"));
        assert_eq!(
            p.skew_tiled_output_path_for("Sword", 1002),
            dir.join("Sword_skew_1002.png")
        );
    }

    #[test]
    fn skew_tiles_route_1001_only() {
        let mut p = panel();
        // Off: no skew jobs, no skips.
        assert_eq!(p.skew_tiles(&[1001], &[1001]), (Vec::new(), Vec::new()));
        p.set_skew_enabled(true);
        // Single-tile mesh: the pre-UDIM whole-mesh path covers 1001.
        assert_eq!(p.skew_tiles(&[1001], &[1001]), (vec![1001], Vec::new()));
        assert_eq!(p.skew_tiles(&[], &[]), (vec![1001], Vec::new()));
        // Multi-tile mesh: 1001 bakes whole-mesh, the rest are reported
        // skipped — never written under the wrong tile's name.
        assert_eq!(
            p.skew_tiles(&[1001, 1002], &[1001, 1002]),
            (vec![1001], vec![1002])
        );
        assert_eq!(
            p.skew_tiles(&[1001, 1002], &[1002]),
            (Vec::new(), vec![1002])
        );
    }

    #[test]
    fn skipped_skew_note_names_tiles() {
        assert_eq!(skipped_skew_note(&[]), None);
        assert_eq!(
            skipped_skew_note(&[1002, 1011]).as_deref(),
            Some("skew bakes tile 1001 only, skipped tiles: 1002, 1011")
        );
    }

    #[test]
    fn bake_map_of_covers_the_checklist() {
        // The auto-rebake dirty set (BakeMap) meets the checklist
        // (BakeSelection) 1:1 for the four color maps; skew is panel
        // state, not a BakeSelection (see BakeRecord's docs).
        for (selection, map) in [
            (BakeSelection::Ao, umber_bake::BakeMap::AmbientOcclusion),
            (BakeSelection::Curvature, umber_bake::BakeMap::Curvature),
            (BakeSelection::Thickness, umber_bake::BakeMap::Thickness),
            (BakeSelection::Position, umber_bake::BakeMap::Position),
            (BakeSelection::Normal, umber_bake::BakeMap::Normal),
            (
                BakeSelection::WorldNormal,
                umber_bake::BakeMap::WorldSpaceNormal,
            ),
            (BakeSelection::Id, umber_bake::BakeMap::Id),
            (BakeSelection::BentNormal, umber_bake::BakeMap::BentNormal),
        ] {
            assert_eq!(bake_map_of(selection), map, "{selection:?}");
        }
    }

    #[test]
    fn sets_checklist_syncs_filters_and_bakes_all() {
        // Material names become the checklist rows (sorted, deduped).
        let mesh = umber_mesh::MeshData {
            material_names: vec!["B".into(), "A".into(), "A".into()],
            ..umber_mesh::MeshData::default()
        };
        assert_eq!(
            BakesPanel::set_names_for(&mesh, None),
            vec!["A".to_string(), "B".to_string()]
        );
        // No materials: the single texture-set fallback (today's path).
        let bare = umber_mesh::MeshData::default();
        assert_eq!(
            BakesPanel::set_names_for(&bare, Some(Path::new("/m/Sword.obj"))),
            vec!["Sword".to_string()]
        );

        let mut p = panel();
        assert!(p.sets().is_empty());
        assert!(p.enabled_sets().is_empty());
        p.sync_sets(&["A".to_string(), "B".to_string()]);
        // New sets arrive enabled (Painter checks all sets by default).
        assert_eq!(p.enabled_sets(), vec!["A".to_string(), "B".to_string()]);
        assert!(p.set_set_enabled("B", false));
        assert_eq!(p.enabled_sets(), vec!["A".to_string()]);
        assert!(!p.set_set_enabled("Z", true));
        // Re-sync keeps the unchecked-away set unchecked, drops vanished
        // sets, enables brand-new ones.
        p.sync_sets(&["B".to_string(), "C".to_string()]);
        assert_eq!(
            p.sets(),
            &[
                SetCheck {
                    name: "B".to_string(),
                    enabled: false,
                },
                SetCheck {
                    name: "C".to_string(),
                    enabled: true,
                },
            ]
        );
        // Bake-all re-checks everything: sets, maps, and skew.
        for selection in BakeSelection::ALL {
            p.set_map_enabled(selection, false);
        }
        p.set_skew_enabled(false);
        p.bake_all_sets();
        assert_eq!(p.enabled_sets(), vec!["B".to_string(), "C".to_string()]);
        assert_eq!(p.selected_maps(), BakeSelection::ALL.to_vec());
        assert!(p.skew_enabled());
    }

    #[test]
    fn log_entry_format_and_jump_to_setting() {
        // THE FORMAT PROBE: timestamp, map, set, duration, warnings —
        // exactly this string (the dragon checks it statically).
        let mut log = BakeLog::new();
        assert!(log.is_empty());
        let clean = log.push(1, "Sword".into(), Some(BakeSelection::Ao), 1001, 7, 0);
        let clamped = log.push(2, "Sword".into(), Some(BakeSelection::Ao), 1001, 9, 3);
        let skew = log.push(2, "Blade".into(), None, 1001, 4, 0);
        assert_eq!(log.len(), 3);
        assert_eq!(
            log.entry(clean).expect("just pushed").summary(),
            "[1] Sword Ambient occlusion (tile 1001): 7 ms"
        );
        assert_eq!(
            log.entry(clamped).expect("just pushed").summary(),
            "[2] Sword Ambient occlusion (tile 1001): 9 ms — 3 skew-clamped texels"
        );
        assert_eq!(
            log.entry(skew).expect("just pushed").summary(),
            "[2] Blade Skew (correction mask) (tile 1001): 4 ms"
        );

        // Jump-to-setting: the log row click highlights the responsible
        // row (clamped → threshold, clean AO → rays, skew → threshold,
        // position → resolution, curvature → dilation).
        let mut p = panel();
        assert!(!p.jump_to_setting(9999), "unknown id jumps nowhere");
        let t = BakesPanel::now_unix_secs();
        let id_ao = p
            .log
            .push(t, "S".into(), Some(BakeSelection::Ao), 1001, 1, 0);
        let id_clamped = p
            .log
            .push(t, "S".into(), Some(BakeSelection::Ao), 1001, 1, 5);
        let id_skew = p.log.push(t, "S".into(), None, 1001, 1, 0);
        let id_pos = p
            .log
            .push(t, "S".into(), Some(BakeSelection::Position), 1001, 1, 0);
        let id_curv = p
            .log
            .push(t, "S".into(), Some(BakeSelection::Curvature), 1001, 1, 0);
        assert!(p.jump_to_setting(id_ao));
        assert_eq!(p.highlighted_setting(), Some(BakeSettingId::Rays));
        assert!(p.jump_to_setting(id_clamped));
        assert_eq!(p.highlighted_setting(), Some(BakeSettingId::SkewThreshold));
        assert!(p.jump_to_setting(id_skew));
        assert_eq!(p.highlighted_setting(), Some(BakeSettingId::SkewThreshold));
        assert!(p.jump_to_setting(id_pos));
        assert_eq!(p.highlighted_setting(), Some(BakeSettingId::Resolution));
        assert!(p.jump_to_setting(id_curv));
        assert_eq!(p.highlighted_setting(), Some(BakeSettingId::Dilation));
        // The highlighted row carries the jump marker.
        assert_eq!(
            p.row_label(BakeSettingId::Dilation, "Dilation".to_string()),
            "▶ Dilation"
        );
        assert_eq!(p.row_label(BakeSettingId::Rays, "Rays".to_string()), "Rays");
    }

    // --- Margin type (Blender's Extend / Adjacent Faces) ----------------

    #[test]
    fn margin_defaults_to_extend_and_round_trips() {
        let mut p = panel();
        assert_eq!(p.margin(), MarginType::Extend);
        p.set_margin(MarginType::AdjacentFaces);
        assert_eq!(p.margin(), MarginType::AdjacentFaces);
        p.set_margin(MarginType::Extend);
        assert_eq!(p.margin(), MarginType::Extend);
        assert_eq!(margin_key(MarginType::Extend), "bakes.margin-extend");
        assert_eq!(
            margin_key(MarginType::AdjacentFaces),
            "bakes.margin-adjacent"
        );
    }

    #[test]
    fn margin_change_dirties_what_a_dilation_change_dirties() {
        use std::time::Duration;

        let present = [1001];
        let fire_after = |edit: &dyn Fn(&mut BakesPanel)| {
            let mut p = panel();
            p.set_auto_rebake(true);
            p.tiles_mut().sync(&present);
            p.sync_sets(&["A".to_string()]);
            let start = Instant::now();
            let selected = p.tiles.resolve(&present);
            edit(&mut p);
            p.sync_param_tracking(start, &selected);
            p.poll_autorebake(start + Duration::from_millis(500), &selected)
        };
        let by_margin = fire_after(&|p| p.set_margin(MarginType::AdjacentFaces))
            .expect("a margin change must schedule a rebake");
        let by_dilation = fire_after(&|p| p.set_dilation_iterations(8))
            .expect("a dilation change schedules a rebake");
        assert_eq!(by_margin.maps, by_dilation.maps);
        assert_eq!(by_margin.maps, BakeSelection::DEFAULT_ON.to_vec());
        // An unchanged margin dirties nothing.
        assert!(fire_after(&|p| p.set_margin(MarginType::Extend)).is_none());
    }

    /// `umber-cli`'s `tests/margin_cli.rs` seamed quad at 64 px: island A's
    /// seam on column 24 (body left), island B's on column 40 (body
    /// right), the gap 24..40 uncovered. Both islands share 3D edge A-C.
    fn seamed_quad_64() -> umber_mesh::MeshData {
        umber_mesh::MeshData {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            normals: vec![[0.0, 0.0, 1.0]; 6],
            uvs: vec![
                [0.375, 0.875],
                [0.0, 0.125],
                [0.375, 0.125],
                [0.625, 0.875],
                [0.625, 0.125],
                [1.0, 0.875],
            ],
            indices: vec![0, 1, 2, 3, 4, 5],
            material_names: vec![],
            triangle_materials: Vec::new(),
        }
    }

    /// Columns 0..24 and 40..64 covered (rows 8..56), each texel a distinct
    /// colour so a copy pins exactly which texel was sampled.
    fn seamed_map_64() -> Vec<u8> {
        let mut m = vec![0u8; 64 * 64 * 4];
        for y in 8..56u32 {
            for x in (0..24u32).chain(40..64) {
                let i = ((y * 64 + x) * 4) as usize;
                m[i..i + 4].copy_from_slice(&[(x * 3) as u8, (y * 3) as u8, 7, 255]);
            }
        }
        m
    }

    fn texel_64(m: &[u8], x: u32, y: u32) -> [u8; 4] {
        let i = ((y * 64 + x) * 4) as usize;
        [m[i], m[i + 1], m[i + 2], m[i + 3]]
    }

    #[test]
    fn extend_padding_is_byte_identical_and_builds_no_seams() {
        let mesh = seamed_quad_64();
        let pad = Padding {
            margin: MarginType::Extend,
            iterations: 4,
            size: 64,
        };
        let seams = pad.seams(&mesh);
        assert!(seams.is_none());
        let map = seamed_map_64();
        assert_eq!(pad.fill(&mesh, seams.as_ref(), map.clone()).unwrap(), map);
        // A zero-width Adjacent Faces margin builds nothing either.
        let zero = Padding {
            margin: MarginType::AdjacentFaces,
            iterations: 0,
            size: 64,
        };
        assert!(zero.seams(&mesh).is_none());
    }

    #[test]
    fn adjacent_padding_copies_the_partner_island_across_the_seam() {
        let mesh = seamed_quad_64();
        let pad = Padding {
            margin: MarginType::AdjacentFaces,
            iterations: 4,
            size: 64,
        };
        let seams = pad.seams(&mesh);
        assert!(seams.is_some());
        let map = seamed_map_64();
        let out = pad.fill(&mesh, seams.as_ref(), map.clone()).unwrap();
        // Column 24 (centre 24.5, 0.5 px beyond A's seam) samples island
        // B 0.5 px inside ITS seam: column 40, same row. Column 39 (0.5 px
        // beyond B's seam) samples island A at column 23. Extend would
        // leave both uncovered here (this pass), then repeat each island's
        // own border — never the partner's colour.
        for y in [12u32, 30, 50] {
            assert_eq!(texel_64(&out, 24, y), texel_64(&map, 40, y), "row {y}");
            assert_eq!(texel_64(&out, 39, y), texel_64(&map, 23, y), "row {y}");
        }
        // Beyond the 4 px width (column 28 and 35) stays uncovered for
        // the Extend pass that follows.
        assert_eq!(texel_64(&out, 28, 30)[3], 0);
        assert_eq!(texel_64(&out, 35, 30)[3], 0);
        // Covered texels are untouched.
        assert_eq!(texel_64(&out, 10, 30), texel_64(&map, 10, 30));
    }

    #[test]
    fn param_tracking_marks_dirty_and_autorebake_fires_affected_only() {
        use std::time::Duration;

        let present = [1001, 1002];
        // A ray-count change dirties the raycast maps {AO, thickness} —
        // and nothing else (the affected-map set at panel level).
        let mut p = panel();
        p.set_auto_rebake(true);
        p.tiles_mut().sync(&present);
        p.sync_sets(&["A".to_string(), "B".to_string()]);
        p.set_map_enabled(BakeSelection::Thickness, false);
        let start = Instant::now();
        let selected = p.tiles.resolve(&present);
        p.set_rays(32);
        p.sync_param_tracking(start, &selected);
        // Inside the 500 ms window: pending but not due.
        assert!(p
            .poll_autorebake(start + Duration::from_millis(499), &selected)
            .is_none());
        // Due: ONLY the affected + still-checked maps fire (AO — thickness
        // is unchecked, curvature/position were never dirtied).
        let fire = p
            .poll_autorebake(start + Duration::from_millis(500), &selected)
            .expect("debounced fire is due");
        assert_eq!(fire.maps, vec![BakeSelection::Ao]);
        assert!(!fire.skew);
        assert_eq!(fire.tiles, vec![1001, 1002]);
        assert_eq!(fire.sets, vec!["A".to_string(), "B".to_string()]);
        // Firing takes the dirty sets: nothing pending afterward.
        assert!(p
            .poll_autorebake(start + Duration::from_secs(60), &selected)
            .is_none());

        // A skew-threshold change fires the skew tiles when checked (and
        // only the affected sets).
        let mut p = panel();
        p.set_auto_rebake(true);
        p.set_skew_enabled(true);
        p.tiles_mut().sync(&present);
        p.sync_sets(&["A".to_string(), "B".to_string()]);
        p.set_set_enabled("B", false);
        let start = Instant::now();
        let selected = p.tiles.resolve(&present);
        p.set_skew_threshold_deg(25.0);
        p.sync_param_tracking(start, &selected);
        let fire = p
            .poll_autorebake(start + Duration::from_millis(500), &selected)
            .expect("skew fire is due");
        assert!(fire.skew);
        assert!(fire.maps.contains(&BakeSelection::Ao));
        assert!(!fire.maps.contains(&BakeSelection::Thickness));
        assert_eq!(fire.sets, vec!["A".to_string()]);

        // Disabled auto-rebake never fires, however stale the params.
        let mut p = panel();
        p.tiles_mut().sync(&present);
        let selected = p.tiles.resolve(&present);
        p.set_rays(32);
        p.sync_param_tracking(start, &selected);
        assert!(p
            .poll_autorebake(start + Duration::from_secs(60), &selected)
            .is_none());
    }

    #[test]
    fn landed_bake_feeds_the_log() {
        // A finished job appends one log entry per record (map, set,
        // duration, warnings) — the log survives beside the status line.
        let mut p = panel();
        let (release, work) = gated(Ok(vec![
            BakeRecord {
                selection: Some(BakeSelection::Ao),
                set: "Sword".to_string(),
                tile: 1001,
                path: Path::new("/tmp/umber-bakes-test").join("Sword_ambient_occlusion.png"),
                elapsed_ms: 7,
                skew_clamped: 2,
            },
            BakeRecord {
                selection: None,
                set: "Sword".to_string(),
                tile: 1001,
                path: Path::new("/tmp/umber-bakes-test").join("Sword_skew.png"),
                elapsed_ms: 3,
                skew_clamped: 0,
            },
        ]));
        assert!(p.start_job(2, Vec::new(), Vec::new(), work));
        release.send(()).unwrap();
        await_job(&mut p);
        assert_eq!(p.bake_log().len(), 2);
        let entries = p.bake_log().entries();
        assert_eq!(entries[0].selection, Some(BakeSelection::Ao));
        assert_eq!(entries[0].skew_clamped, 2);
        assert_eq!(entries[0].setting_hint(), BakeSettingId::SkewThreshold);
        assert_eq!(entries[1].selection, None);
        assert!(
            entries[1]
                .summary()
                .contains("Sword Skew (correction mask) (tile 1001): 3 ms"),
            "{}",
            entries[1].summary()
        );
    }

    // ---- R-D1: baker settings sync + linked bake groups ----

    fn three_sets(p: &mut BakesPanel) -> Vec<String> {
        let names: Vec<String> = ["A", "B", "C"].iter().map(|s| s.to_string()).collect();
        p.sync_sets(&names);
        names
    }

    fn rays_of(block: &BakeSettingsBlock) -> Option<umber_graph::ParamValue> {
        block.bakers[&BakeSelection::Ao]
            .get(bake_param::RAYS)
            .cloned()
    }

    #[test]
    fn plain_panel_without_a_focus_reads_and_writes_no_block() {
        let mut p = panel();
        three_sets(&mut p);
        p.set_rays(40);
        p.commit_focus_settings();
        assert!(p.sync().settings_for("A").is_none());
        assert_eq!(
            p.sync_carry(),
            umber_core::project::BakeSyncCarry::default()
        );
        assert!(p.sync_carry().is_empty());
    }

    #[test]
    fn snapshot_round_trips_through_apply() {
        let mut p = panel();
        p.set_rays(40);
        p.set_dilation_iterations(7);
        p.set_margin(MarginType::AdjacentFaces);
        p.set_skew_threshold_deg(12.5);
        assert!(p.set_resolution(1024));
        p.set_map_enabled(BakeSelection::Id, true);
        p.set_output_dir(PathBuf::from("/tmp/out-a"));
        let block = p.settings_snapshot();
        assert_eq!(rays_of(&block), Some(umber_graph::ParamValue::Int(40)));
        // Curvature reads no rays: its entry carries none.
        assert!(!block.bakers[&BakeSelection::Curvature].contains_key(bake_param::RAYS));
        let mut q = panel();
        q.apply_settings(&block);
        assert_eq!(q.settings_snapshot(), block);
        assert_eq!(q.rays(), 40);
        assert_eq!(q.dilation_iterations(), 7);
        assert_eq!(q.margin(), MarginType::AdjacentFaces);
        assert_eq!(q.resolution(), 1024);
        assert!(q.is_map_enabled(BakeSelection::Id));
        assert_eq!(q.output_dir(), Path::new("/tmp/out-a"));
    }

    #[test]
    fn id_multi_sources_round_trip_through_snapshot_and_apply() {
        let mut p = panel();
        p.set_map_enabled(BakeSelection::IdMulti, true);
        p.id_multi_sources = vec![
            IdSourceParams {
                source: IdSource::Manual,
                weight: 0.4,
                mask_path: Some("/tmp/masks/rust.png".to_owned()),
                color: [255, 0, 0],
            },
            IdSourceParams {
                source: IdSource::IdMap,
                weight: 1.0,
                mask_path: None,
                color: [10, 20, 30],
            },
        ];
        p.id_multi_blend_mode = IdBlendMode::Max;
        let block = p.settings_snapshot();
        // Flat scalar keys only: every value survives the BakeParamCarry mirror.
        let idm = &block.bakers[&BakeSelection::IdMulti];
        assert_eq!(
            idm.get(bake_param::ID_MULTI_COUNT),
            Some(&umber_graph::ParamValue::Int(2))
        );
        assert_eq!(
            idm.get(&bake_param::id_multi_src_key(0, "mask")),
            Some(&umber_graph::ParamValue::Asset(
                "/tmp/masks/rust.png".to_owned()
            ))
        );
        assert_eq!(
            idm.get(&bake_param::id_multi_src_key(0, "color_r")),
            Some(&umber_graph::ParamValue::Int(255))
        );
        assert!(!idm.contains_key(&bake_param::id_multi_src_key(1, "mask")));
        assert!(!idm.contains_key(bake_param::ID_MULTI_SOURCES));

        let mut q = panel();
        q.apply_settings(&block);
        assert_eq!(q.id_multi_sources, p.id_multi_sources);
        assert_eq!(q.id_multi_blend_mode, IdBlendMode::Max);
        assert_eq!(q.settings_snapshot(), block);
    }

    #[test]
    fn persisted_material_source_is_refused_after_settings_load() {
        let mut p = panel();
        p.set_map_enabled(BakeSelection::IdMulti, true);
        p.id_multi_sources = vec![IdSourceParams {
            source: IdSource::Material,
            weight: 1.0,
            mask_path: None,
            color: [0, 0, 0],
        }];
        let block = p.settings_snapshot();
        let mut q = panel();
        q.apply_settings(&block);
        assert_eq!(q.id_multi_sources[0].source, IdSource::Material);

        let mesh = umber_mesh::MeshData {
            positions: vec![[0.0; 3]; 3],
            normals: vec![[0.0, 0.0, 1.0]; 3],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            indices: vec![0, 1, 2],
            material_names: vec!["A".into()],
            triangle_materials: vec![0],
        };
        let params = umber_bake::IdMultiParams {
            sources: q.id_multi_sources,
            blend_mode: q.id_multi_blend_mode,
            width: 32,
            height: 32,
        };
        assert!(matches!(
            umber_bake::validate_multi(&mesh, &params),
            Err(umber_bake::IdBakeError::MaterialAssignmentUnsupported)
        ));
    }

    #[test]
    fn id_multi_sources_round_trip_through_the_project_file() {
        let mut p = panel();
        let names = three_sets(&mut p);
        p.set_settings_focus(Some("A".into()));
        p.set_map_enabled(BakeSelection::IdMulti, true);
        p.id_multi_sources = vec![
            IdSourceParams {
                source: IdSource::Manual,
                weight: 0.25,
                mask_path: Some("/tmp/masks/cav.png".to_owned()),
                color: [1, 2, 3],
            },
            IdSourceParams {
                source: IdSource::Triangle,
                weight: 0.9,
                mask_path: None,
                color: [200, 100, 50],
            },
        ];
        p.id_multi_blend_mode = IdBlendMode::Replace;
        p.commit_focus_settings();
        let carry = p.sync_carry();
        // The mask path must reach the carry as Text (survives serde).
        let idm = &carry.sets[&names[0]].bakers["id_multi"];
        assert!(matches!(
            idm.get(&bake_param::id_multi_src_key(0, "mask")),
            Some(umber_core::project::BakeParamCarry::Text(_))
        ));

        let dir = std::env::temp_dir().join(format!(
            "umber-idmulti-{}-{}",
            std::process::id(),
            BakesPanel::now_unix_secs()
        ));
        let model = umber_core::project::ProjectModel::new(
            vec![umber_core::TextureSet::new_default("A")],
            Vec::new(),
            umber_core::project::ProjectSettings::default(),
        )
        .with_bake_sync(carry.clone());
        umber_core::project::save_to_dir(&model, &dir).unwrap();
        let loaded = umber_core::project::load_from_dir(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(loaded.bake_sync, carry);

        let mut q = panel();
        q.sync_sets(&names);
        q.load_sync_carry(&loaded.bake_sync);
        let block = q.sync().settings_for(&names[0]).unwrap().clone();
        let mut r = panel();
        r.apply_settings(&block);
        assert_eq!(r.id_multi_sources, p.id_multi_sources);
        assert_eq!(r.id_multi_blend_mode, IdBlendMode::Replace);
        assert_eq!(r.settings_snapshot(), p.settings_snapshot());
    }

    #[test]
    fn id_multi_legacy_stops_encoding_still_loads() {
        let mut params = BTreeMap::new();
        params.insert(
            bake_param::ID_MULTI_SOURCES.to_owned(),
            umber_graph::ParamValue::Stops(vec![
                (0.0, [0.0, 0.5, 0.0, 0.0]), // Triangle, weight 0.5
                (1.0, [3.0, 1.0, 0.0, 0.0]), // Manual, weight 1.0
            ]),
        );
        params.insert(
            bake_param::ID_MULTI_BLEND_MODE.to_owned(),
            umber_graph::ParamValue::Int(1),
        );
        let block = BakeSettingsBlock {
            bakers: [(BakeSelection::IdMulti, params)].into_iter().collect(),
            out_dir: PathBuf::from("/tmp/umber-bakes-test"),
        };
        let mut q = panel();
        q.apply_settings(&block);
        assert_eq!(q.id_multi_sources.len(), 2);
        assert_eq!(q.id_multi_sources[0].source, IdSource::Triangle);
        assert!((q.id_multi_sources[0].weight - 0.5).abs() < 1e-6);
        assert_eq!(q.id_multi_sources[0].mask_path, None);
        assert_eq!(q.id_multi_sources[0].color, [255, 255, 255]);
        assert_eq!(q.id_multi_sources[1].source, IdSource::Manual);
        assert_eq!(q.id_multi_blend_mode, IdBlendMode::Max);
    }

    #[test]
    fn linked_group_of_three_fans_out_three_jobs_with_equal_settings() {
        let mut p = panel();
        let names = three_sets(&mut p);
        for k in BakeSelection::ALL {
            p.set_map_enabled(k, k == BakeSelection::Ao);
        }
        p.set_settings_focus(Some("A".into()));
        p.set_rays(24);
        let group = p.link_sets(&names).expect("link three");
        assert_eq!(p.sync().groups().len(), 1);
        assert_eq!(p.sync().groups()[0].name, group);
        assert_eq!(p.sync().groups()[0].members, names);

        // One map (AO), single-tile mesh: exactly one job per member.
        let jobs = p.group_plan("B", &[FIRST_TILE]);
        assert_eq!(jobs.len(), 3);
        let members: Vec<&str> = jobs.iter().map(|(m, _, _)| m.as_str()).collect();
        assert_eq!(members, ["A", "B", "C"]);
        assert!(jobs
            .iter()
            .all(|(_, j, _)| j.selection == BakeSelection::Ao));
        assert!(jobs.windows(2).all(|w| w[0].2 == w[1].2), "settings differ");
        assert_eq!(rays_of(&jobs[0].2), Some(umber_graph::ParamValue::Int(24)));
        // Two maps -> 3 members x 2 jobs.
        p.set_map_enabled(BakeSelection::Curvature, true);
        p.commit_focus_settings();
        assert_eq!(p.group_plan("C", &[FIRST_TILE]).len(), 6);
        // An unlinked set fans out to itself only.
        let mut solo = panel();
        three_sets(&mut solo);
        assert!(solo
            .group_plan("A", &[FIRST_TILE])
            .iter()
            .all(|(m, _, _)| m == "A"));
    }

    #[test]
    fn editing_through_member_a_is_visible_reading_member_b() {
        let mut p = panel();
        let names = three_sets(&mut p);
        p.link_sets(&names).unwrap();
        p.set_settings_focus(Some("A".into()));
        p.set_rays(48);
        p.commit_focus_settings();
        let b = p.sync().settings_for("B").unwrap();
        assert_eq!(rays_of(b), Some(umber_graph::ParamValue::Int(48)));
        // Switching the sliders to B shows A's edit.
        p.set_rays(4);
        p.set_settings_focus(Some("B".into()));
        assert_eq!(p.rays(), 4, "the edit before the switch lands on the group");
        assert_eq!(
            rays_of(p.sync().settings_for("C").unwrap()),
            Some(umber_graph::ParamValue::Int(4))
        );
    }

    #[test]
    fn unlink_materializes_the_group_block_and_later_edits_diverge() {
        let mut p = panel();
        let names = three_sets(&mut p);
        p.set_settings_focus(Some("A".into()));
        p.set_rays(32);
        p.link_sets(&names).unwrap();
        p.unlink_set("B").unwrap();
        assert!(p.sync().group_of("B").is_none());
        // B kept the materialized copy.
        assert_eq!(
            rays_of(p.sync().settings_for("B").unwrap()),
            Some(umber_graph::ParamValue::Int(32))
        );
        // Editing A (still linked with C) leaves B unchanged.
        p.set_rays(8);
        p.commit_focus_settings();
        assert_eq!(
            rays_of(p.sync().settings_for("C").unwrap()),
            Some(umber_graph::ParamValue::Int(8))
        );
        assert_eq!(
            rays_of(p.sync().settings_for("B").unwrap()),
            Some(umber_graph::ParamValue::Int(32))
        );
        // Unlinking one of the last two dissolves the group: both keep it.
        p.unlink_set("C").unwrap();
        assert!(p.sync().groups().is_empty());
        assert!(p.sync().group_of("A").is_none());
        assert_eq!(
            rays_of(p.sync().settings_for("A").unwrap()),
            Some(umber_graph::ParamValue::Int(8))
        );
        assert_eq!(
            p.unlink_set("A"),
            Err(BakeSyncError::NotLinked { set: "A".into() })
        );
    }

    #[test]
    fn link_refusals_change_nothing() {
        let mut p = panel();
        three_sets(&mut p);
        assert_eq!(p.link_sets(&["A".into()]), Err(BakeSyncError::TooFewSets));
        assert_eq!(
            p.link_sets(&["A".into(), "A".into()]),
            Err(BakeSyncError::TooFewSets)
        );
        p.link_sets(&["A".into(), "B".into()]).unwrap();
        let before = p.sync().clone();
        assert!(matches!(
            p.link_sets(&["B".into(), "C".into()]),
            Err(BakeSyncError::AlreadyLinked { set, .. }) if set == "B"
        ));
        assert_eq!(p.sync(), &before);
        assert!(!BakeSyncError::TooFewSets.message().is_empty());
    }

    #[test]
    fn paste_onto_a_set_with_the_same_bakers_applies_every_carried_value() {
        let mut p = panel();
        three_sets(&mut p);
        p.set_settings_focus(Some("A".into()));
        p.set_rays(56);
        p.set_dilation_iterations(3);
        p.set_skew_threshold_deg(20.0);
        p.set_output_dir(PathBuf::from("/tmp/out-copied"));
        p.copy_settings();
        let copied = p.sync().clipboard().cloned().unwrap();

        // B has the same baker set (the defaults) but other values.
        p.set_settings_focus(Some("B".into()));
        p.set_rays(4);
        p.set_dilation_iterations(60);
        p.set_output_dir(PathBuf::from("/tmp/out-b"));
        p.commit_focus_settings();
        assert_eq!(p.paste_settings(&["B".into(), "C".into()]), Ok(2));
        assert_eq!(p.sync().settings_for("B"), Some(&copied));
        assert_eq!(p.sync().settings_for("C"), Some(&copied));
        // The focus (B) took the paste: the sliders reload.
        assert_eq!(p.rays(), 56);
        assert_eq!(p.dilation_iterations(), 3);
        assert_eq!(p.output_dir(), Path::new("/tmp/out-copied"));
    }

    #[test]
    fn paste_onto_a_set_missing_a_baker_refuses_naming_the_kind() {
        let mut p = panel();
        three_sets(&mut p);
        p.set_settings_focus(Some("A".into()));
        p.set_map_enabled(BakeSelection::BentNormal, true);
        p.copy_settings();
        // B lacks bent normal.
        p.set_settings_focus(Some("B".into()));
        p.set_map_enabled(BakeSelection::BentNormal, false);
        p.set_rays(4);
        p.commit_focus_settings();
        // C has every baker: the paste is all or nothing, so C is
        // untouched too.
        p.set_settings_focus(Some("C".into()));
        p.set_map_enabled(BakeSelection::BentNormal, true);
        p.set_rays(12);
        p.commit_focus_settings();
        let before = p.sync().clone();
        let err = p
            .paste_settings(&["C".into(), "B".into()])
            .expect_err("partial paste refuses");
        assert_eq!(
            err,
            BakeSyncError::MissingBaker {
                set: "B".into(),
                kind: BakeSelection::BentNormal,
            }
        );
        assert_eq!(p.sync().groups(), before.groups());
        assert_eq!(p.sync().settings_for("B"), before.settings_for("B"));
        assert_eq!(p.sync().settings_for("C"), before.settings_for("C"));
        assert_eq!(p.rays(), 12);
        // The refusal message names the set and the missing kind.
        let message = err.message();
        assert!(message.contains('B'), "{message}");
        assert!(
            message.contains(&BakeSelection::BentNormal.label()),
            "{message}"
        );
        // An empty clipboard refuses too.
        let mut q = panel();
        assert_eq!(
            q.paste_settings(&["A".into()]),
            Err(BakeSyncError::NothingCopied)
        );
    }

    #[test]
    fn sync_carry_round_trips_through_the_project_file() {
        let mut p = panel();
        let names = three_sets(&mut p);
        p.set_settings_focus(Some("A".into()));
        p.set_rays(28);
        p.set_skew_threshold_deg(17.5);
        p.link_sets(&names[..2]).unwrap();
        p.set_settings_focus(Some("C".into()));
        p.set_rays(6);
        p.commit_focus_settings();
        let carry = p.sync_carry();
        assert_eq!(carry.groups.len(), 1);
        assert_eq!(carry.groups[0].members, ["A", "B"]);
        assert!(carry.sets.contains_key("C"));
        assert!(!carry.sets.contains_key("A"));

        let dir = std::env::temp_dir().join(format!(
            "umber-bakes-sync-{}-{}",
            std::process::id(),
            BakesPanel::now_unix_secs()
        ));
        let model = umber_core::project::ProjectModel::new(
            vec![umber_core::TextureSet::new_default("A")],
            Vec::new(),
            umber_core::project::ProjectSettings::default(),
        )
        .with_bake_sync(carry.clone());
        umber_core::project::save_to_dir(&model, &dir).unwrap();
        let loaded = umber_core::project::load_from_dir(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(loaded.bake_sync, carry);

        let mut q = panel();
        q.load_sync_carry(&loaded.bake_sync);
        assert_eq!(q.sync().groups(), p.sync().groups());
        assert_eq!(q.sync().settings_for("C"), p.sync().settings_for("C"));
        assert_eq!(q.sync().clipboard(), None);
        assert_eq!(q.settings_focus(), None);
        // Editing through a member after reload still writes the group.
        q.sync_sets(&names);
        q.set_settings_focus(Some("B".into()));
        assert_eq!(q.rays(), 28);
        q.set_rays(10);
        q.commit_focus_settings();
        assert_eq!(
            rays_of(q.sync().settings_for("A").unwrap()),
            Some(umber_graph::ParamValue::Int(10))
        );
    }

    #[test]
    fn hand_edited_sync_carry_loads_with_mercy() {
        use umber_core::project::{BakeGroupCarry, BakeSettingsBlockCarry, BakeSyncCarry};
        let block = BakeSettingsBlockCarry {
            bakers: [
                ("ao".to_string(), BTreeMap::new()),
                ("nope".to_string(), BTreeMap::new()),
            ]
            .into_iter()
            .collect(),
            out_dir: None,
        };
        let carry = BakeSyncCarry {
            sets: [("A".to_string(), block.clone())].into_iter().collect(),
            groups: vec![
                BakeGroupCarry {
                    name: "G1".into(),
                    members: vec!["A".into(), "B".into()],
                    settings: block.clone(),
                },
                // B is claimed twice; the second group dissolves to C.
                BakeGroupCarry {
                    name: "G2".into(),
                    members: vec!["B".into(), "C".into()],
                    settings: block,
                },
            ],
        };
        let mut p = panel();
        p.load_sync_carry(&carry);
        assert_eq!(p.sync().groups().len(), 1);
        assert_eq!(p.sync().groups()[0].members, ["A", "B"]);
        assert!(p.sync().group_of("C").is_none());
        let c = p.sync().settings_for("C").unwrap();
        // The unknown baker key dropped; the missing out dir fell back.
        assert_eq!(
            c.bakers.keys().copied().collect::<Vec<_>>(),
            [BakeSelection::Ao]
        );
        assert_eq!(c.out_dir, p.output_dir());
    }

    #[test]
    fn kind_keys_are_stable_and_invert() {
        for k in BakeSelection::ALL
            .into_iter()
            .chain([BakeSelection::Height])
        {
            assert_eq!(BakeSelection::from_kind_key(k.kind_key()), Some(k));
        }
        assert_eq!(BakeSelection::Ao.kind_key(), "ao");
        assert_eq!(BakeSelection::from_kind_key("bogus"), None);
    }
}
