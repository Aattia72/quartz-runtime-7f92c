"""Plan, run and aggregate paired GitHub Actions experiments using the V3 validator."""
import hashlib
import json
import math
import os
import random
import re
import statistics
import sys
from pathlib import Path

import bench_periodic as bench

TRAIN = Path("data/train")
FOCUS = [29, 55, 58, 238, 700, 871, 878, 881, 884, 33]
# Cell seconds, seconds per doubling level, squeeze seconds, overrun / layout length.
BUDGETS = {
    "baseline": (70, 10, 12, .02),
    "extended": (150, 30, 45, .02),
    "cell": (150, 10, 12, .02),
    "double": (70, 30, 12, .02),
    "squeeze": (70, 10, 45, .02),
    "cell_double": (150, 30, 12, .02),
    "s225": (150, 30, 45, .0225),
    "s250": (150, 30, 45, .025),
    "s300": (150, 30, 45, .03),
    "cylinder": (70, 10, 12, .02),
}
PAIR = ["baseline", "extended"]
SUITES = {
    "smoke": PAIR + ["s225", "cylinder"],
    "v3": PAIR + ["cylinder"],
    "v3.1a": PAIR,
    "v3.1b": list(BUDGETS)[:6],
    "v3.2a": ["extended", "s225", "s250", "s300"],
    "all-v3": list(BUDGETS),
}


def save(path, data):
    path.write_text(json.dumps(data, indent=2, allow_nan=False))


def plan():
    suite, sample = os.environ["SUITE"], os.environ["SAMPLE"]
    seed = int(os.getenv("SAMPLE_SEED") or os.environ["GITHUB_RUN_ID"])
    rng = random.Random(seed)
    paths = sorted(TRAIN.glob("set_*.json"))
    if [p.name for p in paths] != [f"set_{i:06}.json" for i in range(1000)]:
        sys.exit("Commit all 1000 data/train/set_XXXXXX.json files before dispatch.")
    ids = {"focus10": FOCUS, "fixed25": sorted(int(p.stem[4:]) for p in Path("data/periodic25").glob("set_*.json")),
           "random25": rng.sample(range(1000), 25), "train1000": list(range(1000))}[sample]
    if suite == "smoke":
        ids = [29]
    if not ids:
        sys.exit("Empty dataset")
    hashes = {}
    groups = []
    for i in ids:
        p = paths[i]
        data = json.loads(p.read_bytes())
        if (set(data) != {"L", "W", "pieces"} or (data["L"], data["W"]) != (6000, 1500)
                or any(set(t) - {"id", "quantity", "vertices", "radius"} for t in data["pieces"])
                or not 0 < bench.set_area(data) < math.inf):
            sys.exit(f"Unsupported V3 input: {p}")
        hashes[p.name] = hashlib.sha256(p.read_bytes()).hexdigest()
        repeats = 5 if suite == "v3.1a" or (suite == "all-v3" and (len(ids) < 1000 or i in FOCUS)) else 1
        order = SUITES[suite].copy()
        rng.shuffle(order)
        for rep in range(1, repeats + 1):
            modes = order if rep == 1 else PAIR
            if rep > 1 and (rep % 2 == 0) == (order.index("baseline") < order.index("extended")):
                modes = PAIR[::-1]
            groups.append([p.name, rep, modes])
    # Keep each paired group on one runner. Balance by number of solves.
    rng.shuffle(groups)
    shards = [[] for _ in range(min(256, len(groups)))]
    loads = [0] * len(shards)
    for group in sorted(groups, key=lambda g: -len(g[2])):
        j = loads.index(min(loads))
        shards[j].append(group)
        loads[j] += len(group[2])
    if max(loads) > 45:
        sys.exit("Shard exceeds 45 solves, split the suite")
    save(Path("plan.json"), dict(suite=suite, sample=sample, seed=seed, inputs=hashes,
         commit=os.environ["GITHUB_SHA"], budgets=BUDGETS, shards=shards))
    with open(os.environ["GITHUB_OUTPUT"], "a") as out:
        print("matrix=" + json.dumps({"shard": list(range(len(shards)))}), file=out)
    print(f"Seed {seed}, {len(ids)} inputs, {sum(loads)} solves, {len(shards)} shards, max {max(loads)} solves/job")


