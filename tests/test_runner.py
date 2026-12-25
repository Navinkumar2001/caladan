import io
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from tempfile import TemporaryDirectory
from threading import Event
from unittest import mock

from tools import test as runner

CASE = (
    "import unittest\nclass T(unittest.TestCase):\n    def test_a(self):\n        {}\n"
)


class RunnerTests(unittest.TestCase):
    def run_files(self, *arguments, **bodies):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "tests").mkdir()
            for name, body in bodies.items():
                (root / "tests" / f"test_{name}.py").write_text(CASE.format(body))
            output = io.StringIO()
            with mock.patch.object(runner, "ROOT", root), redirect_stdout(output):
                code = runner.main(["-j", "2", *arguments])
        return code, output.getvalue()

    def test_reports_fast_failure_before_first_file_finishes(self):
        reported = Event()
        output = io.StringIO()

        def run(path):
            if path.name == "test_a.py":
                self.assertTrue(reported.wait(timeout=5))
            return path.name, 1, f"details for {path.name}", 0.0

        def report(*args, **kwargs):
            print(*args, file=output, **kwargs)
            if args == ("details for test_b.py",):
                reported.set()

        with (
            mock.patch.object(runner, "run", run),
            mock.patch.object(runner, "print", report, create=True),
        ):
            code, _ = self.run_files(a="pass", b="pass")
        self.assertTrue(code)
        log = output.getvalue()
        self.assertLess(log.index("details for test_b.py"), log.index("test_a.py"))
        self.assertTrue(
            log.endswith("Rerun with python tools/test.py test_a.py test_b.py\n")
        )

    def test_every_file_runs(self):
        code, output = self.run_files(a="pass", b="pass")
        self.assertFalse(code)
        self.assertIn("2 files", output)

    def test_failures_are_reported(self):
        for body in ("self.fail('reason')", "import os; os._exit(3)"):
            with self.subTest(body=body):
                code, output = self.run_files(a="pass", b=body)
                self.assertTrue(code)
                self.assertIn("FAILED test_b.py", output)

    def test_skips_fail_only_on_request(self):
        code, output = self.run_files(a="self.skipTest('needs x')")
        self.assertFalse(code)
        self.assertIn("skipped 'needs x'", output)
        code, output = self.run_files("--no-skips", a="self.skipTest('needs x')")
        self.assertTrue(code)

    def test_unknown_and_empty_files_fail(self):
        with self.assertRaises(SystemExit), redirect_stderr(io.StringIO()):
            self.run_files("test_b.py", a="pass")
        code, output = self.run_files(a="pass\ndel T")
        self.assertTrue(code)


if __name__ == "__main__":
    unittest.main()
