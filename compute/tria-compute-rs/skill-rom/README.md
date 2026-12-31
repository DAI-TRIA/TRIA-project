# TRIA Compute RS Skill ROM v0.1

[English](#english) | [日本語](#日本語)

## English

This Skill ROM is a routing table made specifically for the 39 operations in TRIA Compute RS v0.3.2. It lets a small LLM or agent search for the right deterministic operation, inspect its argument example, and expand a macro into ordered operation steps before calling the compute module.

It is not a copy or subset of Skill ROM v1.4r2 for Python Compute 2.21. That ROM routes to a different operation set, so this table was newly generated for the Rust operation names.

### Contents

| Entry kind | Count | Purpose |
|---|---:|---|
| `ctrl.*` | 8 | Hold, missing-input, conflict, unknown-term, context, and verified-return routes |
| Operation entries | 39 | One routing entry for every `calc.*`, `draw.*`, and `audio.*` operation |
| `macro.*` | 12 | Ordered recipes composed only from the 39 Rust operations |
| **Total** | **59** |  |

The 12 macros cover exact-expression checking, interval/tolerance checking, unit-checked calculation, N6 audit, number-theory audit, exact linear systems, statistics reporting, circuit design checks, calendar planning, plot/render work, audio synthesis verification, and score-render verification.

`audio.tts_formant` is included because it is one of the 39 operations, but its entry carries experimental and NOT_TTS flags. TTS is not implemented yet; research toward implementing it is under way, with time being spent on creating voice weights without restrictive licensing fences.

### Files

| File | Meaning |
|---|---|
| `skills_rom_rs.bin` | SROM binary: 16-byte header plus 59 fixed 24-byte entries |
| `skills_rom_rs.bin.b64` | Exact SROM bytes in base64; embedded by the Rust binary |
| `skills_rom_rs.manifest.json` | Human-readable names, categories, summaries, English/Japanese keywords, and routing fields |
| `macro_steps_rs.bin` | MSTP binary: 16-byte header plus fixed 8-byte macro-step records |
| `macro_steps_rs.bin.b64` | Exact MSTP bytes in base64; embedded by the Rust binary |
| `macro_steps_rs.manifest.json` | Human-readable macro step table |

The Rust binary embeds the base64 tables and manifests, decodes them, verifies magic, version, sizes, CRC32, binary/manifest field agreement, all 39 operation names, and every macro step. No Skill ROM file is needed beside the executable at runtime. In the GitHub source snapshot, the exact ROM bytes are stored as `.bin.b64`; running the builder also writes the corresponding `.bin` files locally.

### Use

```bash
./tria_compute skill-list
./tria_compute skill-list macro
./tria_compute skill-search "n6 circuit"
./tria_compute skill-search "単位 換算"
./tria_compute skill-expand macro.n6_full_audit
./tria_compute skill-expand 204
```

The same functions are MCP tools:

- `skill.list` with optional `{"kind":"control|op|macro"}`
- `skill.search` with `{"query":"n6 circuit","limit":10}`
- `skill.expand` with `{"name":"macro.n6_full_audit"}` or `{"skill_id":204}`

MCP therefore exposes 42 tools: the 39 compute/draw/audio operations plus these three Skill ROM tools. The operation count remains 39; the Skill ROM tools are routing and inspection tools, not additional compute operations.

### Rebuild

```bash
python3 tools/build_skill_rom.py
```

The builder uses only the Python standard library and deterministically regenerates the `.bin`, `.bin.b64`, and manifest files. The verifier checks that the base64 files decode to the binaries, that manifest SHA-256 values match, and that rebuilding produces identical files.

---

## 日本語

このSkill ROMは、TRIA Compute RS v0.3.2の39操作専用に作ったルーティング表です。小さいLLMやエージェントが、演算モジュールを呼ぶ前に適切な決定論的操作を検索し、引数例を確認し、マクロを順序付き操作手順へ展開できるようにします。

Python版Compute 2.21向けSkill ROM v1.4r2の複写や部分集合ではありません。そちらは別の操作集合へ振り分けるため、この表はRust版の操作名に合わせて新規生成しました。

### 内容

| エントリ種別 | 件数 | 用途 |
|---|---:|---|
| `ctrl.*` | 8 | 保留、入力不足、矛盾、未知語、文脈、検証済み返却への経路 |
| 操作エントリ | 39 | `calc.*`、`draw.*`、`audio.*`の全操作に1件ずつ対応 |
| `macro.*` | 12 | Rust版39操作だけから構成した順序付き手順 |
| **合計** | **59** |  |

12個のマクロは、厳密数式の検算、区間・公差の検算、単位確認つき計算、N6監査、整数論監査、厳密連立一次方程式、統計報告、回路設計検算、日付計画、グラフ・描画、音声合成検証、楽譜レンダリング検証を扱います。

`audio.tts_formant`は39操作の一つなので収録していますが、実験的であることとNOT_TTSであることを示すフラグを付けています。TTSは現在、実装するために研究中で、柵のない重みを作るために時間を使っています。

### ファイル

| ファイル | 内容 |
|---|---|
| `skills_rom_rs.bin` | SROMバイナリ。16バイトヘッダ＋59件の24バイト固定エントリ |
| `skills_rom_rs.bin.b64` | SROMの正確なバイト列をbase64化したもの。Rustバイナリへ埋め込み |
| `skills_rom_rs.manifest.json` | 名前、分類、概要、日英キーワード、ルーティング項目の可読表 |
| `macro_steps_rs.bin` | MSTPバイナリ。16バイトヘッダ＋8バイト固定のマクロ手順レコード |
| `macro_steps_rs.bin.b64` | MSTPの正確なバイト列をbase64化したもの。Rustバイナリへ埋め込み |
| `macro_steps_rs.manifest.json` | マクロ手順の可読表 |

Rustバイナリはbase64表とmanifestを埋め込み、復号して、マジック、バージョン、サイズ、CRC32、バイナリとmanifestの項目一致、39操作名、マクロ全手順を検証します。実行時にSkill ROMファイルを横へ置く必要はありません。GitHubのソーススナップショットでは、正確なROMバイト列を`.bin.b64`として保存し、生成器を実行すると対応する`.bin`もローカルへ書き出されます。

### 使い方

```bash
./tria_compute skill-list
./tria_compute skill-list macro
./tria_compute skill-search "n6 回路"
./tria_compute skill-search "単位 換算"
./tria_compute skill-expand macro.n6_full_audit
./tria_compute skill-expand 204
```

同じ機能をMCPツールとしても公開します。

- `skill.list`：任意で`{"kind":"control|op|macro"}`
- `skill.search`：`{"query":"n6 回路","limit":10}`
- `skill.expand`：`{"name":"macro.n6_full_audit"}`または`{"skill_id":204}`

したがってMCP公開ツールは42件です。計算・描画・音声の39操作に、Skill ROMの検索・展開用3ツールを加えたものです。操作数は39のままで、Skill ROMツールは追加の演算操作ではありません。

### 再生成

```bash
python3 tools/build_skill_rom.py
```

生成器はPython標準ライブラリのみを使い、`.bin`、`.bin.b64`、manifestを決定論的に再生成します。検証器は、base64がバイナリへ戻ること、manifestのSHA-256が一致すること、再生成結果が同一であることを確認します。
