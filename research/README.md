# Research materials and reproduction / 研究資材と再現手順

Current author pen name / 現在の著者筆名: **DAI-TRIA** (formerly DAI0654-TRIA / 旧筆名 DAI0654-TRIA). This identity-only revision changes current author display and citation metadata, not research results, copyright ownership, original research dates, or license terms. Historical notices, frozen materials and archive filenames retain the former identifier for attribution and link compatibility. / 本改訂は著者表示・引用情報のみを変更し、研究結果、著作権の帰属、研究当時の日付及び許諾条件を変更しません。歴史的な通知、凍結資材及びZIPのファイル名は帰属確認とリンク互換性のため旧識別子を保持します。


[English](#english) | [日本語](#日本語) | [Project home / プロジェクト](../README.md)

## English

### Start here

1. [Read the TRIA introduction](../docs/tria/introduction.en.pdf) and [paper](../docs/tria/paper.en.pdf).
2. [Build and try TRIA Compute RS](../compute/tria-compute-rs/README.md). The repository includes the Rust sources and verification script.
3. Download the research archives below to inspect and reproduce selected research results.

For example, with Rust installed, from the repository checkout on Linux:

```bash
cd compute/tria-compute-rs
cargo build --release
./target/release/tria_compute --self-test
python3 verify_compute_rs.py ./target/release/tria_compute
```

See the Compute README for the direct rustc/CLI/MCP instructions, supported operations, requirements and limitations. The voice-like formant experiment is not usable TTS.

### Ongoing experimental research

[TRIA Experimental Lossless Audio Format 0.1](audio-format/README.md) — measured reversible audio storage, standardized FLAC playback bridge, graphs and limitations. Research documentation only.

[TRIA Universal Acoustic Engine 0.1–0.3](acoustic-engine/README.md) — mathematical excitation, shared physical sound generation, compact tone parameters, and measured performance and limitations. Research documentation only.

### Research archives

| Archive | Contents |
|---|---|
| [TRIA v1.7](TRIA-Formal-Research-v1.7-Public-Scope-DAI0654-TRIA-Apache-2.0.zip) | Paper sources, evidence crosswalk, finite mathematical and component verification, synthetic test results, independent audits, figure inputs and drawing provenance. |
| [Memory Vault / Harness v2.4](Vault-Harness-Formal-Research-v2.4-DAI0654-TRIA-Precursor-Only-Apache-2.0.zip) | Paper sources, public aggregate results, synthetic reproduction programs, source ledger, and figure provenance for the precursor work on retrieval and work control. |

After downloading, verify the ZIP against [SHA256SUMS.txt](SHA256SUMS.txt), extract into a fresh directory, verify its internal `SHA256SUMS.txt`, and follow `BUILD-AND-REPRODUCE.md`. The public N6 checks in the TRIA archive are documented in `frozen-v3.0/verification/foundations/REPRODUCE_PUBLIC_N6.md`.

The archives preserve the validated source packages, including their PDFs and selected public historical material; they are not additional versions of the current runtime. They reproduce selected synthetic, finite, mathematical and component tests. They exclude TRIA's dedicated Core and detailed KV memory mechanisms. They do not include the private source records, vault database, original operational precursor code, external model weights, original recordings or the full TRIA implementation. Model inference results reported in the papers must not be conflated with these reproducible tests.

## 日本語

### はじめに

1. [TRIAの紹介PDF](../docs/tria/introduction.ja.pdf)・[正式論文](../docs/tria/paper.ja.pdf)を読む。
2. [TRIA Compute RSの使い方](../compute/tria-compute-rs/README.md)を確認する。Rustソースと検証コードを収録しています。
3. 以下の研究資材をダウンロードして、研究結果の一部を検算・再現する。

例えばRust導入済みのLinux環境で、このリポジトリを取得したディレクトリから次を実行できます。

```bash
cd compute/tria-compute-rs
cargo build --release
./target/release/tria_compute --self-test
python3 verify_compute_rs.py ./target/release/tria_compute
```

直接rustcでのビルド、CLI・MCP接続、対応演算、動作条件・制限は演算ユニットのREADMEに記載しています。声に似たフォルマント実験は実用TTSではありません。

### 継続中の実験研究

[TRIA独自可逆音源形式研究 0.1](audio-format/README.ja.md) — 可逆音源収納、標準FLACへの再生変換、測定グラフと限界。研究文書のみ。

[TRIA汎用音響演算器研究 0.1〜0.3](acoustic-engine/README.ja.md) — 数式励振、物理音源の共通化、小容量音色係数、性能測定と限界。研究文書のみ。

### 研究資材

| 資材 | 収録内容 |
|---|---|
| [TRIA v1.7](TRIA-Formal-Research-v1.7-Public-Scope-DAI0654-TRIA-Apache-2.0.zip) | 日英論文ソース、根拠対応表、有限数学・部品検証、合成試験結果、独立監査、図入力・描画の由来。 |
| [Memory Vault / Harness v2.4](Vault-Harness-Formal-Research-v2.4-DAI0654-TRIA-Precursor-Only-Apache-2.0.zip) | 前提研究の論文ソース、公開可能な集計値、合成再現コード、参照台帳、図版の由来。 |

ダウンロード後に[SHA256SUMS.txt](SHA256SUMS.txt)とZIPを照合し、新しいディレクトリに解凍して内部の `SHA256SUMS.txt` を確認し、`BUILD-AND-REPRODUCE.md` に従ってください。N6の公開検算方法はTRIA ZIP内 `frozen-v3.0/verification/foundations/REPRODUCE_PUBLIC_N6.md` にあります。

ZIPは正本を保持するため論文PDFや公開範囲に限定した歴史的資料も含みます。選定された合成・有限数学・部品試験の再現資材であり、TRIA専用Coreおよび独自KV機構の詳細、私有記録、Vaultの実DB、前提研究の本番コード、外部モデル重み、原録音、TRIA全体の実用版は含みません。論文中の実モデル推論の報告値と、再現可能な試験を混同しないでください。

## License / 許諾範囲

Copyright 2026 DAI0654-TRIA. [Apache-2.0](../LICENSE) applies to original materials in the author's licensing scope, as specified in the archives' LICENSE-SCOPE.md files. Third-party materials retain their original applicable terms.

著者が許諾できる自作部分は各ZIPのLICENSE-SCOPE.mdに従いApache-2.0を適用し、第三者資産の条件は変更しません。
