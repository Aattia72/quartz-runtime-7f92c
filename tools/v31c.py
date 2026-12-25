"""V3.1C paired solves and V3.2B replay on a frozen N+1 layout."""
import hashlib
import itertools
import json
import os
import platform
import re
import statistics
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import bench_periodic as bench

SETS = [0, 29, 81, 173, 174, 238, 643, 700, 767, 781, 808, 912]
BUDGETS = {"extended": 45, "cell_double": 12, "middle": 20}
# First three VARIANTS from solve.rs (relaxation, rotation scale).
LANES = [(1.9, 1), (1.8, .3), (1.8, 1)]
BINARY = Path("bin/hpfn").resolve()
TRAIN = Path("data/train").resolve()
ROOT = Path("parts").resolve()


def save(path, obj):
    path.write_text(json.dumps(obj, indent=2, allow_nan=False))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def plan(suite):
    if suite not in ("smoke", "full"):
        sys.exit("Choose smoke or full")
    jobs = []
    orders = list(itertools.permutations(BUDGETS))
    for idx, number in enumerate([767] if suite == "smoke" else SETS):
        path = TRAIN / f"set_{number:06}.json"
        data = json.loads(path.read_text())
        if (set(data) != {"L", "W", "pieces"} or (data["L"], data["W"]) != (6000, 1500)
                or any(set(t) - {"id", "quantity", "vertices", "radius"} for t in data["pieces"])
                or not 0 < bench.set_area(data) < float("inf")):
            sys.exit(f"Unsupported input: {path}")
        for h in range(1, 2 if suite == "smoke" else 6):
            jobs.append(dict(file=path.name, sha256=digest(path), repeat=h,
                             modes=orders[(idx+h-1) % len(orders)]))
    save(Path("plan.json"), dict(suite=suite, commit=os.getenv("GITHUB_SHA"),
         binary=digest(BINARY), budgets=BUDGETS, cell=150, double_secs=30,
         deadline=290, replay_lanes=LANES, jobs=jobs))
    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a") as f:
            print("matrix=" + json.dumps({"shard": list(range(len(jobs)))}), file=f)
    print(f"{len(jobs)} paired jobs, {3*len(jobs)} solves, up to {9*len(jobs)} replay lanes")


def graph(path, layout):
    data = subprocess.check_output([BINARY, "contacts", path, layout], timeout=60)
    layout.with_suffix(".contacts.json").write_bytes(data)
    return len(json.loads(data)["edges"])


def replay_lane(path, warm, out, seconds, lane, target):
    relax, rot = LANES[lane]
    result = out / f"budget{seconds}_lane{lane}.json"
    cmd = [BINARY, "squeeze", path, warm, "-o", result, "--target-len", "6000",
           "--secs", str(seconds), "--max-sweeps", "3000", "--step", "0.25",
           "--min-step", "0.02", "--gap-margin", "0.002", "--relax", str(relax),
           "--rot-scale", str(rot)]
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=seconds+60)
    result.with_suffix(".log").write_text(proc.stdout + proc.stderr)
    # hpfn squeeze returns 1 for a layout still crossing the right edge.
    if proc.returncode not in (0, 1) or not proc.stdout.startswith("squeeze: ") or not result.exists():
        raise RuntimeError(f"Bad replay {result}: {proc.stderr}")
    fields = dict(re.findall(r"(\w+)=(\S+)", proc.stdout.splitlines()[0]))
    validator = subprocess.run([BINARY, "validate", path, result, "--mode", "strict", "--json"],
                               capture_output=True, text=True, timeout=60)
    v = json.loads(validator.stdout)
    save(result.with_suffix(".validation.json"), v)
    if (validator.returncode != proc.returncode or v["n_total"] != target
            or any(reason != "out_of_sheet" for reasons in v["violations"].values() for reason in reasons)):
        raise RuntimeError(f"Unexpected replay validation: {result}")
    return dict(budget=seconds, lane=lane, seconds=float(fields["secs"]),
                start_mm=float(fields["start_len"]), end_mm=float(fields["len"]),
                steps_ok=int(fields["steps_ok"]), steps_failed=int(fields["steps_failed"]),
                reached=fields["reached"] == "true", valid=v["ne"] == 0 and v["n_valid"] == target)


def replay(path, warm, out, threads, budgets):
    out.mkdir(exist_ok=False)
    target = int(re.search(r"_n(\d+)_warm", warm.stem)[1])
    identity = digest(warm)
    rows = []
    lanes = min(threads-1, len(LANES))
    with ThreadPoolExecutor(max_workers=lanes) as pool:
        for secs in budgets:
            jobs = [pool.submit(replay_lane, path, warm, out, secs, i, target) for i in range(lanes)]
            for job in jobs:
                rows.append(dict(warm_sha256=identity, target=target, **job.result()))
    save(out / "replay.json", rows)
    return rows


