# TRIA Compute RS v0.3.2

[English](#english) | [日本語](#日本語)

## English

TRIA Compute RS is an experimental deterministic compute module from the TRIA project. It is a single Rust binary with a JSON CLI, a stdio JSON-RPC 2.0 MCP server, and an embedded Skill ROM. It is designed so that an LLM or agent can find the right operation, then offload calculation, drawing, and small audio tasks to ordinary CPU code instead of estimating results in generated text.

The implementation uses only the Rust standard library. It has no external crates, no model weights, no network client, and no `unsafe` code. File output happens only when the caller explicitly supplies `--out`; `audio.analyze` can also read a WAV path supplied by the caller.

**Local trust boundary:** This experimental CLI/MCP server is not a filesystem sandbox. A caller-supplied `audio.analyze` path is read with the process's OS permissions, and CLI `--out` can overwrite an existing file. Use a trusted client, least-privilege process permissions and a dedicated working directory. Prefer `wav_base64` for in-memory analysis and do not expose the path-based operation to untrusted callers without external path and resource limits.

**[Linux x86-64 executable build candidate](releases/TRIA-Compute-RS-0.3.2-Linux-x86_64-Build-Candidate-DAI0654-TRIA.zip)** (ZIP 573,126 B; stripped executable 989,592 B). [Independent validation](releases/BUILD-VALIDATION.md): official Rust 1.85.1, self-test PASS and verifier ALL_PASS for 39 operations, 59 Skill ROM entries and 12 macros. Source code is unchanged; the archive preserves the pre-link source snapshot and its checksums. This is Linux x86-64 only, not an Android/ARM, Windows or macOS binary. Zero external Rust crates; GNU/Linux dynamic libraries are required.

### Specification

| Item | v0.3.2 |
|---|---:|
| Operations | **39** (`calc.*` 30, `draw.*` 4, `audio.*` 5), plus 3 Skill ROM tools |
| Skill ROM | **59 entries**: 8 control, 39 operation, 12 macro; SROM 1,432 bytes, MSTP 312 bytes |
| Language / edition | Rust 2021 |
| Minimum Rust version | 1.70 (`std::sync::OnceLock`) |
| External crates | 0 |
| Model weights | 0 bytes |
| Rust source | 11 files, 7,178 lines, 270,012 bytes |
| Verification script | 368 lines, Python standard library only |
| Earlier release binary measured on Linux x86_64 | 889,128 bytes with Cargo release, LTO, and stripping (different build) |
| Bundled Linux x86-64 build candidate | **989,592 bytes** (Rust 1.85.1) |
| Direct `rustc -O` binary measured on Linux x86_64 | 5,487,128 bytes, not stripped |
| Interfaces | JSON CLI; stdio JSON-RPC 2.0 MCP (`initialize`, `tools/list`, `tools/call`) |
| License | Apache License 2.0 |

Binary size depends on the target, linker, Rust version, and build profile. The measured Linux binary is dynamically linked to the system C library; it is not a static binary.

### What it can do

#### Exact and numerical calculation (`calc.*`, 30 operations)

- Exact expression evaluation with arbitrary-precision integers and rational numbers.
- Floating-point expression evaluation for trigonometric, exponential, logarithmic, and related functions.
- Rational arithmetic and fixed-digit decimal expansion.
- Interval arithmetic with outward rounding and rejection of division by an interval containing zero.
- Tolerance intervals from absolute or percentage tolerances.
- Unit conversion checked against the seven SI base dimensions, including temperature and information units.
- Evaluation, truth tables, circuit simulation, and exhaustive complete-basis verification for the N6 ternary element. The verifier checks all 81 coefficient settings against the 19,683 possible two-input ternary functions and finds 16 complete bases.
- GCD/LCM, prime factorization, primality testing, modular exponentiation, combinations, permutations, and factorials.
- Exact rational matrix multiplication, determinants, and linear-system solving.
- Descriptive statistics and simple linear regression.
- Electrical calculations: Ohm's law and power, parallel resistors, voltage dividers, RC filters, decibel conversion, and exact triode-stage gain.
- Gregorian calendar date differences and date addition.

Exact operations return reduced fractions where applicable. Floating-point operations are approximations, and interval results are enclosures rather than exact point values.

#### Deterministic drawing (`draw.*`, 4 operations)

- RGBA PNG canvas rendering with rectangles, circles, ellipses, polygons, quadratic and cubic Bezier curves, gradients, alpha, lines, polylines, pixels, and a built-in 5x7 ASCII bitmap font.
- SVG and PNG plots from expressions or numeric series.
- SVG schematics for N6 ternary circuits.
- Canvas dimensions are limited to 2048 x 2048.

#### Pure-math audio (`audio.*`, 5 operations)

- Catalog of synthesis primitives, room presets, and formant-voice defaults.
- Stereo 16-bit WAV synthesis from JSON layers, including oscillators, FM, noise, Karplus-Strong, modal synthesis, filters, envelopes, panning, room reverberation, and limiting.
- Multi-track score rendering with simple instrument models and optional vinyl crackle.
- Experimental zero-weight Klatt-style formant sound generation from Japanese hiragana, katakana, and romaji, plus a small English vowel set. The operation name `audio.tts_formant` is retained from the prototype.
- WAV analysis: peak and RMS level, clipping count, zero-crossing rate, spectral centroid, four-band energy ratios, and autocorrelation F0 estimate.

**TTS is not implemented yet.** Research toward implementing it is under way, and time is being spent on creating voice weights without restrictive licensing fences. The formant operation produces a robotic voice-like sound, but intelligible text-to-speech has not been achieved and it must not be treated as a usable TTS feature. This module also does not provide speech recognition.

#### Skill ROM

The embedded Skill ROM contains 59 routing entries: 8 control routes, one entry for each of the 39 operations, and 12 macros composed only from those operations. `skill.list`, `skill.search`, and `skill.expand` are exposed through both CLI and MCP, so MCP lists 42 tools while the compute operation count remains 39. Search accepts English and Japanese keywords; expanding a macro returns its ordered steps with operation summaries and argument examples. See [skill-rom/README.md](skill-rom/README.md).

### Build

```bash
cd compute/tria-compute-rs

# Direct rustc build
rustc --edition 2021 -O src/main.rs -o tria_compute

# Or Cargo release build
cargo build --release
```

### Verify

```bash
./tria_compute --self-test
python3 verify_compute_rs.py ./tria_compute
sha256sum -c SHA256SUMS
```

On 2026-12-31, v0.3.2 was checked on Linux x86_64 with rustc/cargo 1.101.0:

- direct `rustc` build: success, no warnings;
- Cargo release build: success, no warnings;
- `--self-test`: PASS, 39 operations, 59 Skill ROM entries, 12 macros;
- `verify_compute_rs.py`: `ALL_PASS` for 39/39 operations, Skill ROM integrity/rebuild, CLI, MCP, and error guards.

These checks cover the bundled representative cases. They are not a mathematical proof of every operation or a fuzzing campaign.

### Use

```bash
./tria_compute list
./tria_compute schema calc.triode_gain
./tria_compute expr "(1/3 + 1/6) * 2^10"
./tria_compute run calc.mat_solve_exact --json '{"a":[[2,1],[1,3]],"b":[5,7]}'
./tria_compute run calc.n6_complete_bases --json '{}'
./tria_compute run draw.plot_png --json '{"expr":"sin(x) * exp(-0.1*x)","x_min":0,"x_max":20}' --out plot.png
./tria_compute skill-search "n6 circuit"
./tria_compute skill-expand macro.n6_full_audit
./tria_compute mcp
```

Successful CLI operations print JSON to stdout and exit with code 0. Rejected operations print a structured JSON error to stderr and exit with code 2. Examples include `ZERO_CROSSING`, `DIM_MISMATCH`, `DOMAIN_ERROR`, and `SINGULAR_MATRIX`.

MCP client configuration example:

```json
{
  "mcpServers": {
    "tria-compute": {
      "command": "/path/to/tria_compute",
      "args": ["mcp"]
    }
  }
}
```

### Limits and status

- This is research software, not a certified calculator or safety-critical component.
- Some operations have explicit input limits, such as factorial and combinations up to 2000, canvas dimensions up to 2048, audio duration up to 120 seconds, 64 synthesis layers, and 8192 score notes.
- The exhaustive N6 complete-basis search is intentionally computed rather than hard-coded, so its first run in a process can take several seconds on a small shared CPU. The result is cached for later calls in the same process.
- Windows and macOS builds have not yet been verified by the project.
- The instrument-frequency atlas bundled with the internal v0.3.1 package is not included in this repository subtree; the executable does not depend on it. The Skill ROM is newly generated for the Rust 39 operations and is not a copy or subset of Skill ROM v1.4r2 for Python Compute 2.21.

### Development approach

TRIA is developed through a full vibe-coding workflow. The human researcher defines the objectives, design principles, and final decisions. GPT, Gemini, and Muse assist with design, implementation, experimentation, cross-verification, and documentation under that direction.

### License and support

Copyright 2026 DAI0654-TRIA.

Licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE).

