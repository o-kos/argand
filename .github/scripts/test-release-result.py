"""Exercise the release gate against failed, cancelled, skipped and absent results."""

import itertools
from pathlib import Path
import subprocess
import unittest


SCRIPT = Path(__file__).with_name("release-result.sh")


class ReleaseResultTests(unittest.TestCase):
    def accepts(self, *arguments):
        result = subprocess.run(
            ["bash", str(SCRIPT), *arguments], capture_output=True, check=False
        )
        return result.returncode == 0

    def test_release_requires_every_platform_to_succeed(self):
        states = ("success", "failure", "cancelled", "skipped", "")
        for results in itertools.product(states, repeat=3):
            with self.subTest(results=results):
                self.assertEqual(
                    self.accepts(*results),
                    results == ("success", "success", "success"),
                )

    def test_incomplete_or_extra_arguments_cannot_pass(self):
        for arguments in [(), ("success",), ("success", "success"),
                          ("success", "success", "success", "extra")]:
            with self.subTest(arguments=arguments):
                self.assertFalse(self.accepts(*arguments))


if __name__ == "__main__":
    unittest.main()
