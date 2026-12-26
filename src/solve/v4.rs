//! Optional post-Extended search. Never borrow time from the original squeeze.
use super::*;
mod diverse;
mod select;

const K: usize = 8;
const GATE: f64 = 0.03;

// Beam of distinct multisets for each exact count. Prefer fewer seams, then
// shorter boxed span. Canonical order collapses equivalent permutations.
fn plans(weights: &[(f64, usize)], target: usize, end: Instant) -> Vec<Vec<usize>> {
    let mut dp = vec![Vec::<(f64, Vec<usize>)>::new(); target + 1];
    let window = weights.iter().map(|&(_, k)| k).max().unwrap_or(0);
    dp[0].push((0., vec![]));
    for n in 1..=target {
        if Instant::now() >= end {
            return vec![];
        }
        let mut next = vec![];
        for (i, &(width, k)) in weights.iter().enumerate() {
            if k == 0 || k > n {
                continue;
            }
            for (len, seq) in &dp[n - k] {
                let mut seq = seq.clone();
                seq.insert(seq.partition_point(|&j| j < i), i);
                next.push((len + width, seq));
            }
        }
        // Older counts cannot contribute again. Avoid retaining quadratic
        // storage when a sheet holds thousands of small sets.
        if window > 0 && n >= window {
            dp[n - window].clear();
        }
        next.sort_by(|(a, x), (b, y)| x.len().cmp(&y.len()).then(a.total_cmp(b)).then(x.cmp(y)));
        // Reserve a slot for the shortest span even with many seams.
        if next.len() > K {
            let shortest = next
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0))
                .unwrap()
                .0;
            if shortest >= K {
                next.swap(K - 1, shortest);
            }
        }
        for pair in next {
            if !dp[n].iter().any(|(_, s)| *s == pair.1) {
                dp[n].push(pair);
            }
            if dp[n].len() == K {
                break;
            }
        }
    }
    dp.pop().unwrap().into_iter().map(|(_, s)| s).collect()
}

fn orient(mut seq: Vec<usize>, weights: &[(f64, usize)], split: bool) -> Vec<usize> {
    seq.sort_by_key(|&i| std::cmp::Reverse(weights[i].1));
    let run = seq.iter().take_while(|&&i| i == seq[0]).count();
    if split && run >= 2 && run < seq.len() {
        let last = seq.pop().unwrap();
        // Place the smallest remainder between pairs of large cells.
        seq.insert((2 * run.div_ceil(4)).min(seq.len()), last);
    }
    for (pos, i) in seq.iter_mut().enumerate() {
        if (pos % 2 == 0) == split {
            *i += weights.len();
        }
    }
    seq
}

fn alternatives(
    cells: &Cells,
    inst: &Instance,
    target: usize,
    base: &[usize],
    limit: f64,
    end: Instant,
) -> Vec<(&'static str, Vec<usize>, Solution)> {
    let weights = &cells.weights;
    let mut pool = plans(weights, target, end);
    let mut original: Vec<_> = base.iter().map(|i| i % weights.len()).collect();
    original.sort_unstable();
    pool.sort_by_key(|seq| *seq == original);
    let mut out = vec![];
    // Preserve room for both boxed and interlocking layouts.
    for split in [true, false] {
        for seq in &pool {
            let ids = orient(seq.clone(), weights, split);
            for kind in ["boxed", "pitched"] {
                if Instant::now() >= end || out.len() >= K {
                    return out;
                }
                if kind == "pitched" && ids == base {
                    continue;
                }
                let sol = if kind == "boxed" {
                    tile_spaced(inst, &cells.solutions, &ids, inst.gap + 0.011, 0.001)
                } else {
                    pitch::tile_pitched(inst, &cells.solutions, &ids, &cells.pitches)
                };
                let len = extent(inst, &sol).1;
                if (len - inst.l) / len <= limit {
                    out.push((kind, ids.clone(), sol));
                }
            }
        }
    }
    out
}

