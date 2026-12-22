"""Synthetic tests only: these fixtures do not represent game performance."""
import copy
import csv
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import benchmark as b


def metadata():
    return {"build_id": "synthetic-control", "gameplay": True,
            "conditions": {key: "synthetic" for key in b.CONDITIONS} |
                          {"frame_generation": "off", "frame_warp": "off"}}


class BenchmarkTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)

    def analyze(self, text, meta=None, **kwargs):
        path = self.root / "capture.csv"
        path.write_text(text, encoding="utf-8")
        return b.analyze(path, meta or metadata(), **kwargs)

    def test_average_is_time_weighted_not_average_instantaneous_fps(self):
        stats = b.frame_stats([10, 30, 60])
        self.assertEqual(stats["fps_from_intervals"], 30)
        self.assertAlmostEqual(stats["frametime_p95_ms"], 57)
        self.assertEqual(stats["one_percent_low_fps"], 1000 / 60)
        self.assertEqual(stats["over_50ms"]["frame_fraction"], 1 / 3)
        self.assertEqual(stats["over_50ms"]["interval_time_fraction"], .6)

    def test_lows_use_mean_of_slowest_ceil_fraction(self):
        stats = b.frame_stats([10] * 998 + [50, 100])
        self.assertEqual(stats["one_percent_low_fps"], 1000 / 23)
        self.assertEqual(stats["point_one_percent_low_fps"], 10)

    def test_exact_threshold_not_counted_as_slow(self):
        stats = b.frame_stats([1000 / 30, 50])
        self.assertEqual(stats["over_30fps_budget"]["frames"], 1)
        self.assertEqual(stats["over_50ms"]["frames"], 0)

    def test_native_requires_explicit_off_and_gameplay(self):
        text = "MsBetweenPresents\n20\n20\n"
        self.assertEqual(self.analyze(text)["native_fps"], 50)
        for key, value in (("frame_generation", "on"), ("frame_generation", "unknown"),
                           ("frame_warp", "on"), ("frame_warp", False)):
            meta = metadata()
            meta["conditions"][key] = value
            self.assertIsNone(self.analyze(text, meta)["native_fps"])
        meta = metadata()
        meta["gameplay"] = False
        self.assertIsNone(self.analyze(text, meta)["native_fps"])

    def test_generated_or_unknown_frame_type_blocks_native_claim(self):
        for kind in ("Generated", "Nvidia_DLSS_FG", "", "0", "Unknown"):
            report = self.analyze("MsBetweenPresents,FrameType\n20,Application\n20," + kind + "\n")
            self.assertFalse(report["native_fps_eligible"])
        self.assertTrue(self.analyze("MsBetweenPresents,FrameType\n20,Application\n")["native_fps_eligible"])

    def test_invalid_rows_excluded_and_native_withheld(self):
        report = self.analyze("CPUFrameTime\n20\nNaN\ninf\n-1\n0\nNA\n")
        self.assertEqual(report["excluded_invalid_rows"], 5)
        self.assertEqual(report["metrics"]["samples"], 1)
        self.assertIsNone(report["native_fps"])

    def test_all_invalid_raises_and_boolean_is_not_sensor_value(self):
        with self.assertRaises(ValueError):
            self.analyze("MsBetweenPresents\n0\nNA\n")
        self.assertIsNone(b.finite(True))

    def test_mixed_process_and_swapchain_require_selection(self):
        text = "ProcessID,SwapChainAddress,MsBetweenPresents\n1,0xA,10\n2,0xA,30\n1,0xB,40\n"
        with self.assertRaisesRegex(ValueError, "Mixed ProcessID"):
            self.analyze(text)
        with self.assertRaisesRegex(ValueError, "Mixed SwapChainAddress"):
            self.analyze(text, process_id="1")
        report = self.analyze(text, process_id="1", swap_chain="0xA")
        self.assertEqual(report["metrics"]["fps_from_intervals"], 100)

    def test_schema_does_not_accept_gpu_time_as_frame_time(self):
        with self.assertRaises(ValueError):
            self.analyze("MsGPUBusy\n10\n")
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            self.analyze("CPUFrameTime,CPUFrameTime\n10,30\n")

    def test_compare_requires_same_complete_conditions_and_schema(self):
        a = self.analyze("MsBetweenPresents\n20\n")
        control = copy.deepcopy(a)
        a["metrics"]["fps_from_intervals"] = 60
        result = b.compare(control, a)
        self.assertTrue(result["comparable"])
        self.assertAlmostEqual(result["deltas_candidate_minus_control"]["fps_from_intervals"]["percent"], 20)
        a["conditions"]["scene"] = "different"
        self.assertFalse(b.compare(control, a)["comparable"])
        a = copy.deepcopy(control)
        a["missing_conditions"] = ["driver"]
        a["conditions"]["driver"] = "unknown"
        self.assertFalse(b.compare(control, a)["comparable"])
        a["schema_version"] = 2
        with self.assertRaises(ValueError):
            b.compare(control, a)

    def test_coach_requires_measurements_and_keeps_causes_unconfirmed(self):
        stats = b.frame_stats([20, 20, 100])
        result = b.coach(stats, {"local_usage_bytes": 95, "local_budget_bytes": 100,
                                 "ram_used_bytes": 90, "ram_total_bytes": 100,
                                 "gpu_utilization_percent": 99,
                                 "busiest_logical_processor_percent": 98,
                                 "thermal_throttle_active": True})
        self.assertEqual(len(result["recommendations"]), 6)
        self.assertTrue(all(r["evidence"] and r["status"] == "signal_to_investigate" for r in result["recommendations"]))
        self.assertEqual(b.coach(b.frame_stats([20]), {})["recommendations"], [])
        self.assertEqual(b.coach(b.frame_stats([20]), {"gpu_utilization_percent": 999,
                                                      "thermal_throttle_active": "true"})["recommendations"], [])

    def test_compare_rejects_invalid_metrics_and_string_flags(self):
        report = self.analyze("MsBetweenPresents\n20\n")
        for value in (0, "nan", float("inf"), True):
            other = copy.deepcopy(report)
            other["metrics"]["fps_from_intervals"] = value
            with self.assertRaises(ValueError):
                b.compare(report, other)
        other = copy.deepcopy(report)
        other["native_fps_eligible"] = "true"
        with self.assertRaises(ValueError):
            b.compare(report, other)

    def test_missing_conditions_recomputed_not_trusted(self):
        report = self.analyze("MsBetweenPresents\n20\n")
        report["conditions"] = {}
        report["missing_conditions"] = []
        result = b.compare(report, copy.deepcopy(report))
        self.assertFalse(result["comparable"])
        self.assertEqual(set(result["missing_conditions"]), set(b.CONDITIONS))

    def test_compare_rechecks_native_claim_and_rejects_malformed_types(self):
        report = self.analyze("MsBetweenPresents\n20\n")
        other = copy.deepcopy(report)
        other["conditions"]["frame_generation"] = "on"
        self.assertFalse(b.compare(other, copy.deepcopy(other))["comparable"])
        for key, value in (("metrics", []), ("frame_types", {}), ("frame_types", [[]]),
                           ("gameplay", "true"), ("excluded_invalid_rows", True),
                           ("frame_column", [])):
            other = copy.deepcopy(report)
            other[key] = value
            with self.assertRaises(ValueError, msg=key):
                b.compare(report, other)
        other = copy.deepcopy(report)
        other["conditions"]["scene"] = []
        with self.assertRaises(ValueError):
            b.compare(report, other)
        with self.assertRaises(ValueError):
            b.compare([], report)

    def test_csv_does_not_interpret_operator_strings_as_formulas(self):
        report = self.analyze("MsBetweenPresents\n20\n")
        report["conditions"]["scene"] = "=1+1"
        j, c = self.root / "report.json", self.root / "report.csv"
        b.write_reports(report, j, c)
        self.assertEqual(json.loads(j.read_text())["conditions"]["scene"], "=1+1")
        self.assertEqual(next(csv.DictReader(io.StringIO(c.read_text())))["conditions.scene"], "'=1+1")

    def test_cli_malformed_report_has_clean_error_and_no_outputs(self):
        control, candidate = self.root / "control.json", self.root / "candidate.json"
        report = self.analyze("MsBetweenPresents\n20\n")
        control.write_text(json.dumps(report))
        report["metrics"] = []
        candidate.write_text(json.dumps(report))
        output, csv_output = self.root / "diff.json", self.root / "diff.csv"
        proc = subprocess.run([sys.executable, str(Path(b.__file__)), "compare", str(control), str(candidate),
                               "--json-out", str(output), "--csv-out", str(csv_output)], capture_output=True, text=True)
        self.assertEqual(proc.returncode, 2)
        self.assertIn("Error: Report metrics", proc.stderr)
        self.assertNotIn("Traceback", proc.stderr)
        self.assertFalse(output.exists())
        self.assertFalse(csv_output.exists())

    def test_failed_atomic_replace_preserves_old_report(self):
        path = self.root / "result.json"
        path.write_text("old")
        with patch("benchmark.os.replace", side_effect=OSError("fixture")):
            with self.assertRaises(OSError):
                b.atomic_write(path, "new")
        self.assertEqual(path.read_text(), "old")
        self.assertEqual(list(self.root.iterdir()), [path])

    def test_json_csv_export_and_cli_input_protection(self):
        report = self.analyze("msBetweenPresents\n20\n")
        j, c = self.root / "report.json", self.root / "report.csv"
        b.write_reports(report, j, c)
        self.assertEqual(json.loads(j.read_text())["native_fps"], 50)
        row = next(csv.DictReader(io.StringIO(c.read_text())))
        self.assertEqual(row["metrics.samples"], "1")
        m = self.root / "metadata.json"
        m.write_text(json.dumps(metadata()))
        original = (self.root / "capture.csv").read_bytes()
        proc = subprocess.run([sys.executable, str(Path(b.__file__)), "analyze", str(self.root / "capture.csv"),
                               "--metadata", str(m), "--json-out", str(self.root / "capture.csv"),
                               "--csv-out", str(c)], capture_output=True)
        self.assertEqual(proc.returncode, 2)
        self.assertEqual((self.root / "capture.csv").read_bytes(), original)


if __name__ == "__main__":
    unittest.main()
