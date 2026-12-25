//! V3 finite-sheet-aware cylinder search, with V2 methods retained for reproduction.
//! The off mode retains the original contest pipeline.
use crate::{Instance, Placement, Solution, engine::{StripJob, solve_strip}, geom::{self,Bounds,rotate}, io::emit, pitch, solve::extent, squeeze::{self,SqueezeOptions}, validate::{validate,Mode}};
use std::{sync::{Arc,atomic::{AtomicBool,Ordering}},time::{Duration,Instant}};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Method { Partial, Cylinder, Hybrid, CylinderV3 }
impl Method {
    pub fn version(self)->u8 {if self==Self::CylinderV3 {3} else {2}}
    pub fn from_env()->Result<Option<Self>,String> {
        match std::env::var("HPFN_PERIODIC_EXPERIMENT").as_deref() {
            Ok("partial")=>Ok(Some(Self::Partial)), Ok("cylinder")|Ok("cylinder-v3")=>Ok(Some(Self::CylinderV3)), Ok("cylinder-v2")=>Ok(Some(Self::Cylinder)), Ok("hybrid")=>Ok(Some(Self::Hybrid)), Ok("off")|Err(_)=>Ok(None),
            _=>Err("HPFN_PERIODIC_EXPERIMENT must be off, cylinder (V3), cylinder-v2, partial or hybrid".into())
        }
    }
}
fn area(t:&crate::PieceType)->f64 {t.radius.map_or_else(||geom::area(&t.verts),|r|std::f64::consts::PI*r*r)}
fn bounds(inst:&Instance,p:&Placement)->Bounds {
    let t=&inst.types[p.type_idx];
    if let Some(r)=t.radius {Bounds{lo:[p.tx-r,p.ty-r],hi:[p.tx+r,p.ty+r]}}
    else {Bounds::of(t.verts.iter().map(|&v|{let [x,y]=rotate(v,p.theta.sin_cos());[x+p.tx,y+p.ty]}))}
}
// Assign complete sets by type, not by geometric neighbourhood. Any surplus
// pieces are dropped. Never emit partial sets or copies crossing a sheet edge.
fn balance(inst:&Instance,mut s:Solution)->(usize,Solution) {
    let mut counts=vec![0usize;inst.types.len()];
    for p in &s.placements {counts[p.type_idx]+=1;}
    let n=inst.types.iter().zip(&counts).filter(|(t,_)|t.qty>0).map(|(t,&c)|c/t.qty as usize).min().unwrap_or(0).min(inst.n_max());
    counts.fill(0);
    s.placements.retain_mut(|p|{let i=p.type_idx;let q=inst.types[i].qty as usize;if q==0||counts[i]>=n*q{return false;}p.set_id=(counts[i]%n+1) as u32;counts[i]+=1;true});
    (n,s)
}
fn certify(inst:&Instance,s:Solution,n:usize)->Option<(usize,Solution)> {
    let r=validate(inst,&emit(inst,&s),Mode::Strict).ok()?;
    (r.ne==0&&r.n_valid==n&&r.n_total==n).then_some((n,s))
}

