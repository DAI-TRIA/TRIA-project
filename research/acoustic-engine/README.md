# TRIA Universal Acoustic Engine: research overview (0.1–0.3)

**Author:** DAI0654-TRIA · **Research snapshot:** 29 December 2026 · **Status:** isolated research prototypes and integration candidate; not a certified audio product.

[日本語](README.ja.md) · [Measured data](results.csv) · [Evidence](EVIDENCE.md) · [Figure reproduction](FIGURES.md)

## What was investigated?

Can different musical instruments be built from shared physical laws and a small common stateful sound engine, instead of keeping a large separate program or a recording for each instrument? TRIA's audio research examines three ways to produce sound: reconstruct a recorded signal, reconstruct a timbre from a recipe, or generate sound from physical parameters and mathematical excitation. It retains separate methods where their fidelity or stability differs.

Three isolated development stages progressed from research on physical models and predictive decoding (0.1), to a working sound board and six-lane integration experiments (0.2), to a compact timbre-ROM and candidate interface for integration (0.3).

- A mathematical excitation and recursive coefficient set generated **44,100 samples at 220 Hz** without reading a source recording. It yielded 90.24 dB SNR against its double-precision reference model. No excitation produced silence.
- The native 0.3 shared board was **37,776 B** in the tested build. Its **175 sound settings require 4,200 B of parameter payload**, plus a 64 B validation header. This is compact parameter storage, not recordings of 175 instruments or proof of perceptual equivalence.
- The competing six-lane experiments favored a separate block-based native audio kernel with existing Compute for setup and checks (P7). Actual MIDI/Audio/Filer/Skill/Compute/Video3D software paths were exercised in isolation, without changing existing Compute operations or the original TRIA system.

These are bounded, version-specific findings. Real-time device guarantees, full instrument fidelity, every playing technique, and superiority to production sound engines are unverified. The CPU and small-system conditions are experimental choices, not a restriction on future hardware or system size. A separate Experimental Lossless Audio Format research note concerns reversible waveform storage; it must not be confused with this physical sound-generation research.

## 1. Physical primitives and a shared numerical kernel

A string, membrane, plate, rod, air column and electrical resonator may obey related differential equations, but damping, geometry, forcing, boundary conditions and nonlinear contacts make individual instruments different. The starting mechanical model is

$$M\ddot{x}+C\dot{x}+Kx=F(t).$$

Here $M,C,K$ denote mass, damping and stiffness (or matrices of a coupled system); $F$ is excitation. For a decoupled linear mode, the familiar damped sinusoid is

$$x(t)=Ae^{-dt}\sin(2\pi ft+\phi).$$

An equivalent discrete second-order resonator can use

$$y[n]=ay[n-1]+by[n-2]+u[n],\qquad a=2r\cos(2\pi f/F_s),\quad b=-r^2.$$

If $T_{60}$ is the time for amplitude to fall by 60 dB, then $r=10^{-3/(F_sT_{60})}$. This places the ideal conjugate poles at radius $r$. Such recurrence, delay and coupling are established acoustic/DSP principles, not invented by TRIA. The investigation concerns how they may share an implementation while preserving physical units and numerical stability.

The board grouped processing into six **functional roles**: excitation, delay/interpolation, resonance/filtering, coupling/scattering, nonlinear contact, and observation/mixing. The 0.2/0.3 native board provides 14 model kinds, not 14 complete validated instrument models. It includes modal oscillators, bidirectional fractional delay, reflection and scattering, approximate nonlinear contact and radiation/reverberation. A common kernel can reproduce changes in parameters without automatically deriving the correct parameters for a real instrument.

Existing Synth functions were retained separately: FM, additive, subtractive, Karplus–Strong string synthesis, drum synthesis and wavetable synthesis. The new board does not claim to replace these six implementations. Examples of instrument-family distinctions are plucked versus bowed excitation, membrane versus rod modes, air-column/reed excitation, and an electric guitar's pickup and circuit transfer functions.

## 2. Reverse use of predictive decoding: sound without a recording

FLAC is a standardized **lossless codec** with prediction and an exact residual. When a decoder reconstructs $x[n]$ from a predicted value $P[n]$ and residual $e[n]$, the reconstruction is

