"""Run a user-specified command with one reversible scheduling experiment.

No config edits, affinity, priority changes or shader preparation. The child must
be the engine command, not the launcher, which sanitizes managed environment.
"""
import argparse
import os
import subprocess


def child_environment(mode, source):
    env = dict(source)
    if mode == 'inline':
        env['LARP_DEFER_LISTS'] = '0'
    return env


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--mode', choices=('control', 'inline'), required=True)
    p.add_argument('command', nargs=argparse.REMAINDER)
    args = p.parse_args()
    command = args.command[1:] if args.command[:1] == ['--'] else args.command
    if not command:
        p.error('Specify engine and arguments after --; no command is launched automatically')
    raise SystemExit(subprocess.run(command, env=child_environment(args.mode, os.environ), shell=False).returncode)


if __name__ == '__main__':
    main()
