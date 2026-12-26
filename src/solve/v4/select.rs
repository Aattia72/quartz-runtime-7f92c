//! Probe on the original projector stack. A paused worker holds its exact
//! contacts, wall, step size and rotations, but consumes no CPU slot.
use super::*;
use crate::squeeze::{SqueezeResult, observe};

struct Candidate {
    id: usize,
    lane: usize,
    family: Vec<usize>,
    len: f64,
    sol: Solution,
}

struct Paused {
    id: usize,
    score: f64,
    resume: mpsc::Sender<()>,
}

enum Event {
    Probe(Paused),
    Done(usize, Option<SqueezeResult>, f64),
}

// Try the shortest representative of each multiset of k's first, then
// orientations and seam alternatives. Keep original IDs for offline pairing.
fn order(mut pool: Vec<Candidate>) -> Vec<Candidate> {
    pool.sort_by(|a, b| a.len.total_cmp(&b.len).then(a.id.cmp(&b.id)));
    let mut seen = std::collections::BTreeSet::new();
    let (mut first, rest): (Vec<_>, Vec<_>) = pool
        .into_iter()
        .partition(|c| seen.insert(c.family.clone()));
    first.extend(rest);
    first
}

impl Search<'_> {
    fn start_probe(
        &self,
        c: &Candidate,
        end: Instant,
        probe: Duration,
        cancel: Arc<AtomicBool>,
        tx: mpsc::Sender<Event>,
    ) {
        let (id, lane, initial) = (c.id, c.lane, c.len);
        let inst = self.inst.clone();
        let global = self.cancel.clone();
        let warm = c.sol.clone();
        let live = self.live_lanes.0.clone();
        thread::spawn(move || {
            let start = Instant::now();
            let result = catch_unwind(|| {
                let retired = std::cell::Cell::new(false);
                let stop = || {
                    retired.get()
                        || cancel.load(Ordering::Acquire)
                        || global.load(Ordering::Acquire)
                        || Instant::now() >= end
                };
                let mut paused = Duration::ZERO;
                let mut ticks = 0;
                let mut probing = true;
                let mut tick = |state: &SqueezeResult| {
                    if !probing {
                        return;
                    }
                    let elapsed = start.elapsed();
                    if ticks < 1024 && elapsed < probe {
                        ticks += 1;
                        return;
                    }
                    probing = false;
                    if stop() {
                        return;
                    }
                    // Rank by remaining distance projected one short interval
                    // ahead. Cap the extrapolation for very fast early gains.
                    let gain = (initial - state.len).max(0.);
                    let rate = gain / elapsed.as_secs_f64().max(0.001);
                    let score = state.len - inst.l - (rate * 0.5).min(gain);
                    let (resume, ack) = mpsc::channel();
                    eprintln!(
                        "hpfn-v4: probe={id} lane={lane} len={} ticks={ticks} score={score} secs={}",
                        state.len,
                        elapsed.as_secs_f64()
                    );
                    let wait = Instant::now();
                    if tx.send(Event::Probe(Paused { id, score, resume })).is_err()
                        || ack
                            .recv_timeout(end.saturating_duration_since(wait))
                            .is_err()
                    {
                        retired.set(true);
                    }
                    paused = wait.elapsed();
                };
                let r = observe(
                    &inst,
                    &warm,
                    inst.l,
                    &VARIANTS[lane].options(),
                    &stop,
                    &mut tick,
                );
                (!retired.get()).then_some((r, paused))
            });
            drop(live);
            let (result, paused) = match result {
                Ok(Some((r, paused))) => (Some(r), paused),
                Ok(None) => return, // already removed from the active count
                Err(_) => (None, Duration::ZERO),
            };
            let _ = tx.send(Event::Done(
                id,
                result,
                start.elapsed().saturating_sub(paused).as_secs_f64(),
            ));
        });
    }

    pub(super) fn select_layouts(
        &self,
        best: &BestStore,
        target: usize,
        pool: Vec<(&'static str, Vec<usize>, Solution)>,
        end: Instant,
    ) -> (usize, bool) {
        let mut candidates = vec![];
        for (id, (kind, ids, sol)) in pool.into_iter().enumerate() {
            let mut family: Vec<_> = ids.iter().map(|&v| self.cells.variants[v].0).collect();
            family.sort_unstable();
            let len = extent(&self.inst, &sol).1;
            // Pitched and boxed copies of a sequence probe complementary lanes.
            let uniform = family.first() == family.last();
            let diverse = matches!(self.opts.v4, V4::MultiDiverse | V4::CombinedDiverse);
            // Use the full-rotation lane for uniform boxed repetitions.
            let lane = usize::from((kind == "boxed") ^ (diverse && uniform));
            if let Some(c) = &self.opts.captures {
                c.record(format!("multi_{id}_n{target}_warm"), &sol, None);
            }
            eprintln!(
                "hpfn-v4: candidate={id} kind={kind} len={len} lane={lane} family={family:?} ids={ids:?}"
            );
            candidates.push(Candidate {
                id,
                lane,
                family,
                len,
                sol,
            });
        }
        let pool = order(candidates);
        let slots = self.opts.threads.saturating_sub(1).clamp(1, 3);
        let waves = pool.len().div_ceil(slots).max(1) as u32;
        let probe = (end.saturating_duration_since(Instant::now()) / (waves * 8))
            .min(Duration::from_millis(850));
        let cancel = Arc::new(AtomicBool::new(false));
        *self.attempt.lock().unwrap() = cancel.clone();
        let (tx, rx) = mpsc::channel();
        let mut waiting: Vec<Paused> = vec![];
        let (mut next, mut active, mut won) = (0, 0, false);
        loop {
            while !won && !self.stopped() && Instant::now() < end && active < slots {
                if let Some(c) = pool.get(next) {
                    next += 1;
                    eprintln!("hpfn-v4: start={} lane={} order={next}", c.id, c.lane);
                    self.start_probe(c, end, probe, cancel.clone(), tx.clone());
                } else if active == 0 && !waiting.is_empty() {
                    // Start finalists together after all probes have reported.
                    waiting.sort_by(|a, b| b.score.total_cmp(&a.score).then(b.id.cmp(&a.id)));
                    for _ in 0..slots {
                        let Some(p) = waiting.pop() else {
                            break;
                        };
                        if p.resume.send(()).is_ok() {
                            active += 1;
                            eprintln!("hpfn-v4: resume={} score={}", p.id, p.score);
                        }
                    }
                    break;
                } else {
                    break;
                }
                active += 1;
            }
            if active == 0 {
                break;
            }
            let Ok(event) =
                rx.recv_timeout(self.drain_until.saturating_duration_since(Instant::now()))
            else {
                cancel.store(true, Ordering::Release);
                eprintln!("hpfn-v4: drain_timeout active={active}");
                break;
            };
            active -= 1;
            match event {
                Event::Probe(p) => waiting.push(p),
                Event::Done(id, None, _) => eprintln!("hpfn-v4: panic={id}"),
                Event::Done(id, Some(r), secs) => {
                    let lane = pool.iter().find(|c| c.id == id).unwrap().lane;
                    if let Some(c) = &self.opts.captures {
                        c.record(
                            format!("multi_{id}_n{target}_lane{lane}_end"),
                            &r.solution,
                            Some(secs),
                        );
                    }
                    let mut accepted = false;
                    if r.reached && !won {
                        let inst = self.inst.clone();
                        if let Some(Ok(candidate)) =
                            before(self.drain_until, &self.live_lanes, move || {
                                checked(&inst, r.solution)
                            })
                            && candidate.0 == target
                            && best.offer("multi", candidate)
                        {
                            accepted = true;
                            won = true;
                            cancel.store(true, Ordering::Release);
                            self.opts.publish("multi", target);
                        }
                    }
                    let reason = if !r.reached && won {
                        "sibling_cancelled"
                    } else if r.reached && !accepted && !won {
                        "validation_failed"
                    } else {
                        r.termination_reason
                    };
                    eprintln!(
                        "hpfn-debug: multi round={id} lane={lane} len={} reached={} steps_ok={} steps_failed={} sweeps={} secs={secs} accepted={accepted} n={} termination_reason={reason} sweeps_per_s={:.2}",
                        r.len,
                        r.reached,
                        r.steps_ok,
                        r.steps_failed,
                        r.sweeps,
                        best.0.lock().unwrap().n,
                        r.sweeps as f64 / secs.max(1e-9)
                    );
                }
            }
        }
        // Dropping the remaining senders releases every parked worker.
        drop(waiting);
        (next, won)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shorter_split_remainder_beats_first_box_and_preserves_diversity() {
        let pool = [
            6119.71, 6114.32, 6093.07, 6086.88, 6119.71, 6112.36, 6093.07, 6084.91,
        ]
        .into_iter()
        .enumerate()
        .map(|(id, len)| Candidate {
            id,
            len,
            lane: 0,
            sol: Solution::default(),
            family: if id % 4 < 2 { vec![3] } else { vec![1, 2] },
        })
        .collect();
        let ids: Vec<_> = order(pool).iter().map(|p| p.id).collect();
        assert_eq!(&ids[..3], &[7, 5, 3]);
    }
}
