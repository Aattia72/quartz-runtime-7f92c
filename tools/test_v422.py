import tempfile
import unittest
from pathlib import Path

import v4
import v422


class DiverseBenchmark(unittest.TestCase):
    def test_fixed_sample(self):
        sample = v422.sample()
        self.assertEqual(len(set(sample)), 24)
        self.assertEqual(sample, v422.sample())
        self.assertTrue(all(0 <= n < 1000 and v422.cohort(n) == "outside_12" for n in sample))

    def test_paired_wa_averages_repeats(self):
        rows = [dict(file=f"set_{n:06}.json", mode="combined", delta_n=0, wa_m2=2-g,
                     paired_saved_m2=g, direct_saved_m2=0, elapsed_s=10)
                for n, g in [(238, 1), (238, 0), (29, -0.25)]]
        scores, groups = v422.report(rows, ["combined"])
        self.assertEqual(len(scores), 2)
        total = groups["all"]["combined"]
        self.assertEqual(total["saved_m2"], .25)
        self.assertEqual(total["saved_excluding_best_input_m2"], -.25)
        self.assertEqual(total["total_wa_m2"], 3.75)

    def test_prefer_direct_winner_and_fallback(self):
        traces = dict.fromkeys(v4.MODES, "")
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cap = root/"combined"/"capture"
            cap.mkdir(parents=True)
            (cap/"round_0_n10_warm.json").touch()
            traces["combined"] = "hpfn-debug: squeeze round=0 lane=0 sweeps=10 accepted=true"
            self.assertEqual(v4.replay_source(root, traces)[0], "combined")
            (cap/"multi_1_n11_warm.json").touch()
            traces["combined"] += "\nhpfn-debug: multi round=1 lane=0 sweeps=5 accepted=true"
            self.assertEqual(v4.replay_source(root, traces)[1].name, "multi_1_n11_warm.json")
