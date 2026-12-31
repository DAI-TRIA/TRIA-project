# N6 / 6N research: from ternary operators to structured computation

**DAI-TRIA · Research preprint, not submitted for publication or externally peer reviewed · 2026-12-31**

[English](#english) · [日本語](#日本語) · [Papers / 論文](#papers--論文) · [Reproduction / 再現](#reproduction--再現)

## English

The purpose of these investigations is to determine what a small, precisely defined ternary operator can compute, how its physical-connectivity constraints affect finite circuit expressivity, and when mathematical structure can replace large lookup tables.

- **N6:** 81 distinct elementary functions, verified exhaustively on 729 input/configuration pairs. Sixteen individual settings generate all 19,683 two-input ternary truth tables under arbitrary finite ordered composition, input reuse and fan-out without external constants.
- **6N geometry:** a six-vertex octahedron is combinatorially the smallest convex polyhedral boundary whose vertices all have degree four. Each N6 itself has two ordered inputs. With independent cell coefficients and selectable sources (external inputs and earlier neighboring cells), a three-cell triangular face can compute every two-input ternary function with a fixed final output. Exact one-, two-, and three-cell reachability is 91, 6,211 and 19,683 functions. This does not imply the same result for fixed coefficients or fixed ports; six one-fire cells using a common fixed N6 setting attain at most 11,941 functions under the tested model.
- **Time reuse:** a constructed schedule using six cells with a single fixed setting, local edges, dynamic input selection and hold state was correct for all 177,147 function/input cases (4–193 cell firings, mean 124). A 57-byte shared macro representation plus a two-byte function description can generate the instruction sequence. Controller, state and I/O costs are separate. Direct lookup was faster in the reported small benchmark.
- **Scaling and structure:** 72 structured-function tests had zero mismatches. For a particular 12-input SharedMix function, seven contextual states are sufficient and necessary for each fixed nontrivial cut with at least three inputs on the summarized side. A manually specialized four-group implementation uses a 27-byte table, versus 106,289 bytes for a packed full truth table. This is not a guarantee of compressing arbitrary functions.
- **Compilation and bit parallelism:** the reported same-harness 64-lane SWAR results for SharedMix were 1.44945 ns per input for a prepacked gate circuit and 0.27909 ns for a prepacked specialized computation; input/output conversion included in the optimized tiled route, the latter was 2.24366 ns. These are amortized throughput measurements, not single-request latency or independent Rust timing reproductions. The underlying outputs were independently recomputed over all 531,441 inputs.

The integrated paper distinguishes mathematical proofs, exhaustive functional checks, historical engineering tests, reported performance, and open questions. It does not claim a fabricated physical chip, unrestricted ternary hardware superiority, or general model inference performance. Small CPU software experiments are validation environments, not a restriction on the project's intended architecture or scale.

## 日本語

この研究では、小さな三値素子がどこまで演算できるか、接続制約がその能力にどう影響するか、そして規則性のある関数では巨大な真理値表をどこまで省けるかを調べています。

- **N6：** 単体は81種類の異なる関数を実現し、入力・設定729通りを全数検証しました。二射影から始め、外部定数なしで順序付き有限合成・信号の再利用・分岐を認めると、16種類の設定それぞれで二入力三値関数全19,683種類を構成できます。
- **6Nの立体構造：** 全頂点が四方向接続を持つ凸多面体境界として、六頂点の正八面体が組合せ的に最小です。N6自体の入力は二つ。各セルの係数を独立に設定し、外部入力と先に演算した隣接セルから入力元を選べる条件では、三角面の三セルと固定出力位置で全関数を実現しました。一・二・三セルの到達数は91・6,211・19,683です。一方、同じ固定設定で各一回発火する六セルの最大は11,941であり、固定係数・固定端子の万能性を意味しません。
- **時間方向の再利用：** 同じ固定設定の六セル、局所辺、動的入力選択、状態保持を利用する構成を全177,147の関数・入力条件で検証しました。発火数4〜193、平均124。共有命令マクロ57バイトと関数記述2バイトで命令列を展開できます。制御器、状態、入出力は別の費用です。この比較では直接表参照の方が高速でした。
- **入力規模拡大と構造縮約：** 規則的関数の72条件で不一致ゼロ。特定の12入力関数SharedMixでは、要約側が3入力以上で補集合が空でない固定切断について七つの文脈状態が必要十分と証明しました。人手で特化した四群方式の表は27バイトで、全真理値表の106,289バイトと対照できます。任意の関数を同様に圧縮できるという保証ではありません。
- **AOT・ビット並列：** 同一のSharedMix SWAR64件バッチ計測で、変換済みゲート回路1.44945ns/入力に対し、変換済み特化演算は0.27909ns/入力と報告されました。最適化タイル経路では入出力変換込み2.24366ns/入力です。いずれもバッチ処理の償却平均であり、単発遅延ではありません。Rustの速度再測定は独立未実施ですが、同じ全531,441入力に対する結果を独立再演算で照合しました。

統合論文は数学的証明、全数機能検証、既往の工学試験、開発者報告の性能値、未検証事項を分離しています。物理チップの完成、三値方式一般の優位性、AI全体の推論性能を主張するものではありません。小規模CPU実験は検証環境であり、設計の対象ハードウェアや規模を限定しません。

## Papers / 論文

| Study / 研究 | English | 日本語 |
|---|---|---|
| Integrated formal preprint v1.0 / 統合学術論文（最新版） | [PDF](TRIA-N6-6N-Integrated-Preprint-v1.0-EN.pdf) | [PDF](TRIA-N6-6N-Integrated-Preprint-v1.0-JA.pdf) |
| Architecture research v0.1-r1 / アーキテクチャ研究 | [PDF](TRIA-6N-r1-PAPER-EN.pdf) | [PDF](TRIA-6N-r1-PAPER-JA.pdf) |
| Architecture draft specification v0.1-r1 / 規範仕様の草案 | [PDF](TRIA-6N-r1-SPEC-EN.pdf) | [PDF](TRIA-6N-r1-SPEC-JA.pdf) |
| Functional expressivity v0.1 / 演算汎用性研究 | [PDF](TRIA-N6-6N-Expressivity-PAPER-EN.pdf) | [PDF](TRIA-N6-6N-Expressivity-PAPER-JA.pdf) |
| SharedMix AOT/SWAR addendum v0.1-r1 / 追補研究 | [PDF](TRIA-SharedMix-Addendum-r1-PAPER-EN.pdf) | [PDF](TRIA-SharedMix-Addendum-r1-PAPER-JA.pdf) |

The earlier papers are frozen historical research documents; the integrated preprint reconciles their assumptions, evidence and limitations. New terminology and results do not retroactively modify those originals.

旧研究は当時の文書のまま保存しています。最新の主張・条件・限界は統合論文をご参照ください。

## Reproduction / 再現

**[Integrated research and verification archive (ZIP)](TRIA-N6-6N-Integrated-Formal-Preprint-v1.0-Review-Candidate-DAI-TRIA.zip)** · 9,494,216 bytes

Contains bilingual editable manuscripts, PDF and HTML, generated TeX candidates, 11 reproducible figures and their data, evidence registers, finite witnesses and verification scripts. The integrated reproduction suite and figures were independently exercised. Some historical benchmark inputs or executables are not distributed; the archived timing observations are explicitly distinguished from independent functional replays. A self-contained SharedMix checker reconstructs the synthetic circuits from the included closure witnesses. Generated TeX is supplied for editing; the included PDFs use the documented PDF renderer.

日英の編集可能な論文、PDF、HTML、TeX候補、図11点と生成データ、証拠台帳、有限回路証人、検証コードを収録しています。主要な再現手順と図生成は独立検証済みです。一部の旧計測資材は非同梱であり、報告速度と独立機能検証を区別しています。SharedMixについては同梱の閉包証人から合成回路を再構成する自己完結型検証も収録しました。TeXは編集用候補、PDFは記載された別の組版方法で生成しています。

[SHA-256 checksums / 照合用ハッシュ](SHA256SUMS.txt)

The research material does not distribute the private TRIA system, dedicated KV memory details, model weights or private databases.

TRIA本体、独自KV記憶機構の技術詳細、モデル重み、私有データベースは配布していません。

## Authorship and license / 著者・ライセンス

DAI-TRIA directs the research and makes the final decisions. GPT, Gemini, MUSE and Dots were used extensively in parallel for research, design, development, proofs, experiments, cross-checks, writing and translation. AI-assisted internal cross-checking is not external peer review. The author does not speak English; English texts are AI-translated under the author's supervision.

DAI-TRIAが研究方針・設計思想・最終判断を担い、GPT・Gemini・MUSE・Dotsを並列で全面活用して研究、設計、実装、証明、実験、相互検証、執筆、翻訳を行っています。AIによる内部独立検証は外部査読とは別です。著者は英語を話せないため、監修のもとAIで英訳しています。

[Apache License 2.0](../../LICENSE) covers original materials only to the extent rights can be granted. Third-party rights and cited sources retain their respective terms. / 著者に許諾権限のある独自資料にApache 2.0を適用し、第三者資料と引用元には各自の権利・条件が適用されます。
