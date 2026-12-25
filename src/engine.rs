//! Single fixed-height strip job. Keep the original f64 geometry for scoring
//! and convert only at jagua's external representation boundary.
//! Status: a complete layout can seed the next call. The caller decides fit.
//! Cancellation is cooperative during sparrow's search. Recheck latency on
//! larger jobs since initial construction does not poll the terminator.
use crate::{
    Instance, PieceType, Placement,
    geom::{self, Bounds, rotate},
};
use jagua_rs::{
    entities::Layout,
    io::{
        ext_repr::{
            ExtItem, ExtLayout, ExtOrientation, ExtPlacedItem, ExtRotation, ExtSPolygon, ExtShape,
            ExtTransformation,
        },
        import::Importer,
    },
    probs::spp::entities::{SPProblem, SPSolution},
    probs::spp::io::{
        self as spp,
        ext_repr::{ExtItem as DemandItem, ExtSPInstance, ExtSPSolution},
    },
};
use rand::{SeedableRng, rngs::Xoshiro256PlusPlus};
use sparrow::{
    config::{DEFAULT_SPARROW_CONFIG, SparrowConfig, SplitMode},
    optimizer::{optimize, separator::Separator},
    util::{
        listener::{DummySolListener, ReportType, SolutionListener},
        terminator::Terminator,
    },
};
use std::{
    cell::Cell,
    f64::consts::{PI, TAU},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq)]
pub enum Angles {
    Continuous,
    /// Allowed rotations in degrees, without reflections.
    Discrete(Vec<f64>),
}

pub fn parse_angles(value: &str) -> Result<Angles, String> {
    if value == "continuous" {
        return Ok(Angles::Continuous);
    }
    value
        .split(',')
        .map(|s| {
            if s.trim().is_empty() {
                return Err("angles must not be empty".into());
            }
            s.trim()
                .parse::<f64>()
                .ok()
                .filter(|a| a.is_finite())
                .ok_or_else(|| format!("invalid angle: {s}"))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Angles::Discrete)
}

#[derive(Clone, Debug)]
pub struct StripJob {
    pub n_sets: u32,
    pub angles: Angles,
    pub explore_secs: f64,
    pub compress_secs: f64,
    pub stall_secs: f64,
    pub workers: usize,
    pub seed: u64,
    pub min_sep: f64,
    pub cancel: Arc<AtomicBool>,
    pub warm_start: Option<Vec<Placement>>,
    pub target_length: Option<f64>,
}

impl Default for StripJob {
    fn default() -> Self {
        let config = DEFAULT_SPARROW_CONFIG;
        Self {
            n_sets: 1,
            angles: Angles::Continuous,
            explore_secs: config.expl_cfg.time_limit.as_secs_f64(),
            compress_secs: config.cmpr_cfg.time_limit.as_secs_f64(),
            stall_secs: 0.,
            workers: 2,
            seed: 1,
            min_sep: 1.01,
            cancel: Arc::new(AtomicBool::new(false)),
            warm_start: None,
            target_length: None,
        }
    }
}

#[derive(Debug)]
pub struct StripResult {
    pub length: f64,
    pub placements: Vec<Placement>,
    pub density: f64,
    pub elapsed_secs: f64,
    pub last_improve_secs: f64,
}

// A target hit stops this job only. Siblings keep searching until the
// orchestrator has checked the exported f64 geometry.
struct Target<'a> {
    inst: &'a Instance,
    shift: f64,
    length: Option<f64>,
    hit: &'a AtomicBool,
    best_width: Option<f32>,
    last_improve: &'a Cell<Instant>,
}

impl SolutionListener for Target<'_> {
    fn report(&mut self, report: ReportType, solution: &SPSolution) {
        if !matches!(report, ReportType::ExplFeas | ReportType::CmprFeas) {
            return;
        }
        let width = solution.strip_width();
        match self.best_width {
            None => self.best_width = Some(width),
            Some(best) if width < best => {
                self.best_width = Some(width);
                self.last_improve.set(Instant::now());
            }
            _ => {}
        }
        // sparrow 6186a79 src/optimizer/explore.rs:30-39 reports the initial
        // snapshot before separating. Check it with jagua src/entities/layout.rs:163.
        // fit_strip also adds relative padding (spp/entities/problem.rs:52-63),
        // so compare the exported right edge, not the padded strip width.
        if let Some(limit) = self.length
            && export_poses(self.inst, solution, self.shift).1 <= limit
            && Layout::from_snapshot(solution.layout_snapshot()).is_collision_free()
        {
            self.hit.store(true, Ordering::Release);
        }
    }
}

// Give each phase a fresh stall window while keeping the job's width record.
// Opt-in pending bench 2026-12-16. High confidence in the clock rule, poll latency varies.
fn stalled(now: Instant, phase_start: Instant, last_improve: Instant, stall_secs: f64) -> bool {
    stall_secs > 0.
        && now
            .duration_since(phase_start.max(last_improve))
            .as_secs_f64()
            >= stall_secs
}

struct Stop<'a> {
    cancel: &'a AtomicBool,
    hit: &'a AtomicBool,
    end: Instant,
    phase_end: Instant,
    phase_start: Option<Instant>,
    stall_secs: f64,
    last_improve: &'a Cell<Instant>,
}

impl<'a> Stop<'a> {
    fn new(
        job: &'a StripJob,
        hit: &'a AtomicBool,
        end: Instant,
        last_improve: &'a Cell<Instant>,
    ) -> Self {
        Self {
            cancel: &job.cancel,
            hit,
            end,
            phase_end: end,
            phase_start: None,
            stall_secs: if job.target_length.is_some() {
                0.
            } else {
                job.stall_secs
            },
            last_improve,
        }
    }
}

