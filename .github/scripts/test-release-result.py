"""Exercise the release gate against failed, cancelled, skipped and absent results.

The results are those of the three packaging platforms and of the packaging
workflow itself. Also require the packaging workflow to hand each platform's
result to the workflows that gate on it: a reused workflow passes on only the
outputs it declares, and an undeclared one reaches the gate as absent.
"""

import itertools
from pathlib import Path
import re
import subprocess
import unittest


SCRIPT = Path(__file__).with_name("release-result.sh")
WORKFLOWS = Path(__file__).parents[1] / "workflows"
PLATFORMS = ("linux", "windows", "macos")
STATES = ("success", "failure", "cancelled", "skipped", "")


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

    def test_release_requires_every_platform_and_the_workflow_to_succeed(self):
        # The outputs of a reused workflow are set even when one of its steps
        # fails, so the workflow's own result decides too.
        for results in itertools.product(STATES, repeat=len(PLATFORMS) + 1):
            with self.subTest(results=results):
                self.assertEqual(self.accepts(*results), results == ("success",) * 4)

    def test_incomplete_or_extra_arguments_cannot_pass(self):
        for count in (0, 1, 2, 3, 5):
            with self.subTest(count):
                self.assertFalse(self.accepts(*("success",) * count))

    def test_packaging_checks_platforms_before_the_caller_checks_the_workflow(self):
        package = (WORKFLOWS / "package.yml").read_text()
        lines = nested(package, "jobs", "result")
        commands = [line.strip() for line in lines if line.lstrip().startswith("run:")]
        self.assertEqual(commands, [
            'run: bash .github/scripts/ci-result.sh true "$LINUX_RESULT" "$WINDOWS_RESULT" "$MACOS_RESULT"',
        ])
        for platform in PLATFORMS:
            self.assertIn(f"{platform.upper()}_RESULT: ${{{{ needs.{platform}.result }}}}",
                          [line.strip() for line in lines])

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
        for caller, gate in (("ci.yml", "result"), ("release.yml", "publish")):
            text = (WORKFLOWS / caller).read_text()
            read = set(re.findall(r"needs\.package\.outputs\.(\w+)", text))
            self.assertEqual(read, set(PLATFORMS), caller)
            # The gate is handed each platform's result and the workflow's own,
            # in that order.
            lines = nested(text, "jobs", gate)
            environment = dict(re.findall(r"^\s+(\w+): \$\{\{ (.+?) \}\}\s*$",
                                          "\n".join(lines), re.MULTILINE))
            passed = [line for line in lines if "release-result.sh" in line]
            self.assertEqual(len(passed), 1, caller)
            handed = [environment[name] for name in re.findall(r'"\$(\w+)"', passed[0])]
            self.assertEqual(handed, [f"needs.package.outputs.{platform}" for platform in PLATFORMS]
                             + ["needs.package.result"], caller)


if __name__ == "__main__":
    unittest.main()
