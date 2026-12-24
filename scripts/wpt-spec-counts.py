#!/usr/bin/env python3
"""Join a genet WPT census to the standards, in genet's results file.

    python3 scripts/wpt-spec-counts.py CENSUS...                  compare with the file
    python3 scripts/wpt-spec-counts.py CENSUS... --write \\
        --on 2026-12-01 --scope "2026-12-01 disk-mode census"     replace the counts

The file is spec-results.toml in genet, cloned beside this repository, or the one
that --results names. The registry reads it through each claim's `measured_from`.

Each CENSUS is a folder of genet-wpt expectation maps (*.json or *.json.gz), or a
compact `genet-wpt-compact-outcomes-v1` file. Scripted maps must share one engine,
and all maps one runner, manifest, copy of the tests and system. Screenshot maps
must share their graphics, which the rows with screenshot tests name.

A test file counts for every spec whose browser-specs `test_paths` contain it and
whose `exclude_paths` do not. FOLDERS adds folders browser-specs lists for no spec.
Specs that share a folder share its counts, and the row's scope says so.

Each file is counted once. Screenshot tests go to `reftests_run` (passed or failed)
or `reftests_skipped`; only a match against a verified reference is a pass. Every
other record goes to `files`, skips included. A test that varies between runs is in
its total and in the `_vary` count, and is no pass. A row is written when it already
has WPT counts or the census passes something for it. Rows the census does not reach
are left alone. Compare mode exits 1 when any count differs.
"""

import argparse
import gzip
import json
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
REGISTRY = ROOT / "content" / "specs.toml"
RESULTS = ROOT.parent / "genet" / "spec-results.toml"
CATALOG = ROOT / "content" / "spec-catalogs" / "browser-specs.json"
ENGINES = {"nova": "vano", "boa": "bole"}
WPT = ("wpt_pass", "wpt_vary", "wpt_total", "files_all_pass", "files_vary", "files")
REFTESTS = ("reftests_pass", "reftests_vary", "reftests_run", "reftests_skipped")
COUNTS = WPT + REFTESTS
FACTS = ("on", "scope", "engine", "suite", "commit", "tree", "system", "graphics")
HEAD = """# How many web platform tests Genet passes for each standard, for the public list of
# standards (merelyllc.com content/specs.toml, measured_from).
# merelyllc.com's scripts/wpt-spec-counts.py writes this file from a census.
schema = "merely.spec-results/v1"
"""
# Each folder's tests name these specs in their rel=help links (checked 2026-12-21).
FOLDERS = {
    "css/compositing": ["compositing-1", "compositing-2"],
    "css/css-forced-color-adjust": ["css-color-adjust-1"],
    "css/css-masking": ["css-masking-1"],
    "css/filter-effects": ["filter-effects-1", "filter-effects-2"],
    "css/geometry": ["geometry-1"],
    "css/motion": ["motion-1"],
}
NAMES = "; IDL and CSS names in "
SHARED = "; same tests as "


def read(path):
    data = path.read_bytes()
    return json.loads(gzip.decompress(data) if path.suffix == ".gz" else data)


def load_census(paths):
    maps = []
    for path in paths:
        if path.is_dir():
            maps += [read(p) for p in sorted(path.iterdir()) if p.name.endswith((".json", ".json.gz"))]
        else:
            maps += read(path)["shards"].values()
    scripted = [m for m in maps if m["command"] == "testharness"]
    if not scripted:
        sys.exit("no scripted result maps")
    screenshots = [m for m in maps if m["command"] == "reftest"]
    shared = {}
    for key, group in (("engine", scripted), ("manifest_sha256", maps), ("runner_sha256", maps),
                       ("suite", maps), ("system", maps), ("graphics", screenshots)):
        values = {json.dumps(m.get(key), sort_keys=True) for m in group}
        if len(values) > 1:
            sys.exit(f"the census mixes results with different {key}")
        shared[key] = json.loads(values.pop()) if values else None
    suite = shared["suite"] or {}
    facts = {"engine": ENGINES[shared["engine"]], "suite": suite.get("path"), "commit": suite.get("commit"),
             "tree": suite.get("tree"), "system": shared["system"], "graphics": shared["graphics"]}
    tests, shots = {}, {}
    for m in maps:
        target = tests if m["command"] == "testharness" else shots
        repeated = target.keys() & m["tests"].keys()
        if repeated:
            sys.exit(f"{m['subset']} repeats {len(repeated)} files from another map")
        for name, record in m["tests"].items():
            target[name] = {"status": record} if isinstance(record, str) else record
    shots = {k: v for k, v in shots.items() if v.get("reason") != "non-reftest"}
    for name in shots.keys() & tests.keys():
        if tests.pop(name).get("reason") != "non-testharness":
            sys.exit(f"{name} ran as both a scripted and a screenshot test")
    return facts, len(maps), tests, shots


def subtests(record):
    """Passed in every run, varying, and all."""
    if "varies" not in record:
        return record.get("subtests_passed", 0), 0, record.get("subtests_total", 0)
    runs = []
    for outcome in record["varies"]:
        named = {}
        for row in outcome.get("subtests", []) if isinstance(outcome, dict) else []:
            named.setdefault(row["name"], []).append(row["status"])
        runs.append({name: sorted(statuses) for name, statuses in named.items()})
    passed = varying = total = 0
    for name in set().union(*runs):
        each = [run.get(name, []) for run in runs]
        most = max(map(len, each))
        total += most
        if all(statuses == each[0] for statuses in each):
            passed += each[0].count("pass")
        else:
            varying += most
    return passed, varying, total