impl Terminator for Stop<'_> {
    fn kill(&self) -> bool {
        if self.cancel.load(Ordering::Acquire) || self.hit.load(Ordering::Acquire) {
            return true;
        }
        let now = Instant::now();
        now >= self.phase_end
            || (self.stall_secs > 0.
                && self.phase_start.is_some_and(|start| {
                    stalled(now, start, self.last_improve.get(), self.stall_secs)
                }))
    }

    fn new_timeout(&mut self, timeout: Duration) {
        let now = Instant::now();
        self.phase_start = Some(now);
        self.phase_end = now.checked_add(timeout).unwrap_or(self.end).min(self.end);
    }

    fn timeout_at(&self) -> Option<Instant> {
        Some(self.phase_end)
    }
}

fn polygon(piece: &PieceType) -> ExtSPolygon {
    if let Some(r) = piece.radius {
        // Apothem >= r even after f32 rounding. Reserve half the 0.01 mm
        // radial allowance for rounding and the small outward margin.
        let sides = (PI / (r / (r + 0.005)).acos()).ceil() as usize;
        let outer = r * (1. + f64::from(f32::EPSILON)) / (PI / sides as f64).cos();
        ExtSPolygon(
            (0..sides)
                .map(|i| {
                    let (sin, cos) = (TAU * i as f64 / sides as f64).sin_cos();
                    ((outer * cos) as f32, (outer * sin) as f32)
                })
                .collect(),
        )
    } else {
        ExtSPolygon(
            piece
                .verts
                .iter()
                .map(|&[x, y]| (x as f32, y as f32))
                .collect(),
        )
    }
}

#[test]
fn circle_edges_enclose_the_disk_after_f32_conversion() {
    for r in [1., 45., 749.] {
        let ExtSPolygon(vertices) = polygon(&PieceType {
            id: "circle".into(),
            qty: 1,
            verts: vec![],
            radius: Some(r),
        });
        for (&(x, y), &(a, b)) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
            let (x, y, a, b) = (f64::from(x), f64::from(y), f64::from(a), f64::from(b));
            assert!(x.hypot(y) - r < 0.01);
            assert!((x * b - y * a) / (a - x).hypot(b - y) >= r);
        }
    }
}

const EDGE: f64 = 0.005;

// jagua-rs 2.0.0 src/io/import.rs:48-54,88 inflates each piece by sep/2.
// src/probs/spp/io/import.rs:54-61 and entities/strip.rs:46-49 deflate the
// strip by sep/2. Extend each side by sep - EDGE and translate the origin
// by the same amount, preserving the full separation between pieces.
fn shift(job: &StripJob) -> f64 {
    job.min_sep - EDGE
}

fn external(inst: &Instance, job: &StripJob) -> ExtSPInstance {
    let rotation = match &job.angles {
        Angles::Continuous => ExtRotation::Continuous {},
        Angles::Discrete(a) => ExtRotation::Discrete {
            angles: a.iter().map(|&x| x as f32).collect(),
        },
    };
    let items = inst
        .types
        .iter()
        .enumerate()
        .map(|(id, t)| DemandItem {
            demand: u64::from(t.qty) * u64::from(job.n_sets),
            base: ExtItem {
                id: id as u64,
                orientation: ExtOrientation {
                    rotation: rotation.clone(),
                    reflection_axes: vec![],
                },
                shape: ExtShape::SimplePolygon(polygon(t)),
                min_quality: None,
            },
        })
        .collect();
    ExtSPInstance {
        name: "hpfn".into(),
        items,
        // Leave two f32 steps for contact rounding at exact fits (one per
        // edge). Restore the physical margin on export in f64.
        strip_height: ((inst.w + 2. * shift(job)) as f32).next_up().next_up(),
        min_item_separation: job.min_sep as f32,
    }
}

fn local_bounds(inst: &Instance, p: &Placement) -> Bounds {
    let piece = &inst.types[p.type_idx];
    if let Some(r) = piece.radius {
        return Bounds {
            lo: [-r, -r],
            hi: [r, r],
        };
    }
    let rot = p.theta.sin_cos();
    Bounds::of(piece.verts.iter().map(|&v| rotate(v, rot)))
}

fn length(inst: &Instance, placements: &[Placement]) -> f64 {
    placements
        .iter()
        .map(|p| p.tx + local_bounds(inst, p).hi[0])
        .fold(0., f64::max)
}

fn warm_solution(
    inst: &Instance,
    job: &StripJob,
    poses: &[Placement],
) -> Result<ExtSPSolution, String> {
    let mut remaining: Vec<_> = inst
        .types
        .iter()
        .map(|t| u64::from(t.qty) * u64::from(job.n_sets))
        .collect();
    let mut placed_items = Vec::with_capacity(poses.len());
    for p in poses {
        let count = remaining
            .get_mut(p.type_idx)
            .ok_or("unknown warm start type")?;
        *count = count.checked_sub(1).ok_or("excess warm start copies")?;
        if ![p.tx, p.ty, p.theta.to_degrees()]
            .iter()
            .all(|&x| (x as f32).is_finite())
        {
            return Err("invalid warm start pose".into());
        }
        placed_items.push(ExtPlacedItem {
            item_id: p.type_idx as u64,
            transformation: ExtTransformation {
                reflected: false,
                rotation: p.theta.to_degrees() as f32,
                translation: ((p.tx + shift(job)) as f32, (p.ty + shift(job)) as f32),
            },
        });
    }
    if remaining.iter().any(|&n| n != 0) {
        return Err("incomplete warm start".into());
    }
    // From the shifted origin, allow the full inset at the right plus
    // rounding and the circle polygon's outward allowance.
    let width = shift(job) + length(inst, poses) + job.min_sep + 0.01;
    let density = (inst.set_area() * f64::from(job.n_sets) / (inst.w * width)) as f32;
    Ok(ExtSPSolution {
        strip_width: width as f32,
        layout: ExtLayout {
            container_id: 0,
            placed_items,
            density,
        },
        density,
        run_time_sec: 0,
    })
}

