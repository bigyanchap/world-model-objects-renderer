#!/usr/bin/env python3
"""Regenerate ui/index.html from index.template.html.

Injects the 241 materials and 506 objects, then bundles the app script
with the vendored Three.js into one inline script, so the page runs by
double-clicking the file. ES module imports from file:// are blocked by
browser CORS rules, which is why the bundle is inlined.
Requires esbuild on PATH or at ~/workspace/.tool-deps/node_modules/.bin/esbuild.
"""
import glob
import json
import pathlib
import re
import shutil
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
UI = ROOT / "ui"

mats = []
for f in sorted(glob.glob(str(ROOT / "material-modeling/materials/mat_*.json"))):
    d = json.load(open(f))
    mats.append({"id": d["material_id"], "name": d["name"],
                 "kind": d["kind"], "category": d["category"]})
matname = {m["id"]: m["name"] for m in mats}


def natural(o):
    n = o["name"].lower()
    ids = [p["material_id"] for p in o["parts"]]
    if "honey" in n:
        return "#d97706"
    if "butter" in n:
        return "#f6d365"
    if "bread" in n or "croissant" in n:
        return "#c98a4b"
    if any("glass" in m for m in ids):
        return "#bfe3f2"
    if any(k in m for m in ids for k in ("steel", "aluminum", "iron", "copper", "brass")):
        return "#c7d0da"
    if any(k in m for m in ids for k in ("wood", "oak", "pine", "bamboo")):
        return "#b07a45"
    if any(k in m for m in ids for k in ("paper", "cardboard")):
        return "#f3e5c3"
    if o["category"] == "food_drink":
        return "#e58e6d"
    if any(k in m for m in ids for k in ("ceramic", "porcelain")):
        return "#f8fafc"
    return "#93c5fd"


objs = []
for f in sorted(glob.glob(str(ROOT / "real-life-objects/objects/*.wmo"))):
    o = json.load(open(f))
    mids = [p["material_id"] for p in o["parts"]]
    objs.append({
        "id": o["object_id"], "name": o["name"], "category": o["category"],
        "shape": o["geometry"]["shape"], "dims": o["geometry"]["dimensions_m"],
        "mass": o["mass_kg"], "failure": o["behavior"]["failure_mode"],
        "materials": mids,
        "materialNames": [matname.get(m, m) for m in mids],
        "colorable": o["category"] != "food_drink" and not any("glass" in m for m in mids),
        "naturalColor": natural(o),
    })
priority = ["Wooden table", "Wooden chair", "Paper cup",
            "Glass flask (chemistry lab)", "Honey", "Butter",
            "Bread loaf", "Stainless steel knife"]
objs.sort(key=lambda o: (priority.index(o["name"]) if o["name"] in priority else 99,
                         o["name"]))
data = {"materials": mats, "objects": objs}
tpl = (UI / "index.template.html").read_text()
html = tpl.replace("__DATA__", json.dumps(data, separators=(",", ":")))

script = re.search(r'<script type="module">(.*)</script>', html, re.S).group(1)
esbuild = shutil.which("esbuild") or str(
    pathlib.Path.home() / "workspace/.tool-deps/node_modules/.bin/esbuild")
with tempfile.TemporaryDirectory() as td:
    src = pathlib.Path(td) / "main.js"
    out = pathlib.Path(td) / "bundle.js"
    src.write_text(script)
    subprocess.run(
        [esbuild, str(src), "--bundle", "--format=iife", "--minify",
         f"--alias:three={UI / 'vendor/three.module.js'}",
         f"--alias:three/addons/controls/OrbitControls.js={UI / 'vendor/OrbitControls.js'}",
         f"--outfile={out}"],
        check=True)
    bundle = out.read_text()
html = re.sub(r'<script type="importmap">.*?</script>', "", html, flags=re.S)
html = re.sub(r'<script type="module">.*</script>',
              lambda _: "<script>\n" + bundle + "\n</script>", html, flags=re.S)
(UI / "index.html").write_text(html)
print("materials", len(mats), "objects", len(objs), "html bytes", len(html))
