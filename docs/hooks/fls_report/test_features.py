import tempfile
import unittest
from pathlib import Path
from unittest import mock

import features
import report

REPO_ROOT = Path(__file__).resolve().parents[3]

IDS = """# fls-revision: 0123456789abcdef
# chapter: values\tValues
fls_v1\tvalues\tstatics\tStatics\t
fls_v2\tvalues\tconstants\tConstants\t
"""

TABLES = """
[tables.types]
page = "language.md"
"""

PAGES = {
    "language.md": "# Language\n\n## Types {#types}\n\n<!-- fls-features: types -->\n",
    "reference.md": "# Index\n\n<!-- fls-features: index -->\n",
}

# A test as (path, rows it names, tier, classification).
Test = tuple[str, list[str], str, str]


def make_report(tests: list[Test]) -> report.Report:
    headers, entries = {}, {}
    for path, rows, tier, classification in tests:
        headers[path] = report.Header("T", ["fls_v1"], {"lean": tier}, {}, {}, rows)
        entries[path] = report.TestEntry(path, "checked", tier, classification, "T", ["fls_v1"], None)
    backends = {"lean": report.Backend("lean", {}, entries)} if entries else {}
    return report.Report(report.parse_id_list(IDS), backends, [], [], headers=headers)


def make(
    tests: list[Test], rows: str, pages: dict[str, str] = PAGES, tables: str = TABLES
) -> features.Features:
    parsed_tables, parsed_rows = features.parse(tables + rows)
    return features.build(make_report(tests), parsed_tables, parsed_rows, pages)


def row(id: str = "r", scope: str = "supported", extra: str = 'table = "types"') -> str:
    return f'\n[rows.{id}]\nlabel = "R"\nscope = "{scope}"\n{extra}\n'


def tests_of(*classifications: str, row_id: str = "r") -> list[Test]:
    """One test naming the row per classification, the tier following from it."""
    tier = {"supported": "supported", "planned": "supported", "unconfirmed": "supported"}
    return [
        (f"values/statics/t{i}", [row_id], tier.get(c, "unsupported"), c)
        for i, c in enumerate(classifications)
    ]


def status_cell(tests: list[Test], scope: str = "supported") -> str:
    f = make(tests, row(scope=scope))
    return features.cell(f, f.rows["r"], "lean")


def span(status: str) -> str:
    return f'<span class="fls-status {features.STATUS_CLASSES[status]}">{status}</span>'


PLANNED_LINK = "../lean/support.md#planned"
UNCONFIRMED_LINK = "../lean/support.md#unconfirmed"


class CellTest(unittest.TestCase):
    def test_untested_unsupported_row(self):
        self.assertEqual(status_cell([], "unsupported"), span("Unsupported"))

    def test_untested_row(self):
        self.assertEqual(status_cell([], "partial"), span("Not tested"))

    def test_unexpectedly_accepted(self):
        self.assertEqual(
            status_cell(tests_of("supported", report.UNEXPECTED), "partial"),
            span(report.UNEXPECTED),
        )

    def test_only_unsupported_tests(self):
        self.assertEqual(status_cell(tests_of("unsupported"), "partial"), span("Unsupported"))

    def test_unsupported_test_gives_partial(self):
        self.assertEqual(
            status_cell(tests_of("supported", "unsupported"), "partial"), span("Partial")
        )

    def test_partial_scope_caps_supported_tests(self):
        self.assertEqual(status_cell(tests_of("supported", "supported"), "partial"), span("Partial"))

    def test_partial_with_counts(self):
        self.assertEqual(
            status_cell(tests_of("supported", "planned", "unconfirmed", "unsupported"), "partial"),
            span("Partial")
            + f", [1 of 3 planned]({PLANNED_LINK}), [1 of 3 unconfirmed]({UNCONFIRMED_LINK})",
        )

    def test_supported(self):
        self.assertEqual(status_cell(tests_of("supported", "supported")), span("Supported"))

    def test_planned(self):
        self.assertEqual(status_cell(tests_of("planned", "planned")), span("Planned"))

    def test_unconfirmed(self):
        self.assertEqual(status_cell(tests_of("unconfirmed")), span("Unconfirmed"))

    def test_planned_and_unconfirmed(self):
        self.assertEqual(
            status_cell(tests_of("planned", "unconfirmed")),
            span("Planned")
            + f", [1 of 2 planned]({PLANNED_LINK}), [1 of 2 unconfirmed]({UNCONFIRMED_LINK})",
        )

    def test_supported_with_counts(self):
        self.assertEqual(
            status_cell(tests_of("supported", "supported", "planned")),
            span("Supported") + f", [1 of 3 planned]({PLANNED_LINK})",
        )
        self.assertEqual(
            status_cell(tests_of("supported", "unconfirmed")),
            span("Supported") + f", [1 of 2 unconfirmed]({UNCONFIRMED_LINK})",
        )


