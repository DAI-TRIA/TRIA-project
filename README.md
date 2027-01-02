<a name="tria"></a>

![TRIA · Ternary computing · Six N6 elements on an octahedron. The orange face connects three cells.](docs/figures/tria-signal.svg)

<p align="center">
  <a href="#日本語">日本語</a>　 /　 <a href="#english">English</a>　 /　 <a href="docs/proto16/README.md">5D Gallery</a>　 /　 <a href="https://github.com/DAI-TRIA/TRIA-Codec-RS">Codec</a>　 /　 <a href="https://github.com/DAI-TRIA/TRIA-Vault">Vault</a>　 /　 <a href="LICENSE">Apache 2.0</a>
</p>

<h2 align="center">−1、0、＋1。三つの値で、どこまで作れるか。</h2>
<p align="center"><b>How far can three values take us?</b></p>

<p align="center">
<a href="https://github.com/DAI-TRIA/TRIA-6N-Architecture/tree/main/research/n6-6n/lean4"><img width="32%" alt="Lean 4 proof for all 19,683 two-input ternary functions" src="docs/figures/tria-proof.svg"></a>
<a href="compute/tria-compute-rs/README.md"><img width="32%" alt="Compute RS v0.3.2 · 39 Rust operations" src="docs/figures/tria-compute.svg"></a>
<a href="https://github.com/DAI-TRIA/TRIA-Weight-Compression"><img width="32%" alt="BF16 · 33.25% less storage across 21 selected extracts" src="docs/figures/tria-weight.svg"></a>
</p>

**オレンジの三角形に注目。** 頂点にある三つのN6は、それぞれ係数と入力を選べます。信号を再利用でき、外部定数を使わないこの回路では、二入力三値関数の全19,683通りを作れます。二素子では、両方の入力が −1 のときだけ 0、残りは −1 を返す関数に届きません。

**Look at the orange triangle.** Its three N6 cells cover every two-input ternary function. Each cell chooses its own coefficients and ordered inputs. Signals can be reused, with no external constants. Two cells cannot return 0 at (−1, −1) and −1 everywhere else.