fn export_poses(inst: &Instance, solution: &SPSolution, shift: f64) -> (Vec<Placement>, f64) {
    let mut right = 0.0_f64;
    let poses = spp::export(solution, solution.time_stamp)
        .layout
        .placed_items
        .into_iter()
        .map(|item| {
            let t = item.transformation;
            let mut p = Placement {
                type_idx: item.item_id as usize,
                set_id: 0,
                theta: f64::from(t.rotation).to_radians(),
                tx: f64::from(t.translation.0) - shift,
                ty: f64::from(t.translation.1) - shift,
            };
            let b = local_bounds(inst, &p);
            p.tx = p.tx.max(EDGE - b.lo[0]);
            p.ty = p.ty.min(inst.w - EDGE - b.hi[1]).max(EDGE - b.lo[1]);
            right = right.max(p.tx + b.hi[0]);
            p
        })
        .collect();
    (poses, right)
}

// The imported proxy can round neighboring translations apart. Sweep the
// original poses in f64, using the same transforms and distances as output.
fn warm_separated(inst: &Instance, poses: &[Placement], min_sep: f64) -> bool {
    let gap = min_sep - 1e-9;
    let mut shapes = Vec::with_capacity(poses.len());
    for p in poses {
        let t = &inst.types[p.type_idx];
        let center = [p.tx, p.ty];
        let rot = p.theta.sin_cos();
        let vertices: Vec<_> = t
            .verts
            .iter()
            .map(|&v| {
                let [x, y] = rotate(v, rot);
                [x + p.tx, y + p.ty]
            })
            .collect();
        let bounds = match t.radius {
            Some(r) => Bounds {
                lo: [p.tx - r, p.ty - r],
                hi: [p.tx + r, p.ty + r],
            },
            None => Bounds::of(vertices.iter().copied()),
        };
        shapes.push((bounds, center, t.radius, vertices));
    }
    shapes.sort_unstable_by(|a, b| a.0.lo[0].total_cmp(&b.0.lo[0]));
    for (i, (a, c, r, p)) in shapes.iter().enumerate() {
        for (b, d, s, q) in &shapes[i + 1..] {
            if b.lo[0] - a.hi[0] > gap {
                break;
            }
            if a.distance2(*b) > gap * gap {
                continue;
            }
            let distance = match (*r, *s) {
                (Some(r), Some(s)) => geom::circle_distance(*c, r, *d, s),
                (Some(r), None) => geom::circle_polygon_distance(*c, r, q),
                (None, Some(s)) => geom::circle_polygon_distance(*d, s, p),
                (None, None) => geom::polygon_distance(p, q),
            };
            if !distance.is_finite() || distance < gap {
                return false;
            }
        }
    }
    true
}

fn choose_layout(
    inst: &Instance,
    job: &StripJob,
    warm_feasible: bool,
    optimized: (Vec<Placement>, f64),
) -> (Vec<Placement>, f64) {
    // A narrower padded f32 strip need not improve the true f64 right edge.
    if let Some(warm) = &job.warm_start
        && warm_feasible
    {
        let previous = length(inst, warm);
        if previous <= optimized.1 && warm_separated(inst, warm, job.min_sep) {
            return (warm.clone(), previous);
        }
    }
    optimized
}

#[derive(Debug)]
pub(crate) struct Overrides {
    explore_ratio: Option<f64>,
    no_imprv: Option<usize>,
    shrink_step: Option<f32>,
    cmpr_range: Option<(f32, f32)>,
    cmpr_split: Option<SplitMode>,
    expl_handoff: Option<f32>,
    simpl_tol: Option<f32>,
    samples: Option<(usize, usize, usize)>,
    strikes: Option<usize>,
}

pub(crate) fn sparrow_overrides() -> Result<Overrides, String> {
    Overrides::parse(|name| match std::env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(_) => Err(format!("invalid {name}")),
    })
}