def run(config, index):
    root = Path("results-ci").resolve() / str(index)
    root.mkdir(parents=True, exist_ok=True)
    threads = min(4, len(os.sched_getaffinity(0)))
    save(root / "runner.json", dict(threads=threads, cpu=Path("/proc/cpuinfo").read_text().split("\n\n")[0]))
    failed = False
    with (root / "rows.jsonl").open("w") as stream:
        for name, rep, modes in config["shards"][index]:
            path = (TRAIN / name).resolve()
            if hashlib.sha256(path.read_bytes()).hexdigest() != config["inputs"][name]:
                sys.exit(f"Input changed: {name}")
            for mode in modes:
                cell, double, squeeze, ratio = config["budgets"][mode]
                opts = ["--deadline", "290", "--threads", str(threads), "--lane-workers", "1",
                        "--strategy", "ab", "--pitch", "true", "--race-secs", "0",
                        "--cell-budget", str(cell), "--double", "2", "--double-secs", str(double),
                        "--squeeze-secs", str(squeeze), "--squeeze-max", str(ratio)]
                # run_case enables Cylinder for any mode except baseline/extended.
                engine = "cylinder" if mode == "cylinder" else "baseline"
                row = bench.run_case(Path("bin/hpfn").resolve(), path, engine, opts, root / mode, rep)
                row.update(mode=mode, shard=index, threads=threads)
                if mode == "cylinder" and row["status"] == "ok" and row["periodic_status"] not in ("committed", "cutoff_retained"):
                    row["status"] = "cylinder_incomplete"
                print(json.dumps(row), file=stream, flush=True)
                print(name, rep, mode, row["status"], row["wa_m2"], flush=True)
                failed |= row["status"] != "ok"
    return int(failed)


def merge(config):
    out = Path("combined")
    out.mkdir(exist_ok=True)
    save(out / "plan.json", config)
    expected = {(f, r, m): i for i, shard in enumerate(config["shards"])
                for f, r, modes in shard for m in modes}
    seen = {}
    traces = []
    errors = []
    for src in sorted(Path("results-ci").glob("*/rows.jsonl")):
        for line in src.read_text().splitlines():
            try:
                row = json.loads(line)
            except ValueError:
                errors.append(str(src))
                continue
            key = f, r, m = row["file"], row["repeat"], row["mode"]
            if key in seen or expected.get(key) != row["shard"] or str(row["shard"]) != src.parent.name:
                errors.append(str(key))
                continue
            seen[key] = row
            engine = "cylinder" if m == "cylinder" else "baseline"
            log = src.parent / m / engine / f"run_{r:02}" / (Path(f).stem + ".log")
            if not log.exists():
                errors.append(str(log))
                continue
            for event in log.read_text(errors="replace").splitlines():
                if not event.startswith("hpfn-debug: squeeze "):
                    continue
                fields = dict(re.findall(r"(\w+)=([^ ]+)", event))
                if fields.get("reason") == "too-long":
                    ratio = float(fields["ratio"])
                    fields["need"] = 6000 * ratio / (1 - ratio)
                traces.append(dict(file=f, repeat=r, mode=m, **fields))
    missing = sorted(expected.keys() - seen.keys())
    bad = [k for k, row in seen.items() if row["status"] != "ok"]
    save(out / "coverage.json", dict(expected=len(expected), recorded=len(seen), missing=missing, failed=bad, errors=errors))
    rows = [seen[k] for k in sorted(seen)]
    bench.write_csv(out / "runs.csv", rows, bench.FIELDS + ["shard", "threads"])
    bench.write_csv(out / "squeeze.csv", traces, sorted(set().union(*(t.keys() for t in traces))))
    # Compare all modes on repeat 1 only; repeated pairs have a separate denominator.
    modes = SUITES[config["suite"]]
    bench.compare(out, [x for x in rows if x["repeat"] == 1], modes, len(config["inputs"]))
    repeated = {f for f, r, m in expected if r > 1}
    if repeated:
        dest = out / "repeated"
        dest.mkdir(exist_ok=True)
        subset = [x for x in rows if x["file"] in repeated and x["mode"] in PAIR]
        bench.compare(dest, subset, PAIR, 5 * len(repeated))
        stats = []
        for f in sorted(repeated):
            for m in PAIR:
                wa = [x["wa_m2"] for x in subset if x["file"] == f and x["mode"] == m and x["status"] == "ok"]
                if wa:
                    stats.append(dict(file=f, mode=m, valid=len(wa), mean=statistics.mean(wa),
                        median=statistics.median(wa), sd=statistics.stdev(wa) if len(wa)>1 else None,
                        best=min(wa), worst=max(wa)))
        if stats:
            bench.write_csv(dest / "wa_by_input.csv", stats, list(stats[0]))
    print(f"Recorded {len(rows)}/{len(expected)}, failed {len(bad)}, errors {len(errors)}")
    return int(bool(missing or bad or errors))


if __name__ == "__main__":
    if sys.argv[1] == "plan":
        plan()
    else:
        config = json.loads(Path("plan.json").read_text())
        sys.exit(run(config, int(sys.argv[2])) if sys.argv[1] == "run" else merge(config))
