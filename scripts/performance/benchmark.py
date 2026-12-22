#!/usr/bin/env python3
"""Offline PresentMon CSV analysis. No capture, process launch or settings writes.

Original implementation for VODKA LOW SPECS; GPL-3.0-or-later.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
import math
import os
from pathlib import Path
import statistics
import tempfile

SCHEMA = 1
FRAME_COLUMNS = ("MsBetweenPresents", "msBetweenPresents", "CPUFrameTime", "MsBetweenAppStart")
CONDITIONS = ("hardware", "driver", "windows", "resolution", "graphics_settings", "power_plan",
              "scene", "cache_state", "frame_generation", "frame_warp", "capture_tool_version")
COMPARISON_METRICS = ("fps_from_intervals", "frametime_mean_ms", "frametime_p95_ms", "frametime_p99_ms",
                      "one_percent_low_fps", "point_one_percent_low_fps")


def finite(value):
    """Reject booleans, NaNs, infinity and missing strings as measurements."""
    if isinstance(value, bool):
        return None
    try:
        n = float(value)
        return n if math.isfinite(n) else None
    except (TypeError, ValueError, OverflowError):
        return None


def percentile(values, p):
    """Linear interpolation at (n-1)*p, including endpoints."""
    ordered = sorted(values)
    index = (len(ordered) - 1) * p
    low = int(index)
    return ordered[low] + (ordered[math.ceil(index)] - ordered[low]) * (index - low)


def frame_stats(values):
    if not values:
        raise ValueError("No finite positive frame intervals in selected stream")
    total = math.fsum(values)
    ordered = sorted(values, reverse=True)
    def low(fraction):
        return 1000 / statistics.fmean(ordered[:max(1, math.ceil(len(values) * fraction))])
    result = {
        "samples": len(values), "interval_sum_seconds": total / 1000,
        "fps_from_intervals": 1000 * len(values) / total,
        "frametime_mean_ms": total / len(values),
        "frametime_p95_ms": percentile(values, .95),
        "frametime_p99_ms": percentile(values, .99),
        "one_percent_low_fps": low(.01), "point_one_percent_low_fps": low(.001),
    }
    for threshold, name in ((1000 / 30, "over_30fps_budget"), (50., "over_50ms")):
        slow = [v for v in values if v > threshold]
        result[name] = {"threshold_ms": threshold, "frames": len(slow),
                        "frame_fraction": len(slow) / len(values),
                        "interval_time_fraction": math.fsum(slow) / total}
    return result


def coach(metrics, telemetry):
    """Explain evidence; never turn a single noisy signal into a proven bottleneck."""
    advice = []
    def add(kind, evidence, recommendation):
        advice.append({"category": kind, "status": "signal_to_investigate", "evidence": evidence,
                       "recommendation": recommendation})
    if metrics["frametime_p99_ms"] > max(50, metrics["frametime_mean_ms"] * 2):
        add("frame_pacing", {"p99_ms": metrics["frametime_p99_ms"], "mean_ms": metrics["frametime_mean_ms"]},
            "Repetir escena con caché caliente y correlacionar los picos con carga de recursos y pipelines.")
    for used, limit, category in (("local_usage_bytes", "local_budget_bytes", "vram_pressure"),
                                   ("ram_used_bytes", "ram_total_bytes", "ram_pressure")):
        u, b = finite(telemetry.get(used)), finite(telemetry.get(limit))
        if u is not None and b is not None and u >= 0 and b > 0 and u / b >= .90:
            add(category, {used: u, limit: b, "ratio": u / b},
                "Contrastar uso y presupuesto durante la misma escena antes de reducir ajustes; no borrar cachés.")
    gpu = finite(telemetry.get("gpu_utilization_percent"))
    if gpu is not None and 95 <= gpu <= 100:
        add("gpu_load", {"gpu_utilization_percent": gpu},
            "Posible límite GPU: comparar resolución/escalado con el mismo recorrido. La carga sola no prueba el límite.")
    thread = finite(telemetry.get("busiest_logical_processor_percent"))
    if thread is not None and 95 <= thread <= 100:
        add("cpu_load", {"busiest_logical_processor_percent": thread},
            "Correlacionar saturación por hilo con GPU y frametime. No aplicar afinidad automática.")
    if telemetry.get("thermal_throttle_active") is True:
        add("thermal", {"thermal_throttle_active": True},
            "El sensor indica limitación térmica; correlacionar frecuencia efectiva, potencia y temperatura.")
    return {"recommendations": advice,
            "unresolved": "Sin sensores correlacionados no se determina causa, temperatura ni throttling; no se estiman ganancias."}


def analyze(csv_path, metadata, *, process_id=None, swap_chain=None, frame_column=None):
    if not isinstance(metadata, dict) or not isinstance(metadata.get("conditions"), dict):
        raise ValueError("Metadata must contain a conditions object")
    raw = Path(csv_path).read_bytes()
    reader = csv.DictReader(io.StringIO(raw.decode("utf-8-sig")))
    fields = reader.fieldnames or []
    if len(fields) != len(set(fields)):
        raise ValueError("Duplicate CSV column names")
    column = frame_column or next((c for c in FRAME_COLUMNS if c in fields), None)
    if column not in FRAME_COLUMNS or column not in fields:
        raise ValueError("Unsupported frame interval schema; expected " + ", ".join(FRAME_COLUMNS))
    rows = []
    for row in reader:
        if process_id is not None and row.get("ProcessID") != str(process_id):
            continue
        if swap_chain is not None and row.get("SwapChainAddress") != swap_chain:
            continue
        rows.append(row)
    for identity in ("ProcessID", "SwapChainAddress", "Application"):
        if identity in fields and len({row.get(identity) for row in rows}) > 1:
            raise ValueError(f"Mixed {identity}; select exactly one process/swap chain before analysis")
    values, rejected = [], 0
    types = set()
    for row in rows:
        if "FrameType" in fields:
            types.add((row.get("FrameType") or "").strip())
        value = finite(row.get(column))
        if value is None or value <= 0:
            rejected += 1
        else:
            values.append(value)
    metrics = frame_stats(values)
    conditions = metadata["conditions"]
    # FrameType values differ among PresentMon versions. A generated OR unknown
    # label never authorizes a native claim, even if a sidecar incorrectly says off.
    only_application_types = not types or types <= {"Application"}
    native = (conditions.get("frame_generation") == "off" and conditions.get("frame_warp") == "off"
              and metadata.get("gameplay") is True and only_application_types and rejected == 0)
    missing = [key for key in CONDITIONS if key not in conditions or conditions[key] in (None, "", "unknown")]
    telemetry = metadata.get("telemetry", {})
    if not isinstance(telemetry, dict):
        raise ValueError("telemetry must be an object")
    return {"schema_version": SCHEMA, "input_sha256": hashlib.sha256(raw).hexdigest(),
            "conditions": conditions, "missing_conditions": missing,
            "gameplay": metadata.get("gameplay") is True, "build_id": metadata.get("build_id"),
            "metric_domain": "application_present_intervals", "frame_column": column,
            "frame_types": sorted(types), "excluded_invalid_rows": rejected,
            "native_fps_eligible": native, "native_fps": metrics["fps_from_intervals"] if native else None,
            "metrics": metrics, "telemetry": telemetry, "coach": coach(metrics, telemetry),
            "notes": ["FPS=N/sum(intervals), not mean of instantaneous FPS.",
                      "Lows=1000/mean(slowest ceil(N*fraction) intervals); not inverse percentile.",
                      "Present intervals do not establish displayed/generated FPS or visual correctness.",
                      "Intervals describe selected valid samples; interval sum is not independently measured session duration.",
                      "Native eligibility relies on explicit user-supplied FG/Frame Warp OFF metadata and gameplay declaration."]}


def compare(a, b):
    missing = set()
    eligible = []
    for report in (a, b):
        if not isinstance(report, dict):
            raise ValueError("Report must be a JSON object")
        if type(report.get("schema_version")) is not int or report.get("schema_version") != SCHEMA:
            raise ValueError("Unsupported report schema")
        if not isinstance(report.get("conditions"), dict):
            raise ValueError("Missing report conditions")
        conditions = report["conditions"]
        for key in CONDITIONS:
            value = conditions.get(key)
            if value is not None and not isinstance(value, str):
                raise ValueError("Condition must be a string: " + key)
            if value is None or value.strip().lower() in ("", "unknown"):
                missing.add(key)
        if not isinstance(report.get("metrics"), dict):
            raise ValueError("Report metrics must be an object")
        for key in COMPARISON_METRICS:
            value = report["metrics"].get(key)
            if type(value) not in (int, float) or finite(value) is None or value <= 0:
                raise ValueError("Invalid comparison metric: " + key)
        if type(report.get("native_fps_eligible")) is not bool or type(report.get("gameplay")) is not bool:
            raise ValueError("Report eligibility/gameplay must be booleans")
        if report.get("frame_column") not in FRAME_COLUMNS:
            raise ValueError("Invalid report frame column")
        types = report.get("frame_types")
        invalid = report.get("excluded_invalid_rows")
        if not isinstance(types, list) or any(not isinstance(t, str) for t in types):
            raise ValueError("Report frame_types must be a string list")
        if type(invalid) is not int or invalid < 0:
            raise ValueError("Invalid excluded row count")
        eligible.append(report["native_fps_eligible"] and report["gameplay"]
                        and conditions.get("frame_generation") == "off" and conditions.get("frame_warp") == "off"
                        and invalid == 0 and set(types) <= {"Application"})
    mismatches = [key for key in CONDITIONS if a["conditions"].get(key) != b["conditions"].get(key)]
    missing = sorted(missing)
    comparable = (not mismatches and not missing and all(eligible)
                  and a["frame_column"] == b["frame_column"])
    result = {"schema_version": SCHEMA, "comparable": bool(comparable),
              "mismatched_conditions": mismatches, "missing_conditions": missing,
              "warning": "A single pair does not establish a performance improvement or absence of visual regressions."}
    if comparable:
        result["deltas_candidate_minus_control"] = {
            key: {"absolute": b["metrics"][key] - a["metrics"][key],
                  "percent": 100 * (b["metrics"][key] / a["metrics"][key] - 1)}
            for key in COMPARISON_METRICS}
    return result


def atomic_write(path, content):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    name = None
    try:
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", newline="", dir=path.parent,
                                         prefix="." + path.name + ".", delete=False) as out:
            name = out.name
            out.write(content)
            out.flush()
            os.fsync(out.fileno())
        os.replace(name, path)
    finally:
        if name and os.path.exists(name):
            os.unlink(name)


def write_reports(report, json_path, csv_path):
    if Path(json_path).resolve() == Path(csv_path).resolve():
        raise ValueError("JSON and CSV output paths must differ")
    def flatten(value, prefix=""):
        for key, item in value.items():
            name = prefix + key
            if isinstance(item, dict):
                yield from flatten(item, name + ".")
            else:
                yield name, item if not isinstance(item, list) else json.dumps(item, ensure_ascii=False)
    flat = dict(flatten(report))
    output = io.StringIO(newline="")
    writer = csv.DictWriter(output, fieldnames=list(flat))
    writer.writeheader()
    # Reports may contain operator-supplied strings. Prevent spreadsheet formula
    # interpretation without changing numbers or the canonical JSON data.
    writer.writerow({k: "'" + v if isinstance(v, str) and v.lstrip().startswith(("=", "+", "-", "@")) else v
                     for k, v in flat.items()})
    # Each file is atomically replaced. This pair is not a cross-file transaction.
    atomic_write(json_path, json.dumps(report, indent=2, ensure_ascii=False, allow_nan=False) + "\n")
    atomic_write(csv_path, output.getvalue())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("analyze")
    p.add_argument("input", type=Path)
    p.add_argument("--metadata", type=Path, required=True)
    p.add_argument("--process-id")
    p.add_argument("--swap-chain")
    p.add_argument("--frame-column", choices=FRAME_COLUMNS)
    p = sub.add_parser("compare")
    p.add_argument("control", type=Path)
    p.add_argument("candidate", type=Path)
    for p in sub.choices.values():
        p.add_argument("--json-out", type=Path, required=True)
        p.add_argument("--csv-out", type=Path, required=True)
    args = parser.parse_args()
    try:
        inputs = [args.input, args.metadata] if args.command == "analyze" else [args.control, args.candidate]
        for output in (args.json_out, args.csv_out):
            if output.resolve() in [p.resolve() for p in inputs]:
                raise ValueError("Output must not overwrite an input file")
        load = lambda path: json.loads(path.read_text(encoding="utf-8-sig"))
        if args.command == "analyze":
            report = analyze(args.input, load(args.metadata), process_id=args.process_id,
                             swap_chain=args.swap_chain, frame_column=args.frame_column)
        else:
            report = compare(load(args.control), load(args.candidate))
        write_reports(report, args.json_out, args.csv_out)
    except (OSError, ValueError, KeyError, TypeError) as error:
        parser.exit(2, f"Error: {error}\n")


if __name__ == "__main__":
    main()
