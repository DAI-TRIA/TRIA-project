# Evidence and reproducibility boundary / 証拠と再現範囲

**DAI0654-TRIA · 31 December 2026.** All measurements in this research note refer to the dated isolated research records. Summary data are public-candidate transcriptions and arithmetic, not a new codec implementation. The source archives, raw waveforms, executable codec and full implementation are not redistributed. These records are internal research verification, not external peer review.

## Archived experiments / 既存測定記録

- *TRIA 波形・6分類による音楽圧縮独立検証 0.1*: original procedural 16-second material, 64 reversible candidates, 256 short/boundary conditions, 30 invalid class code and four file corruption cases rejected. The separately measured initial FLAC8 differed from later metadata-controlled comparison by 30 bytes.
- *TRIA 立体3軸音響圧縮試験（時間×定位×6分岐階層）*: 45 full-format candidates, 1,728 short/remainder/extreme-value packet cases, 258 malformed-header/length rejections. Reported 494/6/0 selected hierarchy depth counts. The three-axis effect and optional hierarchy consistent with the data.
- *TRIA 中央専用パイプ・周辺分離収納研究*: 17 full music packets, direct byte comparison with left/right payloads. Separation of metadata effects (4,936 B) and central payload improvement (19,385 B).
- *TRIA 中央パイプ・新規音源固定方式独立検証 0.1*: source creation and frozen test independently performed; four additional sources tested with central method=1, adjacent history and no central order reselection. Prior 1536-frame adaptive tile, Rice basis, pre-specified secondary reselected mode, same FLAC setting; 20 saved containers independently reopened and decoded.
- *TRIA 中央パイプの整数周期予測・完全可逆試験*: 15 complete candidates, time-only/periodic coding and actual complete file selection. Periodic prediction locally decreased Rice cost but could increase full LZMA size.
- *TRIA 中央波形を生成規則へ変換：6N多拍三値・位相・整数コンデンサ・残差0整列*: 28 model and 15 alignment files exact PCM, old outer side byte streams unchanged. State reuse and zero mask checks. Equal model binary storage smaller than ternary across five music-like sources.
- *TRIA-FLAC Converter Lab 0.1*: paged TFP1 converter emitting standard FLAC verbatim; three primary inputs exact PCM, original page 0/3/83 exact seek, six malformed/out-of-range/existing-output cases rejected. These are finite fault probes, not security proof.
- Independent final publication audit: decoded final experimental candidates and FLAC8 comparators anew (10/10 PCM byte equality); checked TFP1 48 kHz/16-bit and 96 kHz/24-bit native C stream conversion through external FFmpeg (2/2 exact), RSS 3,328 KiB. Observed output waiting up to 273.454 ms and 61.410 ms on the two cases; no real-time guarantee.

Each stage's original report and raw evidence remain in the original research archive. The current work checked the original report tables and actual file byte lengths; the independently verified PCM fingerprints below identify exact input/output pairs. No private locations or original recordings are necessary to read this public summary. Original samples are synthetic, not a representative commercial recording corpus.

## Exact verification fingerprints / 完全復元の照合値

| Source | Original PCM SHA-256 | Selected smallest packet SHA-256 |
|---|---|---|
| Original | a903a7b4d8c86a342341d094796071faa96de61d960f5dc44730a7a8690a24d9 | 91a54a29784de5dc8515a58dab1d72b6f6d7c3f5625a5267da98a3f5df03da52 |
| Sparse | 492f13142b9c2bb72ec8dd9910ddb460ec62c12b3e8cf081117c3346720e55a5 | c6d17260a5c3a4841e8880f5e674d8b4153f888b25ec4b03a59b6240f73044a3 |
| Dense | b8e2ce1a474a90cd5c1259af63ca09f1d583cd711c9c7b216301b5381ecdff57 | 257947b731e52be4a827861047eb4bbc0b9b07c9aaa6b5431aea0b42238990b2 |
| Transient | 262749d6668dcd00d9599afff633fa53bd6e724f881a07959ed8c53d476e1fc4 | 11c4d3c756e4f0a5e3d1a05d5ea98838ba945f636a76f2f3a5f0b3d2f3a21e85 |
| Delay diagnostic | 827b0eb848112ebdb0d48fd91c95d023a417c6c50162dc5336c835c8eca3c660 | 5dd7d39828904e1f00f9d9457c4a526f8ca6fee96a78e477b6a5b5646cc5653e |

## Comparison controls / 比較条件

The original and later FLAC8 actual files were generated using FFmpeg. Relevant flags: `-c:a flac -compression_level 8 -fflags +bitexact -flags:a +bitexact -map_metadata -1 -metadata_header_padding 0`. All five reference files were independently parsed: metadata block type 0 length 34, type 4 length 14, no type 1 (padding); total 60 B including signature and metadata headers. Different codec implementations/settings can produce different byte counts. There is no claim of equal CPU time; the developmental encoders explored candidates and compared full stored file sizes. The FLAC decoding and experimental decoding gave identical original PCM.

The held-out comparison was frozen only for the initial fixed central experiment. Later candidates were developed using the same five-source material. Formula: percentage change $100(B_{experimental}/B_{FLAC}-1)$. Aggregate percentage uses sums (not mean of per-file percentages). A 20% reduction target is $0.8B_{FLAC}$, not an achieved reduction.

## Selected CSV files / 公開数値表

- `results.csv`: five source comparisons, frozen, later time/periodic and post-hoc selected model/zero candidates.
- `original_16s.csv`: stages for the original 16 seconds, identifying selection scope and representation.
- `analytic_model_controls.csv`: positive-control model signals; not music.
- `class_count_short_signals.csv`: earlier 20-piece classification experiment, separate from musical-source totals. No guaranteed gain with more groups.
- `secondary_exact_four_signals.csv`: separate short-signal secondary compression probes; the historical FLAC comparison is not asserted to be level 8.
- `converter_probe.csv`: separate TFP1 conversion trials. Output standard FLAC bytes are interchange cost, not storage size.

See `FIGURES.md` for reproducing figures using an authorized engine source. A reader can reproduce arithmetic from the CSVs and replay drawing operations. Fully repeating compression/decoding requires the separate unreleased experimental code and original inputs; this research note does not claim to supply them. 

公開範囲は著者の研究文章、選定した測定値、図および図再現手順のみ。元音源、第三者ソース、既存TRIA本体、非公開実装は同梱しない。先行技術としてFLAC/Rice/整数lifting/LZMA/zlib等を引用し、独自の統合研究と区別する。

Complementary official implementation documentation: [zlib manual](https://zlib.net/manual.html), [XZ Utils manual](https://tukaani.org/xz/man/xz.1.html), [FFmpeg codecs](https://www.ffmpeg.org/ffmpeg-codecs.html). No third-party source is relicensed.
