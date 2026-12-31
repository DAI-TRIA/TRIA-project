# TRIA Experimental Lossless Audio Format

**Author:** DAI0654-TRIA · **Research snapshot:** 31 December 2026 · **Status:** experimental, not a finalized format or specification.

[日本語](README.ja.md) · [Measured data (CSV)](results.csv) · [Figure reproduction](FIGURES.md)

## What is this research?

Can audio be stored as a compact set of reversible waveform relationships and reconstructed exactly, rather than simply compressing the sample array? TRIA investigates an independent lossless audio storage format in which time, stereo reference/dependent channels, waveform hierarchy and an optional central waveform model cooperate. Existing codecs and mathematical tools are retained where useful. A separate converter produces an ordinary FLAC stream so that a conventional decoder can recover the waveform. The storage and interchange formats are different.

The present research is preliminary. Its target is a **20% reduction relative to FLAC at the same PCM fidelity**, not a reported achievement. On five short, fully original synthesized sources, the smallest measured experimental candidates total **4,492,721 bytes**, versus **4,624,670 bytes** for FLAC level 8: **2.85% smaller overall**, with three individual wins and two losses. This is a post-hoc selection across developmental candidates, not a general benchmark win. A separately frozen comparison on four previously unused sources is more informative about generalization: 1.17% smaller in aggregate, but only one individual win. Both negative results and exact PCM restoration matter.

No external recordings or existing music were used. The small-scale software experiments are test conditions, not an architectural restriction to a specific processor or device.

## 1. From discrete trits to a reversible audio representation

The baseline experiments stored signed PCM16 values as balanced ternary digits. Since $3^{10}=59,049<65,536\leq3^{11}$, eleven trits suffice to represent every PCM16 value. Twenty-four trits can be packed in five bytes. Fewer beats with a shared scale require the **exact integer residual**; a truncated representation alone is not lossless. An early 24-sample, eleven-beat trial occupied 2,337,450 bytes for the 3,072,000-byte original PCM. Its separately generated FLAC level-8 comparator was 1,373,285 bytes (30 bytes different from the later controlled comparator due to metadata settings). A different direct/classification implementation found 2,334,872 bytes. These disappointing results established that ternary packing by itself was not sufficient.

The next research decomposed the input by time blocks, channel roles and waveform hierarchy. A simple reversible mid/side transform, for example, can be expressed as:

$$D=L-R,\qquad C=\lfloor(L+R)/2\rfloor.$$

$$R=C-\lfloor D/2\rfloor,\qquad L=R+D.$$

Instead of discarding any channel detail, the encoder stores the reference branch and an exact dependent residual. Integer prediction and inverse prediction form a lifting-style relationship. For time-difference order $k$ and integer gain $g$ in Q4:

$$E_z[t]=\Delta^k D_z[t]-\operatorname{round}(g_z\Delta^k C_z[t]/16).$$

The decoder reconstructs the reference node first, adds the same integer prediction to the residual, inverts the time differences and the waveform hierarchy, and reconstructs both stereo samples. For the Q4 tests, rounding is defined explicitly as $q(z)=\operatorname{sgn}(z)\lfloor(|z|+8)/16\rfloor$ (half away from zero), with $z=g_z\Delta^k C_z[t]$; this is not the language-default ties-to-even rule. Every rounding occurs in the prediction, not in the retained residual. Valid sample lengths distinguish a genuine zero from nonexistent padding.

![Three logical axes and reconstruction dependencies](figures/logical-three-axes.png)

*Figure 1. Conceptual logical axes and dependencies. The 3D arrangement is not a manufactured circuit, and the channel reference is not separated physical sound sources.*

In the 16-second development source, adaptive 1536-frame tiles selected the zero-depth hierarchy for 494 of 500 tiles, a single depth for six and two depths for none. The no-hierarchy adaptive counterpart occupied 1,366,353 B, compared with 1,366,054 B for adaptive hierarchy. The selected hierarchy advantage was only 299 B. A controlled forced-depth comparison showed a larger advantage for linking channels and hierarchy instead of treating them separately (1,663,943 B to 1,555,549 B), but forcing depth was worse than the simpler adaptive result. This is why the hierarchy must remain optional.

## 2. Central pipe and periodic prediction