Voluntary support details will be added when the funding setup is ready.

---

## 日本語

TRIA Compute RSは、TRIAプロジェクトの実験的な決定論的演算モジュールです。JSON CLI、stdio JSON-RPC 2.0 MCPサーバー、内蔵Skill ROMを持つ単体のRustバイナリで、LLMやエージェントが適切な操作を探し、計算・描画・小規模な音声処理を生成文の中で見積もらず、通常のCPUコードへ渡せるように作られています。

実装はRust標準ライブラリのみを使います。外部クレート、モデル重み、ネットワーククライアント、`unsafe`コードはありません。ファイル出力は呼び出し側が明示的に`--out`を指定した場合だけ行われ、`audio.analyze`は呼び出し側が指定したWAVパスを読むこともできます。

**ローカル利用時の信頼境界：** この実験用CLI/MCPサーバー自体には、ファイルシステムのサンドボックス機能はありません。`audio.analyze`に指定したパスはプロセスのOS権限で読み込まれ、CLIの`--out`は既存ファイルを上書きする場合があります。信頼できるクライアント、必要最小限の実行権限、専用の作業ディレクトリを使用してください。メモリ内の解析には`wav_base64`を優先し、信頼できない呼び出し元にパス指定の操作を提供する場合は外部でパスと資源使用量を制限してください。

