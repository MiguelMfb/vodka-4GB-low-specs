"""Opt-in Windows hardware sampling. Standard library, read-only APIs, no GUI.

DXGI CurrentUsage belongs to THIS diagnostic process, not the game or whole GPU.
Use game-emitted telemetry to assess the game's own residency pressure.
"""
import argparse
import csv
import ctypes as C
import io
import json
import os
from pathlib import Path
import struct
import tempfile
import time
import uuid

U32 = C.c_uint32
U64 = C.c_uint64
PTR = C.c_void_p
WINCALL = getattr(C, 'WINFUNCTYPE', C.CFUNCTYPE)


def cpu_percent(before, after):
    """GetSystemTimes kernel includes idle. Scope: primary processor group."""
    idle, kernel, user = (b - a for a, b in zip(before, after))
    total = kernel + user
    if min(idle, kernel, user) < 0 or total <= 0 or idle > total:
        return None
    return 100.0 * (total - idle) / total


def thread_percent(before, after, seconds):
    """One running logical CPU equals 100%, even on hybrid hardware."""
    if seconds <= 0 or after < before:
        return None
    return (after - before) / (seconds * 10_000_000) * 100.0


def parse_cpu_sets(data):
    rows, offset = [], 0
    while offset < len(data):
        if len(data) - offset < 8:
            raise ValueError('Truncated CPU set header')
        size, kind = struct.unpack_from('<II', data, offset)
        if size < 8 or size > len(data) - offset:
            raise ValueError('Invalid CPU set record size')
        if kind == 0:
            if size < 24:
                raise ValueError('Truncated CPU set record')
            ident, group, logical, core, cache, numa, efficiency, flags = struct.unpack_from('<IHBBBBBB', data, offset + 8)
            rows.append(dict(id=ident, group=group, logical=logical, core=core,
                             efficiency_class=efficiency, parked=bool(flags & 1)))
        offset += size
    classes = sorted({r['efficiency_class'] for r in rows})
    for row in rows:
        row['relative_class'] = ('homogeneous_or_unknown' if len(classes) < 2 else
                                 'higher_performance' if row['efficiency_class'] == classes[-1] else
                                 'higher_efficiency' if row['efficiency_class'] == classes[0] else 'intermediate')
    return rows


class Guid(C.Structure):
    _fields_ = [('data', C.c_ubyte * 16)]

    @classmethod
    def from_text(cls, text):
        return cls((C.c_ubyte * 16).from_buffer_copy(uuid.UUID(text).bytes_le))


class AdapterDesc(C.Structure):
    _fields_ = [('description', C.c_wchar * 128), ('vendor', U32), ('device', U32),
                ('subsys', U32), ('revision', U32), ('dedicated_video', C.c_size_t),
                ('dedicated_system', C.c_size_t), ('shared_system', C.c_size_t),
                ('luid', U64), ('flags', U32)]


class VideoInfo(C.Structure):
    _fields_ = [(n, U64) for n in ('budget', 'current_usage', 'available_reservation', 'current_reservation')]


class PerformanceInfo(C.Structure):
    _fields_ = [('cb', U32)] + [(n, C.c_size_t) for n in (
        'commit_total', 'commit_limit', 'commit_peak', 'physical_total', 'physical_available',
        'system_cache', 'kernel_total', 'kernel_paged', 'kernel_nonpaged', 'page_size')] + [
        ('handles', U32), ('processes', U32), ('threads', U32)]


class ThreadEntry(C.Structure):
    _fields_ = [('size', U32), ('usage', U32), ('thread_id', U32), ('process_id', U32),
                ('base_priority', C.c_int32), ('delta_priority', C.c_int32), ('flags', U32)]


def com_call(obj, index, result, args, *values):
    table = C.cast(obj, C.POINTER(C.POINTER(PTR))).contents
    return WINCALL(result, PTR, *args)(table[index])(obj, *values)


def release(obj):
    if obj:
        com_call(obj, 2, U32, [])


