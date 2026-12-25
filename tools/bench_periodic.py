#!/usr/bin/env python3
"""HPFN V3 paired benchmark: original phase budgets, extended HPFN, cylinder V3."""
import argparse
import csv
import json
import math
import os
import platform
import re
import random
import hashlib
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MODES = ['baseline', 'extended', 'cylinder']
FIELDS = ['file', 'repeat', 'mode', 'status', 'n_valid', 'wa_m2', 'utilization_pct',
          'elapsed_s', 'ne', 'min_gap_mm', 'periodic_status', 'before_periodic',
          'after_periodic', 'periodic_gain', 'partial_gain', 'cylinder_gain',
          'periodic_remaining_s', 'within_run_wa_saved_m2', 'finite_best_len_mm',
          'finite_best_target', 'periodic_restarts', 'periodic_attempts', 'bridge_attempts', 'detail']


def set_area(data):
    def area(t):
        if 'radius' in t:
            return math.pi * t['radius'] ** 2
        v = t['vertices']
        return abs(math.fsum(x * b - y * a for (x, y), (a, b) in zip(v, v[1:] + v[:1]))) / 2
    return math.fsum(t['quantity'] * area(t) for t in data['pieces'])


def write_csv(path, rows, fields):
    with path.open('w', encoding='utf-8', newline='') as f:
        w = csv.DictWriter(f, fieldnames=fields)
        w.writeheader()
        w.writerows(rows)


def read_trace(text, mode, area):
    if mode in ('baseline', 'extended'):
        return {'periodic_status': 'off'}
    row = {'periodic_status': 'missing_log'}
    start = re.findall(r'hpfn-periodic: start version=3 .*?remaining_s=([\d.]+)', text)
    if start:
        row.update(periodic_status='started_not_committed', periodic_remaining_s=float(start[-1]))
    for name, before, after, gain in re.findall(
            r'hpfn-periodic: phase=(partial|cylinder) before=(\d+) after=(\d+) gain=(\d+)', text):
        row[name + '_gain'] = int(gain)
    commit = re.findall(r'hpfn-periodic: committed version=3 .*?before=(\d+) after=(\d+) gain=(\d+) completed=(true|false)', text)
    skip = re.findall(r'hpfn-periodic: skipped version=3 .*?before=(\d+) after=(\d+) gain=(\d+)', text)
    if commit:
        before, after, gain, completed = commit[-1]
        row.update(periodic_status='committed' if completed == 'true' else 'cutoff_retained',
                   before_periodic=int(before), after_periodic=int(after), periodic_gain=int(gain),
                   within_run_wa_saved_m2=round(int(gain)*area/1e6, 8))
    elif skip:
        before, after, gain = skip[-1]
        row.update(periodic_status='skipped', before_periodic=int(before), after_periodic=int(after),
                   periodic_gain=int(gain), within_run_wa_saved_m2=0.)
    finite = re.findall(r'v3 finite k=\d+ target=(\d+) period=[\d.]+ required_len=([\d.]+)', text)
    if finite:
        target = max(int(n) for n, _ in finite)
        row.update(finite_best_target=target, finite_best_len_mm=min(float(v) for n,v in finite if int(n)==target))
    native = re.findall(r'v3 native attempts=(\d+) accepted_periods=(\d+) restarts=(\d+)', text)
    row.update(periodic_attempts=sum(int(a) for a,_,_ in native), periodic_restarts=sum(int(r) for _,_,r in native),
               bridge_attempts=len(re.findall(r'v3 bridge k=',text)))
    return row