### 仕様

| 項目 | v0.3.2 |
|---|---:|
| 操作数 | **39**（`calc.*` 30、`draw.*` 4、`audio.*` 5）＋Skill ROMツール3件 |
| Skill ROM | **59エントリ**：制御8、操作39、マクロ12。SROM 1,432バイト、MSTP 312バイト |
| 言語 / edition | Rust 2021 |
| 最低Rustバージョン | 1.70（`std::sync::OnceLock`） |
| 外部クレート | 0 |
| モデル重み | 0バイト |
| Rustソース | 11ファイル、7,178行、270,012バイト |
| 検証スクリプト | 368行、Python標準ライブラリのみ |
| 旧Linux x86_64 releaseバイナリの測定値 | Cargo release、LTO、strip適用で889,128バイト（別ビルド） |
| 同梱Linux x86-64ビルド候補 | **989,592バイト**（Rust 1.85.1） |
| Linux x86_64で測定した`rustc -O`直接ビルド | 5,487,128バイト、stripなし |
| 接続口 | JSON CLI、stdio JSON-RPC 2.0 MCP（`initialize`、`tools/list`、`tools/call`） |
| ライセンス | Apache License 2.0 |

バイナリサイズは対象環境、リンカ、Rustバージョン、ビルドプロファイルで変わります。測定したLinuxバイナリはシステムCライブラリへ動的リンクしており、静的バイナリではありません。