class WindowsMonitor:
    def __init__(self, process_id=None):
        if os.name != 'nt' or C.sizeof(PTR) != 8:
            raise RuntimeError('Windows x64 and Python x64 required')
        self.pid = process_id
        self.kernel = C.WinDLL('kernel32', use_last_error=True)
        self.psapi = C.WinDLL('psapi', use_last_error=True)
        self.kernel.GetSystemTimes.argtypes = [C.POINTER(U64)] * 3
        self.kernel.GetSystemCpuSetInformation.argtypes = [PTR, U32, C.POINTER(U32), PTR, U32]
        self.kernel.CreateToolhelp32Snapshot.argtypes = [U32, U32]
        self.kernel.CreateToolhelp32Snapshot.restype = PTR
        self.kernel.OpenThread.argtypes = [U32, C.c_int, U32]
        self.kernel.OpenThread.restype = PTR
        self.kernel.CloseHandle.argtypes = [PTR]
        self.kernel.GetThreadTimes.argtypes = [PTR] + [C.POINTER(U64)] * 4
        self.kernel.Thread32First.argtypes = [PTR, C.POINTER(ThreadEntry)]
        self.kernel.Thread32Next.argtypes = [PTR, C.POINTER(ThreadEntry)]
        self.psapi.GetPerformanceInfo.argtypes = [C.POINTER(PerformanceInfo), U32]
        self.adapters = []
        self.errors = []
        self._open_adapters()

    def _open_adapters(self):
        dxgi = C.WinDLL('dxgi')
        dxgi.CreateDXGIFactory1.argtypes = [C.POINTER(Guid), C.POINTER(PTR)]
        dxgi.CreateDXGIFactory1.restype = C.c_int32
        factory = PTR()
        if dxgi.CreateDXGIFactory1(C.byref(Guid.from_text('770aae78-f26f-4dba-a829-253c83d1b387')), C.byref(factory)) < 0:
            self.errors.append('DXGI factory unavailable')
            return
        try:
            index = 0
            while True:
                adapter = PTR()
                hr = com_call(factory, 12, C.c_int32, [U32, C.POINTER(PTR)], index, C.byref(adapter))
                if hr < 0:
                    if hr != -2005270526:  # DXGI_ERROR_NOT_FOUND
                        self.errors.append('DXGI enumeration failed: ' + str(hr))
                    break
                try:
                    desc = AdapterDesc()
                    if com_call(adapter, 10, C.c_int32, [C.POINTER(AdapterDesc)], C.byref(desc)) < 0:
                        self.errors.append('Adapter description unavailable')
                        index += 1
                        continue
                    a3 = PTR()
                    hr = com_call(adapter, 0, C.c_int32, [C.POINTER(Guid), C.POINTER(PTR)],
                                  C.byref(Guid.from_text('645967a4-1392-4310-a798-8053ce3e93fd')), C.byref(a3))
                    self.adapters.append((a3 if hr >= 0 else PTR(), dict(
                        index=index, name=desc.description, vendor_id=desc.vendor, software=bool(desc.flags & 2),
                        physical_dedicated_bytes=desc.dedicated_video,
                        shared_capacity_bytes=desc.shared_system)))
                finally:
                    release(adapter)
                index += 1
        finally:
            release(factory)

    def close(self):
        for obj, _ in self.adapters:
            release(obj)
        self.adapters = []

    def cpu_sets(self):
        size = U32()
        self.kernel.GetSystemCpuSetInformation(None, 0, C.byref(size), None, 0)
        if not size.value:
            raise OSError(C.get_last_error(), 'CPU set sizing failed')
        buffer = C.create_string_buffer(size.value)
        if not self.kernel.GetSystemCpuSetInformation(buffer, size.value, C.byref(size), None, 0):
            raise OSError(C.get_last_error(), 'CPU set enumeration failed')
        return parse_cpu_sets(buffer.raw[:size.value])

    def times(self):
        values = [U64() for _ in range(3)]
        if not self.kernel.GetSystemTimes(*(C.byref(v) for v in values)):
            raise OSError(C.get_last_error(), 'GetSystemTimes failed')
        return tuple(v.value for v in values)

    def threads(self):
        if self.pid is None:
            return {}
        snapshot = self.kernel.CreateToolhelp32Snapshot(4, 0)
        if snapshot == C.c_void_p(-1).value:
            raise OSError(C.get_last_error(), 'Thread snapshot failed')
        rows = {}
        try:
            entry = ThreadEntry(); entry.size = C.sizeof(entry)
            more = self.kernel.Thread32First(snapshot, C.byref(entry))
            while more:
                if entry.process_id == self.pid:
                    handle = self.kernel.OpenThread(0x0800, False, entry.thread_id)
                    if handle:
                        try:
                            values = [U64() for _ in range(4)]
                            if self.kernel.GetThreadTimes(handle, *(C.byref(v) for v in values)):
                                # Creation time avoids attributing recycled thread IDs to the old thread.
                                rows[(entry.thread_id, values[0].value)] = values[2].value + values[3].value
                        finally:
                            self.kernel.CloseHandle(handle)
                more = self.kernel.Thread32Next(snapshot, C.byref(entry))
        finally:
            self.kernel.CloseHandle(snapshot)
        return rows

    def memory(self):
        data = PerformanceInfo(); data.cb = C.sizeof(data)
        if not self.psapi.GetPerformanceInfo(C.byref(data), data.cb):
            raise OSError(C.get_last_error(), 'GetPerformanceInfo failed')
        return {n + '_bytes': getattr(data, n) * data.page_size for n in (
            'physical_total', 'physical_available', 'commit_total', 'commit_limit')}

    def gpu(self):
        rows = []
        for obj, desc in self.adapters:
            row = dict(desc)
            for group, name in [(0, 'local'), (1, 'nonlocal')]:
                info = VideoInfo()
                hr = com_call(obj, 14, C.c_int32, [U32, U32, C.POINTER(VideoInfo)], 0, group, C.byref(info)) if obj else -1
                row[name] = {n + '_bytes': getattr(info, n) for n, _ in info._fields_} if hr >= 0 else None
            row['usage_scope'] = 'diagnostic_process_only_not_game_or_adapter_total'
            rows.append(row)
        return rows


