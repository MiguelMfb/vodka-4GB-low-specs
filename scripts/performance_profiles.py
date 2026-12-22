"""Generate opt-in profile files; never read or write a live launcher config."""
import argparse
import copy
import json
from pathlib import Path


def candidates(base):
    if not isinstance(base, dict) or not isinstance(base.get('settings'), dict) or not isinstance(base.get('launch'), dict):
        raise ValueError('Expected a standalone profile with launch and settings objects')
    result = {}
    for name in ('LOW SPEC 4GB', 'BALANCED', 'QUALITY', 'CUSTOM'):
        item = copy.deepcopy(base)
        item['name'] = name
        if name != 'CUSTOM':
            s = item['settings']
            s.update(frame_generation='off', frame_warp='off', frame_rate='30')
            s['upscaler_mode'] = {'LOW SPEC 4GB': 'performance', 'BALANCED': 'balanced', 'QUALITY': 'quality'}[name]
        result[name] = item
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--base', type=Path, required=True, help='Standalone exported profile JSON; not launcher-config.json')
    parser.add_argument('--out', type=Path, required=True, help='New directory; existing directories are refused')
    args = parser.parse_args()
    profiles = candidates(json.loads(args.base.read_text(encoding='utf-8-sig')))
    # Exclusive mkdir also prevents accidental replacement of an existing export.
    args.out.mkdir(parents=False, exist_ok=False)
    for name, profile in profiles.items():
        (args.out / (name + '.json')).write_text(json.dumps(profile, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print('Created four optional profiles. No active profile or settings changed.')


if __name__ == '__main__':
    main()