// Deterministic RNG for repeatable experimental neighbourhoods.
struct Rng(u64);
impl Rng {
    fn next(&mut self)->u64 { let mut x=self.0; x^=x<<13; x^=x>>7; x^=x<<17; self.0=x; x }
    fn unit(&mut self)->f64 { (self.next()>>11) as f64 / ((1u64<<53) as f64) }
    fn index(&mut self,n:usize)->usize {(self.next() % n as u64) as usize}
}
const PROFILE_ROWS:usize=24;
struct Profile { w:f64,h:f64,rows:Vec<(f64,f64)> }
fn profile(t:&crate::PieceType,theta:f64)->Profile {
    let v:Vec<_>=if let Some(r)=t.radius {
        (0..32).map(|i|{let a=i as f64*std::f64::consts::TAU/32.;[r*a.cos(),r*a.sin()]}).collect()
    } else {t.verts.iter().map(|&p|rotate(p,theta.sin_cos())).collect()};
    let b=Bounds::of(v.iter().copied()); let [w,h]=b.size();
    let mut rows=Vec::with_capacity(PROFILE_ROWS);
    for j in 0..PROFILE_ROWS {
        let y=b.lo[1]+h*(j as f64+0.5)/PROFILE_ROWS as f64;
        let mut lo=f64::INFINITY;let mut hi=f64::NEG_INFINITY;
        for ([x0,y0],[x1,y1]) in geom::edges(&v) {
            if (y0<=y && y<y1)||(y1<=y && y<y0) {
                let x=x0+(x1-x0)*(y-y0)/(y1-y0)-b.lo[0];lo=lo.min(x);hi=hi.max(x);
            }
        }
        rows.push(if lo.is_finite(){(lo,hi)}else{(0.,w)});
    }
    Profile{w,h,rows}
}
fn row(p:&Profile,y:f64)->(f64,f64) {
    p.rows[((y/p.h*PROFILE_ROWS as f64) as usize).min(PROFILE_ROWS-1)]
}
// Coarse side-profile affinity, not a collision certificate. It estimates how
// much bounding-box area two shapes can save by interlocking, with y offsets.
// Actual poses are found by Sparrow and accepted only by the strict validator.
fn affinity(a:&Profile,b:&Profile)->f64 {
    if a.h<=0.||b.h<=0. {return 0.;}
    let mut best:f64=0.;
    for offset in [0.,(a.h-b.h)*0.5,a.h-b.h,a.h*0.25-b.h*0.75,a.h*0.75-b.h*0.25] {
        let lo=0f64.max(offset);let hi=a.h.min(offset+b.h);
        if hi-lo<0.35*a.h.min(b.h){continue;}
        let mut dx=0f64;
        for j in 0..PROFILE_ROWS {
            let y=lo+(hi-lo)*(j as f64+0.5)/PROFILE_ROWS as f64;
            dx=dx.max(row(a,y).1-row(b,y-offset).0);
        }
        let union_w=a.w.max(dx+b.w);
        let union_h=a.h.max(offset+b.h)-0f64.min(offset);
        let separate=a.w*a.h+b.w*b.h;
        if separate>0. {best=best.max(((separate-union_w*union_h)/separate).max(0.));}
    }
    best
}
fn affinity_matrix(inst:&Instance,stop:&dyn Fn()->bool)->Option<Vec<Vec<f64>>> {
    let profiles:Vec<Vec<_>>=inst.types.iter().map(|t|(0..4).map(|r|profile(t,r as f64*std::f64::consts::FRAC_PI_2)).collect()).collect();
    let n=profiles.len();let mut m=vec![vec![0.;n];n];
    for i in 0..n {for j in i..n {
        if stop(){return None;}
        let mut score=0f64;
        for a in &profiles[i] {for b in &profiles[j] {score=score.max(affinity(a,b)).max(affinity(b,a));}}
        m[i][j]=score;m[j][i]=score;
    }}
    Some(m)
}
fn partition_score(a:&[u32],tot:&[u32],areas:&[f64],aff:&[Vec<f64>],balance_weight:f64)->f64 {
    let mut area_a=0.;let mut total_area=0.;let mut count_a=0u64;let mut count=0u64;
    let mut f=vec![0.;a.len()];
    for i in 0..a.len(){
        if tot[i]==0{continue;}
        area_a+=a[i] as f64*areas[i];total_area+=tot[i] as f64*areas[i];
        count_a+=a[i] as u64;count+=tot[i] as u64;
        f[i]=2.*a[i] as f64/tot[i] as f64-1.;
    }
    if count_a==0||count_a==count||total_area<=0. {return f64::NEG_INFINITY;}
    let imbalance=(2.*area_a/total_area-1.).abs();
    if imbalance>0.65 {return f64::NEG_INFINITY;}
    let mut value=0.;let mut scale=0.;
    for i in 0..a.len(){if tot[i]==0{continue;}for j in i..a.len(){if tot[j]==0{continue;}
        // A small concentration reward also groups repeated identical shapes.
        let w=aff[i][j]+if i==j {0.035}else{0.};
        value+=w*f[i]*f[j];scale+=w;
    }}
    value/scale.max(1e-9)-balance_weight*imbalance-0.08*(2.*count_a as f64/count as f64-1.).abs()
}
fn split_geometry(inst:&Instance,k:u32,variant:usize,aff:&[Vec<f64>])->(Vec<u32>,Vec<u32>){
    let tot:Vec<_>=inst.types.iter().map(|t|2*k*t.qty).collect();
    let areas:Vec<_>=inst.types.iter().map(area).collect();
    let mut rng=Rng(0x6a09e667f3bcc909 ^ ((variant+1) as u64*7919) ^ k as u64);
    let balance_weight=if variant%2==0 {1.1}else{0.55};
    let mut a:Vec<_>=tot.iter().map(|&q|q/2).collect();
    // Search integer quantity vectors (not restricted to +/-1 per type).
    let mut current=partition_score(&a,&tot,&areas,aff,balance_weight);
    let mut best=a.clone();let mut best_score=f64::NEG_INFINITY;
    for it in 0..900 {
        let mut next=a.clone();let i=rng.index(a.len());let j=rng.index(a.len());
        if tot[i]==0{continue;}
        if it%5==0 {next[i]=if rng.unit()<0.5{0}else{tot[i]};}
        else if rng.unit()<0.5 {next[i]=(next[i]+1).min(tot[i]);if j!=i && it%3==0 {next[j]=next[j].saturating_sub(1);}}
        else {next[i]=next[i].saturating_sub(1);if j!=i && it%3==0 {next[j]=(next[j]+1).min(tot[j]);}}
        let score=partition_score(&next,&tot,&areas,aff,balance_weight);
        if !score.is_finite(){continue;}
        let nontrivial=next.iter().zip(&tot).any(|(&v,&t)|v*2!=t);
        if nontrivial && score>best_score {best=next.clone();best_score=score;}
        let temp=0.03*(1.-it as f64/900.)+0.002;
        if score>=current || rng.unit()<((score-current)/temp).exp(){a=next;current=score;}
    }
    let b=tot.iter().zip(&best).map(|(&t,&v)|t-v).collect();(best,b)
}
fn make_partial(inst:&Instance,counts:&[u32],secs:f64,workers:usize,seed:u64,cancel:&Arc<AtomicBool>)->Option<Solution> {
    let mut sub=inst.clone();sub.types.clear();let mut map=Vec::new();
    for (i,&n) in counts.iter().enumerate() {if n>0 {let mut t=inst.types[i].clone();t.qty=n;sub.types.push(t);map.push(i);}}
    if map.is_empty(){return None;}
    // Targeted jobs use short Sparrow strikes, limiting phase overrun.
    // 94% density is a search target, not an assumption of feasibility.
    let target=sub.set_area()/(sub.w*0.94);
    let job=StripJob{n_sets:1,explore_secs:secs*0.8,compress_secs:secs*0.2,workers,seed,cancel:cancel.clone(),min_sep:inst.gap+0.01,target_length:Some(target),..Default::default()};
    let r=solve_strip(&sub,&job).ok()?;sub.l=r.length+0.01;
    let mut sol=Solution{placements:r.placements};certify(&sub,sol.clone(),1)?;
    for p in &mut sol.placements {p.type_idx=map[p.type_idx];}
    Some(sol)
}
// Find a low-width exact remainder from the existing complete cells. No
// dependency on the presence of a one-set cell (auto tile units may skip it).
fn remainder(inst:&Instance,cells:&[(usize,Solution)],n:usize)->Option<Vec<usize>>{
    let mut dp=vec![f64::INFINITY;n+1];let mut prev=vec![usize::MAX;n+1];dp[0]=0.;
    for r in 1..=n {for (i,(k,s)) in cells.iter().enumerate(){
        if *k==0||*k>r {continue;}
        let (lo,hi)=extent(inst,s);let v=dp[r-*k]+hi-lo+inst.gap;
        if v<dp[r]{dp[r]=v;prev[r]=i;}
    }}
    if !dp[n].is_finite(){return None;}
    let mut r=n;let mut seq=Vec::new();while r>0{let i=prev[r];seq.push(i);r-=cells[i].0;}
    Some(seq)
}
fn partial(inst:&Instance,cells:&[(usize,Solution)],best:&mut (usize,Solution),end:Instant,workers:usize,cancel:&Arc<AtomicBool>, cycles:&mut Vec<(usize,Solution)>,publish:&mut dyn FnMut(&'static str,&(usize,Solution))) {
    let stop=||Instant::now()>=end||cancel.load(Ordering::Relaxed);
    if inst.types.len()<2 || best.0>=inst.n_max().min(crate::solve::PLAN_CAP) {return;}
    let Some(aff)=affinity_matrix(inst,&stop) else{return;};
    let mut tried:Vec<Vec<u32>>=Vec::new();
    // Distinct quantity partitions, different balance weights and cycle sizes.
    for variant in 0..8 {
        let left=end.saturating_duration_since(Instant::now()).as_secs_f64();if left<5.||stop(){break;}
        let k=if variant%3==0 {1} else if variant%3==1 {2}else{3};
        if 2*k as usize>inst.n_max(){continue;}
        let (ca,cb)=split_geometry(inst,k,variant,&aff);
        if ca==cb || tried.contains(&ca) || tried.contains(&cb){continue;}
        tried.push(ca.clone());
        let aa:f64=ca.iter().zip(&inst.types).map(|(&q,t)|q as f64*area(t)).sum();
        let ab:f64=cb.iter().zip(&inst.types).map(|(&q,t)|q as f64*area(t)).sum();
        eprintln!("hpfn-periodic: v2 partial variant={variant} k={k} counts_a={ca:?} counts_b={cb:?} area_a={aa:.0} area_b={ab:.0} remaining_s={left:.3}");
        // Parallel complementary jobs with a shared thread budget. Keep a
        // reserve for pitch calculation and exact validation of the tiling.
        let per=if workers>=2 {(left-2.).min(8.)}else{((left-2.)/2.).min(8.)};
        let (a,b)=if workers>=2 {
            let wa=(workers/2).clamp(1,2);let wb=(workers-wa).clamp(1,2);
            std::thread::scope(|scope|{
                let h=scope.spawn(||make_partial(inst,&ca,per,wa,5100+variant as u64*2,cancel));
                let b=make_partial(inst,&cb,per,wb,5101+variant as u64*2,cancel);
                (h.join().ok().flatten(),b)
            })
        }else{
            let a=make_partial(inst,&ca,per,1,5100+variant as u64*2,cancel);
            let b=if stop(){None}else{make_partial(inst,&cb,per,1,5101+variant as u64*2,cancel)};(a,b)
        };
        let (Some(a),Some(b))=(a,b) else {eprintln!("hpfn-periodic: v2 partial variant={variant} no valid pair");continue;};
        if stop(){break;}
        let cycle_k=2*k as usize;
        let target=best.0+1;if target>inst.n_max().min(crate::solve::PLAN_CAP){break;}
        let pairs=target/cycle_k;let rest=target%cycle_k;
        let rem=remainder(inst,cells,rest);
        let mut parts=vec![a,b];
        let mut rem_seq=Vec::new();
        if let Some(ref r)=rem {
            let mut indices=std::collections::BTreeMap::new();
            for &i in r {
                let pos=*indices.entry(i).or_insert_with(||{parts.push(cells[i].1.clone());parts.len()-1});
                rem_seq.push(pos);
            }
        }
        let Some(pitches)=pitch::matrix(inst,&parts,inst.gap+0.01,end) else {break;};
        let mut supercycles:Vec<_>=[[0,1],[1,0]].into_iter().map(|seq|pitch::tile_pitched(inst,&parts,&seq,&pitches)).map(|s|(extent(inst,&s).1,s)).collect();
        supercycles.sort_by(|a,b|a.0.total_cmp(&b.0));
        let (_,sc)=supercycles.remove(0);let (cn,sc)=balance(inst,sc);
        if cn==cycle_k {
            let mut check_inst=inst.clone();check_inst.l=extent(inst,&sc).1+0.01;
            if certify(&check_inst,sc.clone(),cn).is_some(){cycles.push((cn,sc));}
        }
        if pairs==0||rem.is_none(){continue;}
        let mut sequences=Vec::new();
        for reverse in [false,true] {
            let (a,b)=if reverse{(1,0)}else{(0,1)};
            for pattern in 0..3 {
                let mut core=Vec::new();
                match pattern {
                    0=>{for _ in 0..pairs{core.extend([a,b]);}},
                    1=>{core.extend(std::iter::repeat_n(a,pairs));core.extend(std::iter::repeat_n(b,pairs));},
                    _=>{for _ in 0..pairs/2{core.extend([a,a,b,b]);}if pairs%2!=0{core.extend([a,b]);}},
                }
                for pos in [0,core.len()/2,core.len()]{let mut seq=core.clone();seq.splice(pos..pos,rem_seq.iter().copied());sequences.push(seq);}
            }
        }
        let mut candidates:Vec<_>=sequences.iter().map(|seq|pitch::tile_pitched(inst,&parts,seq,&pitches)).map(|s|(extent(inst,&s).1,s)).collect();
        candidates.sort_by(|a,b|a.0.total_cmp(&b.0));
        eprintln!("hpfn-periodic: v2 partial variant={variant} target={target} best_len={:.3}",candidates.first().map_or(f64::INFINITY,|c|c.0));
        for (len,s) in candidates.into_iter().take(3){
            if stop(){break;}
            let (n,mut s)=balance(inst,s);if n<=best.0{continue;}
            if len>inst.l {
                if len>inst.l*1.025{continue;}
                let local=end.min(Instant::now()+Duration::from_secs(3));
                let r=squeeze::squeeze(inst,&s,inst.l,&SqueezeOptions{gap_margin:0.002,relax:1.8,..Default::default()},&||stop()||Instant::now()>=local);
                if !r.reached{continue;}s=r.solution;
            }
            if let Some(candidate)=certify(inst,s,n){eprintln!("hpfn-periodic: v2 partial accepted n={n}");*best=candidate;publish("partial",best);break;}
        }
    }
}
// For a given period, all changes of the finite-sheet inventory occur when
// a piece enters/exits a physical edge. Test both events and open intervals.
fn unroll(inst:&Instance,cell:&Solution,p:f64,incumbent:usize,stop:&dyn Fn()->bool)->Option<(usize,Solution)> {
    if !p.is_finite() || p<=0. || inst.n_max()>crate::solve::PLAN_CAP {return None;}
    let box_margin=0.0001;
    let boxes:Vec<_>=cell.placements.iter().map(|x|bounds(inst,x)).collect();
    let mut events=vec![0.,p];
    for b in &boxes {events.push((box_margin-b.lo[0]).rem_euclid(p));events.push((inst.l-box_margin-b.hi[0]).rem_euclid(p));}
    events.sort_by(f64::total_cmp);events.dedup_by(|a,b|(*a-*b).abs()<1e-9);
    let mut best_n=incumbent;let mut best_phase=0.;
    let phases=events.iter().copied().chain(events.windows(2).map(|w|(w[0]+w[1])/2.));
    for phase in phases {
        if stop(){return None;}
        let mut counts=vec![0usize;inst.types.len()];
        for (piece,b) in cell.placements.iter().zip(&boxes) {
            let low=((box_margin-b.lo[0]-phase)/p).ceil() as i64;
            let high=((inst.l-box_margin-b.hi[0]-phase)/p).floor() as i64;
            if high>=low {counts[piece.type_idx]+=(high-low+1) as usize;}
        }
        let n=inst.types.iter().zip(counts).filter(|(t,_)|t.qty>0).map(|(t,c)|c/t.qty as usize).min().unwrap_or(0).min(inst.n_max());
        if n>best_n {best_n=n;best_phase=phase;}
    }
    if best_n==incumbent{return None;}
    let mut sol=Solution::default();
    for (piece,b) in cell.placements.iter().zip(&boxes) {
        let low=((box_margin-b.lo[0]-best_phase)/p).ceil() as i64;
        let high=((inst.l-box_margin-b.hi[0]-best_phase)/p).floor() as i64;
        for j in low..=high {let mut q=piece.clone();q.tx+=best_phase+j as f64*p;sol.placements.push(q);}
    }
    let (n,s)=balance(inst,sol);certify(inst,s,n)
}
fn cylinder(inst:&Instance,cells:&[(usize,Solution)],best:&mut (usize,Solution),end:Instant,cancel:&Arc<AtomicBool>,publish:&mut dyn FnMut(&'static str,&(usize,Solution))) {
    let stop=||Instant::now()>=end||cancel.load(Ordering::Relaxed);
    let mut order:Vec<_>=cells.iter().filter(|(k,s)|*k>0&&!s.placements.is_empty()).collect();
    order.sort_by(|a,b|{let(l,h)=extent(inst,&a.1);let(l2,h2)=extent(inst,&b.1);((h-l)/a.0 as f64).total_cmp(&((h2-l2)/b.0 as f64))});
    // Try several different cycle sizes; divide the budget instead of giving
    // the first cell all of the remaining time. Prioritize high density.
    let limit=order.len().min(4);
    for (rank,(k,cell)) in order.into_iter().take(limit).enumerate(){
        if stop()||best.0>=inst.n_max(){break;}
        let(lo,hi)=extent(inst,cell);let period=hi-lo+inst.gap+0.03;
        let max_span=cell.placements.iter().map(|p|bounds(inst,p).size()[0]).fold(0.,f64::max);
        let lower=(*k as f64*inst.set_area()/inst.w).max(max_span+inst.gap+0.01);
        if lower>=period{continue;}
        let left=end.saturating_duration_since(Instant::now());
        let local=end.min(Instant::now()+left/(limit-rank) as u32);
        let opts=SqueezeOptions{gap_margin:0.002,step:(period*0.012).clamp(0.5,12.),min_step:0.05,max_sweeps:30,relax:1.3,..Default::default()};
        let local_stop=||stop()||Instant::now()>=local;
        let mut last_period=period;
        let target_period=(*k as f64*inst.l/(best.0+1) as f64).max(lower);
        squeeze::search_cylinder_v2(inst,cell,period,lower,target_period,&opts,0x9e3779b97f4a7c15 ^ rank as u64,&local_stop,|p,s|{
            last_period=p;
            if let Some(candidate)=unroll(inst,s,p,best.0,&local_stop){eprintln!("hpfn-periodic: v2 cylinder accepted n={} period={p:.4}",candidate.0);*best=candidate;publish("cylinder",best);}
            best.0>=inst.n_max()
        });
        eprintln!("hpfn-periodic: v2 cylinder k={k} start={period:.4} end={last_period:.4} target={target_period:.4}");
    }
}

// V3 uses an orientation-independent lower bound. A hull's minimum caliper
// width is attained at an edge normal. This bound also reflects the current
// cylindrical implementation's restriction x_span + gap < period.
fn minimum_span(t: &crate::PieceType) -> f64 {
    if let Some(r) = t.radius { return 2.*r; }
    let hull = geom::convex_hull(&t.verts);
    let mut best = f64::INFINITY;
    for ([ax,ay],[bx,by]) in geom::edges(&hull) {
        let dx=bx-ax; let dy=by-ay; let norm=dx.hypot(dy);
        if norm<=1e-12 { continue; }
        let (mut lo,mut hi)=(f64::INFINITY,f64::NEG_INFINITY);
        for &[x,y] in &hull { let z=(-dy*x+dx*y)/norm;lo=lo.min(z);hi=hi.max(z); }
        best=best.min(hi-lo);
    }
    if best.is_finite() { (best-1e-8).max(0.) } else { 0. }
}
fn cycle_lower(inst:&Instance,k:usize)->f64 {
    let span=inst.types.iter().filter(|t|t.qty>0).map(minimum_span).fold(0.,f64::max);
    (k as f64*inst.set_area()/inst.w).max(span+inst.gap+0.004)
}

const FINITE_MARGIN:f64=0.001;
#[derive(Clone,Copy,Debug)]
struct FinitePlan { length:f64, phase:f64 }
fn first_copy(b:&Bounds,p:f64,phase:f64)->i64 {
    ((FINITE_MARGIN-b.lo[0]-phase)/p).ceil() as i64
}

/// Minimal finite-sheet length for a requested inventory at a fixed phase.
/// Earliest right ends of each sequence are in (margin, margin+2P), since
/// every piece spans less than P. Thus the first floor(want/m)-2 copies of
/// each of the m sequences must be among the first `want` right ends. Skip
/// these full periods, then select the remaining order statistic exactly.
fn type_end(ends:&[f64],p:f64,want:usize)->Option<f64> {
    if want==0 {return Some(0.);}
    if ends.is_empty(){return None;}
    let m=ends.len();let base=(want/m).saturating_sub(2);
    let rem=want-base*m;
    let extra=rem.div_ceil(m)+2;
    let mut candidates=Vec::with_capacity(m*extra);
    for &r in ends {for j in base..base+extra {candidates.push(r+j as f64*p);}}
    let (_,v,_)=candidates.select_nth_unstable_by(rem-1,f64::total_cmp);
    Some(*v)
}

/// Unlike period/k, this evaluates the actual number of whole pieces lost
/// at physical sheet ends. Between left-entry events each earliest right end
/// grows linearly with phase, so minima occur at those events. Small inward
/// offsets avoid floating-point ambiguity at an event; the original polygon
/// validator still certifies any emitted solution.
fn finite_target_plan(inst:&Instance,cell:&Solution,p:f64,n:usize,stop:&dyn Fn()->bool)->Option<FinitePlan> {
    if !p.is_finite()||p<=0.||n==0||n>inst.n_max().min(crate::solve::PLAN_CAP)||stop(){return None;}
    let boxes:Vec<_>=cell.placements.iter().map(|v|bounds(inst,v)).collect();
    if boxes.iter().any(|b|b.size()[0]>=p){return None;}
    let mut groups=vec![Vec::new();inst.types.len()];
    for (i,v) in cell.placements.iter().enumerate(){groups[v.type_idx].push(i);}
    let mut events=vec![0.];
    for b in &boxes {let t=(FINITE_MARGIN-b.lo[0]).rem_euclid(p);events.push(t);events.push((t+1e-6).rem_euclid(p));}
    events.sort_by(f64::total_cmp);events.dedup_by(|a,b|(*a-*b).abs()<1e-9);
    let mut best:Option<FinitePlan>=None;
    for phase in events {
        if stop(){return None;}
        let mut right=0f64;
        for (t,ids) in inst.types.iter().zip(&groups){
            if t.qty==0{continue;}
            let ends:Vec<_>=ids.iter().map(|&i|boxes[i].hi[0]+phase+first_copy(&boxes[i],p,phase) as f64*p).collect();
            right=right.max(type_end(&ends,p,n.checked_mul(t.qty as usize)?)?);
            if best.is_some_and(|b|right+FINITE_MARGIN>=b.length){break;}
        }
        let length=right+FINITE_MARGIN;
        if best.is_none_or(|b|length<b.length){best=Some(FinitePlan{length,phase});}
    }
    best
}

/// Rebuild exactly n complete sets using the earliest right endpoints of
/// every type. Do not clip a piece at the seam and do not emit surplus pieces.
fn finite_layout(inst:&Instance,cell:&Solution,p:f64,n:usize,plan:FinitePlan,stop:&dyn Fn()->bool)->Option<Solution>{
    let mut groups=vec![Vec::<(f64,Placement)>::new();inst.types.len()];
    for piece in &cell.placements {
        if stop(){return None;}
        let b=bounds(inst,piece);
        let lo=first_copy(&b,p,plan.phase);
        let hi=((plan.length-FINITE_MARGIN+1e-7-b.hi[0]-plan.phase)/p).floor() as i64;
        for j in lo..=hi {
            let dx=plan.phase+j as f64*p;let mut q=piece.clone();q.tx+=dx;
            groups[q.type_idx].push((b.hi[0]+dx,q));
        }
    }
    let mut s=Solution::default();
    for (t,group) in inst.types.iter().zip(&mut groups){
        let want=n.checked_mul(t.qty as usize)?;
        if group.len()<want{return None;}
        group.sort_by(|a,b|a.0.total_cmp(&b.0));
        s.placements.extend(group.drain(..want).map(|(_,v)|v));
    }
    let (got,s)=balance(inst,s);(got==n).then_some(s)
}

struct CycleSeed {
    k:usize, period:f64, fallback:f64, cell:Solution,
    shortest:Option<(f64,Solution)>, finite:Option<(usize,f64,f64,Solution)>, visits:usize,
}
struct Bridge { k:usize,n:usize,length:f64,solution:Solution }

/// V3 is independent of the rejected Partial-set branch. Keep the original
/// incumbent, explore several certified cycles in bounded round-robin slices,
/// and spend a small final reserve on N+1 finite-sheet layouts within 90 mm.
fn cylinder_v3(inst:&Instance,cells:&[(usize,Solution)],best:&mut (usize,Solution),end:Instant,cancel:&Arc<AtomicBool>,publish:&mut dyn FnMut(&'static str,&(usize,Solution))) {
    let stop=||Instant::now()>=end||cancel.load(Ordering::Relaxed);
    let cap=inst.n_max().min(crate::solve::PLAN_CAP);
    let mut seeds=Vec::new();
    for (k,cell) in cells {
        if stop(){break;}
        if *k==0||cell.placements.is_empty(){continue;}
        let(lo,hi)=extent(inst,cell);let fallback=hi-lo+inst.gap+0.03;
        let lower=cycle_lower(inst,*k);
        if fallback<=lower{continue;}
        // Pairwise self pitch is an initial guess only. The native search
        // verifies all images and falls back to a separated cycle if needed.
        let local=end.min(Instant::now()+Duration::from_secs(2));
        let p=pitch::matrix(inst,std::slice::from_ref(cell),inst.gap+0.006,local)
            .map_or(fallback,|m|(m[0][0]+0.004).max(lower).min(fallback));
        eprintln!("hpfn-periodic: v3 seed k={k} boxed={fallback:.4} pitch={p:.4} lower={lower:.4}");
        seeds.push(CycleSeed{k:*k,period:p,fallback,cell:cell.clone(),shortest:None,finite:None,visits:0});
    }
    if seeds.is_empty(){return;}
    let mut bridges:Vec<Bridge>=Vec::new();
    let mut round=0usize;
    while !stop()&&best.0<cap {
        bridges.retain(|b|b.n==best.0+1);
        let left=end.saturating_duration_since(Instant::now()).as_secs_f64();
        // Reserve actual finite-sheet squeezing only when a near candidate
        // exists. Otherwise spend the budget on further periodic search.
        if !bridges.is_empty()&&left<=24. {break;}
        if left<1. {break;}
        let n=best.0+1;
        let Some(idx)=(0..seeds.len()).min_by(|&a,&b|{
            let score=|i:usize|seeds[i].finite.as_ref().filter(|v|v.0==n).map_or(seeds[i].period/seeds[i].k as f64*n as f64,|v|v.1);
            // Every seed gets an initial chance; later alternate better
            // finite-sheet candidates with less visited seeds.
            let key=|i:usize|if round%3==2{0}else{seeds[i].visits};
            key(a).cmp(&key(b)).then_with(||score(a).total_cmp(&score(b))).then_with(||a.cmp(&b))
        })else{break;};
        let s=&seeds[idx];let k=s.k;
        let (period,cell,fallback)=if s.visits%2==1 {
            if let Some((_,_,p,c))=&s.finite {(*p,c.clone(),*p)}
            else if let Some((p,c))=&s.shortest{(*p,c.clone(),*p)}else{(s.period,s.cell.clone(),s.fallback)}
        }else if let Some((p,c))=&s.shortest{(*p,c.clone(),*p)}else{(s.period,s.cell.clone(),s.fallback)};
        let lower=cycle_lower(inst,k);
        if fallback<=lower {seeds.remove(idx);if seeds.is_empty(){break;}continue;}
        let available=if bridges.is_empty(){left}else{(left-24.).max(1.)};
        let slice=available.min(if seeds.len()>1 {18.} else {24.});
        let local=end.min(Instant::now()+Duration::from_secs_f64(slice));
        let local_stop=||stop()||Instant::now()>=local;
        let target=(k as f64*inst.l/n as f64).max(lower);
        let opts=SqueezeOptions{gap_margin:0.002,step:(period*0.012).clamp(0.5,10.),min_step:0.05,max_sweeps:40,relax:1.3,..Default::default()};
        let mut shortest=seeds[idx].shortest.clone();let mut finite=seeds[idx].finite.clone();
        let mut visited=0usize;let before=best.0;
        squeeze::search_cylinder_v3(inst,&cell,period,fallback,lower,target,&opts,
            0x9e3779b97f4a7c15u64.wrapping_add((round as u64+1).wrapping_mul(7919)),&local_stop,|p,sol|{
            visited+=1;
            if shortest.as_ref().is_none_or(|v|p<v.0){shortest=Some((p,sol.clone()));}
            if best.0>=cap||local_stop(){return true;}
            let want=best.0+1;
            let Some(plan)=finite_target_plan(inst,sol,p,want,&local_stop)else{return local_stop();};
            if finite.as_ref().is_none_or(|v|v.0!=want||plan.length<v.1-1e-7){
                finite=Some((want,plan.length,p,sol.clone()));
                eprintln!("hpfn-periodic: v3 finite k={k} target={want} period={p:.4} required_len={:.4} overrun={:.4}",plan.length,plan.length-inst.l);
            }
            if plan.length<=inst.l {
                if let Some(layout)=finite_layout(inst,sol,p,want,plan,&local_stop){
                    if let Some(candidate)=certify(inst,layout,want){
                        eprintln!("hpfn-periodic: v3 cylinder accepted n={want} period={p:.4} via=finite");
                        *best=candidate;publish("cylinder",best);bridges.clear();
                        // Refresh the finite objective against the new N+1
                        // in the next slice, rather than rank stale scores.
                        return true;
                    }
                }
            }else if plan.length<=inst.l+90. && bridges.iter().find(|b|b.k==k&&b.n==want).is_none_or(|b|plan.length<b.length-0.01){
                if let Some(layout)=finite_layout(inst,sol,p,want,plan,&local_stop){
                    bridges.retain(|b|b.k!=k||b.n!=want);
                    bridges.push(Bridge{k,n:want,length:plan.length,solution:layout});
                    bridges.sort_by(|a,b|a.length.total_cmp(&b.length));bridges.truncate(3);
                }
            }
            local_stop()
        });
        let s=&mut seeds[idx];s.visits+=1;s.shortest=shortest;s.finite=finite;
        eprintln!("hpfn-periodic: v3 slice round={round} k={k} visited={visited} before={before} after={} remaining_s={:.3}",best.0,end.saturating_duration_since(Instant::now()).as_secs_f64());
        round+=1;
        // If initial pitch cannot be certified, don't waste every later
        // round on it. A successful state is retained for subsequent slices.
        if visited==0 && s.visits>=2 {seeds.remove(idx);if seeds.is_empty(){break;}}
    }
    bridges.retain(|b|b.n==best.0+1);
    for (i,b) in bridges.into_iter().enumerate(){
        if stop()||b.n!=best.0+1{break;}
        let mut wide=inst.clone();wide.l=b.length+0.002;
        let Some((_,warm))=certify(&wide,b.solution,b.n)else{continue;};
        let local=end.min(Instant::now()+Duration::from_secs(if i==0{12}else{6}));
        let opts=SqueezeOptions{gap_margin:0.002,relax:1.8,step:0.5,max_sweeps:1000,..Default::default()};
        let r=squeeze::squeeze(inst,&warm,inst.l,&opts,&||stop()||Instant::now()>=local);
        eprintln!("hpfn-periodic: v3 bridge k={} target={} start_len={:.4} end_len={:.4} reached={}",b.k,b.n,b.length,r.len,r.reached);
        if r.reached {if let Some(candidate)=certify(inst,r.solution,b.n){*best=candidate;publish("cylinder",best);break;}}
    }
    eprintln!("hpfn-periodic: v3 search rounds={round} remaining_s={:.3}",end.saturating_duration_since(Instant::now()).as_secs_f64());
}


pub fn search(inst:&Instance,cells:&[(usize,Solution)],mut best:(usize,Solution),method:Method,end:Instant,workers:usize,cancel:Arc<AtomicBool>,mut publish:impl FnMut(&'static str,&(usize,Solution)))->(usize,Solution) {
    let initial=best.0;let start=Instant::now();let mut cycles=Vec::new();let version=method.version();
    eprintln!("hpfn-periodic: start version={version} method={method:?} n={initial} cells={} remaining_s={:.3}",cells.len(),end.saturating_duration_since(start).as_secs_f64());
    if matches!(method,Method::Partial|Method::Hybrid){
        let partial_end=if method==Method::Hybrid{start+end.saturating_duration_since(start)/2}else{end};
        let before=best.0;let t=Instant::now();
        partial(inst,cells,&mut best,partial_end,workers,&cancel,&mut cycles,&mut publish);
        eprintln!("hpfn-periodic: phase=partial before={before} after={} gain={} elapsed_s={:.3} cycles={}",best.0,best.0-before,t.elapsed().as_secs_f64(),cycles.len());
    }
    if method==Method::CylinderV3 {
        let before=best.0;let t=Instant::now();
        cylinder_v3(inst,cells,&mut best,end,&cancel,&mut publish);
        eprintln!("hpfn-periodic: phase=cylinder before={before} after={} gain={} elapsed_s={:.3}",best.0,best.0-before,t.elapsed().as_secs_f64());
    }
    if matches!(method,Method::Cylinder|Method::Hybrid){
        let before=best.0;let t=Instant::now();cycles.extend_from_slice(cells);
        cylinder(inst,&cycles,&mut best,end,&cancel,&mut publish);
        eprintln!("hpfn-periodic: phase=cylinder before={before} after={} gain={} elapsed_s={:.3}",best.0,best.0-before,t.elapsed().as_secs_f64());
    }
    eprintln!("hpfn-periodic: end version={version} method={method:?} n={} gain={} elapsed_s={:.3}",best.0,best.0-initial,start.elapsed().as_secs_f64());best
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample()->Instance {Instance{l:50.,w:12.,gap:1.,types:vec![crate::PieceType{id:"A".into(),qty:1,verts:vec![[0.,0.],[10.,0.],[10.,10.],[0.,10.]],radius:None},crate::PieceType{id:"B".into(),qty:1,verts:vec![[0.,0.],[2.,0.],[2.,2.],[0.,2.]],radius:None}]}}
    #[test] fn v3_caliper_bound_is_not_original_width(){
        let t=crate::PieceType{id:"rect".into(),qty:1,verts:vec![[0.,0.],[40.,0.],[40.,10.],[0.,10.]],radius:None};
        assert!((minimum_span(&t)-10.).abs()<1e-6);
    }
    #[test] fn v3_type_end_matches_full_enumeration(){
        let ends=[1.2,9.3,15.1,18.9];let p=10.;
        for n in 1..=64usize{
            let mut brute=Vec::new();for r in ends{for j in 0..n{brute.push(r+j as f64*p);}}
            brute.sort_by(f64::total_cmp);
            assert!((type_end(&ends,p,n).unwrap()-brute[n-1]).abs()<1e-8);
        }
    }
    #[test] fn v3_finite_target_reconstructs_complete_sets(){
        let mut i=sample();i.types.truncate(1);
        let cell=Solution{placements:vec![Placement{type_idx:0,set_id:1,theta:0.,tx:8.,ty:1.}]};
        let plan=finite_target_plan(&i,&cell,11.01,4,&||false).unwrap();
        assert!((plan.length-43.032).abs()<1e-5,"{plan:?}");
        let layout=finite_layout(&i,&cell,11.01,4,plan,&||false).unwrap();
        assert!(certify(&i,layout,4).is_some());
        assert!(finite_target_plan(&i,&cell,11.01,5,&||false).unwrap().length>i.l);
    }
    #[test] fn profile_affinity_is_symmetric_and_finite(){let i=sample();let m=affinity_matrix(&i,&||false).unwrap();for a in 0..m.len(){for b in 0..m.len(){assert!(m[a][b].is_finite());assert_eq!(m[a][b],m[b][a]);assert!((0.0..=1.0).contains(&m[a][b]));}}}
    #[test] fn geometry_partitions_conserve_inventory(){let mut i=sample();i.types[0].qty=3;i.types[1].qty=2;let m=affinity_matrix(&i,&||false).unwrap();for k in 1..=3{for v in 0..8{let(a,b)=split_geometry(&i,k,v,&m);assert_ne!(a,b);for j in 0..i.types.len(){assert_eq!(a[j]+b[j],2*k*i.types[j].qty);}}}}
    #[test] fn remainder_can_use_larger_cells(){let i=sample();let cells=vec![(2,Solution::default()),(3,Solution::default())];assert!(remainder(&i,&cells,1).is_none());let seq=remainder(&i,&cells,5).unwrap();assert_eq!(seq.iter().map(|&j|cells[j].0).sum::<usize>(),5);}
    #[test] fn complementary_counts(){let i=sample();for k in 1..=2{let aff=affinity_matrix(&i,&||false).unwrap();let(a,b)=split_geometry(&i,k,0,&aff);assert_ne!(a,b);for j in 0..i.types.len(){assert_eq!(a[j]+b[j],2*k*i.types[j].qty);}}}
    #[test] fn balance_drops_surplus(){let i=sample();let mut s=Solution::default();for t in [0,0,1]{s.placements.push(Placement{type_idx:t,set_id:99,theta:0.,tx:0.,ty:0.});}let(n,s)=balance(&i,s);assert_eq!(n,1);assert_eq!(s.placements.len(),2);assert!(s.placements.iter().all(|p|p.set_id==1));}
    #[test] fn finite_unroll_keeps_whole_pieces(){let mut i=sample();i.types.truncate(1);let cell=Solution{placements:vec![Placement{type_idx:0,set_id:1,theta:0.,tx:8.,ty:1.}]};let(n,s)=unroll(&i,&cell,11.01,0,&||false).unwrap();assert_eq!(n,4);assert!(certify(&i,s,n).is_some());}
}