def run(config, index):
    group = config["jobs"][index]
    path = TRAIN / group["file"]
    if digest(path) != group["sha256"] or digest(BINARY) != config["binary"]:
        sys.exit("Input or binary mismatch")
    threads = min(4, len(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else os.cpu_count())
    if threads < 2:
        sys.exit("Need at least two CPUs")
    root = ROOT / str(index)
    root.mkdir(parents=True, exist_ok=False)
    cpu = Path("/proc/cpuinfo")
    save(root / "runner.json", dict(threads=threads, cpu=cpu.read_text().split("\n\n")[0]
         if cpu.exists() else platform.machine(), platform=platform.platform()))
    rows = []
    for mode in group["modes"]:
        cap = root / mode / "capture"
        opts = ["--deadline", str(config["deadline"]), "--threads", str(threads), "--lane-workers", "1",
                "--strategy", "ab", "--pitch", "true", "--race-secs", "0",
                "--cell-budget", str(config["cell"]), "--double", "2",
                "--double-secs", str(config["double_secs"]), "--squeeze-max", "0.02",
                "--squeeze-secs", str(config["budgets"][mode]), "--capture-dir", str(cap)]
        # bench.run_case disables periodic search for the extended engine.
        row = bench.run_case(BINARY, path, "extended", opts, root / mode, group["repeat"], config["deadline"])
        row.update(mode=mode, shard=index, threads=threads)
        rows.append(row)
        save(root / "runs.json", rows)
        print(index, mode, row["status"], row["n_valid"], row["wa_m2"], flush=True)
    if any(a["status"] != "ok" for a in rows):
        sys.exit("At least one production solve failed")
    snapshots, events, candidates = [], [], []
    for mode in group["modes"]:
        cap = root / mode / "capture"
        info = json.loads((cap / "index.json").read_text())
        log = next((root / mode / "extended").rglob("*.log")).read_text()
        for line in log.splitlines():
            if line.startswith("hpfn-debug: squeeze "):
                events.append(dict(mode=mode, **dict(re.findall(r"(\w+)=(\S+)", line))))
        if not any(key.startswith("cell_") for key in info):
            raise ValueError(f"No cells captured in {mode}")
        for event in events:
            if event["mode"] != mode or not event.get("lanes"):
                continue
            label = f"round_{event['round']}_n{event['target']}"
            if label + "_warm" not in info or any(
                    f"{label}_lane{i}_end" not in info for i in range(int(event["lanes"]))):
                raise ValueError(f"Incomplete capture: {mode}/{label}")
        for key, meta in info.items():
            layout = cap / (key + ".json")
            contacts = graph(path, layout) if key.startswith("round_") else None
            snapshots.append(dict(mode=mode, key=key, contacts=contacts, **meta))
            if key.endswith("_warm") and meta["length_mm"] > 6000:
                attempted = any(k.startswith(key[:-4]+"lane") for k in info)
                # Fixed source priority, independent of final WA or squeeze success.
                candidates.append((not attempted, list(BUDGETS).index(mode), key, mode, layout))
        final = next((root / mode / "extended").rglob(path.name))
        graph(path, final)
    save(root / "snapshots.json", snapshots)
    save(root / "events.json", events)
    report = {"source": None, "replays": []}
    if candidates:
        skipped, _, key, mode, warm = min(candidates)
        budgets = list(config["budgets"].values())
        shift = index % len(budgets)
        report.update(source=mode, key=key, skipped=skipped, sha256=digest(warm),
                      replays=replay(path, warm, root / "replay", threads, budgets[shift:]+budgets[:shift]))
    save(root / "report.json", report)


def merge(config):
    out = Path("combined")
    out.mkdir(exist_ok=True)
    save(out / "plan.json", config)
    rows, snapshots, events, replays, sources, errors = [], [], [], [], [], []
    for index, group in enumerate(config["jobs"]):
        root = ROOT / str(index)
        identity = dict(file=group["file"], repeat=group["repeat"], shard=index)
        try:
            runs = json.loads((root / "runs.json").read_text())
            if [a["mode"] for a in runs] != list(group["modes"]) or any(
                    any(a[k] != v for k, v in identity.items()) or a["status"] != "ok" for a in runs):
                raise ValueError("missing, mismatched or failed solve")
            rows.extend(runs)
            report = json.loads((root / "report.json").read_text())
            shots = json.loads((root / "snapshots.json").read_text())
            snapshots.extend(dict(**identity, **a) for a in shots)
            events.extend(dict(**identity, **a) for a in json.loads((root / "events.json").read_text()))
            runner = json.loads((root / "runner.json").read_text())
            lane_rows = report.pop("replays")
            if report["source"]:
                warm = root / report["source"] / "capture" / (report["key"] + ".json")
                expected = {(b, i) for b in config["budgets"].values() for i in range(runner["threads"]-1)}
                if (digest(warm) != report["sha256"] or len(lane_rows) != len(expected)
                        or {(a["budget"], a["lane"]) for a in lane_rows} != expected
                        or any(a["warm_sha256"] != report["sha256"] for a in lane_rows)):
                    raise ValueError("missing or unpaired replay")
            elif lane_rows or any(a["key"].endswith("_warm") and a["length_mm"] > 6000 for a in shots):
                raise ValueError("missing replay source")
            sources.append(dict(**identity, **runner, **report))
            replays.extend(dict(**identity, **a) for a in lane_rows)
        except (OSError, ValueError, KeyError, TypeError) as e:
            errors.append(f"shard {index}: {e}")
    if not replays:
        errors.append("No replayable warm layout in this suite")
    coverage = dict(expected=len(config["jobs"])*3, valid=len(rows), shards=len(sources),
                    replay_inputs=sum(bool(a["source"]) for a in sources), replay_lanes=len(replays),
                    snapshots=len(snapshots), errors=errors)
    save(out / "coverage.json", coverage)
    print(coverage)
    for name, data in [("runs", rows), ("snapshots", snapshots), ("squeeze", events),
                       ("replay", replays), ("sources", sources)]:
        if data:
            bench.write_csv(out / (name+".csv"), data, sorted(set().union(*(a.keys() for a in data))))
    if errors:
        sys.exit("Incomplete suite, see coverage.json")
    bench.compare(out, rows, list(BUDGETS), len(config["jobs"]))
    stats = []
    for name in sorted({a["file"] for a in rows}):
        for mode in BUDGETS:
            values = [a["wa_m2"] for a in rows if a["file"] == name and a["mode"] == mode]
            stats.append(dict(file=name, mode=mode, count=len(values), mean=statistics.mean(values),
                              sd=statistics.stdev(values) if len(values)>1 else None,
                              best=min(values), worst=max(values)))
    bench.write_csv(out / "wa_by_input.csv", stats, list(stats[0]))
    pairs = []
    for source in sources:
        if not source["source"]:
            continue
        for secs in sorted(config["budgets"].values()):
            lanes = [a for a in replays if a["shard"] == source["shard"] and a["budget"] == secs]
            pairs.append(dict(file=source["file"], repeat=source["repeat"], shard=source["shard"],
                              source=source["source"], skipped=source["skipped"], budget=secs,
                              target=lanes[0]["target"], start_mm=lanes[0]["start_mm"],
                              best_mm=min(a["end_mm"] for a in lanes), valid=any(a["valid"] for a in lanes)))
    bench.write_csv(out / "replay_by_budget.csv", pairs, list(pairs[0]))
    changes = []
    for source in sources:
        if not source["source"]:
            continue
        sub = {a["budget"]: a for a in pairs if a["shard"] == source["shard"]}
        for short, long in itertools.combinations(sorted(sub), 2):
            a, b = sub[short], sub[long]
            outcome = "tie" if a["valid"] == b["valid"] else ("win" if b["valid"] else "loss")
            changes.append(dict(file=a["file"], repeat=a["repeat"], shard=a["shard"],
                                source=a["source"], skipped=a["skipped"], target=a["target"],
                                short_s=short, long_s=long, longer_outcome=outcome,
                                short_valid=a["valid"], long_valid=b["valid"],
                                length_saved_mm=round(a["best_mm"]-b["best_mm"], 3)))
    bench.write_csv(out / "replay_pairs.csv", changes, list(changes[0]))
    if "GITHUB_STEP_SUMMARY" in os.environ:
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as f:
            print("| Mode | Solves | Total WA (m²) | Mean time (s) |\n|---|---:|---:|---:|", file=f)
            for mode, v in json.loads((out / "summary.json").read_text())["modes"].items():
                print(f"| {mode} | {v['valid']} | {v['total_wa_m2']:.5f} | {v['mean_elapsed_s']:.2f} |", file=f)
            print("\nReplay results on identical layouts (includes over-threshold probes)\n", file=f)
            for secs in sorted(config["budgets"].values()):
                sub = [a for a in pairs if a["budget"] == secs]
                print(f"- {secs}s: {sum(a['valid'] for a in sub)}/{len(sub)} strictly valid", file=f)


if __name__ == "__main__":
    if sys.argv[1] == "plan":
        plan(sys.argv[2])
    elif sys.argv[1] == "run":
        run(json.loads(Path("plan.json").read_text()), int(sys.argv[2]))
    elif sys.argv[1] == "merge":
        merge(json.loads(Path("plan.json").read_text()))
    else:
        sys.exit("Use plan smoke|full, run INDEX, or merge")
