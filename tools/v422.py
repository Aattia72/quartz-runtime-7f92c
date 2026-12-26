"""Frozen evaluation cohorts and per-input paired WA for V4.2.2."""
import hashlib
from statistics import mean

from v31c import SETS
import v421

SUITES = ("v422-smoke", "v422-full", "v422-generalization")


def sample():
    # Fixed order, independent of solver outcomes and of the commit under test.
    def key(n):
        return hashlib.sha256(f"hpfn-v422-eval-1/{n}".encode()).digest()
    return sorted(set(range(1000)) - set(SETS) - set(v421.SETS), key=key)[:24]


def cohort(n):
    if n in v421.SETS:
        return "development"
    return "other_historical" if n in SETS else "outside_12"


def report(rows, modes):
    # One vote per input after averaging repeats. No picking the best run.
    complete = [r for r in rows if "delta_n" in r]
    per_input = []
    for file in sorted({r["file"] for r in complete}):
        group = [r for r in complete if r["file"] == file]
        for mode in modes:
            rs = [r for r in group if r["mode"] == mode]
            per_input.append(dict(file=file, cohort=cohort(int(file[4:10])), mode=mode,
                                  repeats=len(rs), wa_m2=mean(r["wa_m2"] for r in rs),
                                  saved_m2=mean(r["paired_saved_m2"] for r in rs),
                                  direct_m2=mean(r["direct_saved_m2"] for r in rs),
                                  elapsed_s=mean(r["elapsed_s"] for r in rs)))
    summary = {}
    for cohort_name in ["all"] + sorted({r["cohort"] for r in per_input}):
        selected = [r for r in per_input if cohort_name == "all" or r["cohort"] == cohort_name]
        by_mode = {}
        for mode in modes:
            rs = [r for r in selected if r["mode"] == mode]
            if not rs:
                continue
            savings = [r["saved_m2"] for r in rs]
            by_mode[mode] = dict(inputs=len(rs), mean_wa_m2=round(mean(r["wa_m2"] for r in rs), 8),
                                 total_wa_m2=round(sum(r["wa_m2"] for r in rs), 8),
                                 saved_m2=round(sum(savings), 8),
                                 saved_excluding_best_input_m2=round(sum(savings)-max(savings), 8),
                                 wins=sum(x > 0 for x in savings), losses=sum(x < 0 for x in savings))
        summary[cohort_name] = by_mode
    return per_input, summary