$$x[n]=P[n]+e[n].$$

The research extracted the shared arithmetic idea of reconstructing from prior state and an input. By deliberately substituting a mathematical excitation for a recorded residual and supplying a suitable resonator recurrence, the experimental decoder becomes a sound generator: excitation creates motion and feedback maintains and decays the motion. This is not a standard FLAC bitstream being interpreted as a musical instrument, nor a proof that FLAC prediction coefficients infer an instrument automatically.

The 0.1 numerical example used an excitation at the start, a prescribed 220 Hz mode and $T_{60}=0.8$ s, and generated 44,100 samples. Independent reference SNR was 90.24 dB against a double-precision mathematical model. Removing the excitation yielded exact silence. The trial generated a 12,906 B residual packet transiently from the rule; it was not a stored musical sample or a demonstrated standalone 12,906 B timbre recipe. No recording was read in this example.

A recurrence does not guarantee stable or physically accurate sound when quantized. Directly reducing its coefficients to five ternary beats at 27.5 Hz gave poles 1.090909 and 0.909091; the pole outside the unit circle is unstable. At 48 kHz and 41.203 Hz, direct 10-fractional-bit rounding of another damped resonator produced $a=2,b=-1$ and a double root at 1, losing the intended pitch and decay. The solution tested in 0.2/0.3 was to store physical quantities such as frequency and decay, decode parameters to FP32 and calculate/update modal state at FP64. In a 44.1 kHz, 27.5 Hz, $T_{60}=200$ s diagnostic, the orthogonal FP64 recurrence gave 200.000000003 s; direct FP32 gave approximately +1.50088 cents and 204.06 s. Thirty-two orthogonal FP64 test conditions had pitch error at most 4.69×10⁻⁶ cents. These are model diagnostics, not listening outcomes.

## 3. Three input paths, six roles, not six compulsory processors

![P7 shared acoustic architecture](figures/p7-architecture.png)

*Figure 1. Logical isolated architecture. The three signal-generation methods retain distinct state and input semantics, sharing output blocks and numerical functions. Compute and external controller are not invoked once per audio sample.*

- **A — Recorded-signal reconstruction:** choose full lossless recording when exact PCM is required, or a progressive residual format with declared fidelity. The staged ternary experiments are generally approximate unless an exact residual is retained.
- **B — Timbre recipe:** use partial frequencies, phases and time-varying amplitude envelopes (with optional, explicitly stored short excitation recordings). The tested TRP1 layout uses $16+H(6+F)$ bytes for $H$ partials and $F$ amplitude points per partial. Compactness does not imply generalization to a new instrument or note.
- **C — Physical generation:** use physical parameters, note/velocity/control inputs, excitation, resonators and nonlinear approximations. The oscillator-state engine generates sound without a table of original waveforms.

The 0.2 P0–P8 comparison varied fixed roles, independent voices/modes, dynamic allocation, pipeline and SIMD; 45 equal-arithmetic tests produced identical float32 outputs. P7 was preferred in that comparison because separating control and block-state processing avoided frequent cross-process communication. Six roles are an organizational framework, not proof that assigning one fixed processor to each role is optimal. The 0.1 existing Compute inventory reported 417 operations, of which 15 out of 21 representative interface contracts could be called unchanged; this is an interface sample, not coverage of all possible DSP operations.

In 0.3, actual Compute settings supplied 108 operation results (432 B) to the native reference path, and the six-worker configuration path executed 18 commands across six workers with equivalent results. Its warm median was 7.38 ms—longer than a 128-sample block's 2.667 ms deadline at 48 kHz. Settings and independent FFT/IFFT verification therefore belong outside the sample-processing loop.

A representative cylinder-memory state-sharing experiment assigned 12,288 B for 768 two-state FP64 modes, with matching intermediate recovery and 256-block PCM. This does not establish moving the entire audio engine's state into that shared memory. No original Compute operation or original source was added or changed for the isolated board.

## 4. Compact timbre ROM and numerical integrity