[**Lean 4 · 証明を実行 / Run the proof**](https://github.com/DAI-TRIA/TRIA-6N-Architecture/tree/main/research/n6-6n/lean4)　·　[**Zenodo · 論文 / Preprint v1.1**](https://zenodo.org/records/25843024)　·　[**Rust · 全39操作 / Operations**](#operation-catalog)

## 5D in motion　/　流体と布の動きを見る

| Blue Tide · 1,170 particles / 流体 | Leap · Motion and cloth / 跳躍と布 |
| :---: | :---: |
| [![Blue Tide · 1,170 particles](docs/proto16/BlueTide.gif)](docs/proto16/BlueTide.json) | [![Leap · running figure and cloth simulation](docs/proto16/Leap.gif)](docs/proto16/Leap.json) |

[Ray-traced still and scene files / レイトレーシング画像と入力JSON](docs/proto16/README.md)  
Rendered with **TRIA Compute RS 5D proto16**. The v0.3.2 download below is an earlier build.  
映像は開発版 **proto16** で生成しました。下の公開ビルド v0.3.2 とは機能が異なります。

## TRIA Engine in motion / 開発中の物理演算エンジン

[![TRIA Motion Study · development build v2.21.6](docs/motion/TRIA-Motion-Study-preview.gif)](docs/motion/TRIA-Motion-Study-v2.21.6.mp4)

**[Full video (MP4) / 動画本編（MP4）](docs/motion/TRIA-Motion-Study-v2.21.6.mp4)** · 14 s · 1280 × 720 · 60 fps · Silent / 無音

開発中の物理演算エンジン **TRIA Engine v2.21.6** を用いた動作研究。走る・お辞儀・旋回・手を振る動作を、物理演算とキーフレームを組み合わせて表現した映像デモです。エンジン本体や未公開実装を配布するものではありません。

A motion study using the **TRIA Engine v2.21.6** physics engine currently in development. Running, bowing, turning and waving are demonstrated using physics and keyframes. This is a video demonstration, not a release of the engine or its unpublished implementation.

## Research highlights / 研究ハイライト

TRIA began with a question about running AI on Android. These studies explore compact circuits, memory and storage.  
AndroidでAIを動かそうと始めたTRIA。演算回路、記憶、重みの保存をどこまで小さくできるか、実験を重ねています。

| Study / 研究 | What to look for / 着眼点 | PDF |
| :-- | :-- | :-- |
| [6N-5D](https://github.com/DAI-TRIA/TRIA-6N-Architecture) | Six processors, 15 links. Change the meaning of the fifth coordinate to search or combine states.<br>6基を15本の経路で接続。第5軸の意味を切り替え、状態を検索・集約します。 | [EN](https://github.com/DAI-TRIA/TRIA-6N-Architecture/blob/main/research/6n-5d/TRIA-6N-5D-Formal-Preprint-v1.0-EN.pdf) · [日本語](https://github.com/DAI-TRIA/TRIA-6N-Architecture/blob/main/research/6n-5d/TRIA-6N-5D-Formal-Preprint-v1.0-JA.pdf) |
| [Tetra-4D](https://github.com/DAI-TRIA/TRIA-6N-Architecture) | What survives when computation stalls? Four processors track elapsed time and memory updates separately.<br>演算が止まっても記憶を保てるか。4基で経過時間と記憶の更新を分けて検証します。 | [EN](https://github.com/DAI-TRIA/TRIA-6N-Architecture/blob/main/research/tetra-4d/TRIA-Tetra-4D-Formal-Preprint-v1.0-EN.pdf) · [日本語](https://github.com/DAI-TRIA/TRIA-6N-Architecture/blob/main/research/tetra-4d/TRIA-Tetra-4D-Formal-Preprint-v1.0-JA.pdf) |
| [BF16 compression / 可逆圧縮](https://github.com/DAI-TRIA/TRIA-Weight-Compression) | **33.25% less storage** on 21 selected Gemma 4 E4B matrix extracts, with bit-exact recovery.<br>Gemma 4 E4B系の21行列から抽出したデータで、元のビット列を完全復元しながら**容量を33.25%削減**。 | [EN](https://github.com/DAI-TRIA/TRIA-Weight-Compression/blob/main/papers/TRIA-BF16-Lossless-Compression-EN.pdf) · [日本語](https://github.com/DAI-TRIA/TRIA-Weight-Compression/blob/main/papers/TRIA-BF16-Lossless-Compression-JA.pdf) |

**Try the tools / 実験キット** · [Weight24 + GGUF Pipe](https://github.com/DAI-TRIA/TRIA-Weight-Compression#experimental-cli-kits) · [日本語の使い方と注意点](https://github.com/DAI-TRIA/TRIA-Weight-Compression#kits-ja)  
Weight24 takes raw BF16 data. The follow-up test used 25 tensor extracts. Neither figure describes an entire model.  
Weight24の入力は生のBF16データです。後続のキット試験は25テンソルの抽出データを使用。いずれもモデル全体の圧縮率ではありません。

## [TRIA Compute RS](compute/tria-compute-rs/README.md) · v0.3.2

| **989,592 bytes** | **39 operations** | **0 external crates** |
| --- | --- | --- |
| Validated Linux x86-64 build<br>独立検証済 約966 KiB | 30 math · 4 drawing · 5 audio<br>演算30・描画4・音響5 | No model weights<br>学習済み重みも不要 |

**[Download the independently built Linux x86-64 ZIP](compute/tria-compute-rs/releases/TRIA-Compute-RS-0.3.2-Linux-x86_64-Build-Candidate-DAI0654-TRIA.zip)** (573,126 B; executable 989,592 B) · [Build validation / ビルド検証](compute/tria-compute-rs/releases/BUILD-VALIDATION.md). This candidate is Linux x86-64 only; it is not an Android/ARM, Windows or macOS build.

**[Linux x86-64用ビルド候補ZIP](compute/tria-compute-rs/releases/TRIA-Compute-RS-0.3.2-Linux-x86_64-Build-Candidate-DAI0654-TRIA.zip)**（573,126 B、実行ファイル989,592 B）。Android・ARM・Windows・macOS用ではありません。元Rust実装を変えず、39操作・59 Skill ROM項目・12マクロを独立検証しています。

Run it from a terminal or connect an AI client via MCP. Three additional [Skill ROM tools](compute/tria-compute-rs/skill-rom/README.md) let the client look up operations, inspect arguments and expand saved procedures.

ターミナルから直接使えます。MCP経由でAIにつなぐと、内蔵のSkill ROMが提供する3つのツールで、操作の検索・引数の確認・手順の展開ができます。

### Try it / 試してみる

From the repository root with Rust and Cargo installed / RustとCargoを用意し、リポジトリのルートで実行します。

```bash
cd compute/tria-compute-rs
cargo run --release -- expr '(1/3 + 1/6) * 2^10'
```

The exact result is **512**. / 分数のまま計算すると **512** になります。

[Connect via MCP / MCP接続](compute/tria-compute-rs/README.md) · [Browse all operations / 全39操作の一覧](#operation-catalog)

## Explore the research / 研究を読む

The repository includes the standalone compute unit and research materials. The full AI system is still in development.

ここに収録しているのは単体で動く演算器と研究資料です。AI本体は開発中です。

| Topic / テーマ | Result / 研究結果 |
| --- | --- |
| [N6 → 6N](research/n6-6n/README.md) | **19,683 functions with three independently configured cells** on an octahedral face, with selectable ordered input sources and a fixed final output. The elementary N6 has 81 functions.<br>正八面体の三角面にある三素子（独立係数・入力選択・固定出力）で二入力三値関数全19,683種類を構成。単体N6は81関数。 |
| [Weight storage / 重みの収納](research/README.md) | **521 MB → 434 MB** with exact recovery across 210 BitNet matrices.<br>既存の三値重み約20.84億個を追加量子化せずに圧縮し、完全復元。 |
| [Acoustic engine / 音響エンジン](research/acoustic-engine/README.md) | **24 bytes per preset** across 175 sounds.<br>175音色の設定を計4,200バイトに収納。原録音なしで音を作る予測合成も試作。 |
| [Lossless audio / 可逆音源圧縮](research/audio-format/README.md) | Compare compressed sizes against FLAC and check bit-exact recovery.<br>FLACとの容量比較と、元のPCMを完全復元できるかの検証。 |

**Illustrated introduction / 図解** · [English PDF](docs/tria/introduction.en.pdf) · [日本語 PDF](docs/tria/introduction.ja.pdf)  
**Paper / 論文** · [English PDF](docs/tria/paper.en.pdf) · [日本語 PDF](docs/tria/paper.ja.pdf)  
**Reproduction / 追試** · [Data and code / データとコード](research/README.md)  
**N6/6N · [v1.1 on Zenodo / 形式検証付き最新版](https://zenodo.org/records/25843024)**  
**Archive / 原版 v1.0** · [Research overview / 研究概要](research/n6-6n/README.md) · [English PDF](research/n6-6n/TRIA-N6-6N-Integrated-Preprint-v1.0-EN.pdf) · [日本語 PDF](research/n6-6n/TRIA-N6-6N-Integrated-Preprint-v1.0-JA.pdf)

## English

TRIA began as a research project aimed at running an AI system on Android devices. As development progressed, the resulting technologies revealed potential applications well beyond that initial goal. I therefore decided to share the research openly in the hope that it could contribute to the wider community.

### The fundamental structure

TRIA is built around a small ternary computing element called **N6**.

An N6 compares two inputs, each taking one of three values (−1, 0, +1), using four ternary coefficients. Its output can be passed to another N6, allowing computational branches to grow, diverge, and merge.

Six N6 elements connected in an octahedral arrangement form a **6N** unit. By connecting these units, the project explores structures for computation, memory, information transmission, and decision-making.

[![6N octahedral structure: six N6 elements, 24 ternary coefficients and 12 undirected edges](docs/figures/6n-octahedron.png)](docs/figures/6n-octahedron.svg)

*6N mathematical schematic: six N6 elements and 12 edges. Vector figure generated by TRIA Image & Draw Engine 0.1, rasterized separately using Inkscape. / 6Nの数理構造図。SVGはTRIA自身で生成、PNG変換は別工程。物理ハードウェアの測定図ではありません。*

### Research and applications

TRIA is not just a proposal for an AI architecture. Its research has produced mathematical results, working prototypes, and model integration experiments in several fields.

- **Ternary circuits, memory, and active pipes.** N6 has two inputs and four ternary coefficients, giving 81 distinct functions verified across all 729 input/configuration combinations. Of the 81 N6 configurations, 16 can each construct all 19,683 two-input ternary truth tables under unrestricted finite composition, fan-out and input reuse. A single N6 does not implement all of them. A later exhaustive construction reaches every two-input truth table using three independently configured cells on a 6N triangular face, with selectable ordered input sources and a fixed final output. This result does not apply to arbitrary fixed coefficients and fixed ports; see the [integrated study](research/n6-6n/README.md). Connecting elements creates branches, merges, and feedback-based state retention. An octahedral 6N unit contains six N6 elements and 24 ternary coefficients. Connections can also be made into processing elements, so information can be compared and routed while it travels.
- **Reversible weight compression and direct computation.** All 2,084,044,800 existing ternary weights across 210 BitNet matrices were repacked from 521,011,200 to 434,390,400 bytes (16.63% less), with exact inverse recovery reported for every matrix. Five ternary values fit in one byte. Packed values can be used by lookup-table (LUT) computation without expanding the entire weight array. No additional quantization is introduced by this lossless repacking; conversion from general BF16 weights into a finite multi-beat representation is a separate approximation.
- **Large models and memory.** A Gemma 4 12B model was converted from approximately 23.92 GB to 5.83 GB, including the multimodal weight sections. Full 48-layer inference and Japanese generation through the TRIA connection path were reported. TRIA also has a dedicated KV memory mechanism for retaining and reusing processed context, designed to work in conjunction with its own Core. A functioning prototype is operating in the development environment (developer report). It remains under research: my current experimental environment is rather modest, so larger-scale validation is not yet sufficient for public release. TRIA's dedicated Core and the KV mechanism's implementation, technical details, settings and reproduction data are not being released at this stage. The weight storage format or a converter alone, or simple attachment to an existing kernel, cannot reproduce this TRIA-specific mechanism.
- **An independent computation unit in Rust.** The implementation available in this repository is **TRIA Compute RS v0.3.2**, a Rust module with an embedded Skill ROM, CLI and MCP server. It provides 39 operation entries and 3 Skill ROM tools. TRIA's research separates numerical and symbolic calculation from probabilistic language generation. The 417-operation count in the historical Python Compute 2.22 research inventory refers to a different earlier implementation, not the currently distributed Rust module.
- **Generating audio rather than storing recordings.** By applying FLAC's predictive-decoding principles in reverse, a prototype generates audio from mathematical excitation and recurrence coefficients without retaining an original recording. A test generated 44,100 samples of a 220 Hz signal with 90.24 dB SNR against the numerical reference; zero excitation produced silence. A separate acoustic-engine prototype stores 175 distinct sound settings (128 GM programs and 47 percussion sounds) at 24 bytes each: 4,200 bytes of parameters, or 4,264 bytes including the header. The small compiled C++ synthesis core was 37,776 bytes. These are synthesis and storage results, not proof that all instruments are perceptually identical to real recordings.
- **3D, image processing, and shared transformer computation.** Experiments reused Compute matrix operations for 2D and 3D transformer projections. Tiled attention at 1,536 tokens reduced intermediate storage from approximately 19.1 MB to 197 KB without reducing the number of attention pairs. Mathematical 3D generation produced a closed four-hole flange mesh with 4,010 vertices and 8,032 faces; its volume differed from the analytic result by approximately 0.0026%. A separate streaming test handled the equivalent of ten million vertex coordinates. These are component and geometry tests, not a finished general-purpose CAD or trained 3D generator.
- **Knowledge storage with processing paths.** Smart Warehouse studies connect knowledge elements in a 20-neighbor 3D graph, with multiple simultaneous search pins and configurable processing along paths. Real-data experiments preserved source information and reduced one transmission count from 218 to 211; the conventional index was still faster. The precursor Memory Vault and Harness research also separated persistent storage, LLM-assisted information selection, and verifiable work execution. In a fixed 31-query retrieval test, changing the ranking method with the same three routes increased first-place matches from 21 to 29; this measures retrieval ranking rather than answer correctness.
- **Graphics generated by TRIA.** Four diagrams in the public-scope research materials were generated with TRIA's actual Image & Draw Engine API. Independent regeneration reproduced all four SVG files byte-for-byte. The graphics themselves come from TRIA; rasterization and PDF layout are separate operations.

These results span mathematical verification, isolated software prototypes, reported model experiments, and capacity calculations. The development status, sources, reproducibility details, and remaining limitations are documented in the papers. They do not imply that every capability is integrated into one completed system.

### Development approach

TRIA is developed entirely through a full vibe-coding workflow, using GPT, Gemini, and MUSE in parallel.

The human researcher defines the research objectives and design principles and makes the final decisions. AI assists with prior research, mathematical analysis, design, implementation, experimentation, cross-verification, falsification, and academic writing.

I do not speak English, so English translations are handled by AI. The text on GitHub is also written by AI under my direction, with my supervision of its content and intent.

Research papers, reproducibility materials, and implementations will be released progressively. The Rust computation module is available below as the first implementation deliverable.

## 日本語

TRIAは、当初Android端末への搭載を目指して始まった研究プロジェクトです。開発を進める中で、そこで得られた技術が当初の目的を超え、幅広い分野に応用できる可能性が見えてきたため、研究成果を公開することにしました。

### 基本構造

TRIAの基礎となるのは、**N6**という小さな三値演算素子です。

N6は、−1、0、+1の三つの値を取り得る二つの入力を、四つの三値係数によって比較します。その結果を次のN6へ渡すことで、演算の枝を伸ばし、分岐させ、再び合流させることができます。

六つのN6を正八面体状に接続したものが**6N**です。これらを組み合わせ、演算、記憶、情報伝達、判断を行う構造を研究しています。

### 研究と応用

TRIAはAIの構造を提案するだけの研究ではありません。三値演算の数学的検証から、実際のソフトウェア試作、既存モデルの変換・接続まで、さまざまな分野で具体的な成果が得られています。

- **三値回路・記憶・演算パイプ：** N6は2入力・4三値係数によって81種類の異なる関数を実現し、729通りの入力・設定の全数検証を行いました。自由な有限回路合成・分岐・入力再利用を認める条件では、16種類のN6設定それぞれから全19,683種類の二入力三値関数を構成できます。単一N6が全関数を実装するわけではありません。その後の全数構成試験では、6Nの三角面内の三素子に独立係数と順序付き入力元選択を認め、固定出力位置で全関数を実現しました。任意の固定係数・固定入力端子で万能になるという意味ではありません。詳細は[統合研究](research/n6-6n/README.md)を参照してください。素子をつないで枝分かれ・合流・帰還による状態保持を構成し、正八面体状の6Nでは6個のN6に24係数を持たせます。さらに接続するパイプ自体を演算素子として使い、情報を送りながら比較や経路選択を行う構造も研究しています。
- **重みの可逆圧縮と直接演算：** BitNetの210行列、2,084,044,800個の既存三値重みを、521,011,200バイトから434,390,400バイトへ再符号化。16.63%削減し、全行列の逆変換完全一致が報告されています。1バイトに5個の三値を格納でき、全重みを展開せず圧縮形式のままLUT（演算表）で処理する方式も研究しました。この可逆収納に追加量子化はありません。一般のBF16重みから有限の多拍三値への変換は、これとは別の近似処理です。
- **大規模モデルとメモリ：** Gemma 4 12Bを、マルチモーダル用の重み区画も含めて約23.92GBから約5.83GBのROMに変換。全48層を通した推論とTRIAの接続経路を使った日本語生成が報告されています。TRIAには処理済み文脈を保持・再利用する独自のKV記憶機構があり、専用Coreと連携して開発環境での稼働を確認しています（開発者報告）。ただし研究継続中です。何しろ現在の実験環境が貧弱で、十分な規模の検証を行えていないため、まだ公開できる段階ではありません。専用CoreおよびKV機構の詳細方式・実装・設定・再現データは現時点では非公開です。重みの収納形式・コンバーターだけ、あるいは既存カーネルへの単純な接続では、このTRIA固有の機構を再現できません。
- **独立したRust演算ユニット：** このリポジトリで提供している実装は、Skill ROM・CLI・MCPサーバーを内蔵した**Rust版TRIA Compute RS v0.3.2**です。39操作とSkill ROMの3ツールを備えています。TRIAでは数値・数式などの決定論的演算を言語モデルの確率的な生成から分離します。旧研究のPython版Compute 2.22で記録された417演算は別の実装の目録であり、現在掲載しているRust版の演算数ではありません。
- **録音を保存しない音源生成：** FLACの予測復号原理を解析し、数式による励振と再帰係数を与えて原録音なしで音を作る試作を行いました。220Hz、44,100サンプルの生成試験では数値参照に対するSNRが90.24dB、励振がゼロなら無音となりました。別の物理音源エンジンではGM128音色＋打楽器47音色の計175種類の異なる発音設定を、1音色24バイト、合計4,200バイト（ヘッダ込み4,264バイト）に収納。C++発音核の実行サイズは37,776バイトでした。実在する全楽器との聴感一致ではなく、発音と収納の成立を確認した成果です。
- **立体・画像・共通Transformer演算：** 既存Computeの行列演算を2D/3D Transformerの投影処理に流用。1,536トークンのAttention分割試験では演算する比較組数を減らさず、中間領域を約19.1MBから197KBに削減しました。数式による立体生成では、頂点4,010個・面8,032枚の4穴フランジの閉じたメッシュを生成し、解析解との体積差は約0.0026%。別の座標処理試験では1,000万頂点相当の順次処理も行いました。完成した汎用CADや学習済み3D生成器ではなく、各要素の試作です。
- **演算する経路を持つ知識倉庫：** Smart Warehouseでは知識素子を20近傍の立体網でつなぎ、複数箇所からのピン探索と、パイプを通過する情報の選択的演算を研究しました。実データ試験の一条件では出典情報を保持して伝送回数を218回から211回に削減しましたが、速度は通常索引の方が優れていました。また、前提研究であるMemory VaultとHarnessでは永続記憶、LLMによる情報選別、検証可能な作業実行を分離。同じ3経路を使った31照会の順位比較では首位一致が21件から29件に改善しました（回答の正答率ではなく検索順位の結果です）。
- **TRIA自身による描画：** 公開範囲の研究論文に掲載した4枚の図は、TRIAのImage & Draw Engineの実際のAPIで生成しました。独立再実行で4枚すべてのSVGが完全一致しており、図形生成自体はTRIAの機能です。PNG化とPDF組版は別工程です。

これらは数学的検証、隔離試作、開発報告、容量計算など異なる段階での成果です。全機能が一つの完成システムに統合済みという意味ではありません。成果の根拠、再現手順、限界については論文に記載しています。

### 開発手法

本プロジェクトは、GPT・Gemini・MUSEを並列で活用するフルバイブコーディングによって開発しています。

人間が研究構想、設計思想、最終判断を担い、AIが先行研究の調査、数式の検討、設計、実装、実験、相互反証、論文作成を支援しています。

なお、製作者は英語が全くできないため、英語への翻訳はAIに任せています。GitHub上の文章についても、製作者が内容と方針を監修したうえで、文章の作成をAIに委ねています。

研究論文、再現資料、実装を順次公開します。Rust版演算ユニットは、最初の実装成果物として以下に掲載しています。

## Implementation deliverables / 実装成果物

### TRIA Compute RS v0.3.2

[Source, specification, capabilities, and verification](compute/tria-compute-rs/README.md)

**An MCP server that gives an LLM access to exact computation.** An MCP-compatible LLM or agent can consult the built-in Skill ROM to find the required operation, inspect its arguments, and expand a registered procedure into ordered steps. It can then delegate exact rational, integer, symbolic, and other supported deterministic calculations to Compute RS, rather than relying on generated text to estimate the answer.

**LLMに厳密な演算を提供するMCPサーバー。** MCP対応のLLMやエージェントは、内蔵Skill ROMを参照して必要な演算・引数・複合手順を探し、Compute RSに実際の計算を任せることができます。厳密な有理数・整数・数式演算などを、言語モデルの推測ではなく専用演算器から取得する仕組みです。

TRIA Compute RS is a deterministic Rust compute module with a JSON CLI, a stdio JSON-RPC 2.0 MCP server, and an embedded Skill ROM for operation routing. It provides exact rational calculation, interval arithmetic, SI dimensional unit conversion, N6 ternary-element evaluation and exhaustive complete-basis verification, exact linear algebra, electrical calculations, deterministic PNG/SVG drawing, pure-math WAV synthesis, and WAV analysis. TTS is not implemented yet; research toward implementing it is under way, with time being spent on creating voice weights without restrictive licensing fences. The retained formant operation is only a voice-like sound experiment.

| Item | v0.3.2 |
|---|---:|
| Operations | 39 (`calc.*` 30, `draw.*` 4, `audio.*` 5), plus 3 Skill ROM tools |
| Skill ROM | 59 entries: 8 control, 39 operation, 12 macro |
| External crates / model weights | 0 / 0 bytes |
| Rust source | 11 files, 7,178 lines, 270,012 bytes |
| Repository subtree | 24 files, 387,762 bytes |
| Earlier Linux x86_64 release binary measured by the project (different toolchain/build) | 889,128 bytes |
| Bundled independently built Linux x86-64 candidate (Rust 1.85.1) | 989,592 bytes |
| License | Apache License 2.0 |

TRIA Compute RSは、JSON CLI、stdio JSON-RPC 2.0 MCPサーバー、操作ルーティング用Skill ROMを内蔵した決定論的なRust演算モジュールです。Skill ROMは制御8件、操作39件、マクロ12件の計59エントリで、日英キーワード検索とマクロ展開ができます。厳密な有理数計算、区間演算、SI次元解析つき単位換算、N6三値素子の評価と完全基底の全数検証、厳密線形代数、電気回路計算、決定論的なPNG/SVG描画、純数式WAV合成、WAV解析を提供します。TTSは現在、実装するために研究中で、柵のない重みを作るために時間を使っています。残っているフォルマント操作は声らしい音の実験に過ぎません。

仕様、できること、サイズ、ビルドと検証手順、制限は[演算ユニットのREADME](compute/tria-compute-rs/README.md)にまとめています。

<a name="operation-catalog"></a>

#### Complete operation catalog / 全39演算・機能一覧

The following 39 operations are listed in the current Compute RS v0.3.2 source catalog. Exact integer/rational operations, floating-point approximations, and interval enclosures are distinguished; not every numerical result is exact.

Compute RS v0.3.2の実装カタログにある39操作を、すべて掲載しています。任意精度整数・有理数の厳密演算、浮動小数点による近似演算、区間による包含範囲を区別しています。

##### Arithmetic, intervals and units / 数式・区間・単位 (7)

| MCP / CLI operation | English | 日本語 |
|---|---|---|
| `calc.expr_exact` | Exact arithmetic expression evaluation (arbitrary-precision rationals) | 任意精度有理数による厳密な数式評価 |
| `calc.expr_float` | Scientific expression evaluation in f64 (trigonometry, log, exp, sqrt) | 三角関数・対数・指数・平方根などの浮動小数点数式評価 |
| `calc.rat_arith` | Exact rational arithmetic and powers | 有理数の四則演算・べき乗 |
| `calc.rat_decimal` | Fixed-digit decimal expansion of a rational (up to 200 digits) | 分数の指定桁数小数展開（最大200桁） |
| `calc.interval_arith` | Outward-rounded interval arithmetic; zero-containing divisors rejected | 外向き丸めによる区間演算・ゼロを含む区間での除算拒否 |
| `calc.tolerance_eval` | Tolerance interval from nominal value and absolute/percentage tolerance | 基準値と絶対・百分率公差から誤差範囲を計算 |
| `calc.unit_convert` | SI dimension-checked unit conversion | SI次元を確認した単位換算 |

##### N6 ternary computation / N6三値演算 (4)

| MCP / CLI operation | English | 日本語 |
|---|---|---|
| `calc.n6_eval` | Evaluate one N6 ternary element | N6三値素子1個の演算 |
| `calc.n6_truth_table` | N6 truth table over all nine input pairs | N6の全9入力対の真理値表 |
| `calc.n6_complete_bases` | Exhaustive verification of the 16 complete N6 configurations | N6の16種類の完全基底設定を全数検証 |
| `calc.n6_circuit` | Evaluate feedforward N6 gate circuits (DAG) | N6素子を接続した非循環回路の評価 |

##### Number theory and combinatorics / 整数論・組合せ (6)

| MCP / CLI operation | English | 日本語 |
|---|---|---|
| `calc.gcd_lcm` | Exact greatest common divisor and least common multiple | 最大公約数・最小公倍数（任意精度整数） |
| `calc.prime_factors` | Prime factorization (positive u64) | 素因数分解（正のu64整数） |
| `calc.is_prime` | Deterministic primality test (u64) | 決定論的な素数判定（u64整数） |
| `calc.mod_pow` | Modular exponentiation | 剰余付きべき乗 |
| `calc.comb_perm` | Exact combinations and permutations (nCr, nPr) | 組合せ・順列（nCr、nPr） |
| `calc.factorial` | Exact factorial (0–2000) | 階乗（0〜2000） |

##### Linear algebra and statistics / 線形代数・統計 (5)

| MCP / CLI operation | English | 日本語 |
|---|---|---|
| `calc.mat_mul_exact` | Exact rational matrix multiplication | 有理数行列の厳密な積 |
| `calc.mat_det_exact` | Exact rational determinant | 有理数行列の厳密な行列式 |
| `calc.mat_solve_exact` | Exact rational linear-system solving (Gauss–Jordan) | 連立一次方程式の厳密解（Gauss–Jordan法） |
| `calc.stats_summary` | Count, sum, mean, median, variance, standard deviation, min/max | 個数・合計・平均・中央値・分散・標準偏差・最小最大 |
| `calc.linear_regression` | Least-squares linear regression and R² | 最小二乗法による一次回帰と決定係数 |

##### Electrical calculations and calendar / 電気回路・暦 (8)

| MCP / CLI operation | English | 日本語 |
|---|---|---|
| `calc.ohm_power` | Ohm’s law and electrical power | オームの法則・電力計算 |
| `calc.resistors_parallel` | Equivalent resistance of parallel resistors | 並列抵抗の合成抵抗 |
| `calc.voltage_divider` | Resistive voltage divider | 抵抗分圧回路の計算 |
| `calc.rc_filter` | First-order RC filter: cutoff, time constant, gain/phase | 一次RCフィルタの遮断周波数・時定数・利得・位相 |
| `calc.db_convert` | Power/amplitude ratio and dB conversion | 電力比・振幅比とデシベルの換算 |
| `calc.triode_gain` | Exact rational common-cathode triode voltage gain (specified circuit model) | 指定三極管モデルのカソード接地増幅率 |
| `calc.date_diff` | Day difference between ISO dates | 日付間の日数差 |
| `calc.date_add` | Add or subtract days with leap-year handling | 閏年を考慮した日付の加減算 |

##### Drawing / 描画 (4)

| MCP / CLI operation | English | 日本語 |
|---|---|---|
| `draw.canvas_png` | RGBA PNG drawing: shapes, curves, lines, text, gradients | RGBA PNG図形・曲線・線・文字・グラデーション描画 |
| `draw.plot_svg` | SVG plots from expressions or numeric series | 数式・数値列からSVGグラフ生成 |
| `draw.plot_png` | PNG plots from expressions or numeric series | 数式・数値列からPNGグラフ生成 |
| `draw.n6_circuit_svg` | Evaluate and draw color-coded N6 DAG schematics | N6の非循環回路を評価・色分けしたSVG回路図生成 |

##### Audio / 音響 (5)

| MCP / CLI operation | English | 日本語 |
|---|---|---|
| `audio.info` | List mathematical audio primitives and room presets | 数式音源の構成部品・空間音響プリセット一覧 |
| `audio.synth_graph` | Generate sounds from mathematical synthesis layers (stereo WAV) | 数式合成レイヤーによるステレオWAV生成 |
| `audio.render_score` | Render a multi-track note list using synthetic instrument models | 複数トラックの音符列を合成音源でWAV化 |
| `audio.tts_formant` | Experimental formant voice-like sound generation; not usable TTS | フォルマントによる声様音の実験（実用TTS未実装） |
| `audio.analyze` | WAV analysis: peak, RMS, clipping, ZCR, spectral centroid, band ratios, F0 | WAV解析：ピーク・RMS・クリップ・ゼロ交差・スペクトル重心・帯域比・基本周波数 |

##### Embedded Skill ROM tools / 内蔵Skill ROMの操作 (3)

| MCP tool | English | 日本語 |
|---|---|---|
| `skill.list` | List registered controls, operations or macros | 制御・演算・マクロ一覧 |
| `skill.search` | Search by Japanese/English keyword and find argument examples | 日英キーワード検索・引数例参照 |
| `skill.expand` | Expand a registered macro into ordered operation steps | マクロを順序付きの演算手順に展開 |

**Total: 39 operations + 3 Skill ROM tools = 42 MCP tools.** For arguments, supported input ranges, examples and limitations, see the [Compute RS manual](compute/tria-compute-rs/README.md).

**合計：演算・描画・音響39操作とSkill ROMの3ツール＝MCP 42ツール。** 引数、入力範囲、使用例、制限は[演算ユニットのREADME](compute/tria-compute-rs/README.md)を参照してください。

#### Embedded Skill ROM / Compute RSの内蔵Skill ROM

[Embedded Skill ROM details and usage / 内蔵Skill ROMの仕様・使い方](compute/tria-compute-rs/skill-rom/README.md)

Compute RS v0.3.2 incorporates Skill ROM as an integral part of the computation unit. The same executable and MCP connection provide both deterministic operations and the built-in procedural knowledge that tells an LLM or agent **which operation to use and how to call it**. No separate Skill ROM installation is required. Instead of asking a language model to invent a calculation or remember every tool signature, the client can search Japanese or English keywords, inspect argument examples, and expand a macro into an ordered sequence of operations. The client is responsible for executing and checking the returned steps.

| Skill ROM component / 構成 | Count / 容量 |
|---|---:|
| Control entries / 制御・保留経路 | 8 |
| Operation entries / 演算への経路 | 39 |
| Macro recipes / マクロ手順 | 12 |
| Total entries / 合計 | 59 |
| Ordered macro steps / マクロ内手順 | 37 |
| SROM binary | 1,432 B |
| MSTP binary | 312 B |
| **Total binary ROM payload / バイナリROM本体** | **1,744 B** |
| MCP tools / MCP公開ツール | 42 (39 compute + 3 Skill ROM) |

Compute RS 0.3.2 embeds these ROM tables and their human-readable manifests in the executable. The binary payload size above excludes the manifests and program code. Skill lookup and expansion are procedural metadata, not pretrained model weights or automatic macro execution. The ROM is part of this released Compute RS build; it does not require a separate ROM file at runtime.

Compute RS v0.3.2は、演算機能とその使い方を記述したSkill ROMを一体化しています。同じ実行ファイル・MCP接続で、演算器の利用とLLMやエージェントによる**演算の検索・引数確認・手順展開**ができます。別途Skill ROMをインストールする必要はありません。日英キーワードで演算を探し、引数例を確認し、複数操作をまとめたマクロを順序付きの手順に展開できます。たとえば単位換算を伴う計算やN6の全数検算などを、その都度LLMが手順を考え直すことなく呼び出せます。

今回のRust演算器専用Skill ROMは、制御8件・演算39件・マクロ12件の計59エントリ、マクロ内手順37件を、SROM 1,432バイトとMSTP 312バイト、合計1,744バイトのバイナリ本体に収納しています（可読manifest・プログラム本体は別計上）。実行ファイルに内蔵され、39演算とは別に3つの検索・展開ツールを追加したMCPの公開ツール数は42件です。展開した手順の実行と検算は呼び出し側が担います。

学習済みの重みではなく、演算器の使い方を保持する内蔵機構です。Compute RSの機能として提供しています。

Examples / 操作例:

```bash
./tria_compute skill-list
./tria_compute skill-search "単位 換算"
./tria_compute skill-expand macro.n6_full_audit
```

## Research papers and introductions / 研究論文・紹介資料

The illustrated papers and short introductions are available as PDFs in English and Japanese. The four added research figures were generated using TRIA's drawing engine; historical figures, rasterization and PDF layout are separate.

図入りの論文と短い紹介資料を日英で掲載しています。公開範囲に収録した研究図4点はTRIAの描画エンジンで生成しています。以前の図、PNG化、PDF組版は別です。

| Research / 研究 | Introduction / 紹介 | Paper / 論文 |
|---|---|---|
| TRIA (v1.7) | [English](docs/tria/introduction.en.pdf) · [日本語](docs/tria/introduction.ja.pdf) | [English](docs/tria/paper.en.pdf) · [日本語](docs/tria/paper.ja.pdf) |
| Memory Vault & Work-Control Harness (paper v2.3) | [English](docs/precursor/introduction.en.pdf) · [日本語](docs/precursor/introduction.ja.pdf) | [English](docs/precursor/paper.en.pdf) · [日本語](docs/precursor/paper.ja.pdf) |
| N6 / 6N integrated preprint (v1.0 review candidate) | [Research overview / 研究概要](research/n6-6n/README.md) | [English](research/n6-6n/TRIA-N6-6N-Integrated-Preprint-v1.0-EN.pdf) · [日本語](research/n6-6n/TRIA-N6-6N-Integrated-Preprint-v1.0-JA.pdf) |

[SHA-256 checksums / 照合用ハッシュ](docs/SHA256SUMS.txt) · [Attribution and license scope / 帰属・許諾範囲](docs/NOTICE.md)

## Research data and reproduction / 研究データ・再現資料

[Start here: research data and reproduction guide / 案内と再現手順](research/README.md)

| Research archive / 研究資材 | Download / ダウンロード |
|---|---|
| TRIA v1.7 | [ZIP](research/TRIA-Formal-Research-v1.7-Public-Scope-DAI0654-TRIA-Apache-2.0.zip) |
| Memory Vault & Work-Control Harness v2.4 | [ZIP](research/Vault-Harness-Formal-Research-v2.4-DAI0654-TRIA-Precursor-Only-Apache-2.0.zip) |
| N6 / 6N integrated preprint v1.0 | [ZIP](research/n6-6n/TRIA-N6-6N-Integrated-Formal-Preprint-v1.0-Review-Candidate-DAI-TRIA.zip) · [Checksums](research/n6-6n/SHA256SUMS.txt) |

These archives contain bilingual paper sources, verification programs, selected synthetic test results, figure-generation inputs, verification records, and reproduction instructions. These are self-contained research supplements for selected mathematical and component tests, not a distribution of external model weights, private records, or the entire TRIA system.

日英論文ソース、検証プログラム、公開可能な合成試験結果、図の生成入力、検証記録、再現手順をまとめています。選定された数学・部品試験のための研究資材であり、第三者モデルの重み、私有記録、TRIA全体の実用版は含みません。

[Archive checksums / ZIPの照合用SHA-256](research/SHA256SUMS.txt)

**Publication scope / 公開範囲:** TRIA's complete Core and dedicated KV memory implementation and technical details are excluded from the research archives. / TRIA本体のCoreと独自KV記憶機構の技術詳細・実装は研究資材に含まれていません。

## Support / 研究への支援

If you find this research useful and would like to support its continued development, voluntary donations would be greatly appreciated. Sponsorship details will be added when the funding setup is ready.

本研究に関心を持っていただき、今後の開発を応援していただける方からの任意の寄付も歓迎します。寄付の受付方法は準備が整い次第ご案内します。

## License / ライセンス

Current author pen name / 現在の著者筆名: **DAI-TRIA** (formerly DAI0654-TRIA / 旧筆名 DAI0654-TRIA). This identity-only revision changes current author display and citation metadata, not research results, copyright ownership, original research dates, or license terms. Historical notices, frozen materials and archive filenames retain the former identifier for attribution and link compatibility. / 本改訂は著者表示・引用情報のみを変更し、研究結果、著作権の帰属、研究当時の日付及び許諾条件を変更しません。歴史的な通知、凍結資材及びZIPのファイル名は帰属確認とリンク互換性のため旧識別子を保持します。

Copyright 2026 **DAI0654-TRIA**

[Apache License 2.0](LICENSE)

Original materials and code are licensed under Apache-2.0 to the extent that the author has the right to grant such permission. Third-party materials retain their respective licenses.

著者が許諾権限を持つ独自資料・コードにApache-2.0を適用します。第三者の資料にはそれぞれのライセンスが適用されます。