def compare(out, rows, modes, expected):
    by = {(r['file'], r['repeat'], r['mode']): r for r in rows}
    records = []
    for (file, repeat, mode), r in sorted(by.items()):
        if mode == 'baseline':
            continue
        for ref in (('baseline',) if mode == 'extended' else ('baseline', 'extended')):
            if ref == mode:
                continue
            b = by.get((file, repeat, ref))
            if not b:
                continue
            ok = b['status'] == r['status'] == 'ok'
            records.append(dict(file=file, repeat=repeat, reference=ref, mode=mode,
                                reference_n=b['n_valid'], new_n=r['n_valid'],
                                reference_wa_m2=b['wa_m2'], new_wa_m2=r['wa_m2'],
                                wa_saved_m2=round(b['wa_m2'] - r['wa_m2'], 8) if ok else '',
                                outcome=('win' if r['n_valid'] > b['n_valid'] else 'loss' if r['n_valid'] < b['n_valid'] else 'tie') if ok else 'not_comparable'))
    write_csv(out / 'comparison.csv', records, ['file', 'repeat', 'reference', 'mode', 'reference_n',
              'new_n', 'reference_wa_m2', 'new_wa_m2', 'wa_saved_m2', 'outcome'])
    summary = {'expected_runs_per_mode': expected, 'modes': {}, 'paired': {}}
    for mode in modes:
        rr = [r for r in rows if r['mode'] == mode]
        ok = [r for r in rr if r['status'] == 'ok']
        logged = [r for r in ok if isinstance(r['periodic_gain'], int)]
        summary['modes'][mode] = dict(runs=len(rr), valid=len(ok), complete=len(ok) == expected,
             total_n=sum(r['n_valid'] for r in ok), total_wa_m2=sum(r['wa_m2'] for r in ok),
             mean_elapsed_s=sum(r['elapsed_s'] for r in ok)/len(ok) if ok else None,
             logged_periodic_runs=len(logged), periodic_gain=sum(r['periodic_gain'] for r in logged),
             within_run_wa_saved_m2=sum(r['within_run_wa_saved_m2'] for r in logged),
             skipped=sum(r['periodic_status']=='skipped' for r in rr),
             missing_periodic_log=sum(r['periodic_status'] in ('missing_log','started_not_committed') for r in rr))
    for mode in modes:
        for ref in (('baseline',) if mode == 'extended' else ('baseline','extended')):
            if mode == ref or mode == 'baseline' or ref not in modes:
                continue
            sub = [r for r in records if r['mode'] == mode and r['reference'] == ref and r['outcome'] != 'not_comparable']
            basewa = sum(r['reference_wa_m2'] for r in sub)
            saved = sum(r['wa_saved_m2'] for r in sub)
            summary['paired'][f'{mode}_vs_{ref}'] = dict(paired_valid=len(sub), complete=len(sub)==expected,
                win=sum(r['outcome']=='win' for r in sub), tie=sum(r['outcome']=='tie' for r in sub), loss=sum(r['outcome']=='loss' for r in sub),
                reference_wa_m2=basewa,new_wa_m2=sum(r['new_wa_m2'] for r in sub),wa_saved_m2=saved,
                wa_reduction_pct=100*saved/basewa if basewa>0 else None)
    (out / 'summary.json').write_text(json.dumps(summary, indent=2), encoding='utf-8')