impl Overrides {
    fn parse(get: impl Fn(&str) -> Result<Option<String>, String>) -> Result<Self, String> {
        let explore_ratio = get("HPFN_EXPLORE_RATIO")?
            .map(|s| {
                s.parse::<f64>()
                    .ok()
                    .filter(|&v| 0. < v && v < 1.)
                    .ok_or("HPFN_EXPLORE_RATIO must be in (0, 1)")
            })
            .transpose()?;
        let no_imprv = get("HPFN_NO_IMPRV")?
            .map(|s| {
                s.parse::<usize>()
                    .ok()
                    .filter(|&v| v >= 1)
                    .ok_or("HPFN_NO_IMPRV must be a positive integer")
            })
            .transpose()?;
        let shrink_step = get("HPFN_SHRINK_STEP")?
            .map(|s| {
                s.parse::<f32>()
                    .ok()
                    .filter(|&v| 0. < v && v < 1.)
                    .ok_or("HPFN_SHRINK_STEP must be in (0, 1)")
            })
            .transpose()?;
        let cmpr_range = get("HPFN_CMPR_RANGE")?
            .map(|s| {
                s.split_once(',')
                    .and_then(|(a, b)| Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?)))
                    .filter(|&(a, b)| 1. > a && a >= b && b > 0.)
                    .ok_or("HPFN_CMPR_RANGE must be a,b with 1 > a >= b > 0")
            })
            .transpose()?;
        let cmpr_split = get("HPFN_CMPR_SPLIT")?
            .map(|s| match s.as_str() {
                "random" => Ok(SplitMode::Random),
                "golden" => Ok(SplitMode::Golden),
                _ => Err("HPFN_CMPR_SPLIT must be random or golden"),
            })
            .transpose()?;
        let expl_handoff = get("HPFN_EXPL_HANDOFF")?
            .map(|s| {
                s.parse::<f32>()
                    .ok()
                    .filter(|&v| 0. < v && v < 1.)
                    .ok_or("HPFN_EXPL_HANDOFF must be in (0, 1)")
            })
            .transpose()?;
        let simpl_tol = get("HPFN_SIMPL_TOL")?
            .map(|s| {
                s.parse::<f32>()
                    .ok()
                    .filter(|&v| 0. < v && v < 0.05)
                    .ok_or("HPFN_SIMPL_TOL must be in (0, 0.05)")
            })
            .transpose()?;
        let positive = |s: &str| s.parse::<usize>().ok().filter(|&v| v > 0);
        let samples = get("HPFN_SAMPLES")?
            .map(|s| {
                let mut parts = s.split(',').map(positive);
                match (parts.next(), parts.next(), parts.next(), parts.next()) {
                    (Some(Some(c)), Some(Some(f)), Some(Some(d)), None) => Ok((c, f, d)),
                    _ => Err("HPFN_SAMPLES must be c,f,d with three positive integers"),
                }
            })
            .transpose()?;
        let strikes = get("HPFN_STRIKES")?
            .map(|s| positive(&s).ok_or("HPFN_STRIKES must be a positive integer"))
            .transpose()?;
        Ok(Self {
            explore_ratio,
            no_imprv,
            shrink_step,
            cmpr_range,
            cmpr_split,
            expl_handoff,
            simpl_tol,
            samples,
            strikes,
        })
    }

    fn apply(self, cfg: &mut SparrowConfig) -> Result<(), String> {
        if let Some(ratio) = self.explore_ratio {
            let total = cfg
                .expl_cfg
                .time_limit
                .checked_add(cfg.cmpr_cfg.time_limit)
                .ok_or("deadline out of range")?;
            cfg.expl_cfg.time_limit = Duration::try_from_secs_f64(total.as_secs_f64() * ratio)
                .map_err(|e| format!("invalid time: {e}"))?;
            cfg.cmpr_cfg.time_limit = total
                .checked_sub(cfg.expl_cfg.time_limit)
                .ok_or("deadline out of range")?;
        }
        if let Some(limit) = self.no_imprv {
            cfg.expl_cfg.separator_config.iter_no_imprv_limit = limit;
            cfg.cmpr_cfg.separator_config.iter_no_imprv_limit = limit;
        }
        if let Some(step) = self.shrink_step {
            cfg.expl_cfg.shrink_step = step;
        }
        if let Some(range) = self.cmpr_range {
            cfg.cmpr_cfg.shrink_range = range;
        }
        if let Some(mode) = self.cmpr_split {
            cfg.cmpr_cfg.split_mode = mode;
        }
        if let Some(fraction) = self.expl_handoff {
            cfg.expl_cfg.stall_handoff = Some(fraction);
        }
        if let Some(tolerance) = self.simpl_tol {
            cfg.poly_simpl_tolerance = Some(tolerance);
        }
        for sep in [
            &mut cfg.expl_cfg.separator_config,
            &mut cfg.cmpr_cfg.separator_config,
        ] {
            if let Some((container, focussed, descents)) = self.samples {
                sep.sample_config.n_container_samples = container;
                sep.sample_config.n_focussed_samples = focussed;
                sep.sample_config.n_coord_descents = descents;
            }
            if let Some(strikes) = self.strikes {
                sep.strike_limit = strikes;
            }
        }
        Ok(())
    }
}

