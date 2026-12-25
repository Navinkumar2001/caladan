import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from tools.check_release import check


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        (self.root / "pyproject.toml").write_text('[project]\nversion = "1.2.3"\n')
        self.citation = self.root / "CITATION.cff"
        self.citation.write_text("version: 1.2.3\ndate-released: 2026-01-02\n")
        (self.root / "CHANGELOG.md").write_text(
            "## Unreleased\n\n## 1.2.3 - 2026-01-02\n"
        )

    def test_matching_metadata(self):
        check(self.root, "v1.2.3")

    def test_wrong_tag(self):
        with self.assertRaisesRegex(ValueError, "expected tag"):
            check(self.root, "v1.2.4")

    def test_inconsistent_citation(self):
        for contents, message in (
            ("version: 1.2.4", "version"),
            ("version: 1.2.3", "date-released"),
            ("version: 1.2.3\ndate-released: 2026-02-30", "date-released"),
            ("version: 1.2.3\ndate-released: 2026-01-03", "CHANGELOG"),
        ):
            with self.subTest(contents=contents):
                self.citation.write_text(contents)
                with self.assertRaisesRegex(ValueError, message):
                    check(self.root, "v1.2.3")
