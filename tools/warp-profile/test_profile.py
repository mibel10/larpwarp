from pathlib import Path
import tempfile
import unittest

from warp_profile import inventory, report


class ProfileTests(unittest.TestCase):
    def test_include_tree_handles_cycle_and_ignores_comments(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp)
            (p / "0000000000000001.compute.hlsl").write_text('#include "a.hlsli"')
            (p / "a.hlsli").write_text('#include "b.hlsli"')
            (p / "b.hlsli").write_text('#include "a.hlsli"\nRayQuery<RAY_FLAG_NONE> q;')
            (p / "0000000000000002.pixel.hlsl").write_text('// TraceRayInline')
            entries = inventory(p)["entries"]
            self.assertEqual(entries[0]["rt_sources"], ["b.hlsli"])
            self.assertEqual(entries[1]["rt_sources"], [])

    def test_groups_shared_draw_timing_instead_of_double_counting(self):
        result = report([
            "DEBUG slow list command, 3.0 ms: draw 4 shaders=[1234567890abcdef,0123456789abcdef] targets [truncated",
            "DEBUG slow list command, 5.0 ms: draw 8 | 1234567890abcdef: | 0123456789abcdef:",
            "DEBUG slow list command, 9.0 ms: Fill buffer",
            "not a timing line | 1234567890abcdef:",
        ], 20)
        self.assertEqual(result["unattributed_samples"], 1)
        self.assertEqual(result["top"][0]["logged_ms"], 8.0)
        self.assertEqual(len(result["top"][0]["hashes"]), 2)


if __name__ == "__main__":
    unittest.main()
