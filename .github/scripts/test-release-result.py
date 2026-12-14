"""Exercise the release gate against failed, cancelled, skipped and absent results.

Also require the packaging workflow to hand each platform's result to the
workflows that gate on it: a reused workflow passes on only the outputs it
declares, and an undeclared one reaches the gate as absent.
"""

import itertools
from pathlib import Path
import re
import subprocess
import unittest


SCRIPT = Path(__file__).with_name("release-result.sh")
WORKFLOWS = Path(__file__).parents[1] / "workflows"
PLATFORMS = ("linux", "windows", "macos")


def nested(text, *path):
    """The lines under a path of keys that stand alone on their lines, by indentation."""
    lines = text.splitlines()

    def end_of(start, depth):
        """Where the lines nested deeper than `depth` end, comments left aside."""
        return next((index for index in range(start, len(lines))
                     if lines[index].strip() and not lines[index].strip().startswith("#")
                     and len(re.match(r"\s*", lines[index]).group()) <= depth), len(lines))

    # A key is looked for inside the block of its parent only.
    at, depth = 0, -1
    for key in path:
        for at in range(at, end_of(at, depth)):
            indent = len(re.match(r"\s*", lines[at]).group())
            if indent > depth and lines[at].strip() == f"{key}:":
                depth = indent
                break
        else:
            return []
        at += 1
    return lines[at:end_of(at, depth)]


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

    def test_the_packaging_workflow_hands_each_platform_s_result_to_its_callers(self):
        package = (WORKFLOWS / "package.yml").read_text()
        declared = [line.strip() for line in nested(package, "on", "workflow_call", "outputs")]
        reported = [line.strip() for line in nested(package, "jobs", "result", "outputs")]
        for platform in PLATFORMS:
            with self.subTest(platform=platform):
                self.assertTrue(nested(package, "jobs", platform))
                self.assertIn(f"{platform}: ${{{{ needs.{platform}.result }}}}", reported)
                self.assertIn(f"{platform}:", declared)
                self.assertIn(f"value: ${{{{ jobs.result.outputs.{platform} }}}}", declared)
        for caller in ("ci.yml", "release.yml"):
            read = set(re.findall(r"needs\.package\.outputs\.(\w+)",
                                  (WORKFLOWS / caller).read_text()))
            self.assertEqual(read, set(PLATFORMS), caller)


if __name__ == "__main__":
    unittest.main()
