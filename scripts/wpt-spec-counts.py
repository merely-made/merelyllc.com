#!/usr/bin/env python3
"""Join a genet WPT census to the spec registry's `measured` counts.

    python3 scripts/wpt-spec-counts.py CENSUS                  compare with the registry
    python3 scripts/wpt-spec-counts.py CENSUS --write \\
        --on 2026-12-01 --scope "2026-12-01 disk-mode census"  replace the counts

CENSUS is a folder of genet-wpt expectation maps (*.json or *.json.gz) from one
engine, or a compact `genet-wpt-compact-outcomes-v1` file.

A test file counts for every spec whose browser-specs `test_paths` contain it and
whose `exclude_paths` do not. `files` is every record, skips included. A row is
written when it already has WPT counts or the census passes at least one subtest.
Compare mode exits 1 when any count differs.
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
NAMES = "; IDL and CSS names in "


def read(path):
    data = path.read_bytes()
    return json.loads(gzip.decompress(data) if path.suffix == ".gz" else data)


def load_census(path):
    if path.is_dir():
        maps = [read(p) for p in sorted(path.iterdir()) if p.name.endswith((".json", ".json.gz"))]
    else:
        maps = list(read(path)["shards"].values())
    if not maps:
        sys.exit(f"{path} holds no result maps")
    for key in ("engine", "manifest_sha256", "runner_sha256"):
        if len({m[key] for m in maps}) != 1:
            sys.exit(f"{path} mixes results with different {key}")
    tests = {}
    for m in maps:
        repeated = tests.keys() & m["tests"].keys()
        if repeated:
            sys.exit(f"{m['subset']} repeats {len(repeated)} files from another map")
        tests.update(m["tests"])
    return ENGINES[maps[0]["engine"]], len(maps), tests


def join(tests):
    owners, excluded = {}, {}
    for spec in json.loads(CATALOG.read_text(encoding="utf-8"))["spec"]:
        for path in spec.get("test_paths", []):
            owners.setdefault(path, []).append(spec["shortname"])
        excluded[spec["shortname"]] = set(spec.get("exclude_paths", []))
    counts = {}
    for name, record in tests.items():
        parts = name.split("/")
        prefixes = {"/".join(parts[:i]) for i in range(1, len(parts) + 1)}
        for spec in {s for p in prefixes for s in owners.get(p, [])}:
            if excluded[spec] & prefixes:
                continue
            row = counts.setdefault(spec, dict.fromkeys(WPT, 0))
            record = {"status": record} if isinstance(record, str) else record
            row["wpt_pass"] += record.get("subtests_passed", 0)
            row["wpt_total"] += record.get("subtests_total", 0)
            row["files_all_pass"] += record["status"] == "pass"
            row["files"] += 1
    return counts


def inline(measured):
    body = ", ".join(f"{k} = {json.dumps(v, ensure_ascii=False)}" for k, v in measured.items())
    return f"measured = {{ {body} }}"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("census", type=pathlib.Path)
    parser.add_argument("--repo", default="genet")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--on")
    parser.add_argument("--scope")
    args = parser.parse_args()
    if args.write and not (args.on and args.scope):
        parser.error("--write needs --on and --scope")

    engine, shards, tests = load_census(args.census)
    counts = join(tests)
    raw = REGISTRY.read_bytes().decode("utf-8")
    newline = "\r\n" if "\r\n" in raw else "\n"
    blocks = re.split(r"(?m)^(?=\[\[)", raw.replace("\r\n", "\n"))
    same, changed = 0, []
    for index, block in enumerate(blocks):
        if not block.startswith("[[claim]]"):
            continue
        claim = tomllib.loads(block)["claim"][0]
        old = claim.get("measured", {})
        new = counts.get(claim["spec"])
        if claim["repo"] != args.repo or not (new or "wpt_total" in old):
            continue
        if "wpt_total" not in old and not new["wpt_pass"]:
            continue
        new = new or dict.fromkeys(WPT, 0)
        if all(old.get(k) == new[k] for k in WPT) and not args.write:
            same += 1
            continue
        changed.append((claim["spec"], [old.get(k) for k in WPT], [new[k] for k in WPT]))
        rest = {k: v for k, v in old.items() if k not in WPT + ("on", "engine", "scope")}
        scope = args.scope
        if rest and scope:
            named = old["scope"].split(NAMES)[-1].removeprefix("names in ")
            scope += NAMES + named
        measured = {"on": args.on, "engine": engine, "scope": scope, **new, **rest}
        line = inline(measured)
        if old:
            block, n = re.subn(r"(?m)^measured = .*$", lambda _: line, block)
        else:
            block, n = re.subn(r"(?m)^(?=source = )", lambda _: line + "\n", block)
        assert n == 1, claim["spec"]
        blocks[index] = block
    print(f"{engine}: {len(tests)} files in {shards} maps; {same} rows match, {len(changed)} differ")
    for spec, old, new in changed:
        print(f"  {spec}: {old} -> {new}")
    if args.write:
        REGISTRY.write_bytes("".join(blocks).replace("\n", newline).encode("utf-8"))
    elif changed:
        sys.exit(1)


if __name__ == "__main__":
    main()
