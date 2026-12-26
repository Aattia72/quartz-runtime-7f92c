"""Paired V4 benchmark. Run from repository root after building bin/hpfn."""
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import bench_periodic as bench
import v421
import v422
from v31c import BINARY, TRAIN, ROOT, LANES, SETS, digest, save

MODES = ["extended", "gate", "multi", "combined"]
PLAN = Path("plan.json")


def plan(suite):
    numbers, repeats = {"smoke": ([767, 781, 808], 1), "full": (SETS, 3), "expanded": (v421.SETS, 2),
                        "v422-smoke": (v421.SETS, 2), "v422-full": (SETS, 3),
                        "v422-generalization": (v422.sample(), 1)}[suite]
    jobs = []
    for i, number in enumerate(numbers):
        path = TRAIN / f"set_{number:06}.json"
        for j in range(repeats):
            shift = (i+j) % len(MODES)
            order = MODES[shift:]+MODES[:shift]
            if suite in v422.SUITES and j % 2:
                order = list(reversed(MODES[i % 4:]+MODES[:i % 4]))
            jobs.append(dict(file=path.name, repeat=j+1, sha=digest(path),
                             order=order))
    config = dict(suite=suite, commit=os.getenv("GITHUB_SHA"), binary=digest(BINARY),
                    jobs=jobs, deadline=290, cell=150, double=30, squeeze=45, threads=4)
    if suite == "expanded" or suite in v422.SUITES:
        config.update(multi="diverse" if suite in v422.SUITES else "select", pose_retries=v421.RETRIES, max_error_mm=v421.TOL_MM,
                      control_lanes=v421.LANES, control_sweeps=v421.LIMIT)
    save(PLAN, config)
    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a") as f:
            print("matrix="+json.dumps({"shard": list(range(len(jobs)))}), file=f)
    print(f"{len(jobs)} paired jobs, {len(jobs)*4} solves plus frozen replay")


def frozen(path, warm, out, lane, limit, exact=False):
    target = int(warm.stem.split("_")[-2][1:])
    relax, rot = LANES[lane]
    cmd = [BINARY, "squeeze", path, warm, "-o", out, "--target-len", "6000",
           "--max-sweeps", "3000", "--step", ".25", "--min-step", ".02",
           "--gap-margin", ".002", "--relax", str(relax), "--rot-scale", str(rot),
           "--secs", "160", "--sweep-limit", str(limit)]
    if exact:
        cmd.append("--exact-pose")
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=180)
    out.with_suffix(".log").write_text(p.stdout+p.stderr)
    if p.returncode not in (0, 1) or not p.stdout.startswith("squeeze: "):
        raise RuntimeError(p.stderr)
    info = dict(re.findall(r"(\w+)=(\S+)", p.stdout.splitlines()[0]))
    check = subprocess.run([BINARY, "validate", path, out, "--mode", "strict", "--json"],
                           capture_output=True, text=True, timeout=60)
    v = json.loads(check.stdout)
    save(out.with_suffix(".validation.json"), v)
    failed = (v["n_total"] != target or check.returncode != p.returncode
              or any(x != "out_of_sheet" for reasons in v["violations"].values() for x in reasons)
              or (info["reached"] == "true" and v["ne"] != 0))
    valid = v["ne"] == 0 and v["n_valid"] == target
    return dict(validation_failed=failed, lane=lane, warm=warm.name, sha=digest(warm), sweep_limit=limit,
                start_len=info["start_len"], end_len=info["len"], sweeps=info["sweeps"],
                rate=info["sweeps_per_s"], reason=info["termination_reason"],
                reached=info["reached"], valid=valid)


def replay_source(root, traces):
    # Audit a supplemental winner first, then any winner, then the longest attempt.
    trials = []
    for mode in MODES:
        for line in traces[mode].splitlines():
            m = re.match(r"hpfn-debug: (squeeze|gate|multi) round=\d+ lane=", line)
            if m:
                t = dict(re.findall(r"(\w+)=(\S+)", line))
                trials.append((mode, m[1], t))
    if not trials:
        return None
    mode, phase, t = max(trials, key=lambda x: (x[2]["accepted"] == "true",
                                                x[1] != "squeeze", int(x[2]["sweeps"])))
    prefix = {"squeeze": f"round_{t['round']}", "gate": "gate", "multi": f"multi_{t['round']}"}[phase]
    warm, = (root/mode/"capture").glob(prefix+"_n*_warm.json")
    return mode, warm, t


