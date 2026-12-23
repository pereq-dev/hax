"""Renders the feature tables of the input-language chapter from its feature
data and the FLS results: the rows of `features.toml`, the tests that name
them with `@feature`, and the stages of these tests on every backend."""

from __future__ import annotations

import html
import re
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

import report

# The chapter, relative to the docs directory, and its feature data.
CHAPTER = "manual/input-language/"
FEATURES = "docs/manual/input-language/features.toml"

# The support page of a backend, relative to the pages of the chapter.
SUPPORT = "../{backend}/support.md"

MARKER = re.compile(r"<!--\s*fls-features:\s*([^\s>]+)\s*-->")
INDEX = "index"

SCOPES = ("supported", "partial", "unsupported")

# The column header of every backend with a runner.
BACKEND_LABELS = {"lean": "Lean", "fstar": "F\\*"}

# The classification of a supported test whose guard the oracle of its backend
# does not decide.
UNCONFIRMED = "unconfirmed"

SUPPORTED = "Supported"
PARTIAL = "Partial"
PLANNED = "Planned"
UNSUPPORTED = "Unsupported"
UNCONFIRMED_STATUS = "Unconfirmed"
NOT_TESTED = "Not tested"

# The colour class of each cell text, styled by the report stylesheet. An
# override may state any text; one outside this table is shown uncoloured.
STATUS_CLASSES = {
    SUPPORTED: "fls-supported",
    PARTIAL: "fls-partial",
    PLANNED: "fls-planned",
    UNSUPPORTED: "fls-out-of-scope",
    UNCONFIRMED_STATUS: "fls-unconfirmed",
    NOT_TESTED: "fls-not-tested",
    "No effect": "fls-no-effect",
    report.UNEXPECTED: "fls-unexpected",
}

# An explicit anchor of a heading, as in `## Types {#types}`.
HEADING_ANCHOR = re.compile(r"^#+\s.*\{[^}]*#([\w-]+)[^}]*\}\s*$", re.MULTILINE)
# Leading characters of a label that the index order ignores.
LEADING = re.compile(r"^[^0-9A-Za-z]+")


@dataclass
class Override:
    status: str
    note: str


@dataclass
class Row:
    id: str
    label: str
    scope: str
    table: str | None = None
    notes: str | None = None
    see: list[str] = field(default_factory=list)
    overrides: dict[str, Override] = field(default_factory=dict)
    # The paths of the tests that name the row.
    tests: list[str] = field(default_factory=list)


@dataclass
class Features:
    report: report.Report
    # The page of every table, by table name.
    tables: dict[str, str]
    rows: dict[str, Row]
    # The rows of the tests without a `@feature` line, one per section.
    automatic: list[Row]


# ----------------------------------------------------------------- loading


def parse(text: str) -> tuple[dict[str, str], dict[str, Row]]:
    """The tables and rows of `features.toml`."""
    data = tomllib.loads(text)
    tables = {name: entry["page"] for name, entry in data.get("tables", {}).items()}
    rows = {}
    for id, entry in data.get("rows", {}).items():
        overrides = {}
        for backend, o in entry.get("override", {}).items():
            if "status" not in o or "note" not in o:
                raise ValueError(f"features.toml: the {backend} override of `{id}` needs `status` and `note`")
            overrides[backend] = Override(o["status"], o["note"])
        rows[id] = Row(
            id,
            entry["label"],
            entry["scope"],
            entry.get("table"),
            entry.get("notes"),
            list(entry.get("see", [])),
            overrides,
        )
    return tables, rows


def section_title(data: report.Report, chapter: str, section: str) -> str:
    for p in data.ids.paragraphs:
        if p.chapter == chapter and p.section == section:
            return p.section_title
    return section


def build(
    data: report.Report, tables: dict[str, str], rows: dict[str, Row], pages: dict[str, str]
) -> Features:
    """The feature data with the tests of every row, validated against the
    tests and against `pages`, the Markdown of the chapter by file name."""
    sections: dict[str, list[str]] = {}
    for path, header in data.headers.items():
        if not header.features:
            sections.setdefault(path.rsplit("/", 1)[0], []).append(path)
        for id in header.features:
            if id not in rows:
                raise ValueError(f"{path}: `@feature` names `{id}`, which features.toml lacks")
            rows[id].tests.append(path)
    automatic = []
    for section, paths in sorted(sections.items()):
        chapter, _, name = section.partition("/")
        label = section_title(data, chapter, name)
        backends = [b for b in report.SCALES if any(b in data.headers[p].tiers for p in paths)]
        see = [f"[{BACKEND_LABELS.get(b, b)}]({SUPPORT.format(backend=b)}#{chapter})" for b in backends]
        automatic.append(Row(section, label, "supported", see=see, tests=paths))
    features = Features(data, tables, rows, automatic)
    validate(features, pages)
    return features


