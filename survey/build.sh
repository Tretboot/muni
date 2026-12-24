#!/bin/sh
# Puts the page and its questions into one file, target/playground/survey/index.html,
# so that it is published next to the playground.
set -eu
cd "$(dirname "$0")/.."
python3 - <<'PY'
import json, pathlib
items = json.loads(pathlib.Path("survey/items.json").read_text("utf-8"))
page = pathlib.Path("survey/page.html").read_text("utf-8")
assert page.count("ITEMS_JSON") == 1
out = pathlib.Path("target/playground/survey/index.html")
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(page.replace("ITEMS_JSON", json.dumps(items, ensure_ascii=False).replace("<", "\\u003c")), "utf-8")
print(out)
PY
