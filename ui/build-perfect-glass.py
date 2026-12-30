#!/usr/bin/env python3
"""Bundle perfect-glass.template.html with vendored Three.js into one file."""
import pathlib, re, subprocess, tempfile
UI = pathlib.Path(__file__).resolve().parent
tpl = (UI / "perfect-glass.template.html").read_text()
script = re.search(r'<script type="module">(.*)</script>', tpl, re.S).group(1)
esbuild = str(pathlib.Path.home() / "workspace/.tool-deps/node_modules/.bin/esbuild")
with tempfile.TemporaryDirectory() as td:
    src = pathlib.Path(td) / "main.js"; out = pathlib.Path(td) / "bundle.js"
    src.write_text(script)
    subprocess.run([esbuild, str(src), "--bundle", "--format=iife", "--minify",
        f"--alias:three={UI / 'vendor/three.module.js'}",
        f"--alias:three/addons/controls/OrbitControls.js={UI / 'vendor/OrbitControls.js'}",
        f"--outfile={out}"], check=True, capture_output=True)
    bundle = out.read_text()
html = re.sub(r'<script type="module">.*</script>',
              lambda _: "<script>\n" + bundle + "\n</script>", tpl, flags=re.S)
(UI / "perfect-glass.html").write_text(html)
print("perfect-glass.html", len(html), "bytes")
