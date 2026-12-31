# Figures / 図表の来歴

All four SVGs were produced by actual TRIA Image & Draw Engine 0.1 calls (svg_create and svg_draw; eight successful calls). Inkscape rasterized the SVGs to PNG. No claim is made that document assembly, instrument model calculation, or rasterization ran inside TRIA. The engine archive's SHA and source hash are recorded in figures/DRAWING-PROVENANCE.json; its own manifest was independently checked. It is not distributed with this document.

全4図のSVGは実際のTRIA Image & Draw Engine 0.1の描画APIを利用して作成（8呼出し成功）。PNG化はInkscape。音響演算や文書組版を描画器が行ったという意味ではない。原エンジンは別取得する必要があり、本資料には含めない。

- p7-architecture: logical schematic, not a measured physical circuit.
- rom-storage: checked bytes and derived payload; code, runtime, optional overlay are separate.
- prediction-snr: archived SNR medians, equal byte cost within each binary/ternary pair; the wrong-history result is deliberately invalid.
- deadline-performance: archived mixed-voice render p99 and missed render deadlines, not hardware real-time certification.

The figure declaration inputs (.draw.json), data JSON and SVG/PNG are included in the reading edition. The separate archive includes make_figures.py; the Git reading edition may omit that script. With an authorized original engine archive, Python 3 and Inkscape installed, reproduce the four diagrams using:

```sh
python3 -B make_figures.py --engine-zip /path/to/authorized/TRIA-Image-0.1_Proto.zip --out new_figures
```

SVG bytes depend on engine version and inputs; PNG bytes may vary with rasterizer/font version. The shipped figure hashes identify the delivered assets. This regenerates diagrams only, not the original audio experiments.