def collect(monitor, count, interval):
    topology = monitor.cpu_sets()
    before, threads, started = monitor.times(), monitor.threads(), time.monotonic()
    samples = []
    for _ in range(count):
        time.sleep(interval)
        after, latest, ended = monitor.times(), monitor.threads(), time.monotonic()
        elapsed = ended - started
        per_thread = [dict(thread_id=k[0], cpu_percent_one_logical_cpu=thread_percent(v, latest[k], elapsed))
                      for k, v in threads.items() if k in latest]
        samples.append(dict(utc=time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), interval_seconds=elapsed,
                            cpu_percent_primary_group=cpu_percent(before, after), process_id=monitor.pid,
                            threads=per_thread, memory=monitor.memory(), adapters=monitor.gpu(),
                            cpu_temperature_c=None, gpu_temperature_c=None, cpu_effective_mhz=None,
                            thermal_throttling=None, gpu_utilization_percent=None))
        before, threads, started = after, latest, ended
    return dict(schema_version=1, cpu_sets=topology, samples=samples, warnings=monitor.errors,
                unavailable_sensors=['CPU/GPU temperature', 'thermal throttling', 'CPU effective frequency',
                                     'GPU utilization', 'game-process DXGI residency'],
                notes=['Efficiency classes are relative, not vendor-specific P/E identities.',
                       'Thread utilization is execution-time share, not instruction throughput or core placement.',
                       'DXGI CurrentUsage/Budget describe this diagnostic process, never the game.',
                       'Shared capacity is not physical dedicated VRAM; no affinity or scheduler settings changed.'])


def csv_report(report):
    output = io.StringIO(newline='')
    writer = csv.writer(output)
    writer.writerow(['sample', 'utc', 'interval_seconds', 'cpu_percent_primary_group',
                     'physical_available_bytes', 'commit_total_bytes', 'commit_limit_bytes',
                     'adapter_index', 'adapter_name', 'physical_dedicated_bytes', 'shared_capacity_bytes',
                     'diagnostic_local_budget_bytes', 'diagnostic_local_usage_bytes',
                     'diagnostic_nonlocal_budget_bytes', 'diagnostic_nonlocal_usage_bytes'])
    for index, s in enumerate(report['samples']):
        for a in s['adapters'] or [{}]:
            writer.writerow([index, s['utc'], s['interval_seconds'], s['cpu_percent_primary_group'],
                             s['memory']['physical_available_bytes'], s['memory']['commit_total_bytes'],
                             s['memory']['commit_limit_bytes'], a.get('index'), a.get('name'),
                             a.get('physical_dedicated_bytes'), a.get('shared_capacity_bytes'),
                             (a.get('local') or {}).get('budget_bytes'), (a.get('local') or {}).get('current_usage_bytes'),
                             (a.get('nonlocal') or {}).get('budget_bytes'), (a.get('nonlocal') or {}).get('current_usage_bytes')])
    return output.getvalue()


def write_new(path, text):
    # Publish each complete file atomically and without replacing an earlier run.
    # Both paths share a directory/volume; hard-link creation is exclusive.
    path = Path(path)
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', newline='',
                                         dir=path.parent, delete=False) as target:
            temporary = Path(target.name)
            target.write(text)
            target.flush()
            os.fsync(target.fileno())
        os.link(temporary, path)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--samples', type=int, default=3)
    parser.add_argument('--interval', type=float, default=1)
    parser.add_argument('--process-id', type=int, help='Existing process to sample; never launches it')
    parser.add_argument('--output', type=Path, required=True, help='New report prefix; writes .json and .csv')
    args = parser.parse_args()
    if not 1 <= args.samples <= 3600 or not 0.1 <= args.interval <= 60:
        parser.error('samples must be 1..3600 and interval 0.1..60 seconds')
    if args.process_id is not None and args.process_id <= 0:
        parser.error('process-id must be positive')
    paths = [Path(str(args.output) + suffix) for suffix in ('.json', '.csv')]
    if any(p.exists() for p in paths):
        parser.error('output already exists; choose a new prefix')
    monitor = WindowsMonitor(args.process_id)
    try:
        report = collect(monitor, args.samples, args.interval)
    finally:
        monitor.close()
    write_new(paths[0], json.dumps(report, indent=2, ensure_ascii=False) + '\n')
    write_new(paths[1], csv_report(report))
    print('Wrote read-only diagnostic reports. DXGI usage scope: diagnostic process, not game.')


if __name__ == '__main__':
    main()