### できること

#### 厳密計算・数値計算（`calc.*`、30操作）

- 任意精度整数と有理数による数式の厳密評価。
- 三角関数、指数、対数などを含む浮動小数点数式の評価。
- 有理数演算と固定桁の小数展開。
- 外側丸めを行う区間演算と、ゼロを含む区間での除算拒否。
- 絶対公差またはパーセント公差からの公差区間生成。
- SI 7基本次元で検証する単位換算。温度と情報量の単位も含みます。
- N6三値素子の評価、真理値表、回路シミュレーション、完全基底の全数検証。全81設定について2入力三値関数の全19,683通りへの到達を調べ、16個の完全基底を見つけます。
- 最大公約数・最小公倍数、素因数分解、素数判定、剰余べき乗、組合せ、順列、階乗。
- 厳密な有理数行列積、行列式、連立一次方程式の解。
- 記述統計と単回帰。
- 電気回路計算。オームの法則と電力、並列抵抗、分圧、RCフィルタ、デシベル変換、三極管増幅段の厳密な電圧利得。
- グレゴリオ暦の日数差と日付加減算。

厳密操作は該当する場合に既約分数を返します。浮動小数点操作は近似であり、区間結果は一点の厳密値ではなく包含区間です。

#### 決定論的描画（`draw.*`、4操作）

- 矩形、円、楕円、多角形、2次・3次ベジェ曲線、グラデーション、透過、線、折れ線、ピクセル、内蔵5×7 ASCIIビットマップフォントによるRGBA PNGキャンバス描画。
- 数式または数値系列からのSVG・PNGグラフ描画。
- N6三値回路のSVG配線図生成。
- キャンバス寸法は最大2048×2048です。

#### 純数式オーディオ（`audio.*`、5操作）

- 合成プリミティブ、部屋プリセット、フォルマント声初期値の一覧。
- JSONレイヤーからのステレオ16-bit WAV合成。オシレーター、FM、ノイズ、Karplus-Strong、モーダル合成、フィルタ、エンベロープ、パン、部屋残響、リミッターを含みます。
- 簡易楽器モデルと任意のレコードノイズを持つ複数トラック楽譜レンダリング。
- 日本語のひらがな、カタカナ、ローマ字と小規模な英語母音集合から音を作る、重みゼロの実験的Klatt風フォルマント音生成。操作名`audio.tts_formant`は試作時の名前を残したものです。
- WAV解析。ピークとRMSレベル、クリップ数、ゼロ交差率、スペクトル重心、4帯域エネルギー比、自己相関によるF0推定。

**TTSは現在、実装するために研究中です。** 柵のない重みを作るために時間を使っています。フォルマント操作はロボットのような声らしい音を出しますが、聞き取れる文章読み上げには達しておらず、使えるTTS機能として扱ってはいけません。このモジュールは音声認識も提供しません。

#### Skill ROM

内蔵Skill ROMには59件のルーティングエントリがあります。制御経路8件、39操作それぞれへのエントリ、マクロ12件です。`skill.list`、`skill.search`、`skill.expand`をCLIとMCPの両方で公開するため、MCPツールは42件になりますが、演算操作数は39のままです。検索は日英キーワードに対応し、マクロ展開では順序付き手順、操作概要、引数例を返します。詳細は[skill-rom/README.md](skill-rom/README.md)を参照してください。

### Linux x86-64用ビルド候補