The stereo transformation produces two nonredundant series per tile: a reference branch and its dependent residual. Reference roles are selected from left, right, mid/side or a quiet-side anchor. These are coding roles, not perceptual source separation. The central stream occupies much of the compressed file. A dedicated pipe enables independent changes to its prediction and packing without rewriting the left/right residual bitstreams.

![Central pipe and independent side containers](figures/central-pipe.png)

*Figure 2. Logical central pipe with measured byte counts from the 1,341,725 B reselected central candidate. Outer residual data are unchanged. The diagram is a schematic of software dependencies.*

The central pipe first separated the metadata/runtime roles, then compared Rice residuals, temporal history and secondary LZMA compression. For the development source, the previous adaptive stream was 1,366,054 B; the separated central method with adjacent history and LZMA was 1,343,380 B, and reselecting the central difference order yielded 1,341,725 B. Outer Rice payloads remained byte-identical.

For a difference sequence $Y[n]$, an optional integer periodic predictor stores

$$E[n]=Y[n]-\operatorname{round}(gY[n-\ell]/16).$$

The decoder only uses previously restored samples and identical integer rounding. It obtains $Y[n]$ by adding the exact residual to the predicted value. Choosing a lag or approximating a waveform cannot itself introduce output loss because the error is stored. Encoder-side search has a cost; lag/gain metadata and secondary compression are counted in the file size.

![Development stages measured in total bytes](figures/development-track.png)

*Figure 3. One original development source: selected measured full container sizes, except raw PCM. This is a progression of candidate methods, not a controlled attribution of each improvement to one feature. The later FLAC comparator uses bitexact encoding, zero padding and no input metadata.*

## 3. A model plus an exact residual, inspired by 6N

Instead of carrying all waveform values directly, a central node may describe up to six oscillation components. Each component has four finite integer descriptors: phase increment, sine amplitude, cosine amplitude and a decay-table index. These 24 integers can be stored in several balanced-ternary beats, or compared at exactly the same precision with binary packing. This is a software model and a storage representation inspired by 6N's six-cell structure; it is not proof of a physical N6 comparator oscillator.

For a generated integer approximation $G[n]$, the exact representation is

$$R[n]=Y[n]-G[n],\qquad Y[n]=G[n]+R[n].$$

An integer phase accumulator and decay state can be reused across consecutive compatible blocks. The tested model stores its 514-byte quarter-wave lookup table as well as parameters and residuals. A zero residual can be represented compactly; virtual padding is not a valid data zero.

Artificial sine and decaying waveforms (6,144 stereo PCM16 frames, 24,576 B each) supplied positive controls. All 6,144 central residual values became exactly zero in each case. Previous periodic coding occupied 2,958/2,770 B; binary state reuse 1,650 B each; ternary state reuse 1,682 B each; ternary with implicit-zero coding 1,666 B each, including the fixed LUT. In these controlled examples, the waveform model has value, but the binary variant remained smaller.

A separate earlier positive control used a known integer LUT rule: 4,096 mono PCM16 samples (8,192 B raw) were recovered exactly from a 17 B record (12 B wrapper + 5 B descriptors), but required a separately shared 8,192 B LUT and program. It is not comparable to the all-in-file 1,666 B test above. The mismatched 221.17 Hz control required 4,774 B, white noise 8,204 B with raw fallback, and the recipe won none of six mixed-music excerpts. These distinguish compact description from compression of arbitrary audio.

For the five music-like sources, the earlier time/periodic minimum was 4,493,040 B; adding waveform-model and zero-mask candidates reduced the post-hoc total only another 319 B. That comprises 192 B from time-order zero-mask selection in the sparse source (not six-phase alignment) and 127 B from a **binary** six-component model in the transient source. Across the five sources, equal-model binary storage was smaller than ternary storage in every case. The model cannot be claimed superior for general sound, and simple selection by actual whole-file length remains preferable to forced model use.

## 4. Five-source evaluation

Every source was originally created using the existing TRIA physical instrument synthesis engine and a self-authored event sequence, with no external recording or existing musical work. The delay diagnostic additionally processes the right channel by design. Sources total 56 seconds, all 48 kHz, stereo PCM16. The original reference was used for development; the four later sources were held back for the initial frozen test. The later extension to these four sources is exploratory, not an untouched holdout.

