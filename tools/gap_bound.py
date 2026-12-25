"""Gap-aware upper bound on the number of sets (Brunn-Minkowski).

Pieces at distance >= g have disjoint open (g/2)-neighbourhoods, all inside the
sheet grown by g/2. For any compact K in the plane, area(K + B_r) >=
(sqrt(area K) + r*sqrt(pi))^2. So n * sum_i q_i (sqrt(A_i) + r sqrt(pi))^2 <=
L*W + 2r(L+W) + pi r^2.
"""
import csv
import json
import math
import os
import sys

data_dir, csv_path, gap = sys.argv[1], sys.argv[2], 1.0
r = gap / 2
rows = list(csv.DictReader(open(csv_path, newline="", encoding="utf-8")))
tot_area = tot_bm = tot_final = dropped = 0
drop_hist = {}
reach = 0
for row in rows:
    inst = json.load(open(os.path.join(data_dir, row["file"]), encoding="utf-8"))
    plain = grown = 0.0
    for p in inst["pieces"]:
        q = int(p.get("quantity", 1))
        if "vertices" in p:
            v = p["vertices"]
            a = abs(sum(v[i][0] * v[(i + 1) % len(v)][1] - v[(i + 1) % len(v)][0] * v[i][1]
                        for i in range(len(v)))) / 2
        else:
            rad = float(p.get("radius", p.get("r")))
            a = math.pi * rad * rad
        plain += q * a
        grown += q * (math.sqrt(a) + r * math.sqrt(math.pi)) ** 2
    L, W = inst["L"], inst["W"]
    n_area = int(L * W // plain)
    n_bm = int((L * W + 2 * r * (L + W) + math.pi * r * r) // grown)
    assert n_area == int(row["n_max"]), (row["file"], n_area, row["n_max"])
    assert n_bm <= n_area
    d = n_area - n_bm
    drop_hist[d] = drop_hist.get(d, 0) + 1
    dropped += 1 if d else 0
    tot_area += n_area
    tot_bm += n_bm
    f = int(row["final_n"])
    tot_final += f
    assert f <= n_bm, (row["file"], f, n_bm)
    reach += 1 if f == n_bm else 0
print(f"files={len(rows)} n_area={tot_area} n_bm={tot_bm} lowered_files={dropped} hist={sorted(drop_hist.items())}")
print(f"final={tot_final} of_area={tot_final / tot_area * 100:.2f}% of_bm={tot_final / tot_bm * 100:.2f}% files_at_bm={reach}")
