#!/bin/sh
set -eu
cargo +stable build --locked --release --target wasm32-unknown-unknown
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/turbo.wasm" web/
# Use only the platform and audio glue from the locked crates.
cargo +stable metadata --locked --format-version 1 --filter-platform wasm32-unknown-unknown | python3 -c '
import json, sys, pathlib
roots = {p["name"]: pathlib.Path(p["manifest_path"]).parent for p in json.load(sys.stdin)["packages"]}
print((roots["miniquad"]/"js/gl.js").read_text())
print(";(function(){")
print((roots["quad-snd"]/"js/audio.js").read_text())
print("})();")
' > web/mq_js_bundle.js
# A single file can also be launched directly without a local HTTP server.
python3 - <<'PY'
from pathlib import Path
from base64 import b64encode
web = Path("web")
page = (web / "index.html").read_text()
js = (web / "mq_js_bundle.js").read_text()
license_text = (web / "LICENSE-MIT").read_text()
data = b64encode((web / "turbo.wasm").read_bytes()).decode()
page = page.replace('<script src="mq_js_bundle.js"></script>', f'<script>/*{license_text}*/\n{js}\n</script>')
page = page.replace('load("turbo.wasm")', f'load("data:application/wasm;base64,{data}")')
Path("dist").mkdir(exist_ok=True)
Path("dist/Turbo.html").write_text(page)
PY