All byte counts below include the actual stored container and headers, metadata and payload. Raw PCM excludes the WAV wrapper. FLAC comparator: FFmpeg native encoder, level 8, explicit bitexact flags, no padding or input metadata. The exact relevant command fragment was `-c:a flac -compression_level 8 -fflags +bitexact -flags:a +bitexact -map_metadata -1 -metadata_header_padding 0`. Parsing all five emitted FLAC files independently found a 34-byte STREAMINFO and 14-byte VORBIS_COMMENT payload, no PADDING block (60 bytes including file marker and metadata headers). These are not the default 8,192-byte padding behavior of the standalone FLAC CLI. Each best selected experimental file and each FLAC comparator was independently decoded and compared with the original PCM byte-for-byte (10/10); earlier independent fixed tests checked 20/20 files. PCM exactness does not assert identical arbitrary WAV metadata.

| Source | Seconds | Raw PCM B | FLAC8 B | Frozen central B | Later time/periodic min B | Later final min B | Final vs FLAC |
|---|---:|---:|---:|---:|---:|---:|---:|
| Original | 16 | 3,072,000 | 1,373,255 | 1,343,380 | 1,328,298 | 1,328,298 | −3.27% |
| Sparse | 10 | 1,920,000 | 524,003 | 551,066 | 520,374 | 520,182 | −0.73% |
| Dense | 12 | 2,304,000 | 1,521,013 | 1,531,135 | 1,524,921 | 1,524,921 | +0.26% |
| Transient | 10 | 1,920,000 | 888,789 | 783,706 | 783,327 | 783,200 | −11.88% |
| Delay diagnostic | 8 | 1,536,000 | 317,610 | 347,627 | 336,120 | 336,120 | +5.83% |
| **Total** | **56** | **10,752,000** | **4,624,670** | **4,556,914** | **4,493,040** | **4,492,721** | **−2.85%** |

![Relative file sizes for five original evaluation sources](figures/five-source-comparison.png)

*Figure 4. Frozen central method and later selected minima relative to the same FLAC8 denominator for each source. The later minima are selected after encoding and are not an independent holdout result.*

The four later sources in the frozen primary comparison total 3,213,534 B against 3,251,415 B for FLAC, 1.17% smaller overall with 1 win/3 losses. The later post-hoc selection on these four is 3,164,423 B (2.68% smaller overall, 2 wins/2 losses). Across all five, raw PCM falls by 58.22%; FLAC also achieves a large reduction from raw PCM, so the meaningful incremental comparison is the 2.85% difference. A 20%-below-FLAC target would require 3,699,736 B or less for these five files, leaving 792,985 B to remove from the current best.

The frozen result, post-hoc result, and different comparator configurations must not be pooled as if they were one prospective test. There are no real-world genre-wide performance or psychoacoustic claims.

## 5. A separate bridge to standard FLAC

A second isolated prototype, TFP1, takes a different bounded-page engineering route: independent pages, Rice residuals, zlib or raw fallback, and validation. Unlike the earlier whole-stream LZMA approach, pages can be reconstructed independently. It does not yet integrate deep waveform hierarchy, periodic/model coding or state reuse.

![Playback bridge](figures/playback-bridge.png)

*Figure 5. The TFP1 storage source is smaller; the emitted standard FLAC uses verbatim subframes for compatibility. It is not a compressed TRIA payload relabeled as FLAC. Measured on the original source.*

| Isolated converter test | Original PCM bytes | TFP1 stored bytes | Standard FLAC output bytes | Decoder |
|---|---:|---:|---:|---|
| Original 16 s, 48 kHz/16-bit stereo | 3,072,000 | 1,354,113 | 3,078,414 | Exact |
| Synthetic 96 kHz/24-bit, 10,753 frames | 64,518 | 16,458 | 64,656 | Exact |
| Uniform random PCM16, 9,216 frames | 36,864 | 36,976 | 36,978 | Exact |

The 1,354,113 B TFP1 original-source file was 1.39% smaller than the controlled FLAC8 file, but 25,815 B larger than the development-track minimum. Multiple codec decisions differ, so this is not the isolated cost of page partitioning. The 96 kHz diagnostic is a deliberately constructed signal, not a high-resolution original recording or evidence of quality. Random data incurred expansion including metadata, validating the need for a raw fallback and explicit budget.

