# Figure provenance / 図の由来

All five vector illustrations were drawn by the unmodified **TRIA Image & Draw Engine 0.1** using its actual `svg_create` and `svg_draw` APIs; the research script calculates coordinates and supplies declarative SVG operations. Rasterization to PNG is by Inkscape. We do not describe the rasterizer as TRIA or claim that the image engine computed the compression metrics.

The separately held engine archive was SHA-256 verified against `9bbaec0995830682c7cbd584e101ee7d202302f6a38f319f7e13c37f03658810`; every entry on its own SHA manifest was also verified. The engine is not redistributed in this package. Use only a copy you are authorized to access. The separately archived research ZIP includes the figure-generation script. The Git reading edition provides documents, CSV, SVG/PNG and declarative drawing inputs but does not include the script itself; the command below applies to the research ZIP.

```sh
python3 -B make_figures.py --engine-zip /path/to/authorized/TRIA-Image-0.1_Proto.zip --out new_figures
```

The generated SVGs, PNGs and `*.draw.json` inputs are included, with source values and hashes in `figures/FIGURE-DATA.json` and verified rendering provenance in `figures/DRAWING-PROVENANCE.json`. Different Inkscape/font versions may change PNG raster bytes. SVG inputs and fixed coordinates are recorded for replay. Check `SHA256SUMS.txt` for package integrity. The logical diagrams are illustrations, not a claim of physical 3D chip manufacture or actual sound-source localization.

Figure 3 uses full-file costs (except unwrapped raw PCM) and the controlled FLAC8 comparison; the dashed 20% reduction line is a goal, not an achieved mark. Figure 4 compares frozen and post-hoc selected variants relative to FLAC on each source, with losses retained. Figure 5 separately shows compatibility output size and dedicated arena vs observed process RSS.

5枚のSVGは既存TRIA Image & Draw Engineの実APIで描画し、PNGのみInkscapeで変換した。図生成の数値と座標は本スクリプト、圧縮結果は既存測定に由来する。数値の再検算および図の再現が可能。描画エンジン原本は許諾未確認のため収録しない。Git閲覧版には図生成スクリプトを同梱せず、別保存の研究ZIPに収録する。上記コマンドはその研究ZIP向け。模式図は実回路・音源分離の実証ではない。