def replay(path, root, traces):
    source = replay_source(root, traces)
    if not source:
        return dict(status="no_lane")
    mode, warm, t = source
    info = frozen(path, warm, root/"replay.json", int(t["lane"]), int(t["sweeps"]))
    match = (int(t["sweeps"]) == int(info["sweeps"]) and
             abs(float(t["len"])-float(info["end_len"])) <= .001 and
             t["reached"] == info["reached"])
    status = ("guard" if info["reason"] == "time_limit"
              else "matched" if match else "diverged")
    return dict(status=status, source=mode, source_reason=t["termination_reason"],
                source_len=t["len"], source_rate=t["sweeps_per_s"], **info)


def same_pool(path, root):
    # Additional offline control. Hold cell provenance, lane and work constant.
    cap = root/"multi"/"capture"
    alternatives = sorted(cap.glob("multi_*_warm.json"))
    if not alternatives:
        return []
    target = alternatives[0].stem.split("_")[-2]
    base = list(cap.glob(f"control_{target}_warm.json")) or list(cap.glob(f"round_*_{target}_warm.json"))
    if not base:
        return []
    return [frozen(path, warm, root/f"control_{i}.json", 0, 100000)
            for i, warm in enumerate(base[:1]+alternatives[:2])]


def run(index):
    config = json.loads(PLAN.read_text())
    job = config["jobs"][index]
    path = TRAIN/job["file"]
    if digest(path) != job["sha"] or digest(BINARY) != config["binary"]:
        raise ValueError("Input or solver changed")
    root = ROOT/str(index)
    area = bench.set_area(json.loads(path.read_text()))/1e6
    rows, traces, events = [], {}, []
    for mode in job["order"]:
        opts = ["--strategy", "ab", "--pitch", "true", "--race-secs", "0",
                "--threads", str(config["threads"]), "--lane-workers", "1",
                "--deadline", str(config["deadline"]), "--cell-budget", str(config["cell"]),
                "--double", "2", "--double-secs", str(config["double"]),
                "--squeeze-max", ".02", "--squeeze-secs", str(config["squeeze"]),
                "--capture-dir", str(root/mode/"capture"),
                "--v4", "off" if mode == "extended" else mode]
        if config["suite"] == "expanded" or config["suite"] in v422.SUITES:
            if mode in ("multi", "combined"):
                opts[-1] += "-" + config["multi"]
            opts.append("--capture-poses")
        r = bench.run_case(BINARY, path, "extended", opts, root/mode, job["repeat"], config["deadline"])
        log = root/mode/"extended"/f"run_{job['repeat']:02}"/(path.stem+".log")
        trace = log.read_text()
        traces[mode] = trace
        events.extend(f"{mode} {line}" for line in trace.splitlines()
                      if line.startswith(("hpfn-v4:", "hpfn-debug: gate ", "hpfn-debug: multi ",
                                          "hpfn-debug: squeeze ", "hpfn-debug: variant ")))
        (root/"events.log").write_text("\n".join(events)+"\n")
        row = {k: r[k] for k in bench.FIELDS[:10]+["detail"]}
        row.update(mode=mode, shard=index, before=r["n_valid"], generated=0,
                   attempted=0, winner="none", gain=0, direct_saved_m2=0.)
        if mode != "extended" and r["status"] == "ok":
            m = re.search(r"hpfn-v4: before=(\d+) after=(\d+) generated=(\d+) attempted=(\d+) winner=(\w+)", trace)
            if not m or int(m[2]) != r["n_valid"] or int(m[2])-int(m[1]) != int(m[5] != "none"):
                row.update(status="trace_mismatch")
            else:
                gain = int(m[2])-int(m[1])
                row.update(before=int(m[1]), generated=int(m[3]), attempted=int(m[4]),
                           winner=m[5], gain=gain, direct_saved_m2=round(area*gain, 8))
        print(row, flush=True)
        rows.append(row)
        save(root/"rows.json", rows)
    if any(r["status"] != "ok" for r in rows):
        sys.exit("Invalid solve")
    if config["suite"] == "expanded" or config["suite"] in v422.SUITES:
        v421.offline(path, root, traces, replay_source(root, traces), frozen)
    else:
        audit = replay(path, root, traces)
        checks = same_pool(path, root)
        if any(r.get("validation_failed") for r in [audit]+checks):
            raise RuntimeError("Unexpected replay validation failure")
        save(root/"audit.json", audit)
        save(root/"controls.json", checks)


