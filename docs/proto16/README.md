# TRIA Compute RS 5D · proto16

![Orbit — chrome, glass and a luminous sphere above a reflective floor](Orbit.jpg)

**Orbit** · [Scene JSON](Orbit.json) · `sim.physics3d_av`  
Frame 3 of 4. The renderer traced 4,058,394 rays across the sequence.  
反射と透過を組み合わせた剛体シーンの3コマ目。全4コマで約406万本の光線を追跡しました。

## Motion / 動作例

| [Blue Tide](BlueTide.json) | [Leap](Leap.json) |
| :---: | :---: |
| ![Fluid particles against two spheres](BlueTide.gif) | ![Running jump with a simulated cape](Leap.gif) |
| 960 × 540 · 120 frames · 4.8 s | 640 × 360 · 64 frames · 3.2 s |

**Blue Tide** · A 10 × 13 × 9 particle grid collapses against two obstacles. The run recorded 13,478 sampled states in 5D memory, using 93,454 bytes after compression (175,214 bytes before).  
青い粒子1,170個が崩れ、2つの球に衝突します。5Dメモリに記録した13,478件の状態は175,214 Bから93,454 Bに圧縮され、部分復元にも成功しました。

**Leap** · The character runs and jumps with a simulated cape. Try changing `style_s` from 0.94 to 0.2 while leaving `time_warp` unchanged to compare poses.  
走って跳ぶキャラクターとマントの動きを描きます。時間設定を固定したまま第5軸の `style_s` を0.94から0.2に変えると、姿勢の違いを比較できます。

## Rendering / 生成手順

These inputs require the proto16 development build. Run from this folder with the executable on your PATH. FFmpeg converted the original AVIs to silent 10 fps GIF previews and extracted the still.  
開発版proto16用の入力例です。実行ファイルにパスを通し、このフォルダで実行します。掲載用の無音GIF（10 fps）と静止画への変換にはFFmpegを使いました。

```sh
tria_compute_5d_p16 run draw.softfluid3d_gif --json-file BlueTide.json --out BlueTide.avi
tria_compute_5d_p16 run sim.character5d_av --json-file Leap.json --out Leap.avi
tria_compute_5d_p16 run sim.physics3d_av --json-file Orbit.json --out Orbit.avi
```

[TRIA](../../README.md) · [6N-5D & Tetra-4D papers / 論文](https://github.com/DAI-TRIA/TRIA-6N-Architecture)