def run_case(binary, path, mode, opts, out, repeat, limit=290):
    sub = out / mode / f'run_{repeat:02}'
    sub.mkdir(parents=True, exist_ok=True)
    layout = sub / path.name
    layout.unlink(missing_ok=True)
    env = {k: v for k, v in os.environ.items() if not k.startswith('HPFN_')}
    env.update(HPFN_PERIODIC_EXPERIMENT='off' if mode in ('baseline','extended') else 'cylinder-v3', HPFN_DEBUG='1')
    cmd = [str(binary), 'solve', str(path), '-o', str(layout), *opts]
    row = dict.fromkeys(FIELDS, '')
    row.update(file=path.name, repeat=repeat, mode=mode)
    data = json.loads(path.read_text());area=set_area(data)
    logpath = sub / (path.stem + '.log')
    start = time.monotonic()
    with logpath.open('w', encoding='utf-8') as log:
        try:
            p = subprocess.run(cmd, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=limit, cwd=ROOT)
            elapsed = time.monotonic() - start
            row['elapsed_s'] = round(elapsed, 4)
            if elapsed > limit:
                row.update(status='timeout', detail='wall clock exceeded')
            elif p.returncode != 0 or not layout.exists():
                row.update(status='error', detail=f'exit {p.returncode}')
        except subprocess.TimeoutExpired:
            row.update(status='timeout', elapsed_s=round(time.monotonic()-start,4), detail='hard timeout')
        except OSError as exc:
            row.update(status='error', elapsed_s=round(time.monotonic()-start,4), detail=str(exc))
    row.update(read_trace(logpath.read_text(errors='replace'), mode, area))
    if row['status']:
        return row
    # Offline independent validator, outside timed solve. No WA assigned to
    # invalid layouts or timeouts. Keep logs for diagnosis.
    try:
        v = subprocess.run([str(binary),'validate',str(path),str(layout),'--mode','strict','--json'],
                           capture_output=True,text=True,timeout=120,cwd=ROOT)
        (sub/(path.stem+'.validation.json')).write_text(v.stdout,encoding='utf-8')
        r = json.loads(v.stdout);n=int(r['n_valid']);wa=(data['L']*data['W']-n*area)/1e6
        row.update(ne=r['ne'],min_gap_mm=r['min_gap'])
        if v.returncode or r['ne'] or r['n_total']!=n or not math.isclose(r['wa']/1e6,wa,abs_tol=1e-7):
            row.update(status='invalid',detail='strict validator or WA check failed')
        elif isinstance(row['after_periodic'],int) and row['after_periodic']!=n:
            row.update(status='trace_mismatch',detail='committed count differs from validated result')
        else:
            row.update(status='ok',n_valid=n,wa_m2=round(wa,8),utilization_pct=round(100*n*area/(data['L']*data['W']),8))
    except (ValueError,KeyError,OSError,subprocess.TimeoutExpired) as exc:
        row.update(status='validation_error',detail=str(exc))
    return row


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--threads',type=int,default=8);ap.add_argument('--lane-workers',type=int,default=2)
    ap.add_argument('--simd',action='store_true',help='nightly + AVX2 (x86-64 only)')
    ap.add_argument('--offline',action='store_true');ap.add_argument('--skip-build',action='store_true');ap.add_argument('--skip-tests',action='store_true')
    ap.add_argument('--modes',nargs='+',choices=MODES,default=MODES)
    ap.add_argument('--out',type=Path,default=ROOT/'periodic_benchmark_v3')
    ap.add_argument('--data',type=Path,required=True,help='directory with selected set_XXXXXX.json files')
    ap.add_argument('--sets',nargs='+',type=int,help='explicit set numbers (overrides sampling)')
    ap.add_argument('--count',type=int,default=25,help='number of input files when --sets is omitted')
    ap.add_argument('--sample-seed',type=int,default=20261225)
    ap.add_argument('--deadline',type=float,default=290.,help='hard wall-clock seconds per input (default 290)')
    ap.add_argument('--repeats',type=int,default=1)
    args=ap.parse_args()
    if args.threads<1 or args.lane_workers<1 or args.lane_workers>args.threads or args.repeats<1:
        ap.error('invalid threads/lane-workers/repeats')
    if 'baseline' not in args.modes or len(set(args.modes))!=len(args.modes):ap.error('include baseline and use distinct modes')
    if args.sets and (len(set(args.sets))!=len(args.sets) or any(i<0 for i in args.sets)):ap.error('sets must be distinct nonnegative numbers')
    if args.count<1 or not math.isfinite(args.deadline) or args.deadline<20:ap.error('invalid count/deadline (minimum 20s)')
    if args.simd and platform.machine().lower() not in ('amd64','x86_64'):ap.error('--simd requires x86-64 AVX2; use plain on ARM')
    data_dir=args.data.resolve()
    if args.sets:
        paths=[data_dir/f'set_{i:06}.json' for i in args.sets]
    else:
        available=sorted(p for p in data_dir.glob('set_*.json') if p.is_file() and re.fullmatch(r'set_\d+\.json',p.name))
        if len(available)<args.count:ap.error(f'found {len(available)} inputs; need {args.count}, or use --sets / --count')
        paths=available if len(available)==args.count else sorted(random.Random(args.sample_seed).sample(available,args.count))
    missing=[str(p) for p in paths if not p.is_file()]
    if missing:ap.error('missing input(s): '+', '.join(missing))
    # Original HPFN parser ignores unknown fields. Refuse a changed input
    # schema instead of silently ignoring final-round rotation constraints.
    for path in paths:
        try:
            data=json.loads(path.read_text())
            if set(data)!= {'L','W','pieces'} or any(set(t)-{'id','quantity','vertices','radius'} for t in data['pieces']):
                ap.error(f'{path.name}: unsupported input fields; V3 supports only the original free-rotation schema')
            if not math.isfinite(set_area(data)) or set_area(data)<=0 or data['L']<=0 or data['W']<=0:
                ap.error(f'{path.name}: invalid geometry/size')
        except (OSError, ValueError, TypeError, KeyError) as exc:
            ap.error(f'{path.name}: {exc}')
    out=args.out.resolve();out.mkdir(parents=True,exist_ok=True)
    if (out/'runs.csv').exists():ap.error('output already contains runs.csv; choose a new --out directory')
    env={k:v for k,v in os.environ.items() if not k.startswith('HPFN_')}
    target=ROOT/('target-periodic-v3-simd' if args.simd else 'target-periodic-v3')
    if (not args.skip_build or not args.skip_tests) and shutil.which('cargo') is None:ap.error('cargo not found; install Rust >= 1.90 first')
    cargo=['cargo']+(['+nightly'] if args.simd else [])
    flags=['--release','--locked','--target-dir',str(target)]+(['--features','simd'] if args.simd else [])+(['--offline'] if args.offline else [])
    if args.simd:env['RUSTFLAGS']='-C target-cpu=x86-64-v3'
    else:env.pop('RUSTFLAGS',None)
    if not args.skip_build:subprocess.run(cargo+['build','--bin','hpfn']+flags,env=env,cwd=ROOT,check=True)
    if not args.skip_tests:
        subprocess.run(cargo+['test','--lib']+flags+['periodic_experiment::tests'],env=env,cwd=ROOT,check=True)
        subprocess.run(cargo+['test','--lib']+flags+['squeeze::tests::cylinder'],env=env,cwd=ROOT,check=True)
    binary=target/'release'/('hpfn.exe' if os.name=='nt' else 'hpfn')
    if not binary.is_file():ap.error(f'missing binary: {binary}')
    cb=35 if args.simd else 70;sq=30 if args.simd else 12
    common=['--deadline',str(args.deadline),'--threads',str(args.threads),'--lane-workers',str(args.lane_workers),'--strategy','ab','--pitch','true','--race-secs','0']
    baseline=common+['--cell-budget',str(cb),'--double','2','--double-secs','10','--squeeze-secs',str(sq)]
    # Extended HPFN is a stronger alternative use of the same 290s cap.
    # Budgets scale down for optional quick smoke tests; V3 always receives
    # exactly the same initial phase options as baseline.
    scale=args.deadline/290.
    extended=common+['--cell-budget',str(150*scale),'--double','2','--double-secs',str(30*scale),'--squeeze-secs',str(45*scale)]
    opts={'baseline':baseline,'extended':extended,'cylinder':baseline}
    inputs=[{'file':p.name,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()} for p in paths]
    (out/'config.json').write_text(json.dumps(dict(version=3,platform=platform.platform(),cpu_count=os.cpu_count(),
        simd=args.simd,baseline_options=baseline,extended_options=extended,cylinder_options=baseline,
        modes=args.modes,hard_timeout_s=args.deadline,repeats=args.repeats,sample_seed=args.sample_seed,inputs=inputs),indent=2),encoding='utf-8')
    print('Selected inputs:', ', '.join(p.name for p in paths), flush=True)
    rows=[];expected=len(paths)*args.repeats
    for repeat in range(1,args.repeats+1):
        for idx,path in enumerate(paths):
            # Rotate mode order to reduce systematic thermal/order effects.
            off=(idx+repeat-1)%len(args.modes);order=args.modes[off:]+args.modes[:off]
            for mode in order:
                r=run_case(binary,path,mode,opts[mode],out,repeat,limit=args.deadline);rows.append(r)
                write_csv(out/'runs.csv',rows,FIELDS);compare(out,rows,args.modes,expected)
                print(f"run={repeat} {path.stem} {mode:8} {r['status']:16} n={r['n_valid']} WA={r['wa_m2']} time={r['elapsed_s']} gain={r['periodic_gain']} phase={r['periodic_status']}",flush=True)
    print((out/'summary.json').read_text())
    return int(any(r['status']!='ok' for r in rows))


if __name__=='__main__':sys.exit(main())
