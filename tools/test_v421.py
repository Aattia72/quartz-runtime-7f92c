import json
from pathlib import Path
import tempfile
import unittest

import v421


class ExpandedSmoke(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.cap = self.root/"multi"/"capture"
        (self.cap/"poses").mkdir(parents=True)

    def test_all_candidates_both_lanes(self):
        poses = self.cap/"poses"
        (poses/"control_n27_warm.json").touch()
        trace = ""
        for i in range(8):
            (poses/f"multi_{i}_n27_warm.json").touch()
            trace += f"hpfn-v4: candidate={i} kind=pitched len=6100 lane=0 family=[1, 2] ids=[2, 3]\n"
        traces = {"multi": trace, "combined": ""}
        tasks, candidates = v421.controls(self.root, traces)
        self.assertEqual(len(candidates), 8)
        self.assertEqual({(i, lane) for _, i, _, lane in tasks},
                         {(i, lane) for i in range(-1, 8) for lane in (0, 1)})
        (poses/"multi_3_n27_warm.json").unlink()
        with self.assertRaises(ValueError):
            v421.controls(self.root, traces)

    def test_geometry_retries_and_stopping(self):
        def layout(x):
            return json.dumps(dict(placements=[dict(piece_id="disk", set_id=1, center=[x, 2])]))
        warm = self.cap/"round_0_n25_warm.json"
        (self.cap/"round_0_n25_lane1_end.json").write_text(layout(1))
        t = dict(lane="1", sweeps="49", reached="true", len="6000", termination_reason="target_reached")
        for extra in (0, 1, 2, 5, 6):
            def frozen(path, warm, out, lane, limit, exact):
                out.write_text(layout(1 if limit == 49+extra else 1.01))
                return dict(reason="sweep_limit", sweeps=limit, reached="true", validation_failed=False)
            rows = v421.audit_one(None, self.root, ("extended", warm, t), False, frozen)
            self.assertEqual(sum(row["final"] for row in rows), 1)
            want = "exact_match" if not extra else "near_match" if extra <= 5 else "trajectory_diverged"
            self.assertEqual(rows[-1]["status"], want)
            self.assertEqual(rows[-1]["extra"], min(extra, 5))

    def test_missing_controls_rejected(self):
        errors = []
        candidates = [dict(shard=0, mode="multi", candidate=0, order="1", resumed=True, won=False)]
        v421.summarize({"extended": {"pairs": 0}}, [], candidates, [], errors)
        self.assertIn("missing or duplicate controls", errors)
