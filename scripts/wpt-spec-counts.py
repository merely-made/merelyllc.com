#!/usr/bin/env python3
"""Join a genet WPT census to the spec registry's `measured` counts.

    python3 scripts/wpt-spec-counts.py CENSUS...                  compare with the registry
    python3 scripts/wpt-spec-counts.py CENSUS... --write \\
        --on 2026-12-01 --scope "2026-12-01 disk-mode census"     replace the counts

Each CENSUS is a folder of genet-wpt expectation maps (*.json or *.json.gz), or a
compact `genet-wpt-compact-outcomes-v1` file. Scripted maps must share one engine,
and all maps one runner and manifest.

A test file counts for every spec whose browser-specs `test_paths` contain it and
whose `exclude_paths` do not. FOLDERS adds folders browser-specs lists for no spec.
Specs that share a folder share its counts, and the row's scope says so.

Each file is counted once. Screenshot tests go to `reftests_run` (passed or failed)
or `reftests_skipped`; only a match against a verified reference is a pass. Every
other record goes to `files`, skips included. A row is written when it already has
WPT counts or the census passes something for it. Rows the census does not reach
are left alone. Compare mode exits 1 when any count differs.
"""

import argparse
import gzip
import json
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
REGISTRY = ROOT / "content" / "specs.toml"
CATALOG = ROOT / "content" / "spec-catalogs" / "browser-specs.json"
ENGINES = {"nova": "vano", "boa": "bole"}
WPT = ("wpt_pass", "wpt_total", "files_all_pass", "files")
REFTESTS = ("reftests_pass", "reftests_run", "reftests_skipped")
COUNTS = WPT + REFTESTS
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
    for key, group in (("engine", scripted), ("manifest_sha256", maps), ("runner_sha256", maps)):
        if len({m[key] for m in group}) != 1:
            sys.exit(f"the census mixes results with different {key}")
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
    return ENGINES[scripted[0]["engine"]], len(maps), tests, shots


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
            row["wpt_pass"] += record.get("subtests_passed", 0)
            row["wpt_total"] += record.get("subtests_total", 0)
            row["files_all_pass"] += record["status"] == "pass"
            row["files"] += 1
    for name, record in shots.items():
        for row in rows(name):
            row["reftests_skipped"] += record["status"] == "skip"
            row["reftests_run"] += record["status"] != "skip"
            row["reftests_pass"] += record["status"] == "pass" and "reason" not in record
    for spec, row in counts.items():
        unused = set()
        if not row["wpt_total"]:
            unused |= {"wpt_pass", "wpt_total"}
        if not row["files"]:
            unused |= {"files_all_pass", "files"}
        if not row["reftests_run"] + row["reftests_skipped"]:
            unused |= set(REFTESTS)
        counts[spec] = {k: v for k, v in row.items() if k not in unused}
    return counts, reached


def inline(measured):
    body = ", ".join(f"{k} = {json.dumps(v, ensure_ascii=False)}" for k, v in measured.items())
    return f"measured = {{ {body} }}"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("census", type=pathlib.Path, nargs="+")
    parser.add_argument("--repo", default="genet")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--on")
    parser.add_argument("--scope")
    args = parser.parse_args()
    if args.write and not (args.on and args.scope):
        parser.error("--write needs --on and --scope")

    engine, maps, tests, shots = load_census(args.census)
    counts, reached = join(tests, shots)
    raw = REGISTRY.read_bytes().decode("utf-8")
    newline = "\r\n" if "\r\n" in raw else "\n"
    blocks = re.split(r"(?m)^(?=\[\[)", raw.replace("\r\n", "\n"))
    same, changed, unreached = 0, [], []
    claimed = {c["spec"] for c in tomllib.loads(raw)["claim"] if c["repo"] == args.repo}
    for index, block in enumerate(blocks):
        if not block.startswith("[[claim]]"):
            continue
        claim = tomllib.loads(block)["claim"][0]
        old = claim.get("measured", {})
        new = counts.get(claim["spec"])
        had = {k: v for k, v in old.items() if k in COUNTS}
        if claim["repo"] != args.repo or not (new or had):
            continue
        if not new:
            unreached.append(claim["spec"])
            continue
        if not had and not (new.get("wpt_pass") or new.get("reftests_pass")):
            continue
        if had == new and not args.write:
            same += 1
            continue
        changed.append((claim["spec"], had, new))
        rest = {k: v for k, v in old.items() if k not in COUNTS + ("on", "engine", "scope")}
        scope = args.scope or ""
        twins = sorted(s for s in claimed - {claim["spec"]} if reached.get(s) == reached[claim["spec"]])
        if twins:
            scope += SHARED + ", ".join(twins)
        if rest:
            scope += NAMES + old["scope"].split(NAMES)[-1].removeprefix("names in ")
        measured = {"on": args.on, "engine": engine, "scope": scope, **new, **rest}
        line = inline(measured)
        if old:
            block, n = re.subn(r"(?m)^measured = .*$", lambda _: line, block)
        else:
            block, n = re.subn(r"(?m)^(?=source = )", lambda _: line + "\n", block)
        assert n == 1, claim["spec"]
        blocks[index] = block
    print(
        f"{engine}: {len(tests)} files and {len(shots)} screenshot tests in {maps} maps; "
        f"{same} rows match, {len(changed)} differ, {len(unreached)} not reached"
    )
    for spec, old, new in changed:
        print(f"  {spec}: {list(old.values())} -> {new}")
    if args.write:
        REGISTRY.write_bytes("".join(blocks).replace("\n", newline).encode("utf-8"))
    elif changed:
        sys.exit(1)


if __name__ == "__main__":
    main()