def join(tests, shots):
    owners, excluded = {}, {}
    for spec in json.loads(CATALOG.read_text(encoding="utf-8"))["spec"]:
        for path in spec.get("test_paths", []):
            if path in FOLDERS:
                sys.exit(f"browser-specs now lists {path}; drop it from FOLDERS")
            owners.setdefault(path, []).append(spec["shortname"])
        excluded[spec["shortname"]] = set(spec.get("exclude_paths", []))
    owners.update(FOLDERS)
    counts, reached = {}, {}

    def rows(name):
        parts = name.split("/")
        prefixes = {"/".join(parts[:i]) for i in range(1, len(parts) + 1)}
        for spec in {s for p in prefixes for s in owners.get(p, [])}:
            if not excluded.get(spec, set()) & prefixes:
                reached.setdefault(spec, set()).add(name)
                yield counts.setdefault(spec, dict.fromkeys(COUNTS, 0))

    for name, record in tests.items():
        for row in rows(name):
            for key, count in zip(("wpt_pass", "wpt_vary", "wpt_total"), subtests(record)):
                row[key] += count
            row["files_all_pass"] += record.get("status") == "pass"
            row["files_vary"] += "varies" in record
            row["files"] += 1
    for name, record in shots.items():
        for row in rows(name):
            status = record.get("status")
            row["reftests_skipped"] += status == "skip"
            row["reftests_run"] += status != "skip"
            row["reftests_vary"] += "varies" in record
            row["reftests_pass"] += status == "pass" and "reason" not in record
    for spec, row in counts.items():
        unused = {key for key in COUNTS if key.endswith("_vary") and not row[key]}
        if not row["wpt_total"]:
            unused |= {"wpt_pass", "wpt_total"}
        if not row["files"]:
            unused |= {"files_all_pass", "files"}
        if not row["reftests_run"] + row["reftests_skipped"]:
            unused |= set(REFTESTS)
        counts[spec] = {k: v for k, v in row.items() if k not in unused}
    return counts, reached


def inline(measured):
    order = FACTS + COUNTS
    keys = [k for k in order if measured.get(k) is not None] + [k for k in measured if k not in order]
    body = ", ".join(f"{k} = {json.dumps(measured[k], ensure_ascii=False)}" for k in keys)
    return f"measured = {{ {body} }}"


def write(path, rows):
    blocks = [f'[[result]]\nspec = "{spec}"\n{inline(rows[spec])}\n' for spec in sorted(rows)]
    path.write_text("\n".join([HEAD, *blocks]), encoding="utf-8", newline="\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("census", type=pathlib.Path, nargs="+")
    parser.add_argument("--repo", default="genet")
    parser.add_argument("--results", type=pathlib.Path, default=RESULTS)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--on")
    parser.add_argument("--scope")
    args = parser.parse_args()
    if args.write and not (args.on and args.scope):
        parser.error("--write needs --on and --scope")

    facts, maps, tests, shots = load_census(args.census)
    counts, reached = join(tests, shots)
    rows = {r["spec"]: r["measured"] for r in tomllib.loads(args.results.read_text(encoding="utf-8"))["result"]}
    claims = {c["spec"]: c for c in tomllib.loads(REGISTRY.read_text(encoding="utf-8"))["claim"]
              if c["repo"] == args.repo}
    same, changed, unreached = 0, [], []
    for spec in claims:
        old, new = rows.get(spec, {}), counts.get(spec)
        had = {k: v for k, v in old.items() if k in COUNTS}
        if not new:
            unreached += [spec] if had else []
            continue
        if not had and not (new.get("wpt_pass") or new.get("reftests_pass")):
            continue
        if had == new and not args.write:
            same += 1
            continue
        changed.append((spec, had, new))
        rest = {k: v for k, v in old.items() if k not in COUNTS + FACTS}
        scope = args.scope or ""
        twins = sorted(s for s in claims.keys() - {spec} if reached.get(s) == reached[spec])
        if twins:
            scope += SHARED + ", ".join(twins)
        if rest:
            scope += NAMES + old["scope"].split(NAMES)[-1].removeprefix("names in ")
        drawn = facts["graphics"] if "reftests_run" in new else None
        rows[spec] = {**facts, "graphics": drawn, "on": args.on, "scope": scope, **new, **rest}
    print(
        f"{facts['engine']}: {len(tests)} files and {len(shots)} screenshot tests in {maps} maps; "
        f"{same} rows match, {len(changed)} differ, {len(unreached)} not reached"
    )
    for spec, old, new in changed:
        print(f"  {spec}: {list(old.values())} -> {new}")
    for spec in sorted(s for s in rows if "measured_from" not in claims.get(s, {})):
        print(f"  {spec}: no claim of {args.repo} reads this row through measured_from")
    if args.write:
        write(args.results, rows)
    elif changed:
        sys.exit(1)


if __name__ == "__main__":
    main()
