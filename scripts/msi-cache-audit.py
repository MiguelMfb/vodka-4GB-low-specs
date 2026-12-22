#!/usr/bin/env python3
"""Audit committed cache inputs without opening or changing any user cache.

SHA-256 here is an inventory digest, not the runtime's BLAKE3 cache key.
Requires Python 3.11+ (tomllib), Git, and the pinned source objects locally.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tomllib

BASE = 'e71f45ab581e2a6e4562e3dd4413ee72a29add5b'
RC4 = '2c103816123d2fb1e4d79acba11674e3e5d9d4dc'
ROOT = Path(__file__).resolve().parents[1]
EXACT = {
    'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml',
    'apps/larp/build.rs',
    'crates/larp-gpu/src/shader_cache.rs',
    'crates/larp-gpu/src/shader_replace.rs',
    'crates/larp-gpu/src/retired_shaders.rs',
    'crates/larp-gpu/src/pipeline/blobs.rs',
    'crates/larp-gpu/src/pipeline/manifest.rs',
    'crates/larp-gpu/src/pipeline/created.rs',
    'crates/larp-gpu/src/pipeline/host.rs',
    'crates/larp-gpu/src/pipeline/samplers.rs',
    'crates/larp-gpu/src/pipeline/make.rs',
}
PREFIXES = ('crates/larp-shader/', 'crates/larp-pipeline/', 'shaders/')


def git(*args, data=None):
    return subprocess.check_output(['git', '-C', str(ROOT), *args], input=data)


def selected(path):
    return path in EXACT or path.startswith(PREFIXES)


def snapshot(revision):
    entries = {}
    for row in git('ls-tree', '-rz', '--full-tree', revision).split(b'\0'):
        if not row:
            continue
        header, raw_path = row.split(b'\t', 1)
        path = raw_path.decode('utf-8')
        if selected(path):
            mode, kind, oid = header.split()
            if kind != b'blob' or mode not in (b'100644', b'100755'):
                raise ValueError(f'ambiguous cache input: {path}')
            entries[path] = oid.decode('ascii')
    # One read-only batch: neither checkout filters nor CRLF conversion applies.
    output = git('cat-file', '--batch', data=''.join(oid+'\n' for oid in entries.values()).encode())
    contents = {}
    cursor = 0
    for path in entries:
        end = output.index(b'\n', cursor)
        _, kind, raw_length = output[cursor:end].split()
        if kind != b'blob':
            raise ValueError(f'non-blob input: {path}')
        length = int(raw_length)
        contents[path] = output[end+1:end+1+length]
        cursor = end+length+2
    return contents


def sha(data):
    return hashlib.sha256(data).hexdigest()


def dependency_closure(raw):
    """Canonical resolved translator package graph, matching the Rust scope.

    This does not reproduce the runtime hash algorithm. It tests equality of
    package records and resolved edges, including optional/build dependencies.
    """
    lock = tomllib.loads(raw.decode())
    if lock['version'] != 4:
        raise ValueError('expected Cargo.lock v4')
    packages, references = {}, {}
    for package in lock['package']:
        identity = (package['name'], package['version'], package.get('source', ''))
        if identity in packages:
            raise ValueError('duplicate package identity')
        packages[identity] = package
        name, version, source = identity
        keys = [name, f'{name} {version}']
        if source:
            keys.append(f'{name} {version} ({source.split("#", 1)[0]})')
        for key in keys:
            references[key] = identity if key not in references else None
    def resolve(key):
        identity = references.get(key)
        if identity is None:
            raise ValueError(f'missing or ambiguous dependency: {key}')
        return identity
    pending, closure = [resolve('larp-shader')], set()
    while pending:
        identity = pending.pop()
        if identity not in closure:
            closure.add(identity)
            pending.extend(resolve(dep) for dep in packages[identity].get('dependencies', []))
    rows = []
    for identity in sorted(closure):
        package = packages[identity]
        rows.append({'identity': identity, 'checksum': package.get('checksum', ''),
                     'dependencies': sorted(resolve(dep) for dep in package.get('dependencies', []))})
    return json.dumps(rows, ensure_ascii=False, separators=(',', ':')).encode()


def summarize(before, after):
    changed = [path for path in sorted(before.keys() | after.keys()) if before.get(path) != after.get(path)]
    return {'changed_count': len(changed), 'changed_paths': changed}


def audit(candidate):
    stable, rc4, current = map(snapshot, [BASE, RC4, candidate])
    dirty = [p for p in git('diff', '--name-only', candidate, '--').decode().splitlines() if selected(p)]
    untracked = [p for p in git('ls-files', '--others', '--exclude-standard').decode().splitlines() if selected(p)]
    if dirty or untracked:
        raise ValueError('commit cache-input edits before auditing the worktree: '+', '.join(dirty+untracked))
    inventory = {path: sha(data) for path, data in sorted(current.items())}
    closure = dependency_closure(current['Cargo.lock'])
    return {
        'format': 1,
        'scope': 'canonical Git blobs; selected worktree inputs verified clean against candidate',
        'algorithm': 'SHA-256 inventory only; not a runtime cache key',
        'base_revision': BASE,
        'rc4_revision': RC4,
        'candidate': 'worktree matching committed selected inputs',
        'inventory_sha256': sha(json.dumps(inventory, sort_keys=True, separators=(',', ':')).encode()),
        'translator_dependency_graph_sha256': sha(closure),
        'translator_dependency_graph_matches_stable': closure == dependency_closure(stable['Cargo.lock']),
        'stable_to_candidate': summarize(stable, current),
        'rc4_to_stable': summarize(rc4, stable),
        'files_sha256': inventory,
        'runtime_cache_acceptance': 'not measured: requires game containers, adapter, driver, settings and warm restart',
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate', default='HEAD')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--check', type=Path, help='compare with a previously generated inventory')
    args = parser.parse_args()
    report = audit(args.candidate)
    if args.check and json.loads(args.check.read_text(encoding='utf-8')) != report:
        raise SystemExit('Cache source inventory differs from the recorded manifest')
    text = json.dumps(report, ensure_ascii=False, indent=2)+'\n'
    if args.output:
        args.output.write_text(text, encoding='utf-8', newline='\n')
    print(json.dumps({key: report[key] for key in ('inventory_sha256', 'translator_dependency_graph_matches_stable', 'stable_to_candidate', 'rc4_to_stable')}, indent=2))


if __name__ == '__main__':
    main()