/// Pack exactly the requested demand. The strip may extend past the sheet.
/// A warm start must be complete, but squeezed seeds can overlap.
pub fn solve_strip(inst: &Instance, job: &StripJob) -> Result<StripResult, String> {
    let start = Instant::now();
    if job.n_sets == 0 || job.workers == 0 {
        return Err("sets and workers must be positive".into());
    }
    if inst
        .types
        .iter()
        .any(|p| p.radius.is_some_and(|r| 2. * (r + EDGE) > inst.w))
    {
        return Err("circle too large for strip".into());
    }
    let mut cfg = DEFAULT_SPARROW_CONFIG;
    let duration =
        |secs| Duration::try_from_secs_f64(secs).map_err(|e| format!("invalid time: {e}"));
    cfg.expl_cfg.time_limit = duration(job.explore_secs)?;
    cfg.cmpr_cfg.time_limit = duration(job.compress_secs)?;
    cfg.expl_cfg.separator_config.n_workers = job.workers;
    cfg.cmpr_cfg.separator_config.n_workers = job.workers;
    if job.target_length.is_some() {
        // Targeted race jobs bypass all Sparrow search overrides.
        // Sparrow polls the terminator between strikes. Its default 200
        // non-improving iterations can keep a cancelled race alive for
        // several seconds on a full sheet. Use shorter strikes for races.
        // HPFN_RACE_STRIKE overrides the cap (0 = keep sparrow's default);
        // experiment knob for search quality versus cancel latency.
        let cap = std::env::var("HPFN_RACE_STRIKE")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(8);
        if cap > 0 {
            for sep in [
                &mut cfg.expl_cfg.separator_config,
                &mut cfg.cmpr_cfg.separator_config,
            ] {
                sep.iter_no_imprv_limit = sep.iter_no_imprv_limit.min(cap);
            }
        }
    } else {
        sparrow_overrides()?.apply(&mut cfg)?;
    }
    let end = start
        .checked_add(cfg.expl_cfg.time_limit)
        .and_then(|t| t.checked_add(cfg.cmpr_cfg.time_limit))
        .ok_or("deadline out of range")?;
    let hit = AtomicBool::new(false);
    // Sparrow calls both callbacks on this lane. No clock is shared across jobs.
    let last_improve = Cell::new(start);
    let mut stop = Stop::new(job, &hit, end, &last_improve);

    let importer = Importer::new(
        cfg.cde_config,
        cfg.poly_simpl_tolerance,
        cfg.narrow_concavity_cutoff_ratio,
    );
    let instance = spp::import_instance(&importer, &external(inst, job))
        .map_err(|e| format!("strip input: {e}"))?;
    let mut initial = job
        .warm_start
        .as_deref()
        .map(|poses| {
            let ext = warm_solution(inst, job, poses).map_err(|e| format!("warm start: {e}"))?;
            spp::import_solution(&instance, &ext).map_err(|e| format!("warm start: {e}"))
        })
        .transpose()?;
    // solve.rs::squeeze scales translations without checking pair distances.
    // explore.rs:30-48 retains the seed unless the strip gets *narrower*,
    // losing a successful separation at the original width. Separate such
    // seeds first so even a zero-improvement optimization has a safe baseline.
    let warm_feasible = initial
        .as_ref()
        .is_some_and(|seed| Layout::from_snapshot(seed.layout_snapshot()).is_collision_free());
    if let Some(seed) = &initial
        && !warm_feasible
    {
        let mut prob = SPProblem::new(instance.clone()).map_err(|e| format!("warm start: {e}"))?;
        prob.restore(seed);
        let mut separator = Separator::new(
            prob,
            Xoshiro256PlusPlus::seed_from_u64(job.seed),
            cfg.expl_cfg.separator_config,
        );
        let (separated, tracker) = separator.separate(&stop, &mut DummySolListener);
        initial = if tracker.get_total_loss() == 0. {
            Some(separated)
        } else if stop.kill() {
            return Err("warm start: separation stopped before feasibility".into());
        } else {
            // A squeezed width can be impossible. Let sparrow construct a
            // cold layout with room to grow instead of retaining collisions.
            None
        };
    }
    let solution = optimize(
        instance,
        Xoshiro256PlusPlus::seed_from_u64(job.seed),
        &mut Target {
            inst,
            shift: shift(job),
            length: job.target_length,
            hit: &hit,
            best_width: None,
            last_improve: &last_improve,
        },
        &mut stop,
        &cfg.expl_cfg,
        &cfg.cmpr_cfg,
        initial.as_ref(),
    )
    .map_err(|e| format!("strip optimization: {e}"))?;
    let optimized = export_poses(inst, &solution, shift(job));
    let (mut placements, right) = choose_layout(inst, job, warm_feasible, optimized);
    let mut counts = vec![0u64; inst.types.len()];
    for p in &mut placements {
        let count = &mut counts[p.type_idx];
        p.set_id = (*count % u64::from(job.n_sets)) as u32 + 1;
        *count += 1;
    }
    if inst
        .types
        .iter()
        .zip(counts)
        .any(|(t, n)| n != u64::from(t.qty) * u64::from(job.n_sets))
    {
        return Err("incomplete strip solution".into());
    }
    Ok(StripResult {
        length: right,
        density: inst.set_area() * f64::from(job.n_sets) / (inst.w * right),
        placements,
        elapsed_secs: start.elapsed().as_secs_f64(),
        last_improve_secs: last_improve.get().duration_since(start).as_secs_f64(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Solution,
        io::{emit, read_instance},
        validate::{Mode, validate},
    };

    #[test]
    fn stall_uses_the_later_clock_and_includes_the_boundary() {
        let start = Instant::now();
        let at = |s| start + Duration::from_secs_f64(s);
        for (phase, last, now, limit, expected) in [
            (0., 2., 6., 5., false),
            (0., 2., 7., 5., true),
            (0., 2., 7.1, 5., true),
            (0., 0., 4.9, 5., false),
            (10., 2., 14., 5., false),
            (10., 2., 15., 5., true),
            (0., 2., 7., 0., false),
        ] {
            assert_eq!(stalled(at(now), at(phase), at(last), limit), expected);
        }
        assert_eq!(StripJob::default().stall_secs, 0.);
    }

    #[test]
    fn stall_only_applies_between_phase_timeouts_for_untargeted_jobs() {
        let start = Instant::now() - Duration::from_secs(10);
        let last = Cell::new(start);
        let hit = AtomicBool::new(false);
        for target_length in [None, Some(10.)] {
            let job = StripJob {
                stall_secs: 5.,
                target_length,
                ..Default::default()
            };
            let mut stop = Stop::new(&job, &hit, start + Duration::from_secs(70), &last);
            assert!(!stop.kill());
            stop.new_timeout(Duration::from_secs(30));
            stop.phase_start = Some(start);
            assert_eq!(stop.kill(), target_length.is_none());
            stop.new_timeout(Duration::from_secs(30));
            assert!(!stop.kill());
        }
    }

    #[test]
    fn only_strict_feasible_width_records_advance_the_job_clock() {
        let inst = sheet(Some(10.));
        let job = short_job(1);
        let seed = |tx| {
            import_seed(
                &inst,
                &job,
                &[Placement {
                    type_idx: 0,
                    set_id: 1,
                    tx,
                    ty: 11.,
                    theta: 0.,
                }],
            )
        };
        let start = Instant::now() - Duration::from_secs(1);
        let last = Cell::new(start);
        let mut listener = Target {
            inst: &inst,
            shift: shift(&job),
            length: None,
            hit: &AtomicBool::new(false),
            best_width: None,
            last_improve: &last,
        };
        listener.report(ReportType::ExplFeas, &seed(50.));
        listener.report(ReportType::ExplInfeas, &seed(20.));
        listener.report(ReportType::ExplFeas, &seed(60.));
        listener.report(ReportType::CmprFeas, &seed(50.));
        assert_eq!(last.get(), start);
        listener.report(ReportType::CmprFeas, &seed(40.));
        assert!(last.get() > start);
    }

    #[test]
    fn empty_env_preserves_sparrow_search_defaults() {
        let mut cfg = DEFAULT_SPARROW_CONFIG;
        Overrides::parse(|_| Ok(None))
            .unwrap()
            .apply(&mut cfg)
            .unwrap();
        assert_eq!(cfg.cmpr_cfg.split_mode, SplitMode::Random);
        assert_eq!(cfg.expl_cfg.stall_handoff, None);
        assert_eq!(cfg.poly_simpl_tolerance, Some(0.001));
        for (sep, strikes) in [
            (cfg.expl_cfg.separator_config, 3),
            (cfg.cmpr_cfg.separator_config, 5),
        ] {
            let samples = sep.sample_config;
            assert_eq!(samples.n_container_samples, 50);
            assert_eq!(samples.n_focussed_samples, 25);
            assert_eq!(samples.n_coord_descents, 3);
            assert_eq!(sep.strike_limit, strikes);
        }
    }

    #[test]
    fn strikes_and_no_improvement_limits_apply_together() {
        let mut cfg = DEFAULT_SPARROW_CONFIG;
        Overrides::parse(|name| {
            Ok(match name {
                "HPFN_NO_IMPRV" => Some("17".into()),
                "HPFN_STRIKES" => Some("4".into()),
                _ => None,
            })
        })
        .unwrap()
        .apply(&mut cfg)
        .unwrap();
        for sep in [cfg.expl_cfg.separator_config, cfg.cmpr_cfg.separator_config] {
            assert_eq!(sep.iter_no_imprv_limit, 17);
            assert_eq!(sep.strike_limit, 4);
        }
    }

    #[test]
    fn sparrow_knobs_validate_independently_and_preserve_unset_defaults() {
        for (key, value) in [
            ("HPFN_EXPLORE_RATIO", "0.6"),
            ("HPFN_NO_IMPRV", "17"),
            ("HPFN_SHRINK_STEP", "0.02"),
            ("HPFN_CMPR_RANGE", "0.003,0.001"),
            ("HPFN_CMPR_SPLIT", "random"),
            ("HPFN_CMPR_SPLIT", "golden"),
            ("HPFN_EXPL_HANDOFF", "0.25"),
            ("HPFN_SIMPL_TOL", "0.005"),
            ("HPFN_SAMPLES", "40,20,4"),
            ("HPFN_STRIKES", "4"),
        ] {
            let mut cfg = DEFAULT_SPARROW_CONFIG;
            let overrides =
                Overrides::parse(|name| Ok((name == key).then(|| value.to_string()))).unwrap();
            overrides.apply(&mut cfg).unwrap();
            let expl = cfg.expl_cfg;
            let cmpr = cfg.cmpr_cfg;
            let mode = match (key, value) {
                ("HPFN_CMPR_SPLIT", "golden") => SplitMode::Golden,
                _ => SplitMode::Random,
            };
            assert_eq!(cmpr.split_mode, mode);
            assert_eq!(
                expl.stall_handoff,
                (key == "HPFN_EXPL_HANDOFF").then_some(0.25)
            );
            let tolerance = if key == "HPFN_SIMPL_TOL" {
                0.005
            } else {
                0.001
            };
            assert_eq!(cfg.poly_simpl_tolerance, Some(tolerance));
            for sep in [expl.separator_config, cmpr.separator_config] {
                if key == "HPFN_SAMPLES" {
                    assert_eq!(sep.sample_config.n_container_samples, 40);
                    assert_eq!(sep.sample_config.n_focussed_samples, 20);
                    assert_eq!(sep.sample_config.n_coord_descents, 4);
                }
                if key == "HPFN_STRIKES" {
                    assert_eq!(sep.strike_limit, 4);
                }
            }
            let ratio = key == "HPFN_EXPLORE_RATIO";
            assert_eq!(
                expl.time_limit,
                Duration::from_secs(if ratio { 360 } else { 540 })
            );
            assert_eq!(
                cmpr.time_limit,
                Duration::from_secs(if ratio { 240 } else { 60 })
            );
            let limit = key == "HPFN_NO_IMPRV";
            assert_eq!(
                expl.separator_config.iter_no_imprv_limit,
                if limit { 17 } else { 200 }
            );
            assert_eq!(
                cmpr.separator_config.iter_no_imprv_limit,
                if limit { 17 } else { 100 }
            );
            assert_eq!(
                expl.shrink_step,
                if key == "HPFN_SHRINK_STEP" {
                    0.02
                } else {
                    0.001
                }
            );
            assert_eq!(
                cmpr.shrink_range,
                if key == "HPFN_CMPR_RANGE" {
                    (0.003, 0.001)
                } else {
                    (0.0005, 0.00001)
                }
            );
        }
        for (key, value) in [
            ("HPFN_EXPLORE_RATIO", "0"),
            ("HPFN_EXPLORE_RATIO", "1"),
            ("HPFN_EXPLORE_RATIO", "NaN"),
            ("HPFN_NO_IMPRV", "0"),
            ("HPFN_NO_IMPRV", "-1"),
            ("HPFN_SHRINK_STEP", "1"),
            ("HPFN_SHRINK_STEP", "0"),
            ("HPFN_CMPR_RANGE", "0.001,0.002"),
            ("HPFN_CMPR_RANGE", "1,0.1"),
            ("HPFN_CMPR_RANGE", "0.1,0"),
            ("HPFN_CMPR_RANGE", "0.1"),
            ("HPFN_CMPR_SPLIT", "GOLDEN"),
            ("HPFN_CMPR_SPLIT", "foo"),
            ("HPFN_EXPL_HANDOFF", "0"),
            ("HPFN_EXPL_HANDOFF", "1"),
            ("HPFN_EXPL_HANDOFF", "NaN"),
            ("HPFN_SIMPL_TOL", "0"),
            ("HPFN_SIMPL_TOL", "0.05"),
            ("HPFN_SIMPL_TOL", "-1"),
            ("HPFN_SAMPLES", "50,25"),
            ("HPFN_SAMPLES", "0,25,3"),
            ("HPFN_SAMPLES", "50,25,3,1"),
            ("HPFN_SAMPLES", "50,25,x"),
            ("HPFN_STRIKES", "0"),
        ] {
            let result = Overrides::parse(|name| Ok((name == key).then(|| value.to_string())));
            assert!(result.unwrap_err().contains(key), "{key}={value}");
        }
    }

    #[test]
    fn parse_angles_accepts_continuous_or_finite_degrees() {
        assert_eq!(parse_angles("continuous"), Ok(Angles::Continuous));
        assert_eq!(
            parse_angles("0, 90,180,270"),
            Ok(Angles::Discrete(vec![0., 90., 180., 270.]))
        );
        for value in ["", "0,,90", "0,  ", "x", "0,NaN", "inf"] {
            assert!(parse_angles(value).is_err(), "{value:?}");
        }
    }

    fn sheet(radius: Option<f64>) -> Instance {
        let a = 1499.99;
        Instance {
            l: 6000.,
            w: 1500.,
            gap: 1.,
            types: vec![PieceType {
                id: "p".into(),
                qty: 1,
                radius,
                verts: if radius.is_some() {
                    vec![]
                } else {
                    vec![[0., 0.], [a, 0.], [a, a], [0., a]]
                },
            }],
        }
    }

    fn check_strip(inst: &Instance, job: &StripJob) -> StripResult {
        let result = solve_strip(inst, job).unwrap();
        let sol = Solution {
            placements: result.placements.clone(),
        };
        let report = validate(inst, &emit(inst, &sol), Mode::Strict).unwrap();
        eprintln!(
            "length={} ms={:.1} {report:?}",
            result.length,
            result.elapsed_secs * 1000.
        );
        assert_eq!(report.ne, 0);
        assert_eq!(report.n_valid, job.n_sets as usize);
        result
    }

    fn short_job(n_sets: u32) -> StripJob {
        StripJob {
            n_sets,
            explore_secs: 2.,
            compress_secs: 0.,
            target_length: Some(6000.),
            ..Default::default()
        }
    }

    #[test]
    fn nearly_full_height_squares() {
        let inst = sheet(None);
        for p in check_strip(&inst, &short_job(3)).placements {
            let b = local_bounds(&inst, &p);
            assert!((p.ty + b.lo[1] - EDGE).abs() < 1e-9);
            assert!((inst.w - p.ty - b.hi[1] - EDGE).abs() < 1e-9);
        }
    }

    #[test]
    fn nearly_full_height_circles() {
        check_strip(&sheet(Some(749.99)), &short_job(3));
    }

    #[test]
    fn training_cell_reaches_horizontal_edge() {
        let inst = read_instance("data/train/set_000000.json").unwrap();
        let cell = check_strip(
            &inst,
            &StripJob {
                seed: 0,
                ..short_job(1)
            },
        );
        let mut margin = f64::INFINITY;
        for p in cell.placements {
            for &v in &inst.types[p.type_idx].verts {
                let y = p.ty + rotate(v, p.theta.sin_cos())[1];
                margin = margin.min(y).min(inst.w - y);
            }
        }
        eprintln!("horizontal margin={margin}");
        assert!((EDGE - 1e-9..=0.02).contains(&margin));
    }

    fn overlapping_pair() -> Vec<Placement> {
        [50., 51.]
            .into_iter()
            .map(|ty| Placement {
                type_idx: 0,
                set_id: 1,
                tx: 10. + EDGE,
                ty,
                theta: 0.,
            })
            .collect()
    }

    fn import_seed(inst: &Instance, job: &StripJob, poses: &[Placement]) -> SPSolution {
        let cfg = DEFAULT_SPARROW_CONFIG;
        let importer = Importer::new(
            cfg.cde_config,
            cfg.poly_simpl_tolerance,
            cfg.narrow_concavity_cutoff_ratio,
        );
        let instance = spp::import_instance(&importer, &external(inst, job)).unwrap();
        spp::import_solution(&instance, &warm_solution(inst, job, poses).unwrap()).unwrap()
    }

    #[test]
    fn proxy_rounding_cannot_restore_overlapping_disks() {
        let inst = sheet(Some(10.));
        let mut job = short_job(2);
        let mut poses = overlapping_pair();
        // At 2^26 an f32 step is 8. The shifted centers round from +3 and
        // +22.9 to +0 and +24, hiding 0.1 mm of actual disk overlap.
        poses[0].tx = 67_108_867. - shift(&job);
        poses[1].tx = poses[0].tx + 19.9;
        poses[1].ty = poses[0].ty;
        let items = warm_solution(&inst, &job, &poses)
            .unwrap()
            .layout
            .placed_items;
        let x = |i: usize| items[i].transformation.translation.0;
        assert_eq!(x(1) - x(0), 24.);
        let mut optimized = poses.clone();
        optimized[1].tx = optimized[0].tx + 24.;
        let right = length(&inst, &optimized);
        job.warm_start = Some(poses);
        let (chosen, edge) = choose_layout(&inst, &job, true, (optimized, right));
        assert_eq!(edge, right);
        assert_eq!(chosen[1].tx - chosen[0].tx, 24.);
    }

    #[test]
    fn restore_checks_rotated_polygons_and_mixed_pairs_at_the_job_gap() {
        let mut inst = sheet(None);
        inst.types[0].verts = vec![[0., 0.], [10., 0.], [10., 2.], [0., 2.]];
        inst.types.push(sheet(Some(1.)).types.remove(0));
        let mut job = short_job(2);
        job.min_sep = 1.25;
        for (kind, offset) in [(0, 2.), (1, 1.)] {
            let mut poses = overlapping_pair();
            poses[0].theta = PI / 2.;
            poses[1].theta = PI / 2.;
            poses[1].type_idx = kind;
            // Rotating the first rectangle puts its right edge at tx.
            for (gap, restore) in [(1.20, false), (1.25, true)] {
                poses[1].tx = poses[0].tx + offset + gap;
                let previous = length(&inst, &poses);
                let mut optimized = poses.clone();
                optimized[1].tx += 2.;
                job.warm_start = Some(poses.clone());
                let (_, edge) = choose_layout(&inst, &job, true, (optimized, previous + 2.));
                assert_eq!(edge, if restore { previous } else { previous + 2. });
            }
        }
    }

    #[test]
    fn overlapping_seed_under_target_is_not_a_hit_or_a_fallback() {
        let inst = sheet(Some(10.));
        let mut job = short_job(2);
        let poses = overlapping_pair();
        let seed = import_seed(&inst, &job, &poses);
        let hit = AtomicBool::new(false);
        let mut listener = Target {
            inst: &inst,
            shift: shift(&job),
            length: job.target_length,
            hit: &hit,
            best_width: None,
            last_improve: &Cell::new(Instant::now()),
        };
        listener.report(ReportType::ExplFeas, &seed);
        assert!(!hit.load(Ordering::Acquire));
        let old_right = length(&inst, &poses);
        job.warm_start = Some(poses);
        let result = check_strip(&inst, &job);
        assert!(result.length >= old_right);
    }

    #[test]
    fn real_right_edge_controls_target_even_when_strip_is_wider() {
        let inst = sheet(Some(10.));
        let mut job = short_job(1);
        let poses = vec![Placement {
            type_idx: 0,
            set_id: 1,
            tx: inst.l - 10.,
            ty: 11.,
            theta: 0.,
        }];
        let seed = import_seed(&inst, &job, &poses);
        assert!(f64::from(seed.strip_width()) > inst.l);
        let hit = AtomicBool::new(false);
        let mut listener = Target {
            inst: &inst,
            shift: shift(&job),
            length: Some(inst.l - 0.01),
            hit: &hit,
            best_width: None,
            last_improve: &Cell::new(Instant::now()),
        };
        listener.report(ReportType::ExplFeas, &seed);
        assert!(!hit.load(Ordering::Acquire));
        listener.length = Some(inst.l);
        listener.report(ReportType::ExplFeas, &seed);
        assert!(hit.load(Ordering::Acquire));
        job.warm_start = Some(poses);
        let result = check_strip(&inst, &job);
        assert!((result.length - inst.l).abs() < 0.001);
        assert!((result.placements[0].ty - 11.).abs() < 0.001);
    }

    #[test]
    fn impossible_seed_width_can_grow_on_cold_construction() {
        let mut inst = sheet(Some(10.));
        inst.w = 22.;
        let mut job = short_job(2);
        let mut poses = overlapping_pair();
        for p in &mut poses {
            p.ty = 11.;
        }
        job.warm_start = Some(poses);
        assert!(check_strip(&inst, &job).length > 40.);
    }

    #[test]
    fn cancelled_separation_cannot_return_imported_overlap() {
        let mut job = short_job(2);
        job.warm_start = Some(overlapping_pair());
        job.cancel.store(true, Ordering::Release);
        let err = solve_strip(&sheet(Some(10.)), &job).unwrap_err();
        assert!(err.starts_with("warm start:"), "{err}");
    }
}
