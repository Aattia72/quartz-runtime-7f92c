//! Deterministic rigid-body compaction of an already separated layout.
use crate::{
    Instance, Placement, Solution,
    geom::{self, Bounds, Point, rotate},
};
use serde::Deserialize;

#[derive(Clone, Debug)]
pub struct SqueezeOptions {
    /// Extra clearance above the instance gap, in mm.
    pub gap_margin: f64,
    /// Inset from the sheet edges and moving wall, in mm.
    pub border: f64,
    /// Maximum residual shortfall for a converged state, in mm.
    pub tol: f64,
    /// Initial wall displacement in mm. Failed attempts halve this.
    pub step: f64,
    /// Stop before trying a smaller wall displacement.
    pub min_step: f64,
    /// Total projection budget across all wall positions (finite squeeze only).
    pub sweep_limit: Option<usize>,
    /// Projection budget per wall position.
    pub max_sweeps: usize,
    /// Multiplier on inverse inertia. Zero preserves all input angles.
    pub rot_scale: f64,
    /// Multiplier on each constraint correction.
    pub relax: f64,
    /// Extra radius of the candidate search in mm.
    pub skin: f64,
}

impl Default for SqueezeOptions {
    fn default() -> Self {
        Self {
            gap_margin: 3e-4,
            border: 1e-4,
            tol: 1e-4,
            step: 0.25,
            min_step: 0.02,
            sweep_limit: None,
            max_sweeps: 300,
            rot_scale: 1.,
            relax: 1.,
            skin: 0.6,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SqueezeResult {
    /// Last converged layout, or the input if initialization failed.
    pub solution: Solution,
    pub start_len: f64,
    pub len: f64,
    pub reached: bool,
    /// Successful wall moves, excluding initial relaxation.
    pub steps_ok: usize,
    pub steps_failed: usize,
    pub sweeps: usize,
    pub termination_reason: &'static str,
    pub rebuilds: usize,
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn scale(p: Point, s: f64) -> Point {
    [p[0] * s, p[1] * s]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn mean(points: &[Point]) -> Point {
    let [x, y] = points.iter().copied().fold([0.; 2], add);
    let n = points.len() as f64;
    [x / n, y / n]
}

// Use integer bit patterns to preserve signed zero and the full f64 mantissa.
// This diagnostic format is separate from contest vertices.
pub(crate) fn encode_poses(inst: &Instance, sol: &Solution) -> Vec<u8> {
    let rows: Vec<_> = sol.placements.iter().map(|p| {
        (&inst.types[p.type_idx].id, p.set_id, [p.tx, p.ty, p.theta].map(f64::to_bits))
    }).collect();
    serde_json::to_vec(&("hpfn-poses-v1", rows)).unwrap()
}

pub fn read_poses(inst: &Instance, text: &str) -> Result<Solution, String> {
    type Row = (String, u32, [u64; 3]);
    let (version, rows): (String, Vec<Row>) = serde_json::from_str(text)
        .map_err(|e| format!("pose JSON: {e}"))?;
    if version != "hpfn-poses-v1" {
        return Err("unsupported pose format".into());
    }
    let mut placements = Vec::with_capacity(rows.len());
    for (id, set_id, bits) in rows {
        let type_idx = inst.types.iter().position(|t| t.id == id)
            .ok_or_else(|| format!("unknown piece id {id}"))?;
        let [tx, ty, theta] = bits.map(f64::from_bits);
        if ![tx, ty, theta].into_iter().all(f64::is_finite) {
            return Err("non-finite pose".into());
        }
        placements.push(Placement { type_idx, set_id, tx, ty, theta });
    }
    Ok(Solution { placements })
}

/// Recover the poses in a contest submission, preserving placement order.
pub fn read_layout(inst: &Instance, text: &str) -> Result<Solution, String> {
    #[derive(Deserialize)]
    struct Layout {
        placements: Vec<Item>,
    }
    #[derive(Deserialize)]
    struct Item {
        set_id: u32,
        piece_id: String,
        vertices: Option<Vec<Point>>,
        center: Option<Point>,
    }
    let layout: Layout = serde_json::from_str(text).map_err(|e| format!("layout JSON: {e}"))?;
    let mut placements = Vec::with_capacity(layout.placements.len());
    for item in layout.placements {
        let id = item.piece_id;
        let type_idx = inst
            .types
            .iter()
            .position(|t| t.id == id)
            .ok_or_else(|| format!("unknown piece id {id:?}"))?;
        let t = &inst.types[type_idx];
        let (theta, [tx, ty]) = match (t.radius, item.center, item.vertices) {
            (Some(_), Some(c), None) => (0., c),
            (None, None, Some(q)) => {
                let fit = geom::fit(&t.verts, &q)
                    .filter(|f| f.deviation <= 1e-6)
                    .ok_or_else(|| format!("{id}: polygon does not fit"))?;
                (
                    fit.theta,
                    sub(mean(&q), rotate(mean(&t.verts), fit.theta.sin_cos())),
                )
            }
            _ => return Err(format!("{id}: invalid layout geometry")),
        };
        placements.push(Placement {
            type_idx,
            set_id: item.set_id,
            theta,
            tx,
            ty,
        });
    }
    Ok(Solution { placements })
}

#[derive(Clone, Copy)]
struct Pose {
    c: Point,
    theta: f64,
    rot: (f64, f64),
}

struct Body {
    pose: Pose,
    mean: Point,
    local: Vec<Point>,
    radius: f64,
    max_arm: f64,
    inv_mass: f64,
    inv_inertia: f64,
}

impl Body {
    fn new(inst: &Instance, p: &Placement, rot_scale: f64) -> Self {
        let t = &inst.types[p.type_idx];
        let (mean, local, mass) = match t.radius {
            Some(r) => ([0.; 2], vec![[0.; 2]], std::f64::consts::PI * r * r),
            None => {
                let m = mean(&t.verts);
                (
                    m,
                    t.verts.iter().map(|&v| sub(v, m)).collect(),
                    geom::area(&t.verts),
                )
            }
        };
        let rot = p.theta.sin_cos();
        let c = add([p.tx, p.ty], rotate(mean, rot));
        let arms2 = local.iter().map(|&v| dot(v, v));
        let max_arm = arms2.clone().fold(0., f64::max).sqrt();
        let inertia = mass * (arms2.sum::<f64>() / local.len() as f64);
        Self {
            pose: Pose {
                c,
                theta: p.theta,
                rot,
            },
            mean,
            local,
            radius: t.radius.unwrap_or(0.),
            max_arm,
            inv_mass: 1. / mass,
            inv_inertia: if inertia > 0. {
                rot_scale / inertia
            } else {
                0.
            },
        }
    }

    fn world(&self, i: usize) -> Point {
        add(self.pose.c, rotate(self.local[i], self.pose.rot))
    }

    fn write_pose(&self, p: &mut Placement) {
        p.theta = self.pose.theta;
        [p.tx, p.ty] = sub(self.pose.c, rotate(self.mean, self.pose.rot));
    }

    fn motion(&self, from: Pose) -> f64 {
        let d = sub(self.pose.c, from.c);
        dot(d, d).sqrt() + (self.pose.theta - from.theta).abs() * self.max_arm
    }

    fn weight(&self, p: Point, n: Point) -> (f64, f64) {
        let [x, y] = sub(p, self.pose.c);
        let torque = x * n[1] - y * n[0];
        (
            self.inv_mass + torque * torque * self.inv_inertia,
            torque * self.inv_inertia,
        )
    }

    fn apply(&mut self, n: Point, angular: f64, lambda: f64) {
        self.pose.c = add(self.pose.c, scale(n, lambda * self.inv_mass));
        if angular != 0. {
            self.pose.theta += lambda * angular;
            self.pose.rot = self.pose.theta.sin_cos();
        }
    }
}

fn closest(p: Point, a: Point, b: Point) -> Point {
    let ab = sub(b, a);
    let length2 = dot(ab, ab);
    if length2 == 0. {
        return a;
    }
    let t = (dot(sub(p, a), ab) / length2).clamp(0., 1.);
    add(a, scale(ab, t))
}

struct Feature {
    a: usize,
    b: usize,
    vertex: usize,
    edge: usize,
}

struct Snapshot {
    index: usize,
    points: Vec<Point>,
    radius: f64,
    bounds: Bounds,
}

impl Snapshot {
    fn new(index: usize, body: &Body) -> Self {
        let points: Vec<_> = (0..body.local.len()).map(|i| body.world(i)).collect();
        let radius = body.radius;
        let mut bounds = Bounds::of(points.iter().copied());
        bounds.lo = sub(bounds.lo, [radius; 2]);
        bounds.hi = add(bounds.hi, [radius; 2]);
        Self {
            index,
            points,
            radius,
            bounds,
        }
    }

    fn overlaps(&self, b: &Self) -> bool {
        self.distance(b) == 0.
    }

    fn distance(&self, b: &Self) -> f64 {
        let (p, q) = (&self.points, &b.points);
        match (self.radius, b.radius) {
            (0., 0.) => geom::polygon_distance(p, q),
            (r, 0.) => geom::circle_polygon_distance(p[0], r, q),
            (0., s) => geom::circle_polygon_distance(q[0], s, p),
            (r, s) => geom::circle_distance(p[0], r, q[0], s),
        }
    }

    fn collect(&self, b: &Self, limit: f64, features: &mut Vec<Feature>) {
        let reach = limit + self.radius + b.radius;
        for (edge, (u, v)) in geom::edges(&b.points).enumerate() {
            let lo = [u[0].min(v[0]) - reach, u[1].min(v[1]) - reach];
            let hi = [u[0].max(v[0]) + reach, u[1].max(v[1]) + reach];
            for (vertex, &p) in self.points.iter().enumerate() {
                if p[0] < lo[0] || p[0] > hi[0] || p[1] < lo[1] || p[1] > hi[1] {
                    continue;
                }
                let d = sub(p, closest(p, u, v));
                if dot(d, d) < reach * reach {
                    features.push(Feature {
                        a: self.index,
                        b: b.index,
                        vertex,
                        edge,
                    });
                }
            }
        }
    }
}

#[derive(Default)]
struct Candidates {
    built_at: Vec<Pose>,
    features: Vec<Feature>,
}

impl Candidates {
    fn stale(&self, bodies: &[Body], skin: f64) -> bool {
        self.built_at.len() != bodies.len()
            || bodies
                .iter()
                .zip(&self.built_at)
                .any(|(b, &old)| b.motion(old) > skin / 2.)
    }

    fn build(&mut self, bodies: &[Body], limit: f64) {
        self.features.clear();
        self.built_at.clear();
        self.built_at.extend(bodies.iter().map(|b| b.pose));
        nearby(bodies, limit, |a, b| {
            a.collect(b, limit, &mut self.features);
            b.collect(a, limit, &mut self.features);
            true
        });
    }
}

fn nearby(
    bodies: &[Body],
    limit: f64,
    mut visit: impl FnMut(&Snapshot, &Snapshot) -> bool,
) -> bool {
    let mut views: Vec<_> = bodies
        .iter()
        .enumerate()
        .map(|(i, b)| Snapshot::new(i, b))
        .collect();
    views.sort_by(|a, b| a.bounds.lo[0].total_cmp(&b.bounds.lo[0]));
    for (i, a) in views.iter().enumerate() {
        for b in &views[i + 1..] {
            if b.bounds.lo[0] - a.bounds.hi[0] > limit {
                break;
            }
            if a.bounds.distance2(b.bounds) <= limit * limit && !visit(a, b) {
                return false;
            }
        }
    }
    true
}

fn separated(bodies: &[Body]) -> bool {
    nearby(bodies, 0., |a, b| !a.overlaps(b))
}

// A zero relaxation factor measures the final residual without moving anything.
// Later corrections in a Gauss-Seidel pass can reopen an earlier constraint.
fn sweep(
    bodies: &mut [Body],
    features: &[Feature],
    gap: f64,
    [wall, width]: Point,
    border: f64,
    relax: f64,
) -> f64 {
    let mut worst = 0.0_f64;
    for &Feature { a, b, vertex, edge } in features {
        let p = bodies[a].world(vertex);
        let q = closest(
            p,
            bodies[b].world(edge),
            bodies[b].world((edge + 1) % bodies[b].local.len()),
        );
        let delta = sub(p, q);
        let dist = dot(delta, delta).sqrt();
        let shortfall = gap - (dist - bodies[a].radius - bodies[b].radius);
        if shortfall <= 0. {
            continue;
        }
        worst = worst.max(shortfall);
        if dist < 1e-12 || relax == 0. {
            continue;
        }
        let n = scale(delta, 1. / dist);
        let (wa, spin_a) = bodies[a].weight(p, n);
        let (wb, spin_b) = bodies[b].weight(q, n);
        let lambda = relax * shortfall / (wa + wb);
        bodies[a].apply(n, spin_a, lambda);
        bodies[b].apply(n, spin_b, -lambda);
    }
    for body in bodies.iter_mut() {
        let inset = border + body.radius;
        let walls = [
            ([1., 0.], inset),
            ([0., 1.], inset),
            ([0., -1.], inset - width),
            ([-1., 0.], inset - wall),
        ];
        for i in 0..body.local.len() {
            let mut p = body.world(i);
            for (n, limit) in walls {
                let shortfall = limit - dot(p, n);
                if shortfall <= 0. {
                    continue;
                }
                worst = worst.max(shortfall);
                if relax != 0. {
                    let (w, spin) = body.weight(p, n);
                    body.apply(n, spin, relax * shortfall / w);
                    p = body.world(i);
                }
            }
        }
    }
    worst
}

struct Projector<'a> {
    opts: &'a SqueezeOptions,
    stop: &'a dyn Fn() -> bool,
    gap: f64,
    width: f64,
    list: Candidates,
    sweeps: usize,
    rebuilds: usize,
    cancelled: bool,
}

impl Projector<'_> {
    fn refresh(&mut self, bodies: &[Body]) {
        if self.list.stale(bodies, self.opts.skin) {
            self.rebuilds += 1;
            self.list.build(bodies, self.gap + self.opts.skin);
        }
    }

    fn relax(&mut self, bodies: &mut [Body], wall: f64, checkpoint: &[Pose], tick: &mut dyn FnMut()) -> bool {
        let (opts, gap, width) = (self.opts, self.gap, self.width);
        let project = |bodies: &mut [Body], features: &[Feature], factor| {
            sweep(
                bodies,
                features,
                gap,
                [wall, width],
                opts.border,
                factor,
            )
        };
        for pass in 0..opts.max_sweeps {
            if opts.sweep_limit.is_some_and(|limit| self.sweeps >= limit) {
                self.cancelled = true;
                return false;
            }
            tick();
            if (self.stop)() {
                self.cancelled = true;
                return false;
            }
            // Separation of overlapping inputs is outside the projection model.
            if pass == 0 && checkpoint.is_empty() && !separated(bodies) {
                return false;
            }
            self.refresh(bodies);
            self.sweeps += 1;
            let worst = project(bodies, &self.list.features, opts.relax);
            if !bodies
                .iter()
                .all(|b| b.pose.theta.is_finite() && b.pose.c.into_iter().all(f64::is_finite))
            {
                return false;
            }
            if worst > opts.tol {
                continue;
            }
            self.refresh(bodies);
            if project(bodies, &self.list.features, 0.) <= opts.tol {
                // Unsigned features cannot detect containment or crossing edges.
                // A prior certified gap rules both out for small displacements.
                let small = !checkpoint.is_empty()
                    && bodies
                        .iter()
                        .zip(checkpoint)
                        .all(|(b, &old)| b.motion(old) < (self.gap - opts.tol) / 2.);
                return small || separated(bodies);
            }
        }
        false
    }
}

fn save(bodies: &[Body], checkpoint: &mut Vec<Pose>, sol: &mut Solution) {
    checkpoint.clear();
    for (p, b) in sol.placements.iter_mut().zip(bodies) {
        checkpoint.push(b.pose);
        b.write_pose(p);
    }
}

fn length(inst: &Instance, sol: &Solution) -> f64 {
    sol.placements
        .iter()
        .map(|p| {
            let t = &inst.types[p.type_idx];
            let rot = p.theta.sin_cos();
            p.tx + t.radius.unwrap_or_else(|| {
                t.verts
                    .iter()
                    .map(|&v| rotate(v, rot)[0])
                    .fold(f64::NEG_INFINITY, f64::max)
            })
        })
        .fold(0., f64::max)
}

/// Shorten a separated layout. Cancellation is polled before every projection
/// sweep.
pub fn squeeze(
    inst: &Instance,
    sol: &Solution,
    target_len: f64,
    opts: &SqueezeOptions,
    stop: &dyn Fn() -> bool,
) -> SqueezeResult {
    observe(inst, sol, target_len, opts, stop, &mut |_| {})
}

// The observer sees only the last converged state, never an in-flight projection.
pub(crate) fn observe(
    inst: &Instance,
    sol: &Solution,
    target_len: f64,
    opts: &SqueezeOptions,
    stop: &dyn Fn() -> bool,
    tick: &mut dyn FnMut(&SqueezeResult),
) -> SqueezeResult {
    let start_len = length(inst, sol);
    let mut result = SqueezeResult {
        solution: sol.clone(),
        start_len,
        len: start_len,
        termination_reason: "initialization_failed",
        reached: start_len <= target_len,
        steps_ok: 0,
        steps_failed: 0,
        sweeps: 0,
        rebuilds: 0,
    };
    let mut bodies: Vec<_> = sol
        .placements
        .iter()
        .map(|p| Body::new(inst, p, opts.rot_scale))
        .collect();
    let mut projector = Projector {
        opts,
        stop,
        gap: inst.gap + opts.gap_margin,
        width: inst.w,
        list: Candidates::default(),
        sweeps: 0,
        rebuilds: 0,
        cancelled: false,
    };
    let mut wall = start_len + opts.border;
    let mut checkpoint = Vec::with_capacity(bodies.len());
    if projector.relax(&mut bodies, wall, &checkpoint, &mut || tick(&result)) {
        save(&bodies, &mut checkpoint, &mut result.solution);
        result.len = length(inst, &result.solution);
        let mut step = opts.step;
        result.termination_reason = "min_step_reached";
        while result.len > target_len && step >= opts.min_step && !projector.cancelled {
            if stop() {
                projector.cancelled = true;
                break;
            }
            // The projection leaves up to `tol` of wall overlap, so aim 2 tol inside the
            // target: stopping exactly at it ended a real run 6e-7 mm long, unreached.
            let next = (wall - step).max(target_len + opts.border - 2. * opts.tol);
            if next >= wall {
                break;
            }
            for b in &mut bodies {
                b.pose.c[0] *= next / wall;
            }
            if projector.relax(&mut bodies, next, &checkpoint, &mut || tick(&result)) {
                save(&bodies, &mut checkpoint, &mut result.solution);
                result.len = length(inst, &result.solution);
                result.steps_ok += 1;
                wall = next;
                if wall - result.len > step {
                    wall = result.len + opts.border;
                }
            } else {
                result.steps_failed += 1;
                step /= 2.;
                for (b, &saved) in bodies.iter_mut().zip(&checkpoint) {
                    b.pose = saved;
                }
            }
        }
    }
    result.reached = result.len <= target_len;
    if result.reached {
        result.termination_reason = "target_reached";
    } else if opts.sweep_limit.is_some_and(|limit| projector.sweeps >= limit) {
        result.termination_reason = "sweep_limit";
    } else if projector.cancelled {
        result.termination_reason = "time_limit";
    }
    result.sweeps = projector.sweeps;
    result.rebuilds = projector.rebuilds;
    result
}

// Experimental cylindrical compaction. Each body has one pose; its periodic
// images are constraints, never independent bodies. Only y has physical walls.
// For this prototype we require each body's x span + clearance < period.
fn shifted_view(v: &Snapshot, dx: f64) -> Snapshot {
    Snapshot { index: v.index, points: v.points.iter().map(|p| [p[0]+dx,p[1]]).collect(),
        radius: v.radius, bounds: Bounds { lo: [v.bounds.lo[0]+dx,v.bounds.lo[1]], hi: [v.bounds.hi[0]+dx,v.bounds.hi[1]] } }
}

fn cylinder_views(bodies: &[Body], period: f64, gap: f64) -> Option<Vec<Snapshot>> {
    let views: Vec<_> = bodies.iter().enumerate().map(|(i,b)| Snapshot::new(i,b)).collect();
    if views.iter().any(|v| v.bounds.size()[0]+gap >= period) { return None; }
    Some(views)
}

// Since centres are in [0,P) and every x span is <P, images with |k|>2
// cannot interact. Self images are separated by the span condition above.
fn cylinder_pairs(views: &[Snapshot], period: f64, limit: f64,
    mut visit: impl FnMut(&Snapshot,&Snapshot,f64) -> bool) -> bool {
    for (i,a) in views.iter().enumerate() {
        for b in &views[i+1..] {
            for k in -2..=2 {
                let dx = k as f64 * period;
                let bb = Bounds { lo: [b.bounds.lo[0]+dx,b.bounds.lo[1]], hi: [b.bounds.hi[0]+dx,b.bounds.hi[1]] };
                if a.bounds.distance2(bb) > limit*limit { continue; }
                if !visit(a,&shifted_view(b,dx),dx) { return false; }
            }
        }
    }
    true
}

fn cylinder_ok(bodies: &[Body], period: f64, width: f64, gap: f64, border: f64) -> bool {
    let Some(v) = cylinder_views(bodies,period,gap) else { return false; };
    v.iter().all(|s| s.bounds.lo[1] >= border && s.bounds.hi[1] <= width-border)
        && cylinder_pairs(&v,period,gap,|a,b,_| a.distance(b)>=gap)
}

fn cylinder_relax(bodies: &mut [Body], period: f64, width: f64, gap: f64,
    opts: &SqueezeOptions, stop: &dyn Fn()->bool) -> bool {
    // Reserve 1e-3 mm for exact certification and serialization.
    let project_gap = gap + 0.001;
    for _ in 0..opts.max_sweeps {
        if stop() { return false; }
        for b in bodies.iter_mut() { b.pose.c[0] = b.pose.c[0].rem_euclid(period); }
        if cylinder_ok(bodies,period,width,gap,opts.border) { return true; }
        let Some(views) = cylinder_views(bodies,period,project_gap) else { return false; };
        let mut features: Vec<(Feature,f64)> = Vec::new();
        cylinder_pairs(&views,period,project_gap+opts.skin,|a,b,dx| {
            let mut fs=Vec::new();
            a.collect(b,project_gap+opts.skin,&mut fs);
            features.extend(fs.into_iter().map(|f|(f,dx)));
            let mut fs=Vec::new();
            b.collect(a,project_gap+opts.skin,&mut fs);
            features.extend(fs.into_iter().map(|f|(f,-dx)));
            true
        });
        for (f,dx) in features {
            let Feature { a,b,vertex,edge } = f;
            let p=bodies[a].world(vertex);
            let shift=[dx,0.];
            let q=closest(p,add(bodies[b].world(edge),shift),add(bodies[b].world((edge+1)%bodies[b].local.len()),shift));
            let d=sub(p,q); let dist=dot(d,d).sqrt();
            let shortfall=project_gap-(dist-bodies[a].radius-bodies[b].radius);
            if shortfall<=0. || dist<1e-12 { continue; }
            let n=scale(d,1./dist);
            let (wa,sa)=bodies[a].weight(p,n);
            let (wb,sb)=bodies[b].weight(sub(q,shift),n);
            let lambda=opts.relax*shortfall/(wa+wb);
            bodies[a].apply(n,sa,lambda); bodies[b].apply(n,sb,-lambda);
        }
        for b in bodies.iter_mut() {
            let inset=opts.border+b.radius+0.001;
            for i in 0..b.local.len() {
                for (n,limit) in [([0.,1.],inset),([0.,-1.],inset-width)] {
                    let p=b.world(i); let d=limit-dot(p,n);
                    if d>0. { let (w,s)=b.weight(p,n); b.apply(n,s,opts.relax*d/w); }
                }
            }
        }
        if !bodies.iter().all(|b|b.pose.theta.is_finite()&&b.pose.c.into_iter().all(f64::is_finite)) {return false;}
    }
    false
}

/// Optimize the periodic length itself. Report only exactly certified states.
/// `visit` may stop search by returning true (e.g. finite sheet target reached).
pub fn compact_cylinder(inst: &Instance, cell: &Solution, period: f64, lower: f64,
    opts: &SqueezeOptions, stop: &dyn Fn()->bool,
    mut visit: impl FnMut(f64,&Solution)->bool) {
    if !period.is_finite() || period<=0. || lower<=0. || cell.placements.is_empty() {return;}
    let mut bodies: Vec<_>=cell.placements.iter().map(|p|Body::new(inst,p,opts.rot_scale)).collect();
    let gap=inst.gap+opts.gap_margin;
    let mut period=period;
    if !cylinder_relax(&mut bodies,period,inst.w,gap,opts,stop) {return;}
    let mut sol=cell.clone(); let mut checkpoint=Vec::new();
    save(&bodies,&mut checkpoint,&mut sol);
    if visit(period,&sol) {return;}
    let mut step=opts.step;
    while step>=opts.min_step && period>lower && !stop() {
        let next=(period-step).max(lower);
        if next>=period {break;}
        for b in &mut bodies {b.pose.c[0]*=next/period;}
        if cylinder_relax(&mut bodies,next,inst.w,gap,opts,stop) {
            period=next; save(&bodies,&mut checkpoint,&mut sol);
            if visit(period,&sol) {return;}
        } else {
            for (b,&pose) in bodies.iter_mut().zip(&checkpoint) {b.pose=pose;}
            step*=0.5;
        }
    }
}

// V2: direct search in the cylindrical configuration space. All physical
// poses share their periodic images. Unlike projection alone, a move can
// relocate a body across the seam or change its neighbours/orientation.
struct PeriodicRng(u64);
impl PeriodicRng {
    fn next(&mut self)->u64 {let mut x=self.0;x^=x<<13;x^=x>>7;x^=x<<17;self.0=x;x}
    fn unit(&mut self)->f64 {(self.next()>>11) as f64/((1u64<<53) as f64)}
    fn index(&mut self,n:usize)->usize {(self.next()%n as u64) as usize}
}

// Surrogate for ranking infeasible states, not a penetration distance.
// Exact f64 separation is still used to certify every feasible state.
fn periodic_pair_loss(a:&Snapshot,b:&Snapshot,p:f64,gap:f64)->f64 {
    let mut cost=0.;
    for k in -2..=2 {
        let dx=k as f64*p;
        let bb=Bounds{lo:[b.bounds.lo[0]+dx,b.bounds.lo[1]],hi:[b.bounds.hi[0]+dx,b.bounds.hi[1]]};
        if a.bounds.distance2(bb)>=gap*gap{continue;}
        let dist=a.distance(&shifted_view(b,dx));
        if dist<gap {
            cost+=gap-dist;
            if dist==0. {
                // Distinguish deep bounding-box overlaps from light contacts.
                let ox=a.bounds.hi[0].min(bb.hi[0])-a.bounds.lo[0].max(bb.lo[0]);
                let oy=a.bounds.hi[1].min(bb.hi[1])-a.bounds.lo[1].max(bb.lo[1]);
                cost+=1.+ox.min(oy).max(0.).min(40.)*0.15;
            }
        }
    }
    cost
}
fn periodic_pose_loss(v:&Snapshot,views:&[Snapshot],period:f64,width:f64,gap:f64,border:f64,stop:&dyn Fn()->bool)->f64 {
    if v.bounds.size()[0]+gap>=period||v.bounds.lo[1]<border||v.bounds.hi[1]>width-border{return f64::INFINITY;}
    let mut loss=0.;
    for b in views {
        if stop(){return f64::INFINITY;}
        if v.index!=b.index{loss+=periodic_pair_loss(v,b,period,gap);}
    }
    loss
}
fn periodic_normalize_pose(body:&mut Body,period:f64,width:f64,border:f64)->bool{
    body.pose.c[0]=body.pose.c[0].rem_euclid(period);
    let v=Snapshot::new(0,body);
    if v.bounds.size()[1]+2.*border>width{return false;}
    if v.bounds.lo[1]<border {body.pose.c[1]+=border-v.bounds.lo[1]+1e-7;}
    else if v.bounds.hi[1]>width-border {body.pose.c[1]-=v.bounds.hi[1]-(width-border)+1e-7;}
    true
}

// Min-conflict repair at a fixed period. Search on x mod P, with physical y
// boundaries. Candidate moves include local, contact, exchange and global
// relocation. No independent movement of ghost images is permitted.
fn periodic_relocate(bodies:&mut [Body],period:f64,width:f64,gap:f64,opts:&SqueezeOptions,rng:&mut PeriodicRng,stop:&dyn Fn()->bool)->bool{
    for b in bodies.iter_mut(){if !periodic_normalize_pose(b,period,width,opts.border){return false;}}
    let mut views:Vec<_>=bodies.iter().enumerate().map(|(i,b)|Snapshot::new(i,b)).collect();
    let n=views.len();
    let mut pair=vec![vec![0.;n];n];
    for i in 0..n {for j in i+1..n {if stop(){return false;}let c=periodic_pair_loss(&views[i],&views[j],period,gap);pair[i][j]=c;pair[j][i]=c;}}
    let mut stale=0usize;
    for it in 0..(bodies.len()*10).clamp(40,900){
        if stop(){return false;}
        let scores:Vec<f64>=(0..n).map(|i|{
            let v=&views[i];
            if v.bounds.size()[0]+gap>=period||v.bounds.lo[1]<opts.border||v.bounds.hi[1]>width-opts.border {f64::INFINITY}
            else {pair[i].iter().sum()}
        }).collect();
        let Some((mut i,&worst))=scores.iter().enumerate().max_by(|a,b|a.1.total_cmp(b.1))else{return false;};
        if worst==0. {return cylinder_ok(bodies,period,width,gap,opts.border);}
        if it%5==4 {let bad:Vec<_>=scores.iter().enumerate().filter(|(_,s)|**s>0.).map(|(i,_)|i).collect();if !bad.is_empty(){i=bad[rng.index(bad.len())];}}
        let old=bodies[i].pose;let old_loss=scores[i];let mut best_pose=old;let mut best_loss=old_loss;
        let span=views[i].bounds.size();
        let reach=(span[0].min(span[1])*0.12).clamp(1.,30.);
        // Nearby bodies are useful contact anchors. Bounds are only used to
        // generate candidates: acceptance always checks the original shapes.
        let mut neighbours:Vec<_>=(0..views.len()).filter(|&j|j!=i).collect();
        neighbours.sort_by(|&a,&b|{
            let dist=|j:usize| {let dx=(bodies[j].pose.c[0]-old.c[0]+period*0.5).rem_euclid(period)-period*0.5;let dy=bodies[j].pose.c[1]-old.c[1];dx*dx+dy*dy};
            dist(a).total_cmp(&dist(b))
        });
        let samples=if stale>4{32}else{24};
        for c in 0..samples {
            if stop(){bodies[i].pose=best_pose;return false;}
            let mut pose=old;
            let r=rng.unit();
            match c {
                0..=3=>{pose.theta+=std::f64::consts::FRAC_PI_2*(c as f64+1.);},
                4..=9=>{pose.c[0]+=(rng.unit()*2.-1.)*reach;pose.c[1]+=(rng.unit()*2.-1.)*reach;pose.theta+=(r*2.-1.)*0.18;},
                10..=15 if !neighbours.is_empty()=>{
                    let j=neighbours[(c-10)%neighbours.len().min(4)];let b=&views[j].bounds;let a=&views[i].bounds;
                    match (c-10)%4 {
                        0=>{pose.c[0]+=b.hi[0]+gap+0.005-a.lo[0];pose.c[1]=bodies[j].pose.c[1];},
                        1=>{pose.c[0]+=b.lo[0]-gap-0.005-a.hi[0];pose.c[1]=bodies[j].pose.c[1];},
                        2=>{pose.c[1]+=b.hi[1]+gap+0.005-a.lo[1];pose.c[0]=bodies[j].pose.c[0];},
                        _=>{pose.c[1]+=b.lo[1]-gap-0.005-a.hi[1];pose.c[0]=bodies[j].pose.c[0];},
                    }
                },
                16..=19 if !neighbours.is_empty()=>{let j=neighbours[rng.index(neighbours.len())];pose.c=bodies[j].pose.c;pose.theta=bodies[j].pose.theta+if r<0.5{0.}else{std::f64::consts::PI};},
                _=>{pose.c=[rng.unit()*period,rng.unit()*width];pose.theta=r*std::f64::consts::TAU;},
            }
            if opts.rot_scale==0. {pose.theta=old.theta;}
            pose.rot=pose.theta.sin_cos();bodies[i].pose=pose;
            if !periodic_normalize_pose(&mut bodies[i],period,width,opts.border){continue;}
            let candidate=Snapshot::new(i,&bodies[i]);
            let score=periodic_pose_loss(&candidate,&views,period,width,gap,opts.border,stop);
            if score<best_loss || (stale>5 && c==samples-1 && score.is_finite() && rng.unit()<0.25 && score<=old_loss+2.) {
                best_loss=score;best_pose=bodies[i].pose;
                if score==0.{break;}
            }
        }
        bodies[i].pose=best_pose;views[i]=Snapshot::new(i,&bodies[i]);
        for j in 0..n{if stop(){return false;}if j!=i{let c=periodic_pair_loss(&views[i],&views[j],period,gap);pair[i][j]=c;pair[j][i]=c;}}
        if best_loss+1e-9<old_loss {stale=0;}else{stale+=1;}
        if stale>=24 {return false;}
    }
    !stop() && cylinder_ok(bodies,period,width,gap,opts.border)
}

/// V2 direct periodic search, seeded by a valid finite cell. Adaptive period
/// jumps are followed by projection and nonlocal relocation at fixed period.
/// All accepted states pass exact periodic clearance checks. The finite-sheet
/// reconstruction is independently checked by the caller's strict validator.
pub fn search_cylinder_v2(inst:&Instance,cell:&Solution,period:f64,lower:f64,target:f64,
    opts:&SqueezeOptions,seed:u64,stop:&dyn Fn()->bool,mut visit:impl FnMut(f64,&Solution)->bool){
    if cell.placements.is_empty()||!period.is_finite()||!lower.is_finite()||lower<=0.||period<=lower||stop(){return;}
    let mut bodies:Vec<_>=cell.placements.iter().map(|p|Body::new(inst,p,opts.rot_scale)).collect();
    let gap=inst.gap+opts.gap_margin;let mut period=period;
    if !cylinder_relax(&mut bodies,period,inst.w,gap,opts,stop){return;}
    let mut sol=cell.clone();let mut checkpoint=Vec::new();save(&bodies,&mut checkpoint,&mut sol);
    if visit(period,&sol){return;}
    let mut rng=PeriodicRng(seed.max(1));
    let mut step=opts.step.max((period-target).max(0.).min(period*0.025));
    let mut attempts=0usize;let mut accepted=0usize;
    while period>lower && step>=opts.min_step && !stop(){
        let next=(period-step).max(lower);if next>=period{break;}
        let mut ok=false;
        for restart in 0..3 {
            if stop(){break;}
            for (b,&pose) in bodies.iter_mut().zip(&checkpoint){b.pose=pose;b.pose.c[0]*=next/period;}
            // Two nonlocal restarts change which bodies meet at the seam.
            if restart>0 {
                let n=bodies.len();
                for _ in 0..(n/12).max(1).min(5){
                    let i=rng.index(n);let j=rng.index(n);
                    if i!=j {let tmp=bodies[i].pose.c;bodies[i].pose.c=bodies[j].pose.c;bodies[j].pose.c=tmp;}
                    if restart==2 && opts.rot_scale!=0. {bodies[i].pose.theta+=std::f64::consts::PI;bodies[i].pose.rot=bodies[i].pose.theta.sin_cos();}
                }
            }
            attempts+=1;
            let short=SqueezeOptions{max_sweeps:opts.max_sweeps.min(12),..opts.clone()};
            ok=(restart==0 && cylinder_relax(&mut bodies,next,inst.w,gap,&short,stop)) || periodic_relocate(&mut bodies,next,inst.w,gap,opts,&mut rng,stop);
            if ok && !stop() && cylinder_ok(&bodies,next,inst.w,gap,opts.border){break;}
            ok=false;
        }
        if ok {
            period=next;accepted+=1;save(&bodies,&mut checkpoint,&mut sol);
            if visit(period,&sol){break;}
            step=(step*1.15).min(opts.step.max(period*0.02));
        }else{
            for (b,&pose) in bodies.iter_mut().zip(&checkpoint){b.pose=pose;}
            step*=0.5;
        }
    }
    eprintln!("hpfn-periodic: v2 native attempts={attempts} accepted_periods={accepted} final_period={period:.4}");
}

/// Reorient pieces whose old x projection does not fit the proposed period.
/// The span restriction is a property of this implementation, not a bound
/// derived from the original pose. Never change an angle when locked.
fn fit_periodic_spans(bodies: &mut [Body], period: f64, width: f64, gap: f64,
    opts: &SqueezeOptions, stop: &dyn Fn()->bool) -> bool {
    for b in bodies {
        if stop() { return false; }
        if periodic_normalize_pose(b, period, width, opts.border) {
            let v = Snapshot::new(0, b);
            if v.bounds.size()[0] + gap + 0.002 < period { continue; }
        }
        if opts.rot_scale == 0. { return false; }
        let old = b.pose;
        let mut found = false;
        for i in 1..=36usize {
            b.pose = old;
            let sign = if i % 2 == 0 { -1. } else { 1. };
            b.pose.theta += sign * i.div_ceil(2) as f64 * std::f64::consts::PI / 18.;
            b.pose.rot = b.pose.theta.sin_cos();
            if periodic_normalize_pose(b, period, width, opts.border)
                && Snapshot::new(0, b).bounds.size()[0] + gap + 0.002 < period {
                found = true; break;
            }
        }
        if !found { b.pose = old; return false; }
    }
    true
}

/// V3: seed from a candidate self pitch (verify all periodic images first),
/// then alternate shrink trials with equal-period structural restarts and
/// occasional bounded expansion. Each accepted state is independently
/// certified on the cylinder. The caller ranks it by finite-sheet inventory.
/// `stop` bounds a search slice; a separate finite attempt cap prevents loops
/// even when unit tests use a constant false stop predicate.
pub fn search_cylinder_v3(inst: &Instance, cell: &Solution, seed_period: f64,
    fallback_period: f64, lower: f64, target: f64, opts: &SqueezeOptions,
    seed: u64, stop: &dyn Fn()->bool, mut visit: impl FnMut(f64, &Solution)->bool) {
    if cell.placements.is_empty() || !seed_period.is_finite() || !fallback_period.is_finite()
        || !lower.is_finite() || lower <= 0. || fallback_period <= lower || stop() { return; }
    let gap = inst.gap + opts.gap_margin;
    let mut bodies: Vec<_> = cell.placements.iter().map(|p| Body::new(inst,p,opts.rot_scale)).collect();
    let original: Vec<_> = bodies.iter().map(|b| b.pose).collect();
    let mut period = seed_period.max(lower).min(fallback_period);
    let short = SqueezeOptions { max_sweeps: opts.max_sweeps.min(16), ..opts.clone() };
    let init = fit_periodic_spans(&mut bodies, period, inst.w, gap, opts, stop)
        && cylinder_relax(&mut bodies, period, inst.w, gap, &short, stop);
    if !init {
        period = fallback_period;
        for (b, &pose) in bodies.iter_mut().zip(&original) { b.pose = pose; }
        if !fit_periodic_spans(&mut bodies, period, inst.w, gap, opts, stop)
            || !cylinder_relax(&mut bodies, period, inst.w, gap, opts, stop) { return; }
    }
    let mut sol = cell.clone(); let mut checkpoint = Vec::new();
    save(&bodies, &mut checkpoint, &mut sol);
    let mut shortest = period; let mut shortest_poses = checkpoint.clone();
    if visit(period,&sol) { return; }
    let mut rng = PeriodicRng(seed.max(1));
    let base_step = opts.step.max(opts.min_step);
    let mut step = base_step.max((period-target).max(0.).min(period*0.025));
    let mut stalled = 0usize; let mut accepted = 0usize; let mut restarts = 0usize;
    let mut attempts = 0usize;
    for iteration in 0..192usize {
        if stop() { break; }
        // Revisit the best certified period, then change its neighbourhood.
        // A failed trial never overwrites the checkpoint.
        let restart = stalled >= 4 || step < opts.min_step || period <= lower + 1e-7;
        if restart {
            restarts += 1; stalled = 0; step = base_step;
            if restarts % 3 == 0 { period = shortest; checkpoint.clone_from(&shortest_poses); }
        }
        let next = if restart {
            // Equal-P move or small expansion, never unbounded drift.
            if restarts % 3 == 2 { (period * 1.006).min(fallback_period.max(shortest*1.006)) } else { period }
        } else if iteration % 7 == 6 && target < period {
            target.max(lower).max(period * 0.97)
        } else { (period-step).max(lower) };
        if next <= 0. || !next.is_finite() { break; }
        let mut ok = false;
        for trial in 0..3usize {
            if stop() { break; }
            for (b,&pose) in bodies.iter_mut().zip(&checkpoint) {
                b.pose = pose; b.pose.c[0] *= next/period;
            }
            if restart || trial > 0 {
                // Perturb a small neighbourhood, including a global exchange.
                // Unlike just shrinking, this changes which pieces touch.
                let n = bodies.len();
                let anchor = rng.index(n);
                let centre = bodies[anchor].pose.c;
                let mut nearby: Vec<_> = (0..n).collect();
                nearby.sort_by(|&a,&b| {
                    let d = |j: usize| {
                        let x = (bodies[j].pose.c[0]-centre[0]+next*0.5).rem_euclid(next)-next*0.5;
                        let y = bodies[j].pose.c[1]-centre[1]; x*x+y*y
                    }; d(a).total_cmp(&d(b))
                });
                let count = (n/8).clamp(1,6).min(n);
                for &i in nearby.iter().take(count) {
                    let j = rng.index(n);
                    if trial == 2 || restart && restarts % 2 == 0 {
                        let c = bodies[i].pose.c; bodies[i].pose.c = bodies[j].pose.c; bodies[j].pose.c = c;
                    } else {
                        bodies[i].pose.c[0] += (rng.unit()*2.-1.)*next*0.12;
                        bodies[i].pose.c[1] += (rng.unit()*2.-1.)*inst.w*0.08;
                    }
                    if opts.rot_scale != 0. && rng.unit() < 0.4 {
                        bodies[i].pose.theta += if rng.unit()<0.5 { std::f64::consts::PI } else { std::f64::consts::FRAC_PI_2 };
                        bodies[i].pose.rot = bodies[i].pose.theta.sin_cos();
                    }
                }
            }
            attempts += 1;
            if !fit_periodic_spans(&mut bodies,next,inst.w,gap,opts,stop) { continue; }
            let repaired = cylinder_relax(&mut bodies,next,inst.w,gap,&short,stop)
                || periodic_relocate(&mut bodies,next,inst.w,gap,opts,&mut rng,stop);
            if repaired && !stop() && cylinder_ok(&bodies,next,inst.w,gap,opts.border) { ok = true; break; }
        }
        if ok {
            let shrunk = next < period - 1e-7;
            period = next; save(&bodies,&mut checkpoint,&mut sol);
            if period < shortest { shortest = period; shortest_poses.clone_from(&checkpoint); }
            if shrunk { accepted += 1; stalled = 0; step = (step*1.2).min(base_step.max(period*0.02)); }
            if visit(period,&sol) { break; }
        } else {
            for (b,&pose) in bodies.iter_mut().zip(&checkpoint) { b.pose = pose; }
            stalled += 1; step *= 0.5;
        }
    }
    eprintln!("hpfn-periodic: v3 native attempts={attempts} accepted_periods={accepted} restarts={restarts} shortest_period={shortest:.4} final_period={period:.4}");
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PieceType,
        io::emit,
        validate::{Mode, validate},
    };

    #[test]
    fn cylinder_v3_certifies_each_reported_state() {
        let (i,s)=row(&[0.,14.]);
        let opts=SqueezeOptions{rot_scale:0.,step:0.5,..Default::default()};
        let mut last=30.;
        search_cylinder_v3(&i,&s,30.,30.,24.,24.,&opts,123,&||false,|p,sol|{
            let bodies:Vec<_>=sol.placements.iter().map(|v|Body::new(&i,v,0.)).collect();
            assert!(cylinder_ok(&bodies,p,i.w,i.gap+opts.gap_margin,opts.border));
            last=f64::min(last,p);p<=24.1
        });
        assert!(last<=24.1,"period={last}");
    }

    #[test]
    fn cylinder_v3_reorients_wide_piece() {
        let i=inst(100.,50.,vec![PieceType{id:"rect".into(),qty:1,
            verts:vec![[0.,0.],[40.,0.],[40.,10.],[0.,10.]],radius:None}]);
        let p=pose(0,5.,5.);
        let mut bodies=vec![Body::new(&i,&p,1.)];
        let opts=SqueezeOptions::default();
        assert!(fit_periodic_spans(&mut bodies,15.,i.w,i.gap,&opts,&||false));
        assert!(Snapshot::new(0,&bodies[0]).bounds.size()[0]+i.gap<15.);
    }

    #[test]
    fn cylinder_v3_cancelled_before_search() {
        let (i,s)=row(&[0.,14.]);let mut called=false;
        search_cylinder_v3(&i,&s,30.,30.,24.,24.,&SqueezeOptions::default(),123,&||true,|_,_|{called=true;false});
        assert!(!called);
    }

    #[test]
    fn cylinder_v2_shortens_separated_period() {
        let (i,s)=row(&[0.,14.]);
        let mut last=30.;
        let opts=SqueezeOptions{rot_scale:0.,step:0.5,..Default::default()};
        search_cylinder_v2(&i,&s,30.,24.,24.,&opts,123,&||false,|p,sol|{
            let bodies:Vec<_>=sol.placements.iter().map(|v|Body::new(&i,v,0.)).collect();
            assert!(cylinder_ok(&bodies,p,i.w,i.gap+opts.gap_margin,opts.border));
            assert!(p<=last);last=p;false
        });
        assert!(last<=24.1,"period={last}");
    }

    #[test]
    fn cylinder_v2_respects_stop() {
        let(i,s)=row(&[0.,14.]);let mut called=false;
        search_cylinder_v2(&i,&s,30.,24.,24.,&SqueezeOptions::default(),1,&||true,|_,_|{called=true;false});
        assert!(!called);
    }

    #[test]
    fn cylinder_detects_seam_collision() {
        let (i,s)=row(&[0.,10.]);
        let bodies:Vec<_>=s.placements.iter().map(|p|Body::new(&i,p,0.)).collect();
        assert!(!cylinder_ok(&bodies,20.5,i.w,1.,0.));
        let (i,s)=row(&[0.,11.1]);
        let bodies:Vec<_>=s.placements.iter().map(|p|Body::new(&i,p,0.)).collect();
        assert!(cylinder_ok(&bodies,22.2,i.w,1.,0.));
        assert!(!cylinder_ok(&bodies,21.5,i.w,1.,0.));
    }

    #[test]
    fn cylinder_can_shorten_a_separated_period() {
        let (i,s)=row(&[0.,14.]);
        let mut last=30.;
        compact_cylinder(&i,&s,30.,24.,&SqueezeOptions{rot_scale:0.,step:0.5,..Default::default()},&||false,|p,_|{last=p;false});
        assert!(last<=24.1, "period={last}");
    }

    fn inst(l: f64, w: f64, pieces: Vec<PieceType>) -> Instance {
        Instance {
            l,
            w,
            gap: 1.,
            types: pieces,
        }
    }

    fn square(side: f64, qty: u32) -> PieceType {
        PieceType {
            id: "square".into(),
            qty,
            verts: vec![[0., 0.], [side, 0.], [side, side], [0., side]],
            radius: None,
        }
    }

    fn circle(qty: u32) -> PieceType {
        PieceType {
            id: "circle".into(),
            qty,
            verts: vec![],
            radius: Some(5.),
        }
    }

    fn pose(type_idx: usize, tx: f64, ty: f64) -> Placement {
        Placement {
            type_idx,
            set_id: 1,
            theta: 0.,
            tx,
            ty,
        }
    }

    fn row(xs: &[f64]) -> (Instance, Solution) {
        (
            inst(100., 12., vec![square(10., xs.len() as u32)]),
            Solution {
                placements: xs.iter().map(|&x| pose(0, x, 1.)).collect(),
            },
        )
    }

    fn slope() -> (Instance, Solution) {
        let triangle = PieceType {
            id: "triangle".into(),
            qty: 1,
            radius: None,
            verts: vec![[0., 0.], [10., 0.], [0., 10.]],
        };
        (
            inst(100., 30., vec![triangle, square(4., 1)]),
            Solution {
                placements: vec![pose(0, 0.5, 1.), pose(1, 8.5, 4.5)],
            },
        )
    }

    fn check(i: &Instance, r: &SqueezeResult) {
        let report = validate(i, &emit(i, &r.solution), Mode::Strict).unwrap();
        assert_eq!((report.ne, report.n_valid), (0, 1), "{report:?}");
        assert!(r.len <= r.start_len + 1e-9, "{r:?}");
    }

    fn run((i, s): (Instance, Solution), target: f64, rot_scale: f64) -> SqueezeResult {
        let opts = SqueezeOptions {
            rot_scale,
            ..Default::default()
        };
        let r = squeeze(&i, &s, target, &opts, &|| false);
        check(&i, &r);
        r
    }

    fn same_poses(a: &Solution, b: &Solution) {
        assert_eq!(a.placements.len(), b.placements.len());
        for (a, b) in a.placements.iter().zip(&b.placements) {
            assert_eq!((a.type_idx, a.set_id), (b.type_idx, b.set_id));
            assert_eq!(
                [a.tx, a.ty, a.theta].map(f64::to_bits),
                [b.tx, b.ty, b.theta].map(f64::to_bits)
            );
        }
    }

    fn wedge() -> (Instance, Solution) {
        let small = PieceType {
            id: "small".into(),
            ..square(2., 1)
        };
        (
            inst(100., 30., vec![square(10., 2), small]),
            Solution {
                placements: vec![pose(0, 0.5, 1.), pose(0, 15.7, 1.), pose(1, 12.1, 5.)],
            },
        )
    }

    #[test]
    fn pose_replay_keeps_every_bit() {
        let (i, mut sol) = wedge();
        sol.placements[0].theta = -0.;
        sol.placements[1].theta = 1e-14;
        let data = String::from_utf8(encode_poses(&i, &sol)).unwrap();
        let copy = read_poses(&i, &data).unwrap();
        same_poses(&sol, &copy);
        let run = |s: &Solution| squeeze(&i, s, 22., &SqueezeOptions::default(), &|| false);
        let (a, b) = (run(&sol), run(&copy));
        assert_eq!(a.sweeps, b.sweeps);
        same_poses(&a.solution, &b.solution);
        assert!(read_poses(&i, &data.replace("v1", "v2")).is_err());
    }

    #[test]
    fn total_sweep_limit_replays_across_wall_steps() {
        let (i, s) = wedge();
        let opts = SqueezeOptions {
            sweep_limit: Some(500), rot_scale: 0., ..Default::default()
        };
        let replay = || squeeze(&i, &s, 22., &opts, &|| false);
        let a = replay();
        assert_eq!((a.sweeps, a.termination_reason), (500, "sweep_limit"));
        assert!(a.steps_ok > 0);
        same_poses(&a.solution, &replay().solution);
        check(&i, &a);
        assert_eq!(squeeze(&i, &s, 22., &opts, &|| true).termination_reason, "time_limit");
    }

    #[test]
    fn full_squeeze_jams_on_wedge() {
        let r = run(wedge(), 22., 0.);
        assert_eq!(
            (r.steps_ok, r.steps_failed, r.sweeps, r.rebuilds),
            (8, 4, 1561, 5)
        );
        assert!(!r.reached && r.len > 23.9, "{r:?}");
        // Original driver output with rotation disabled.
        let (_, mut expected) = wedge();
        expected.placements[0].tx = 0.01199813247396353;
        expected.placements[1].tx = 14.0125;
        expected.placements[2].tx = 11.01220377432592;
        same_poses(&r.solution, &expected);
    }

    #[test]
    fn two_squares_move_together() {
        let r = run(row(&[0.5, 20.]), 0., 0.);
        assert_eq!(r.start_len, 30.);
        assert!((21.0003..=21.06).contains(&r.len), "{r:?}");
        assert!(!r.reached && r.steps_ok > 0);
    }

    #[test]
    fn three_squares_close_both_gaps() {
        let r = run(row(&[0.5, 14., 30.]), 0., 0.);
        assert!((32.0007..=32.07).contains(&r.len), "{r:?}");
    }

    #[test]
    fn target_clamps_wall() {
        let r = run(row(&[0.5, 20.]), 25., 0.);
        assert!(r.reached && r.len <= 25. && r.len > 24., "{r:?}");
    }

    #[test]
    fn slides_up_slope() {
        let r = run(slope(), 0., 0.);
        assert_eq!(r.start_len, 12.5);
        assert!(r.len <= 10.06, "{r:?}");
        assert!(r.solution.placements[1].ty > 4.5);
    }

    #[test]
    fn rotation_off_preserves_bits() {
        let (i, mut s) = slope();
        s.placements[0].theta = -0.;
        let r = run((i, s.clone()), 0., 0.);
        for (a, b) in s.placements.iter().zip(r.solution.placements) {
            assert_eq!(a.theta.to_bits(), b.theta.to_bits());
        }
    }

    #[test]
    fn rotation_on_stays_valid() {
        for case in [slope(), row(&[0.5, 20.])] {
            let fixed = run(case.clone(), 0., 0.);
            let free = run(case, 0., 1.);
            assert!(free.len <= fixed.len + 0.5, "{free:?}");
        }
        let r = run(slope(), 0., 1.);
        assert!(r.solution.placements.iter().any(|p| p.theta != 0.));
    }

    #[test]
    fn strict_across_sets_and_mixed_shapes() {
        let i = inst(100., 12., vec![square(10., 1), circle(1)]);
        let mut s = Solution {
            placements: vec![
                pose(0, 0.5, 1.),
                pose(1, 20., 6.),
                pose(0, 30., 1.),
                pose(1, 50., 6.),
            ],
        };
        for p in &mut s.placements[2..] {
            p.set_id = 2;
        }
        let opts = SqueezeOptions {
            rot_scale: 0.,
            skin: 0.1,
            ..Default::default()
        };
        let r = squeeze(&i, &s, 0., &opts, &|| false);
        let report = validate(&i, &emit(&i, &r.solution), Mode::Strict).unwrap();
        assert_eq!((report.ne, report.n_valid), (0, 2), "{report:?}");
        assert!(report.min_gap >= i.gap + opts.gap_margin - opts.tol);
        assert!(
            r.rebuilds > 1 && r.len < 43.06 && r.len < r.start_len,
            "{r:?}"
        );
    }

    #[test]
    fn stop_during_step_returns_last_checkpoint() {
        let (i, s) = row(&[0.5, 20.]);
        let opts = SqueezeOptions {
            rot_scale: 0.,
            ..Default::default()
        };
        let polls = std::cell::Cell::new(0);
        let r = squeeze(&i, &s, 0., &opts, &|| {
            polls.set(polls.get() + 1);
            polls.get() == 7
        });
        check(&i, &r);
        assert!(r.steps_ok > 0 && r.steps_ok < 3, "{r:?}");
        let prior = squeeze(&i, &s, 30. - r.steps_ok as f64 * opts.step, &opts, &|| {
            false
        });
        same_poses(&r.solution, &prior.solution);
    }

    #[test]
    fn wide_skin_cannot_hide_containment() {
        let small = PieceType {
            id: "small".into(),
            ..square(2., 1)
        };
        let i = inst(100., 20., vec![square(16., 1), small]);
        let s = Solution {
            placements: vec![pose(0, 20., 1.), pose(1, 16., 8.)],
        };
        let opts = SqueezeOptions {
            rot_scale: 0.,
            step: 19.,
            min_step: 19.,
            skin: 100.,
            ..Default::default()
        };
        let r = squeeze(&i, &s, 0., &opts, &|| false);
        check(&i, &r);
        assert_eq!(r.steps_ok, 0);
    }

    #[test]
    fn circles_keep_surface_gap() {
        let i = inst(100., 12., vec![circle(2)]);
        let s = Solution {
            placements: vec![pose(0, 5.5, 6.), pose(0, 30., 6.)],
        };
        let opts = SqueezeOptions::default();
        let r = squeeze(&i, &s, 0., &opts, &|| false);
        check(&i, &r);
        assert!((21.0003..=21.06).contains(&r.len), "{r:?}");
        let [a, b] = &r.solution.placements[..] else {
            panic!()
        };
        assert!((a.tx - b.tx).hypot(a.ty - b.ty) >= 10. + i.gap + opts.gap_margin - opts.tol);
    }

    #[test]
    fn immediate_stop_preserves_input() {
        let (i, s) = row(&[0.5, 20.]);
        let r = squeeze(&i, &s, 0., &Default::default(), &|| true);
        check(&i, &r);
        same_poses(&s, &r.solution);
        assert_eq!(r.len, r.start_len);
        assert_eq!(r.steps_ok, 0);
        assert!(!r.reached);
    }

    #[test]
    fn jam_restores_checkpoint() {
        let (mut i, mut s) = row(&[0.5, 11.6]);
        i.w = 10.01;
        for p in &mut s.placements {
            p.ty = 0.005;
        }
        let r = run((i, s), 0., 1.);
        assert!(
            (21.0003..=21.06).contains(&r.len) && r.steps_failed >= 1,
            "{r:?}"
        );
    }

    #[test]
    fn initial_sweep_budget_preserves_input() {
        let (i, s) = row(&[0.5, 20.]);
        let opts = SqueezeOptions {
            max_sweeps: 0,
            ..Default::default()
        };
        let r = squeeze(&i, &s, 30., &opts, &|| false);
        check(&i, &r);
        same_poses(&s, &r.solution);
        assert!(r.reached);
        assert_eq!((r.steps_ok, r.sweeps), (0, 0));
    }

    #[test]
    fn overlap_preserves_input() {
        // Separating invalid inputs is out of scope. This one must remain invalid.
        let (i, s) = row(&[0.5, 5.]);
        let r = squeeze(&i, &s, 0., &Default::default(), &|| false);
        same_poses(&s, &r.solution);
        assert_eq!(r.steps_ok, 0);
        assert_eq!(r.len, r.start_len);
        assert_eq!(
            validate(&i, &emit(&i, &r.solution), Mode::Strict)
                .unwrap()
                .ne,
            1
        );
    }

    #[test]
    fn layout_round_trip() {
        let (mut i, mut s) = slope();
        i.types.push(circle(1));
        s.placements.push(pose(2, 28., 13.));
        for (p, theta) in s.placements.iter_mut().zip([0.3, -1.2, 2.9]) {
            p.theta = theta;
            p.set_id = 7;
        }
        let original = emit(&i, &s);
        let parsed = read_layout(&i, &original).unwrap();
        let json = |text: &str| serde_json::from_str::<serde_json::Value>(text).unwrap();
        let before = json(&original);
        let after = json(&emit(&i, &parsed));
        assert_eq!(parsed.placements.len(), 3);
        for (k, p) in parsed.placements.iter().enumerate() {
            assert_eq!((p.type_idx, p.set_id), (k, 7));
            let a = &before["placements"][k];
            let b = &after["placements"][k];
            assert_eq!(a["center"], b["center"]);
            for j in 0..i.types[k].verts.len() {
                for axis in 0..2usize {
                    assert!(
                        (a["vertices"][j][axis].as_f64().unwrap()
                            - b["vertices"][j][axis].as_f64().unwrap())
                        .abs()
                            < 1e-7
                    );
                }
            }
        }
    }

    #[test]
    fn layout_rejects_unknown_id() {
        let (i, s) = slope();
        assert!(read_layout(&i, &emit(&i, &s).replace("square", "missing")).is_err());
    }

    #[test]
    fn layout_rejects_deformation() {
        let (i, s) = slope();
        let mut json: serde_json::Value = serde_json::from_str(&emit(&i, &s)).unwrap();
        json["placements"][0]["vertices"][0][0] = 0.51.into();
        assert!(read_layout(&i, &json.to_string()).is_err());
    }

    #[test]
    fn layout_rejects_malformed_json() {
        let (i, _) = slope();
        for text in [
            "{",
            "{}",
            r#"{"placements":[{"piece_id":"square","set_id":1,"center":[1,2]}]}"#,
        ] {
            assert!(read_layout(&i, text).is_err());
        }
    }

    #[test]
    fn deterministic_poses() {
        let twice = || run(row(&[0.5, 14., 30.]), 0., 0.);
        same_poses(&twice().solution, &twice().solution);
    }

    #[test]
    fn grid_compacts() {
        let i = inst(120., 120., vec![square(10., 60)]);
        let placements = (0..60)
            .map(|k| {
                pose(
                    0,
                    0.5 + 11.3 * f64::from(k % 6),
                    1. + 11.3 * f64::from(k / 6),
                )
            })
            .collect();
        let r = run((i, Solution { placements }), 0., 1.);
        assert!(r.steps_ok > 0 && r.len < r.start_len - 1., "{r:?}");
    }
}
