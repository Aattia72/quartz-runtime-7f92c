"""Generate Hình 12 from the 1000-file contest run."""

import csv
import sys
from collections import Counter

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

if len(sys.argv) != 3:
    sys.exit("Usage: python tools/chart_train1000.py <csv> <out_svg>")

base, out_svg = sys.argv[1:]
with open(base, newline="", encoding="utf-8-sig") as source:
    rows = list(csv.DictReader(source))

plt.rcParams.update({
    "font.family": "DejaVu Sans", "font.size": 11,
    "axes.spines.top": False, "axes.spines.right": False, "svg.fonttype": "path",
})
INK, BLUE, GREEN, RED = "#1f2a37", "#5b9bd5", "#4bb5a0", "#e06c5f"
miss = Counter(int(r["n_max"]) - int(r["final_n"]) for r in rows)
secs = [int(r["ms"]) / 1000 for r in rows]
fig, ax = plt.subplots(1, 2, figsize=(11, 3.6))
ks = sorted(miss)
ax[0].bar(ks, [miss[k] for k in ks], color=BLUE, edgecolor=INK, linewidth=0.6)
for k in ks:
    ax[0].text(k, miss[k] + 4, str(miss[k]), ha="center", fontsize=9, color=INK)
ax[0].set_xlabel("Số bộ còn thiếu so với trần diện tích")
ax[0].set_ylabel("Số file")
ax[0].set_title("1000 file train, cấu hình thi: thiếu mấy bộ so với trần", fontsize=11, loc="left")
ax[0].set_xticks(ks)
ax[1].hist(secs, bins=range(34, 101, 2), color=GREEN, edgecolor=INK, linewidth=0.6)
ax[1].axvline(120, color=RED, linestyle="--", linewidth=1.2)
ax[1].text(119, ax[1].get_ylim()[1] * 0.9, "hạn của đề 120 s", ha="right", color=RED, fontsize=10)
ax[1].set_xlim(30, 124)
ax[1].set_xlabel("Thời gian mỗi file (giây)")
ax[1].set_ylabel("Số file")
ax[1].set_title("Thời gian mỗi file, máy hỗ trợ", fontsize=11, loc="left")
fig.tight_layout()
fig.savefig(out_svg)