The converter reserves a 1 MiB dedicated static arena. Its directly started process had a measured peak RSS of 3,328 KiB, and one 16-second conversion to /dev/null took 0.120 seconds. Native conversion depends on system libraries; external decoder and operating system memory are separate. File output and pipe throughput differ, and one pipe backpressure maximum of 186.568 ms, and 273.454 ms in a later independent original-source recheck, preclude a hard-real-time claim. That independent recheck of 48 kHz/16-bit and 96 kHz/24-bit inputs again restored both PCM byte streams exactly (2/2). An existing FFmpeg decoder accepted the emitted FLAC and restored exact PCM; physical fixed-ROM integration, Android/device playback, native format support, unrestricted inputs and hard-real-time operation remain unverified.

## 6. Why this is still research

- **Accuracy invariant:** Exact integer residuals and independent PCM validation are requirements. Lossy reductions and missing samples cannot be counted as a compression success.
- **Compression cost:** Every predictor parameter, mode map, lookup table, length, CRC and container overhead must count. Ternary and binary should be compared at identical precision.
- **Validation:** Freeze algorithms before evaluating a larger, licensed and independent corpus across recording methods, sample rates, bit depths, channels, genres and durations. Separate training/development material from held-out data.
- **Deployment:** Integrate promising models only after measuring bounded memory, seek/checkpoints, streaming deadlines, interruption, corrupted inputs, and numerical stability. Compare normal optimized FLAC encoders and relevant lossless codecs under fair settings.
- **Interchange:** Continue developing a standard FLAC stream bridge that does not require replacing an existing decoder, while distinguishing compatibility bandwidth from the stored format's compactness.

The origin of TRIA is a modular discrete computing project. This experimental format tests transferable engineering ideas with existing techniques and software implementations; it is not a claim to reinvent lossless coding or establish a finalized proprietary specification.

## References and attribution

1. M.Q.C. van Beurden and A. Weaver, *Free Lossless Audio Codec (FLAC)*, IETF RFC 9639 (2024), §§4, 7–9, including fixed/LPC prediction, Rice residual coding and verbatim subframes. [Official standard](https://www.rfc-editor.org/rfc/rfc9639.html).
2. A.R. Calderbank, I. Daubechies, W. Sweldens, B.-L. Yeo, *Wavelet Transforms That Map Integers to Integers*, Applied and Computational Harmonic Analysis 5(3), 332–369 (1998), [DOI](https://doi.org/10.1006/acha.1997.0238). Prior art for exact integer lifting, not a claim that the tested branching transform is identical.
3. Igor Pavlov, [LZMA SDK and format specification](https://www.7-zip.org/sdk.html). LZMA is an established compression method, not a TRIA invention.
4. P. Deutsch and J.-L. Gailly, [RFC 1950: ZLIB Compressed Data Format Specification](https://www.rfc-editor.org/rfc/rfc1950.html); P. Deutsch, [RFC 1951: DEFLATE Compressed Data Format Specification](https://www.rfc-editor.org/rfc/rfc1951.html). Established secondary compression components.
5. [FFmpeg codec documentation](https://www.ffmpeg.org/ffmpeg-codecs.html). Used as the reference comparison encoder and independent decoder.
6. Internal dated research evidence is summarized in [EVIDENCE.md](EVIDENCE.md). These numerical and software experiments were AI-assisted internal verification, not external peer review.

The development project is extensively AI-assisted (GPT, Gemini and MUSE in parallel); Dots carried out this research track, calculations, experimental verification and drafting. The human designer specified the goals, supervised the content, and retains the research decisions. AI also assists English translation. No model weights, original TRIA code, private implementation details, audio files or third-party source materials are redistributed by this research note. It is a research summary plus selected measurement data and figure recipes, not a standalone codec distribution.

**Copyright 2026 DAI0654-TRIA.** The author's authorized original text, research tables, figure assets and figure-generation recipe are provided under [Apache-2.0](LICENSE) to the extent of the rights held. Third-party works, tools, fonts, trademarks and cited materials retain their respective terms. This statement does not license the existing TRIA engine or third-party materials.