def validate(features: Features, pages: dict[str, str]) -> None:
    """Fails on feature data that contradicts the tests or the pages."""
    data = features.report
    if INDEX in features.tables:
        raise ValueError(f"features.toml: `{INDEX}` is not a valid table name")
    markers: dict[str, int] = {}
    for page, text in pages.items():
        for name in MARKER.findall(text):
            if name != INDEX and name not in features.tables:
                raise ValueError(f"{page}: the marker names the table `{name}`, which features.toml lacks")
            markers[name] = markers.get(name, 0) + 1
    for name in features.tables:
        if markers.get(name, 0) != 1:
            raise ValueError(f"the table `{name}` has {markers.get(name, 0)} markers in the chapter, not one")
    for row in features.rows.values():
        where = f"features.toml: `{row.id}`"
        if row.scope not in SCOPES:
            raise ValueError(f"{where}: `scope` is `{row.scope}`, not one of {', '.join(SCOPES)}")
        if row.table is None and not row.see:
            raise ValueError(f"{where}: a row without `table` needs `see`")
        if row.table is not None:
            if row.table not in features.tables:
                raise ValueError(f"{where}: the table `{row.table}` has no entry in `[tables]`")
            page = features.tables[row.table]
            if row.id in HEADING_ANCHOR.findall(pages.get(page, "")):
                raise ValueError(f"{where}: the id is also a heading anchor of {page}")
        for backend in row.overrides:
            if backend not in report.SCALES:
                raise ValueError(f"{where}: an override for `{backend}`, which has no runner")
        if row.scope == "unsupported":
            for path in row.tests:
                if "supported" in data.headers[path].tiers.values():
                    raise ValueError(f"{where}: scope `unsupported`, but `{path}` has tier `supported`")


def load(repo_root: Path, data: report.Report) -> Features | None:
    """The feature data, or `None` for a checkout without it."""
    path = repo_root / FEATURES
    if not path.exists():
        return None
    tables, rows = parse(path.read_text())
    pages = {p.name: p.read_text() for p in sorted(path.parent.glob("*.md"))}
    return build(data, tables, rows, pages)


# --------------------------------------------------------------- rendering


def span(status: str, note: str | None = None) -> str:
    classes = ["fls-status"]
    if status in STATUS_CLASSES:
        classes.append(STATUS_CLASSES[status])
    title = ""
    if note:
        classes.append("fls-reason")
        plain = note.replace("`", "").replace("*", "").replace("\n", " ")
        title = f' title="{html.escape(plain, quote=True).replace("|", "&#124;")}"'
    return f'<span class="{" ".join(classes)}"{title}>{status}</span>'


def cell(features: Features, row: Row, backend: str) -> str:
    """The status of a row for a backend."""
    if backend in row.overrides:
        o = row.overrides[backend]
        return span(o.status, o.note)
    tests = [
        features.report.backends[backend].tests[p]
        for p in row.tests
        if backend in features.report.backends and p in features.report.backends[backend].tests
    ]
    if not tests:
        return span(UNSUPPORTED if row.scope == "unsupported" else NOT_TESTED)
    if any(t.classification == report.UNEXPECTED for t in tests):
        return span(report.UNEXPECTED)
    s = sum(1 for t in tests if t.classification == "supported")
    p = sum(1 for t in tests if t.classification == report.PLANNED)
    q = sum(1 for t in tests if t.classification == UNCONFIRMED)
    u = sum(1 for t in tests if t.tier == "unsupported")
    if s + p + q == 0:
        return span(UNSUPPORTED)
    if u > 0 or row.scope == "partial":
        status = PARTIAL
    elif p == 0 and q == 0:
        status = SUPPORTED
    elif s == 0 and q == 0:
        status = PLANNED
    elif s == 0 and p == 0:
        status = UNCONFIRMED_STATUS
    elif s == 0:
        status = PLANNED
    else:
        status = SUPPORTED
    out = span(status)
    if (status == PLANNED and q == 0) or (status == UNCONFIRMED_STATUS and p == 0):
        return out
    n = s + p + q
    support = SUPPORT.format(backend=backend)
    if p:
        out += f", [{p} of {n} planned]({support}#planned)"
    if q:
        out += f", [{q} of {n} unconfirmed]({support}#unconfirmed)"
    return out


def backend_header() -> list[str]:
    return [BACKEND_LABELS.get(b, b) for b in report.SCALES]


def render_table(features: Features, name: str) -> str:
    rows = [r for r in features.rows.values() if r.table == name]
    body = []
    for row in rows:
        feature = f"{report.escape(row.label)}[](){{ #{row.id} }}"
        statuses = [cell(features, row, b) for b in report.SCALES]
        body.append([feature, *statuses, report.escape(row.notes or "")])
    return report.table(["Feature", *backend_header(), "Notes"], body)


def index_key(row: Row) -> tuple[str, str]:
    return (LEADING.sub("", row.label).lower(), row.label.lower())


def render_index(features: Features) -> str:
    rows = sorted([*features.rows.values(), *features.automatic], key=index_key)
    body = []
    for row in rows:
        feature = report.escape(row.label)
        if row.table is not None:
            feature = f"[{feature}]({features.tables[row.table]}#{row.id})"
        if row.see:
            feature += ": " + ", ".join(row.see)
        body.append([feature, *[cell(features, row, b) for b in report.SCALES]])
    return report.table(["Feature", *backend_header()], body)


def render_page(features: Features | None, src_uri: str, markdown: str) -> str:
    """The Markdown of a page with its markers replaced; a page outside the
    chapter, or any page without feature data, is left alone."""
    if features is None or not src_uri.startswith(CHAPTER):
        return markdown

    def replace(m: re.Match) -> str:
        name = m[1]
        return render_index(features) if name == INDEX else render_table(features, name)

    return MARKER.sub(replace, markdown)