[実行ファイル同梱ZIP](releases/TRIA-Compute-RS-0.3.2-Linux-x86_64-Build-Candidate-DAI0654-TRIA.zip)（573,126 B、実行ファイル989,592 B）。[独立ビルド・検証記録](releases/BUILD-VALIDATION.md)はRust 1.85.1による39操作・59 Skill ROM項目・12マクロの検証済み結果を記載します。元Rust実装に変更なし。ZIP内のソースは配布リンク追記前のスナップショットとSHAを保持しています。外部crateは不要ですがLinux共有ライブラリを使用し、Android・ARM・Windows・macOS用ではありません。

### ビルド

```bash
cd compute/tria-compute-rs

# rustc単体
rustc --edition 2021 -O src/main.rs -o tria_compute

# またはCargo release
cargo build --release
```

### 検証

```bash
./tria_compute --self-test
python3 verify_compute_rs.py ./tria_compute
sha256sum -c SHA256SUMS
```

2026-12-31にLinux x86_64、rustc/cargo 1.101.0でv0.3.2を確認しました。

- `rustc`直接ビルド：成功、警告なし
- Cargo releaseビルド：成功、警告なし
- `--self-test`：PASS、39操作、Skill ROM 59エントリ、マクロ12件
- `verify_compute_rs.py`：39/39操作、Skill ROM整合性・再生成、CLI、MCP、エラーガードについて`ALL_PASS`

これらは同梱した代表ケースの確認です。全操作の数学的証明やファズテストではありません。

### 使い方

```bash
./tria_compute list
./tria_compute schema calc.triode_gain
./tria_compute expr "(1/3 + 1/6) * 2^10"
./tria_compute run calc.mat_solve_exact --json '{"a":[[2,1],[1,3]],"b":[5,7]}'
./tria_compute run calc.n6_complete_bases --json '{}'
./tria_compute run draw.plot_png --json '{"expr":"sin(x) * exp(-0.1*x)","x_min":0,"x_max":20}' --out plot.png
./tria_compute skill-search "n6 回路"
./tria_compute skill-expand macro.n6_full_audit
./tria_compute mcp
```

成功したCLI操作はJSONを標準出力へ出して終了コード0で終わります。拒否された操作は構造化JSONエラーを標準エラーへ出して終了コード2で終わります。例として`ZERO_CROSSING`、`DIM_MISMATCH`、`DOMAIN_ERROR`、`SINGULAR_MATRIX`があります。

MCPクライアント設定例：

```json
{
  "mcpServers": {
    "tria-compute": {
      "command": "/path/to/tria_compute",
      "args": ["mcp"]
    }
  }
}
```

### 制限と状態

- 研究用ソフトウェアであり、認証済み計算機や安全上重要な部品ではありません。
- 一部の操作には明示的な入力制限があります。階乗と組合せは2000まで、キャンバスは2048まで、音声は120秒まで、合成レイヤーは64まで、楽譜ノートは8192までです。
- N6完全基底探索は固定値を返すのではなく実際に全数計算するため、小さい共有CPUではプロセス内の初回実行に数秒かかることがあります。結果は同じプロセス内の後続呼び出し用にキャッシュされます。
- WindowsとmacOSでのビルドはプロジェクト側でまだ検証していません。
- 内部v0.3.1パッケージに同梱されていた楽器周波数アトラスは、このリポジトリ配下には含めていません。実行ファイルはそれに依存しません。Skill ROMはRust版39操作専用に新規生成したもので、Python版Compute 2.21向けSkill ROM v1.4r2の複写や部分集合ではありません。

### 開発手法

TRIAはフルバイブコーディングで開発しています。人間の研究者が目的、設計原則、最終判断を定め、その方針の下でGPT、Gemini、Museが設計、実装、実験、相互検証、文書作成を支援します。

### ライセンスと支援

Copyright 2026 DAI0654-TRIA。

[Apache License 2.0](LICENSE)でライセンスされています。[NOTICE](NOTICE)も参照してください。

任意の支援方法は、受付設定が整い次第案内します。