impl Search<'_> {
    pub(super) fn supplement(&self, best: &BestStore) {
        let before = best.0.lock().unwrap().n;
        let target = before + 1;
        let end = self.stop.min(Instant::now() + Duration::from_secs(45));
        let mut attempted = 0;
        let mut generated = 0;
        let mut winner = "none";
        let mode = self.opts.v4;
        let cells = &self.cells;
        if !self.stopped()
            && target <= self.inst.n_max().min(PLAN_CAP)
            && !cells.pitches.is_empty()
            && !cells.weights.is_empty()
            && let Some(seq) = pitch::exact_plan(&cells.variants, &cells.pitches, target)
        {
            let warm = pitch::tile_pitched(&self.inst, &cells.solutions, &seq, &cells.pitches);
            let len = extent(&self.inst, &warm).1;
            let ratio = (len - self.inst.l) / len;
            let diverse = matches!(mode, V4::MultiDiverse | V4::CombinedDiverse);
            let gate = matches!(
                mode,
                V4::Gate | V4::Combined | V4::CombinedSelect | V4::CombinedDiverse
            );
            let limit = if gate { GATE } else { self.opts.squeeze_max };
            eprintln!(
                "hpfn-v4: target={target} ratio={ratio} remaining_s={} base={seq:?}",
                end.saturating_duration_since(Instant::now()).as_secs_f64()
            );
            if (diverse || matches!(mode, V4::Multi | V4::MultiSelect | V4::CombinedSelect))
                && let Some(c) = &self.opts.captures
            {
                c.record(format!("control_n{target}_warm"), &warm, None);
            }
            if gate && ratio > self.opts.squeeze_max && ratio <= GATE && Instant::now() < end {
                generated += 1;
                attempted += 1;
                if let Some(c) = &self.opts.captures {
                    c.record(format!("gate_n{target}_warm"), &warm, None);
                }
                if self.try_layout(
                    best,
                    warm,
                    target,
                    end,
                    "gate",
                    0,
                    &format!("gate_n{target}"),
                ) {
                    winner = "gate";
                }
            }
            if winner == "none"
                && (diverse
                    || matches!(
                        mode,
                        V4::Multi | V4::Combined | V4::MultiSelect | V4::CombinedSelect
                    ))
                && !self.stopped()
                && Instant::now() < end
            {
                let pool = if diverse {
                    diverse::generate(cells, &self.inst, target, &seq, limit, end)
                } else {
                    alternatives(cells, &self.inst, target, &seq, limit, end)
                };
                generated += pool.len();
                if diverse || matches!(mode, V4::MultiSelect | V4::CombinedSelect) {
                    let (tries, won) = self.select_layouts(best, target, pool, end);
                    attempted += tries;
                    if won {
                        winner = "multi";
                    }
                } else {
                    for (i, (kind, ids, sol)) in pool.into_iter().enumerate() {
                        let prefix = format!("multi_{i}_n{target}");
                        if let Some(c) = &self.opts.captures {
                            c.record(format!("{prefix}_warm"), &sol, None);
                        }
                        eprintln!(
                            "hpfn-v4: candidate={i} kind={kind} len={} ids={ids:?}",
                            extent(&self.inst, &sol).1
                        );
                        if winner != "none" || self.stopped() || Instant::now() >= end {
                            continue;
                        }
                        attempted += 1;
                        // Give a promising layout enough time to finish. A jam
                        // returns immediately at min_step, freeing the next try.
                        if self.try_layout(best, sol, target, end, "multi", i, &prefix) {
                            winner = "multi";
                        }
                    }
                }
            }
        }
        let after = best.0.lock().unwrap().n;
        eprintln!(
            "hpfn-v4: before={before} after={after} generated={generated} attempted={attempted} winner={winner}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diversified_exact_counts() {
        let weights = [(224., 1), (450., 2), (900., 4)];
        let pool = plans(&weights, 27, Instant::now() + Duration::from_secs(1));
        assert_eq!(pool.len(), K);
        assert_eq!(
            orient(pool[0].clone(), &weights, true),
            [5, 2, 5, 2, 3, 2, 5, 1]
        );
        for seq in pool {
            assert_eq!(seq.iter().map(|&i| weights[i].1).sum::<usize>(), 27);
        }
        assert!(plans(&weights[1..], 3, Instant::now() + Duration::from_secs(1)).is_empty());
    }
}
