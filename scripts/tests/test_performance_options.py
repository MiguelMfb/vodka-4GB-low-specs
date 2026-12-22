import importlib.util
from pathlib import Path
import unittest


def module(name):
    path = Path(__file__).resolve().parents[1] / (name + '.py')
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Options(unittest.TestCase):
    def test_custom_and_unknown_fields_preserved(self):
        base = {'name': 'User', 'launch': {'resolution': '1280x720', 'unknown': 3}, 'settings': {'frame_generation': '2x', 'texture_quality': 'medium'}}
        result = module('performance_profiles').candidates(base)
        self.assertEqual(result['CUSTOM']['settings'], base['settings'])
        self.assertEqual(base['name'], 'User')
        for name in ('LOW SPEC 4GB', 'BALANCED', 'QUALITY'):
            self.assertEqual(result[name]['launch'], base['launch'])
            self.assertEqual(result[name]['settings']['texture_quality'], 'medium')
            self.assertEqual(result[name]['settings']['frame_generation'], 'off')
            self.assertEqual(result[name]['settings']['frame_warp'], 'off')
        result['CUSTOM']['launch']['unknown'] = 9
        self.assertEqual(base['launch']['unknown'], 3)

    def test_live_config_rejected(self):
        with self.assertRaises(ValueError):
            module('performance_profiles').candidates({'profiles': {}})

    def test_environment_is_child_only(self):
        original = {'LARP_DEFER_LISTS': 'auto', 'KEEP': 'yes'}
        fn = module('performance_experiment').child_environment
        self.assertEqual(fn('control', original), original)
        self.assertEqual(fn('inline', original)['LARP_DEFER_LISTS'], '0')
        self.assertEqual(original['LARP_DEFER_LISTS'], 'auto')
        self.assertEqual(fn('inline', original)['KEEP'], 'yes')


if __name__ == '__main__':
    unittest.main()
