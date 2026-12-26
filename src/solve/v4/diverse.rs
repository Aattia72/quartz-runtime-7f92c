//! Diversify exact-count multisets before spending the eight online slots.
use super::*;
use std::collections::BTreeSet;

const BEAM: usize = 32;
type Layout = (&'static str, Vec<usize>, Solution);

// Canonicalize by count, not source: duplicate k values must not fill the beam.
// Store compact histograms so a long run of small cells stays cheap.
fn families(weights: &[(f64, usize)], target: usize, gap: f64, end: Instant) -> Vec<Vec<usize>> {
    let mut best = BTreeMap::<usize, usize>::new();
    for (i, &(w, k)) in weights.iter().enumerate() {
        if k > 0
            && k <= target
            && w.is_finite()
            && best.get(&k).is_none_or(|&old| w < weights[old].0)
        {
            best.insert(k, i);
        }
    }
    let kinds: Vec<_> = best.into_iter().collect();
    let Some(&(max_k, _)) = kinds.last() else {
        return vec![];
    };
    let mut pool = vec![];
    for &(k, i) in &kinds {
        if target % k == 0 {
            pool.push(vec![i; target / k]);
        }
    }
    let mut dp = vec![vec![]; target + 1];
    dp[0].push((0., vec![0usize; kinds.len()]));
    for n in 1..=target {
        if Instant::now() >= end {
            return pool;
        }
        let mut next = vec![];
        for (j, &(k, i)) in kinds.iter().enumerate() {
            if k > n {
                break;
            }
            for (cost, h) in &dp[n - k] {
                let mut h = h.clone();
                h[j] += 1;
                next.push((cost + weights[i].0 + gap, h));
            }
        }
        next.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut seen = BTreeSet::new();
        dp[n] = next
            .into_iter()
            .filter(|(_, h)| seen.insert(h.clone()))
            .take(BEAM)
            .collect();
        if n >= max_k {
            dp[n - max_k] = vec![];
        }
    }
    for (_, h) in dp.pop().unwrap() {
        if h.iter().filter(|&&v| v > 0).count() < 2 {
            continue;
        }
        pool.push(
            kinds
                .iter()
                .zip(h)
                .flat_map(|(&(_, i), count)| std::iter::repeat_n(i, count))
                .collect(),
        );
    }
    pool
}

struct Choice {
    family: usize,
    uniform: bool,
    split: bool,
    len: f64,
    layout: Layout,
}

pub(super) fn generate(
    cells: &Cells,
    inst: &Instance,
    target: usize,
    base: &[usize],
    limit: f64,
    end: Instant,
) -> Vec<Layout> {
    let gap = inst.gap + 0.011;
    let mut options = vec![];
    // Bound planning time even on large inputs. Try every primary sequence
    // before spending time on alternative orientations.
    let cutoff = Instant::now()
        + (end.saturating_duration_since(Instant::now()) / 8).min(Duration::from_secs(1));
    let plans = families(&cells.weights, target, gap, cutoff);
    'generate: for split in [true, false] {
        for (family, seq) in plans.iter().enumerate() {
            let uniform = seq.first() == seq.last();
            let ids = orient(seq.clone(), &cells.weights, split);
            for kind in ["boxed", "pitched"] {
                if Instant::now() >= cutoff {
                    break 'generate;
                }
                let sol = if kind == "boxed" {
                    tile_spaced(inst, &cells.solutions, &ids, gap, 0.001)
                } else {
                    if ids == base {
                        continue;
                    }
                    pitch::tile_pitched(inst, &cells.solutions, &ids, &cells.pitches)
                };
                let len = extent(inst, &sol).1;
                if len.is_finite() && (len - inst.l) / len <= limit {
                    options.push(Choice {
                        family,
                        uniform,
                        split,
                        len,
                        layout: (kind, ids.clone(), sol),
                    });
                }
            }
        }
    }
    options.sort_by(|a, b| a.len.total_cmp(&b.len));
    let mut picked = vec![];
    let mut represented = BTreeSet::new();
    // Two alternating repetitions, three distinct mixes, two changed
    // orientations/remainder positions, then shortest available. Reclaim
    // unused quotas for unseen families before adding near duplicates.
    for (phase, quota) in [(0, 2), (1, 3), (2, 2), (3, 1), (4, K), (5, K)] {
        let mut added = 0;
        for (idx, c) in options.iter().enumerate() {
            if picked.len() == K || added == quota {
                break;
            }
            let unseen = !represented.contains(&c.family);
            let keep = match phase {
                0 => c.uniform && c.split && c.layout.0 == "boxed" && unseen,
                1 => !c.uniform && unseen,
                2 => {
                    !c.split
                        && !c.uniform
                        && !picked
                            .iter()
                            .any(|&j: &usize| options[j].layout.1 == c.layout.1)
                }
                4 => unseen,
                _ => true,
            };
            if keep && !picked.contains(&idx) {
                picked.push(idx);
                represented.insert(c.family);
                added += 1;
            }
        }
    }
    options
        .into_iter()
        .enumerate()
        .filter_map(|(i, c)| picked.contains(&i).then_some(c.layout))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_and_diverse_across_counts() {
        let w = [(11., 1), (21., 2), (20., 2), (28., 3), (37., 4)];
        for n in 1..=64 {
            let plans = families(&w, n, 1., Instant::now() + Duration::from_secs(2));
            let mut unique = BTreeSet::new();
            for seq in &plans {
                assert!(!seq.contains(&1));
                assert_eq!(seq.iter().map(|&i| w[i].1).sum::<usize>(), n);
                assert!(unique.insert(seq));
            }
            for k in 1..=4 {
                if n % k == 0 {
                    assert!(plans.iter().any(|seq| seq.iter().all(|&i| w[i].1 == k)));
                }
            }
        }
    }

    // Optional regression with archived cells. The manifest lists the original
    // unrotated cells in capture order, never the expected winning sequence.
    #[test]
    #[ignore = "requires local HPFN_POOL_MANIFEST with archived cells"]
    fn captured_pool() {
        let manifest =
            std::fs::read_to_string(std::env::var("HPFN_POOL_MANIFEST").unwrap()).unwrap();
        let (input, target, paths): (String, usize, Vec<(usize, String)>) =
            serde_json::from_str(&manifest).unwrap();
        let inst = crate::io::parse_instance(&std::fs::read_to_string(input).unwrap()).unwrap();
        let mut cells = Cells::default();
        for (k, path) in paths {
            let sol = crate::squeeze::read_layout(&inst, &std::fs::read_to_string(path).unwrap())
                .unwrap();
            cells.add(&inst, k, sol);
        }
        let end = Instant::now() + Duration::from_secs(60);
        cells.prepare_pitch(&inst, end).unwrap();
        let base = pitch::exact_plan(&cells.variants, &cells.pitches, target).unwrap();
        let pool = generate(&cells, &inst, target, &base, 0.02, end);
        assert!(!pool.is_empty() && pool.len() <= K);
        let opts = Options {
            threads: 4,
            v4: V4::MultiDiverse,
            ..Default::default()
        };
        let search = Search {
            inst: Arc::new(inst),
            opts: &opts,
            cells: Arc::new(cells),
            engine: |_, _| unreachable!(),
            live_lanes: LiveLanes::default(),
            cancel: Arc::new(AtomicBool::new(false)),
            attempt: Arc::new(Mutex::new(Arc::new(AtomicBool::new(false)))),
            stop: end,
            reach_end: None,
            drain_until: end + Duration::from_secs(1),
        };
        let best = BestStore::new(Instant::now(), target - 1, Solution::default());
        let (_, won) = search.select_layouts(&best, target, pool, end);
        assert!(won);
        assert_eq!(best.0.lock().unwrap().n, target);
    }
}
