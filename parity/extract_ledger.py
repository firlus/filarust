#!/usr/bin/env python3
"""Build parity/ledger.csv: one row per upstream Filament Pest test at the pinned commit.

Re-running keeps the status, reason and rust_test of rows that already exist, adds
rows for new upstream tests as `pending`, and marks rows whose upstream test has
disappeared as `removed` so nothing vanishes silently.

    python3 parity/extract_ledger.py            # rewrite the ledger
    python3 parity/extract_ledger.py --check    # exit 1 if the ledger is out of date
    python3 parity/extract_ledger.py --summary  # print counts only
"""

from __future__ import annotations

import csv
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
UPSTREAM = ROOT / "reference" / "filament"
TESTS = UPSTREAM / "tests" / "src"
LEDGER = ROOT / "parity" / "ledger.csv"

FIELDS = ["area", "file", "describe", "name", "tier", "datasets", "status", "reason", "rust_test"]
KEY = ("file", "describe", "name")

# Whole areas that are out of scope by decision; every row still appears in the ledger.
SKIPPED_AREAS = {
    "SpatieMediaLibraryPlugin": "wraps spatie/laravel-medialibrary, which has no Rust counterpart",
    "SpatieSettingsPlugin": "wraps spatie/laravel-settings, which has no Rust counterpart",
    "SpatieTagsPlugin": "wraps spatie/laravel-tags, which has no Rust counterpart",
    "SpatieGoogleFontsPlugin": "wraps spatie/laravel-google-fonts, which has no Rust counterpart",
    "SparkBillingProvider": "wraps Laravel Spark, which has no Rust counterpart",
    "Rector": "PHP upgrade tooling",
}

DECLARATION = re.compile(r"""^(?P<indent>[ \t]*)(?P<kind>it|test|describe)\(\s*(?P<q>['"])(?P<name>(?:\\.|(?!(?P=q)).)*)(?P=q)""")


def unescape(name: str) -> str:
    return re.sub(r"\\(.)", r"\1", name)


def tier_of(body: str) -> str:
    """Coarse test style, used to schedule work; first match wins."""
    if re.search(r"\bvisit\(", body):
        return "browser"
    if re.search(r"->artisan\(|\bartisan\(", body):
        return "command"
    if re.search(r"\blivewire\(|Livewire::test\(", body):
        return "livewire"
    if re.search(r"\$this->(get|post|put|patch|delete)(Json)?\(", body):
        return "http"
    if re.search(r"toMatchSnapshot\(", body):
        return "snapshot"
    if re.search(r"->toHtml\(\)|Blade::render\(|->render\(\)", body):
        return "render"
    return "unit"


def tests_in(path: Path) -> list[dict[str, str]]:
    lines = path.read_text(encoding="utf-8").splitlines()
    declarations = []
    for number, line in enumerate(lines):
        match = DECLARATION.match(line)
        if match:
            indent = len(match["indent"].expandtabs(4))
            declarations.append((number, indent, match["kind"], unescape(match["name"])))

    relative = path.relative_to(UPSTREAM).as_posix()
    area = path.relative_to(TESTS).parts[0]
    rows = []
    stack: list[tuple[int, str]] = []  # open describe blocks as (indent, name)
    for index, (number, indent, kind, name) in enumerate(declarations):
        while stack and stack[-1][0] >= indent:
            stack.pop()
        if kind == "describe":
            stack.append((indent, name))
            continue
        end = len(lines)
        for later_number, later_indent, _, _ in declarations[index + 1 :]:
            if later_indent <= indent:
                end = later_number
                break
        body = "\n".join(lines[number:end])
        rows.append(
            {
                "area": area,
                "file": relative,
                "describe": " > ".join(part for _, part in stack),
                "name": name,
                "tier": tier_of(body),
                "datasets": "yes" if re.search(r"\)\s*->with\(", body) else "",
                "status": "skipped" if area in SKIPPED_AREAS else "pending",
                "reason": SKIPPED_AREAS.get(area, ""),
                "rust_test": "",
            }
        )
    return rows


def upstream_rows() -> list[dict[str, str]]:
    rows = []
    for path in sorted(TESTS.rglob("*Test.php")):
        rows.extend(tests_in(path))
    # The same name can legitimately repeat inside one file; number repeats so keys stay unique.
    seen: Counter[tuple[str, ...]] = Counter()
    for row in rows:
        key = tuple(row[field] for field in KEY)
        seen[key] += 1
        if seen[key] > 1:
            row["name"] = f"{row['name']} #{seen[key]}"
    return rows


def merged(rows: list[dict[str, str]]) -> list[dict[str, str]]:
    existing = {}
    if LEDGER.exists():
        with LEDGER.open(newline="", encoding="utf-8") as handle:
            for row in csv.DictReader(handle):
                existing[tuple(row[field] for field in KEY)] = row
    result = []
    for row in rows:
        old = existing.pop(tuple(row[field] for field in KEY), None)
        if old and old["status"] != "removed":
            row.update({field: old[field] for field in ("status", "reason", "rust_test")})
        result.append(row)
    for old in existing.values():
        old["status"] = "removed"
        result.append(old)
    return sorted(result, key=lambda row: tuple(row[field] for field in KEY))


def render(rows: list[dict[str, str]]) -> str:
    from io import StringIO

    buffer = StringIO()
    writer = csv.DictWriter(buffer, fieldnames=FIELDS, lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    return buffer.getvalue()


def summary(rows: list[dict[str, str]]) -> str:
    pin = subprocess.run(
        ["git", "-C", str(UPSTREAM), "rev-parse", "HEAD"], capture_output=True, text=True
    ).stdout.strip()
    statuses = sorted({row["status"] for row in rows})
    by_area: dict[str, Counter[str]] = {}
    for row in rows:
        by_area.setdefault(row["area"], Counter())[row["status"]] += 1
    out = [f"upstream pin: {pin}", f"{'area':28}" + "".join(f"{status:>10}" for status in statuses) + f"{'total':>10}"]
    for area in sorted(by_area):
        counts = by_area[area]
        out.append(f"{area:28}" + "".join(f"{counts[status]:>10}" for status in statuses) + f"{sum(counts.values()):>10}")
    totals = Counter(row["status"] for row in rows)
    out.append(f"{'TOTAL':28}" + "".join(f"{totals[status]:>10}" for status in statuses) + f"{len(rows):>10}")
    tiers = Counter(row["tier"] for row in rows if row["status"] != "skipped")
    out.append("in-scope tiers: " + ", ".join(f"{tier} {count}" for tier, count in tiers.most_common()))
    return "\n".join(out)


def main() -> int:
    if not TESTS.is_dir():
        print(f"missing {TESTS}; run `git submodule update --init`", file=sys.stderr)
        return 2
    rows = merged(upstream_rows())
    text = render(rows)
    if "--summary" in sys.argv:
        print(summary(rows))
        return 0
    if "--check" in sys.argv:
        if not LEDGER.exists() or LEDGER.read_text(encoding="utf-8") != text:
            print("parity/ledger.csv is out of date; run parity/extract_ledger.py", file=sys.stderr)
            return 1
        return 0
    LEDGER.write_text(text, encoding="utf-8")
    print(summary(rows))
    return 0


if __name__ == "__main__":
    sys.exit(main())