def merge():
    config = json.loads(PLAN.read_text())
    dest = Path("combined")
    dest.mkdir(exist_ok=True)
    shutil.copy(PLAN, dest)
    rows, audits, controls, errors = [], [], [], []
    events, candidates = [], []
    expanded = config["suite"] == "expanded" or config["suite"] in v422.SUITES
    for index, job in enumerate(config["jobs"]):
        root = ROOT/str(index)
        try:
            events.append(f"shard={index} file={job['file']} repeat={job['repeat']}\n")
            events.append((root/"events.log").read_text())
            group = json.loads((root/"rows.json").read_text())
            if ([r["mode"] for r in group] != job["order"] or
                    any(r["file"] != job["file"] or r["repeat"] != job["repeat"]
                        or r["shard"] != index or r["status"] != "ok" for r in group)):
                errors.append(f"bad group {index}")
                rows.extend(group)
                continue
            base = next(r for r in group if r["mode"] == "extended")
            for r in group:
                r.update(delta_n=r["n_valid"]-base["n_valid"],
                         paired_saved_m2=round(base["wa_m2"]-r["wa_m2"], 8))
            rows.extend(group)
            audit = json.loads((root/"audit.json").read_text())
            meta = dict(shard=index, file=job["file"], repeat=job["repeat"])
            if expanded:
                candidates.extend(dict(**meta, **r) for r in json.loads((root/"candidates.json").read_text()))
            audits.extend(dict(**meta, **r) for r in (audit if expanded else [audit]))
            for r in json.loads((root/"controls.json").read_text()):
                controls.append(dict(shard=index, file=job["file"], repeat=job["repeat"], **r))
        except (OSError, ValueError, KeyError) as exc:
            errors.append(f"shard {index} {exc}")
    (dest/"events.log").write_text("".join(events))
    for name, data in [("runs", rows), ("replay", audits), ("same_pool", controls)]:
        bench.write_csv(dest/(name+".csv"), data, list(dict.fromkeys(k for r in data for k in r)))
    summary = {}
    for mode in MODES:
        rs = [r for r in rows if r["mode"] == mode and "delta_n" in r]
        summary[mode] = dict(pairs=len(rs), wins=sum(r["delta_n"] > 0 for r in rs),
                             losses=sum(r["delta_n"] < 0 for r in rs),
                             attempted_runs=sum(r["attempted"] > 0 for r in rs),
                             direct_gain=sum(r["gain"] for r in rs),
                             direct_saved_m2=round(sum(r["direct_saved_m2"] for r in rs), 8),
                             paired_saved_m2=round(sum(r["paired_saved_m2"] for r in rs), 8))
    summary["replay"] = {k: sum(a["status"] == k for a in audits)
                         for k in ("matched", "diverged", "guard", "no_lane")}
    summary["same_pool_groups"] = len({r["shard"] for r in controls})
    if expanded:
        bench.write_csv(dest/"candidates.csv", candidates, list(candidates[0]) if candidates else
                        ["shard", "file", "repeat", "mode", "candidate"])
        v421.summarize(summary, audits, candidates, controls, errors)
    if config["suite"] in v422.SUITES:
        per_input, scores = v422.report(rows, MODES)
        bench.write_csv(dest/"wa_by_input.csv", per_input, list(per_input[0]) if per_input else ["file"])
        summary["wa_by_cohort"] = scores
        summary["families"] = len({(c["shard"], c["mode"], c["family"]) for c in candidates})
        summary["complete"] = not errors
    summary["errors"] = errors
    save(dest/"summary.json", summary)
    print(json.dumps(summary, indent=2))
    if errors:
        sys.exit("Incomplete or invalid groups")


if __name__ == "__main__":
    if sys.argv[1] == "plan":
        plan(sys.argv[2])
    elif sys.argv[1] == "run":
        run(int(sys.argv[2]))
    elif sys.argv[1:] == ["merge"]:
        merge()
    else:
        sys.exit("plan smoke|full|expanded|v422-smoke|v422-full|v422-generalization, run INDEX or merge")