| Archived board | Native compiled library | C++ source + header | Base 48 B settings |
|---|---:|---:|---:|
| 0.2 | 37,416 B | 11,136 + 812 B | 8,400 B |
| 0.3 | 37,776 B | 14,248 + 921 B | 8,400 B (recovery comparator) |

The new bank holds 128 General MIDI program settings plus 47 percussion settings (keys 35–81), 175 in total. Twelve physical parameters were stored in 48 B as FP32; a field-specific 16-bit representation with logarithmic encoding of positive time constants reduces that to 24 B. All 175 are addressable and generated distinct waveforms under the tested note/velocity/seed conditions. The General MIDI program map assigns instrument names to numbers, not detailed acoustics. This is not certification of General MIDI compliance or perceptual recognition of 175 actual instruments.

![ROM capacity comparison](figures/rom-storage.png)

*Figure 2. Measured parameter-bank file/accounting bytes. The 64 B validation header is deliberately separate; dependencies, code, active state, and the optional quality overlay are not counted as base settings.*

The 0.3 file stores 4,200 B parameter payload plus 64 B of validation data, 4,264 B total. Existing 48 B parameters remain available for explicit fallback. At 44.1 kHz, all 175 settings were compared with the same model and 48 B settings: median waveform SNR 92.5636 dB, minimum 45.2248 dB. At 48 kHz the equivalent figures were 92.5373 and 45.2144 dB. These assess parameter quantization, **not similarity to a recorded instrument**. Across 557 selected note/rate/velocity conditions the outputs were finite and non-silent within measured peaks below 1. The old and new C++ board with the same 48 B inputs agreed bit-exactly in 126 of 175 waveforms, maximum absolute difference 7.45×10⁻⁹, minimum SNR 180.77 dB: old/new numerical consistency, not improved instrument fidelity.

An optional version-bound nine-setting quality overlay totals 314 B (80 B header plus nine 26 B records). It must be explicitly selected. On 25 held-out event conditions across nine instrument families, the defined composite shape score decreased 11.147%, with eight of nine families improving; violin worsened by 0.52%, and cymbal spectral total-variation remained near 1. This is a limited model/shape proxy using a locally available soundbank, not a blind perceptual or real-instrument validation. No original recording or playable source-derived recipe is distributed here.

## 5. Multi-beat storage, 6N and negative results

Ternary data representation, comparison elements and numerical precision for a resonator are different questions. The research evaluated multiple beats, shared scale and fixed decoder-state histories. The 0.1 68-note bank contained 692,332 B raw PCM; it differs from the earlier reported 738,376 B bank and is not an exact repeat of those unknown original note endpoints.

| 0.1 mode | Total bytes | Median waveform SNR |
|---|---:|---:|
| FLAC (68 individual files) | 508,385 | PCM exact, 68/68 |
| Periodic 3-beat ternary | 248,438 | 34.45 dB |
| Same-size binary | 248,438 | 35.76 dB |
| Periodic 5-beat ternary | 392,978 | 53.77 dB |
| Same-size binary | 392,978 | 55.69 dB |
| Incorrect 3-beat decode from 5-beat history | 248,438 equivalent | 22.88 dB |
| Fixed common 3-beat history, 3/5 output beats | 248,438 / 392,978 | 34.45 / 53.67 dB |

![Same-size encoding and history stability](figures/prediction-snr.png)

*Figure 3. Archived single-note bank SNR medians. Equal byte sizes apply to matched ternary/binary pairs. The orange bar is a deliberately incorrect history path, not an achievable normal quality mode.*

Binary beat the ternary time-domain counterpart on almost every note at matched cost (ternary wins 1/68 at three beats, 0/68 at five beats). Fixed base-history decoding avoided drift when quality changed: with predictor $p$, base residual $d_b$, and selected residual quality $d_q$, the state is $\mathrm{clip}(p+d_b)$ while the output is $\mathrm{clip}(p+d_q)$. The enhancement never feeds back. Other frequency-domain experiments found small advantages in some ranges, not general ternary superiority. SNR cannot substitute for a listening study. Loop alignment and deterministic reopening can be exact while a loop boundary still clicks. The separate reversible format research addresses exact recording storage, not a blanket claim that finite multi-beat quantization is lossless.