class OverrideTest(unittest.TestCase):
    ROWS = row(extra='table = "types"\noverride.lean = { status = "No effect", note = "Use `hax.toml`." }') + row("s")

    def test_override_replaces_its_backend_only(self):
        with mock.patch.dict(report.SCALES, {"other": None}):
            f = make(tests_of("planned") + tests_of("planned", row_id="s"), self.ROWS)
            self.assertIn("No effect", features.cell(f, f.rows["r"], "lean"))
            self.assertEqual(features.cell(f, f.rows["r"], "other"), span("Not tested"))
            self.assertEqual(features.cell(f, f.rows["s"], "lean"), span("Planned"))

    def test_note_is_hover_text(self):
        f = make([], self.ROWS)
        self.assertEqual(
            features.cell(f, f.rows["r"], "lean"),
            '<span class="fls-status fls-no-effect fls-reason" title="Use hax.toml.">No effect</span>',
        )


class ValidationTest(unittest.TestCase):
    def assertFails(self, message: str, tests: list[Test], rows: str, **kwargs):
        with self.assertRaises(ValueError) as e:
            make(tests, rows, **kwargs)
        self.assertIn(message, str(e.exception))

    def test_unsupported_row_with_supported_test(self):
        self.assertFails("tier `supported`", tests_of("planned"), row(scope="unsupported"))

    def test_unknown_row(self):
        self.assertFails("which features.toml lacks", tests_of("supported", row_id="x"), row())

    def test_unknown_table(self):
        self.assertFails("has no entry in `[tables]`", [], row(extra='table = "other"'))

    def test_table_without_marker(self):
        pages = {"language.md": "no marker"}
        self.assertFails("0 markers", [], row(), pages=pages)

    def test_table_with_two_markers(self):
        pages = {"language.md": "<!-- fls-features: types -->\n" * 2}
        self.assertFails("2 markers", [], row(), pages=pages)

    def test_row_without_table_and_see(self):
        self.assertFails("needs `see`", [], row(extra=""))

    def test_row_id_is_a_heading_anchor(self):
        self.assertFails("heading anchor", [], row("types"))

    def test_marker_naming_an_unknown_table(self):
        pages = {**PAGES, "idioms.md": "<!-- fls-features: other -->"}
        self.assertFails("names the table `other`", [], row(), pages=pages)

    def test_index_is_no_table_name(self):
        tables = TABLES + '\n[tables.index]\npage = "reference.md"\n'
        self.assertFails("not a valid table name", [], row(), tables=tables)

    def test_override_without_runner(self):
        rows = row(extra='table = "types"\noverride.coq = { status = "Planned", note = "n" }')
        self.assertFails("has no runner", [], rows)

    def test_override_without_note(self):
        rows = row(extra='table = "types"\noverride.lean = { status = "Planned" }')
        self.assertFails("needs `status` and `note`", [], rows)

    def test_unknown_scope(self):
        self.assertFails("not one of", [], row(scope="planned"))


