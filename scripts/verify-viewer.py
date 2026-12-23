#!/usr/bin/env python3
"""Verify the immutable, browser-qualified viewer and its delivery ceilings."""
import gzip
import hashlib
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
assets = root / 'assets/graphshell'
provenance = json.loads((assets / 'provenance.json').read_text())
WEBGL2_WASM = 'pkg/webgl2/graphshell_web_bg.wasm'
PHYSICS_WASM = 'pkg/physics/graphshell_physics_bg.wasm'
GLUE = ('pkg/webgl2/graphshell_web.js', 'pkg/physics/graphshell_physics.js', 'pkg/physics/worker.js')
MOUNTING = ('viewer.js', 'mount.js', 'styles.css')
files = provenance['files']
assert provenance['runtime_source'] == '128eb4711e5dbce8463352884b54bcaa53e3cad4'
assert provenance['graphshell_source'] == '669a663c0c6bef5a9d76e6e8e972a6a31f8b2c69'
assert files[WEBGL2_WASM] == 'dc316752eadf8ceb0ea5a6594796191df5d17ddb124a187b51cc4b3c0b91a4b4'
assert files[PHYSICS_WASM] == 'cd1b0bb4b459a678da366d056c75d1ed7a97f1063fd5311deead1872bff0eb61'
for name, expected in files.items():
    assert hashlib.sha256((assets / name).read_bytes()).hexdigest() == expected, name
published = {p.relative_to(assets).as_posix() for p in assets.rglob('*') if p.is_file()}
assert published == set(files) | {'provenance.json'}, sorted(published ^ (set(files) | {'provenance.json'}))
viewer_rs = (root / 'src/viewer.rs').read_text()
assert files[WEBGL2_WASM] in viewer_rs and files[PHYSICS_WASM] in viewer_rs
for name in published:
    assert f'"{name}"' in viewer_rs, name
for name in (WEBGL2_WASM, PHYSICS_WASM):
    for marker in (b'/Users/', b'/home/', b'C:\\Users\\'):
        assert marker.lower() not in (assets / name).read_bytes().lower(), name
def gzipped(path, level):
    return len(gzip.compress(path.read_bytes(), compresslevel=level, mtime=0))
for level in (6, 9):
    sizes = {name: gzipped(assets / name, level) for name in files}
    # Turnstone's own viewer budget (R157, 3.50 MiB), adopted 2026-12-13 to pin current main.
    assert sizes[WEBGL2_WASM] <= 3_670_016, sizes
    assert sizes[PHYSICS_WASM] <= 655_360, sizes
    for name in GLUE:
        assert sizes[name] <= 20_480, sizes
    mounting = sum(sizes[n] for n in MOUNTING) + gzipped(root / 'assets/graph-sandbox-mount.js', level)
    assert mounting <= 10240, mounting
    print(json.dumps({'gzip_level': level, 'files': sizes, 'mount_and_styles': mounting}))