The 6N research considered a six-cell logical unit with four ternary coefficients per cell, but that 24-trit storage is not 24 arbitrary FP32 physical parameters. Core/E54 EDMC reference and the older Compute operation named N6 disagreed on 526 of 729 conditions; identical names do not establish interchangeable operators. Physical audio generation used existing numerical kernels and state-space equations, not a validated physical N6 oscillator network.

Recipe generalization remains difficult. In the 0.1 extracted-timbre test, a 256 B same-note fit yielded median SNR 2.94 dB on 23 bank notes; adding 8 ms of explicit recording increased it to 5.87 dB. On ten different-pitch flute/trumpet cases it remained −1.68 dB with or without the short recording. In the independent synthetic positive control it increased from 22.24 to 37.45 dB. A sound may be spectrally similar while its phase or attack differs; no source samples or recipes are released in this note.

A simple bowed-friction model failed to sustain the amplitude (midsegment RMS ratio approximately 0.081). A 9 kHz cubic distortion at 48 kHz folded a 27 kHz component to 21 kHz at −9.54 dB relative to the fundamental. Stable clipping does not remove aliasing. A hypothetical pickup circuit at fixed coil/load parameters changed resonance from 6.35 to 3.72 kHz when the capacitance changed 240 to 760 pF; that is a model result, not measurement of actual guitar hardware.

## 6. Timing, bounded memory and actual interface tests

The 0.3 same-ROM speed comparison used 144 conditions per release: two sample rates, six block sizes, six voice counts, and a mixed-instrument versus low-note-modulation load. CPU-time median speedup was 1.129×/1.102×; p99 median speedup 1.053×/1.045×. Some conditions worsened.

![0.3 mixed-voice deadline performance](figures/deadline-performance.png)

*Figure 4. 0.3 mixed-voice p99 render times and deadline misses, 48 kHz/128 frames, 100 blocks per condition. The deadline is 2,666.67 µs. This is a render test; separate timed wake-up and contention trials remain essential.*

| Voices, mixed | Old→new mean µs | New p99 µs | New max µs | Deadline misses: old→new per 100 |
|---:|---:|---:|---:|---:|
| 16 | 193.4→192.7 | 519.6 | 1,207.4 | 0→0 |
| 32 | 379.0→427.2 | 1,163.2 | 1,458.9 | 0→0 |
| 64 | 938.8→769.1 | 2,613.2 | 3,701.4 | 6→1 |
| 128 | 2,202.1→1,436.2 | 3,646.1 | 3,754.6 | 20→5 |
| 256 | 4,034.9→3,362.0 | 8,126.4 | 9,157.8 | 100→79 |
| 512 | 8,205.8→5,779.7 | 8,715.2 | 10,288.3 | 100→100 |

At 48 kHz/256 frames, repeated mixed trials for 16/32/64 voices had no misses in 1,080 blocks each; heavy load produced 0/1/2 misses. Timed wake-up plus an interfering worker produced 17/180 late blocks with 44.1 kHz/256 frames, heavy 32 voices, and 27/180 at 48 kHz/128 frames, heavy 64 voices. Device IRQ, audio driver underrun, battery consumption and Android are untested. Thus initial 16–32 voices at a 256-frame block are a **test candidate**, not a promised performance capability.

A separate 0.2 stress profile had 53,561,248 B of logical allocation for 512 very-low-frequency delay-line voices. This is not eliminated by the small ROM. The 0.3 budget guard was exercised: 128 requests at 48 kHz/2 MiB accepted 36 low-frequency voices and held 92, with 2,062,108 B accounted; old active voices were preserved. Logical work budgets differ from process resident memory. A 0.3 60-second mixed A/B/C (two physical voices) at 44.1 kHz/512 frames used logical peak 131,100 B, took 2.107 s offline, p99 1.154 ms and max 5.874 ms against 11.61 ms block duration. The Python/NumPy runtime RSS for a separate API test was 24,064 KiB, not the native board size. The full research runtime included additional scientific libraries.

