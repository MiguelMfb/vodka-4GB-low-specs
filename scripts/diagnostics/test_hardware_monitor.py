import csv
import io
import json
import struct
import tempfile
import unittest
from pathlib import Path

from hardware_monitor import cpu_percent, parse_cpu_sets, thread_percent, write_new, csv_report


def record(efficiency, ident=0):
    return struct.pack('<IIIHBBBBBBIQ', 32, 0, ident, 0, ident, ident, 0, 0, efficiency, 0, 0, 0)


class DiagnosticTests(unittest.TestCase):
    def test_cpu_kernel_includes_idle(self):
        self.assertEqual(cpu_percent((10, 20, 30), (30, 60, 70)), 75)
        self.assertIsNone(cpu_percent((1, 1, 1), (0, 0, 0)))
        self.assertIsNone(cpu_percent((0, 0, 0), (0, 0, 0)))

    def test_cpu_classes_are_relative(self):
        rows = parse_cpu_sets(record(0) + record(8, 1))
        self.assertEqual([r['relative_class'] for r in rows], ['higher_efficiency', 'higher_performance'])
        self.assertEqual(parse_cpu_sets(record(8))[0]['relative_class'], 'homogeneous_or_unknown')

    def test_variable_size_and_unknown_cpu_records(self):
        unknown = struct.pack('<II', 12, 99) + bytes(4)
        extended = bytearray(record(2) + bytes(8)); struct.pack_into('<I', extended, 0, 40)
        self.assertEqual(len(parse_cpu_sets(unknown + extended)), 1)
        for bad in [bytes(3), struct.pack('<II', 0, 0), record(0)[:-1]]:
            with self.assertRaises(ValueError):
                parse_cpu_sets(bad)

    def test_thread_share_and_recycled_counter(self):
        self.assertEqual(thread_percent(0, 10_000_000, 1), 100)
        self.assertIsNone(thread_percent(2, 1, 1))
        self.assertIsNone(thread_percent(1, 2, 0))

    def test_output_never_overwrites(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'report.json'
            write_new(path, '{}')
            with self.assertRaises(FileExistsError):
                write_new(path, 'changed')
            self.assertEqual(json.loads(path.read_text()), {})

    def test_csv_missing_gpu_stays_empty(self):
        report = {'samples': [dict(utc='test', interval_seconds=1, cpu_percent_primary_group=5,
                                  memory=dict(physical_available_bytes=1, commit_total_bytes=2, commit_limit_bytes=3), adapters=[])]}
        row = list(csv.DictReader(io.StringIO(csv_report(report))))[0]
        self.assertEqual(row['diagnostic_local_usage_bytes'], '')
        self.assertNotIn('game', row)


if __name__ == '__main__':
    unittest.main()
