# Evidence register / 証拠区分

Author: DAI0654-TRIA. Research snapshot 2026-12-29; subsequent independent internal record audit. The records are archived privately. Their identities are listed to distinguish stages, not to imply that the original software or source material is distributed, nor that the tests have been repeated on every new platform.

| Internal archive | SHA-256 | ZIP members / verified manifest entries |
|---|---|---:|
| TRIA Universal Acoustic Engine 0.1 Dots | 9ec548a6170e9342d82f5877f7775ce6148b289fe9404cbb9e49e8e7b9bc864a | 116 / 115 |
| TRIA Universal Acoustic Engine 0.2 Dots (rebuilt/retested) | 0d664ff56be78c124cd32be2259499f16f4d0c5a1a5e47668ba46035c8b2a155 | 201 / 200 |
| TRIA Universal Acoustic Engine 0.3 Dots Candidate | bfff696f8c688210c83920a0970eda98f31c71907ada1934aae2066e889979e0 | 58 / 57 |
| TRIA Universal Acoustic Engine 0.3 Dots Research | 9678c7db0f9ffdc867f468867080ff2eb3b5105c6efd77deff68a8f67f8e9767 | 181 / 180 |

Independent internal reviewer reacquired these four archives and checked all ZIP entry CRCs and manifest hashes. The 0.1 archived 68-note comparison was independently reaggregated, including matched-byte binary controls and the invalid feedback-quality experiment. Final 0.3 native shared library, base parameter bank, old 48 B bank, and optional overlay actual file lengths were checked, with 314 B final overlay distinguished from a 282 B interim record. The 0.3 six-worker configuration code and logs agree on 18 total commands, not 18 per worker. The measurements are historical isolated prototype results, not newly measured production-device performance. Analytical equations, derived size totals and schematics are explicitly distinguished from archived measurements in the text. The experimental evidence includes negative results; instrument realism and device real-time operation are not established.

本ページの資料は2026-12-29の隔離研究を後日独立に照合したもの。アーカイブ4件のCRC・SHAは全件一致。0.1の68単音の集計を再計算し、0.3の候補ファイル実長、並列命令内訳と記録を照合した。実測値は当時の記録であって、新しい実機で全部再測定した値ではない。機器保証・楽器忠実度・外部査読ではない。原音・第三者の音源バンク、可奏音色係数、TRIA既存実装及び非公開内部資料は収録しない。

## Public data
- results.csv: selected numerical measurements and storage arithmetic.
- prediction-bank.csv: archived 0.1 single-note medians, including deliberately invalid history and matched-byte comparisons.
- deadline-performance.csv: archived 0.3 mixed-voice benchmark, same old/new 48 B settings, 48 kHz/128 frames, 100 render calls per condition. Not a device underrun test.
- figures/FIGURE-DATA.json: underlying figure values; FIGURES.md explains actual drawing API and scope.