In isolated integration, actual existing MIDI Sequencer, Audio, Workspace Filer, Skill ROM, Compute and Video3D assets were used. A four-track, nine-note, 62-event SMF with tempo 120→90 BPM, program change, pitch bend, modulation, expression, pan, sustain and percussion produced WAV16/24; at 44.1/48 kHz the output contained 109,025/118,667 stereo frames. Actual Audio-to-Compute FFT/IFFT checked 1,024 points at 7.086×10⁻¹³ error in the stated integer-scaled comparison. The 0.2 isolated Skill addition was 104 B. For 0.3 the isolated additional portion was 152 B, five entries and one macro, with provisional port assignment. Unrecognized commands, invalid file paths, existing-file overwrite and insufficient quota were rejected. Full MIDI standard, device input and security against arbitrary untrusted input were not demonstrated.

String displacement was shared with the video demonstration: both media used the same simulated physical time rather than independent invented motion (0.2, 36 frames over 1.2 seconds, 65 displacement points per frame, 2,340 matching observations). Shape-to-acoustic parameter coupling was a bounded demonstration (e.g., cylindrical Helmholtz example: 64 subdivisions 182.113 Hz versus analytic 181.967 Hz in 0.1). Real instrument geometry, losses and boundary conditions are not recoverable from that simple example.

## 7. Recommended next investigations

- Validate separate fidelity targets for PCM copying, recipe resemblance and physical sound generation. Blind listening, actual recordings with appropriate permissions, multiple pitches, technique and strength are necessary.
- Continue shared physical-model development, especially safe nonlinear self-oscillation, transient/reed/bow models, antialiasing and physical calibration. Do not force all variants into the smallest timbre format.
- Establish bounded active memory, controlled scheduling, no allocation or external calls in the audio callback, explicit rejection/cancellation, actual device latency and recovery.
- Compare the same model at matched parameters, bit widths and hardware conditions; do not treat smaller ROM as smaller total RAM.
- Maintain separate compatibility interfaces and direct synthesis. Where bitwise fidelity is the requirement, use an exact recorded-signal path; the experimental lossless audio storage research is an independent continuation.
- Keep the current board as an explicitly versioned integration candidate, not a claim that all original TRIA devices were replaced or integrated in a shipping audio product.

## Prior work and research attribution

1. M.Q.C. van Beurden and A. Weaver, *Free Lossless Audio Codec (FLAC)*, RFC 9639 (2024), [official standard](https://www.rfc-editor.org/rfc/rfc9639.html), especially prediction and residual reconstruction. TRIA's mathematical-excitation experiment is not a standard FLAC file.
2. J.O. Smith III, *Physical Modeling Using Digital Waveguides*, Computer Music Journal 16(4), 74–91 (1992), [DOI](https://doi.org/10.2307/3680470). Established delayed-wave physical synthesis.
3. [Faust physical-model library](https://faustlibraries.grame.fr/libs/physmodels/) and [Synthesis ToolKit in C++](https://github.com/thestk/stk). Prior software and concept references; not identical implementations or redistributions here.
4. [General MIDI Level 1, MIDI Association](https://midi.org/general-midi-level-1), for program-map context rather than proof of compatibility certification.
5. [Opus RFC 6716](https://www.rfc-editor.org/rfc/rfc6716.html), reference background for the earlier lossy comparison. 
6. [Evidence summary](EVIDENCE.md) identifies the internal UAE 0.1–0.3 records and experimental boundaries.

TRIA development is extensively AI-assisted (GPT, Gemini and MUSE in parallel); the isolated research series, independent verification, drafting and diagrams were carried out by Dots with the human designer directing aims, constraints and final decisions. English translation is AI-assisted. Internal independent checks are not external peer review. This research page does not include deployable original TRIA source, timbre coefficients, source audio, model weights, or private implementation data. It does not report subsequent codec developments.

**Copyright 2026 DAI0654-TRIA.** Original research text, selected measurement data, original figures and their recipe are offered under [Apache-2.0](LICENSE) to the extent of the rights held. Third-party papers, standards, tools, instruments, software, fonts and trademarks preserve their respective terms; no third-party source or datasets are relicensed.
