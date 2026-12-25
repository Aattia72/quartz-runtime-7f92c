"""Offline checks for the expanded V4.0.1 + V4.2.1 smoke suite."""
from concurrent.futures import ThreadPoolExecutor
import json
import math
import re

from v31c import save

RETRIES = (0, 1, 2, 5)
TOL_MM = 1e-6
SETS = [238, 643, 767, 781, 808]
LANES = (0, 1)
LIMIT = 100000


def distance(reference, result):
    """Maximum point displacement in mm. Preserve piece and vertex order."""
    left, right = [json.loads(p.read_text())["placements"] for p in (reference, result)]
    worst = 0.
    for a, b in zip(left, right, strict=True):
        if any(a[k] != b[k] for k in ("set_id", "piece_id")):
            raise ValueError("replay placement order changed")
        for x, y in zip(a.get("vertices", [a.get("center")]),
                        b.get("vertices", [b.get("center")]), strict=True):
            worst = max(worst, math.dist(x, y))
    return worst


def audit_one(path, root, source, exact, frozen):
    mode, warm, t = source
    lane, sweeps = int(t["lane"]), int(t["sweeps"])
    end = warm.with_name(warm.name.replace("_warm.", f"_lane{lane}_end."))
    kind = "poses" if exact else "vertices"
    if exact:
        warm = warm.parent/"poses"/warm.name
    attempts = []
    for extra in RETRIES:
        out = root/f"replay_{kind}_{extra}.json"
        info = frozen(path, warm, out, lane, sweeps+extra, exact=exact)
        error = distance(end, out)
        used = int(info["sweeps"])
        if info["reason"] == "time_limit":
            status = "time_guard"
        elif info["validation_failed"]:
            status = "validation_failed"
        elif info["reached"] == t["reached"] and error <= TOL_MM and abs(used-sweeps) <= 5:
            status = "exact_match" if used == sweeps else "near_match"
        else:
            status = "trajectory_diverged"
        attempts.append(dict(status=status, format=kind, source=mode, extra=extra,
                             source_sweeps=sweeps, delta_sweeps=used-sweeps, max_error_mm=error,
                             source_len=t["len"], source_reason=t["termination_reason"], **info))
        if status != "trajectory_diverged" or used < sweeps+extra:
            break
    for row in attempts:
        row["final"] = row is attempts[-1]
    return attempts


def controls(root, traces):
    # Cover both pools independently. IDs may have different meanings across solves.
    tasks, candidates = [], []
    for mode in ("multi", "combined"):
        cap = root/mode/"capture"/"poses"
        trace = traces[mode]
        if re.search(r"hpfn-v4: (panic|drain_timeout)", trace):
            raise ValueError(f"incomplete probe in {mode}")
        ids = re.findall(r"hpfn-v4: candidate=(\d+) kind=(\w+) len=(\S+) lane=(\d+) family=(\[.*?\]) ids=(\[.*?\])", trace)
        warms = sorted(cap.glob("multi_*_warm.json"))
        if len(warms) != len(ids) or len(ids) > 8:
            raise ValueError(f"inconsistent candidate capture in {mode}")
        if not ids:
            continue
        base, = cap.glob("control_*_warm.json")
        starts = dict(re.findall(r"hpfn-v4: start=(\d+) lane=\d+ order=(\d+)", trace))
        probes = {i: (length, score) for i, length, score in re.findall(
            r"hpfn-v4: probe=(\d+) lane=\d+ len=(\S+) ticks=\d+ score=(\S+)", trace)}
        resumed = set(re.findall(r"hpfn-v4: resume=(\d+)", trace))
        won = set(re.findall(r"hpfn-debug: multi round=(\d+) lane=\d+ .*? accepted=true", trace))
        for j, (i, kind, length, lane, family, seq) in enumerate(ids):
            if int(i) != j or warms[j].name != base.name.replace("control_", f"multi_{i}_"):
                raise ValueError("candidate ID or target mismatch")
            probe, score = probes.get(i, ("", ""))
            candidates.append(dict(mode=mode, candidate=i, kind=kind, start_mm=length,
                                   lane=lane, family=family, sequence=seq, order=starts.get(i, ""),
                                   probe_mm=probe, score=score, resumed=i in resumed, won=i in won))
        for j, warm in enumerate([base]+warms):
            for lane in LANES:
                tasks.append((mode, j-1, warm, lane))
    return tasks, candidates


def offline(path, root, traces, source, frozen):
    tasks, candidates = controls(root, traces)
    save(root/"candidates.json", candidates)

    def control(task):
        mode, cid, warm, lane = task
        out = root/f"control_{mode}_{cid}_lane{lane}.json"
        return dict(mode=mode, candidate=cid, **frozen(path, warm, out, lane, LIMIT, exact=True))

    # These processes start after all timed solves, so no solve competes with an audit.
    with ThreadPoolExecutor(max_workers=3) as pool:
        if source:
            trials = [pool.submit(audit_one, path, root, source, exact, frozen) for exact in (True, False)]
            audit = [r for f in trials for r in f.result()]
        else:
            audit = [dict(status="no_lane", format=kind, final=True) for kind in ("poses", "vertices")]
        save(root/"audit.json", audit)
        rows = list(pool.map(control, tasks))
        save(root/"controls.json", rows)
    if any(r.get("validation_failed") for r in rows+audit):
        raise ValueError("unexpected strict validation failure in offline check")


def summarize(summary, audits, candidates, rows, errors):
    summary["replay"] = {}
    for kind in ("poses", "vertices"):
        final = [a for a in audits if a["format"] == kind and a["final"]]
        summary["replay"][kind] = {k: sum(a["status"] == k for a in final) for k in
            ("exact_match", "near_match", "trajectory_diverged", "time_guard", "validation_failed", "no_lane")}
        if len(final) != summary["extended"]["pairs"]:
            errors.append(f"incomplete {kind} audit")
    expected = {(c["shard"], c["mode"], i, lane) for c in candidates
                for i in (-1, int(c["candidate"])) for lane in LANES}
    actual = {(r["shard"], r["mode"], r["candidate"], r["lane"]) for r in rows}
    if actual != expected or len(actual) != len(rows):
        errors.append("missing or duplicate controls")
    if any(r.get("validation_failed") for r in audits+rows):
        errors.append("offline validation failure")
    summary["selection"] = dict(generated=len(candidates), started=sum(bool(c["order"]) for c in candidates),
                                resumed=sum(c["resumed"] for c in candidates), won=sum(c["won"] for c in candidates),
                                controls=len(rows), time_guards=sum(r["reason"] == "time_limit" for r in rows))