class RenderTest(unittest.TestCase):
    ROWS = (
        '\n[rows.closures]\nlabel = "Closures"\nscope = "supported"\ntable = "types"\n'
        'notes = "A | B"\nsee = ["[idioms](idioms.md)"]\n'
        '\n[rows.try]\nlabel = "`?` operator"\nscope = "supported"\ntable = "types"\n'
        '\n[rows.non_exhaustive]\nlabel = "#[non_exhaustive]"\nscope = "supported"\n'
        'see = ["[the Rust subset](language.md)"]\n'
    )
    TESTS: list[Test] = [
        ("values/statics/a", ["closures"], "supported", "supported"),
        ("values/statics/b", [], "supported", "planned"),
        ("values/statics/c", [], "supported", "supported"),
        ("values/constants/d", [], "supported", "supported"),
    ]

    def setUp(self):
        # The expected tables have the column of the Lean backend only.
        patch = mock.patch.object(report, "SCALES", {"lean": report.SCALES["lean"]})
        patch.start()
        self.addCleanup(patch.stop)
        self.features = make(self.TESTS, self.ROWS)

    def test_table(self):
        self.assertEqual(
            features.render_table(self.features, "types"),
            "| Feature | Lean | Notes |\n| --- | --- | --- |\n"
            + f"| Closures[](){{ #closures }} | {span('Supported')} | A \\| B |\n"
            + f"| `?` operator[](){{ #try }} | {span('Not tested')} |  |\n\n",
        )

    def test_automatic_rows(self):
        automatic = {r.id: r for r in self.features.automatic}
        self.assertEqual(list(automatic), ["values/constants", "values/statics"])
        statics = automatic["values/statics"]
        self.assertEqual(statics.label, "Statics")
        self.assertEqual(statics.tests, ["values/statics/b", "values/statics/c"])
        self.assertEqual(statics.see, ["[Lean](../lean/support.md#values)"])
        self.assertEqual(
            features.cell(self.features, statics, "lean"),
            span("Supported") + f", [1 of 2 planned]({PLANNED_LINK})",
        )

    def test_index(self):
        index = features.render_index(self.features)
        lines = index.splitlines()[2:-1]
        self.assertEqual(
            [line.split(" | ")[0] for line in lines],
            [
                "| [Closures](language.md#closures): [idioms](idioms.md)",
                "| Constants: [Lean](../lean/support.md#values)",
                "| #[non_exhaustive]: [the Rust subset](language.md)",
                "| [`?` operator](language.md#try)",
                "| Statics: [Lean](../lean/support.md#values)",
            ],
        )

    def test_render_page(self):
        page = features.render_page(self.features, "manual/input-language/language.md", PAGES["language.md"])
        self.assertNotIn("fls-features", page)
        self.assertIn("| Feature | Lean | Notes |", page)
        index = features.render_page(self.features, "manual/input-language/reference.md", PAGES["reference.md"])
        self.assertIn("| Feature | Lean |\n", index)

    def test_pages_outside_the_chapter_are_left_alone(self):
        text = "<!-- fls-features: types -->"
        self.assertEqual(features.render_page(self.features, "manual/lean/index.md", text), text)

    def test_page_unchanged_without_inputs(self):
        with tempfile.TemporaryDirectory() as root:
            self.assertIsNone(features.load(Path(root), make_report([])))
        text = PAGES["language.md"]
        self.assertEqual(features.render_page(None, "manual/input-language/language.md", text), text)


@unittest.skipUnless((REPO_ROOT / features.FEATURES).exists(), "no feature data")
class CommittedFilesTest(unittest.TestCase):
    def test_load_and_render(self):
        data = features.load(REPO_ROOT, report.load(REPO_ROOT))
        chapter = REPO_ROOT / "docs" / features.CHAPTER
        for page in chapter.glob("*.md"):
            text = features.render_page(data, features.CHAPTER + page.name, page.read_text())
            self.assertNotIn("fls-features", text)


if __name__ == "__main__":
    unittest.main()
