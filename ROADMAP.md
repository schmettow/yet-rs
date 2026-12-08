# Roadmap

The detailed sprint plan is in [`DEVELOPMENT_PLAN.md`](DEVELOPMENT_PLAN.md).

## Milestones

- [x] **M0 Foundations green (S0)** — workspace, protocols, pure engine skeleton,
  GPL-3.0-only license and CI definition. Local checks pass; the three-OS CI
  workflow has been added but not yet exercised in this environment.
- [x] **M1 Risks retired (S1)** — four spike reports in `docs/spikes/`.
  SPK-1/3/4 were measured on this machine; SPK-2 is a conditional go and still
  needs the Windows/macOS/GNOME/Wayland runtime matrix. Linux audio now runs;
  `get_pos()` measured ~128 ms behind wall clock and needs compensation in S8.
- [x] **M2 Headless experiment (S3)** — a two-block experiment runs without a
  window and writes a yet_zero-compatible CSV. The demo completes 5 of 5
  trials; without the camera the CSV contains the header and no gaze rows.
- [ ] **M3 Eye tracking parity (S5)** — quadrant features match Python and the
  Linux camera path works on the GEMBIRD Yet camera (YUYV, 25.6 fps) with a
  graphical calibration window on the portrait presenter. A valid human
  calibration RMSE and the macOS/Windows runtime are still pending.
- [ ] **M4 End-to-end experiment (S7)** — console, fullscreen presenter,
  calibration and a pilot session. The S7 console now runs full and quick
  calibration, shows a live camera preview and writes gaze rows once fitted;
  S8.6 adds the Python per-trial quick gate, presenter PiP and console Reset.
  The 2–3-person pilot remains.
- [x] **M5 Media complete (S8)** — PNG sequences and WAV audio play; the audio
  clock is master, drift and skipped frames are shown, and FFmpeg is a setup
  step only. A beep/flash A/V recording and the Windows/macOS runtime remain.
- [ ] **M6 Overlay parity (S10)** — the overlay core is implemented: an egui
  viewport for Windows/macOS and a Wayland layer-shell backend. Layer-shell was
  protocol-validated against a live compositor. S10 added the naked-compositor
  launcher/profile, the GNOME/XWayland decision record, overlay coalescing
  counters and a soak summary. The Windows/macOS runtime matrix, the real
  KDE/Sway/naked visual matrix and the 60-minute focus/soak gate remain open;
  GNOME is documented as unsupported.
- [ ] **M7 v0.1.0 (S11)** — publication metadata, per-crate READMEs, license
  notices, packaging and the crates.io dry run are prepared. The 2–3-person
  pilot data, a human calibration RMSE and the Windows/macOS runtime matrix
  remain open.

## Sprint status

- **S0 Foundations** — complete.
- **S1 Risk spikes** — complete for this environment; target-platform runtime
  matrix remains.
- **S2 Experiment model and configuration** — complete: `config.toml`,
  `Experiment.csv`, `Stimuli.csv`, typed validation, resolved paths and a
  deterministic per-block plan; `yet-zero plan examples/demo` prints it.
- **S3 Scheduler and headless slice** — complete: absolute-deadline scheduling
  with late-tick accounting, calibration and placement golden scenes, the CSV
  sink, and `yet-zero run --headless`. 89 tests passed at the end of the sprint.
- **S4 CV features and model** — implemented and parity-checked: `GrayFrame`/`EyeRegion`,
  canonical quadrant means with the odd-dimension rule, Rec. 601 luma,
  `LinearGazeModel` (SVD least squares), calibration buffer and RMSE. CV-4 uses
  committed synthetic fixtures generated with NumPy, OpenCV and scikit-learn;
  114 tests passed at the end of the sprint.
- **S5 Camera and calibration** — implemented: `linuxvideo`/`nokhwa` behind
  `Camera`, capture thread and latest-frame mailbox, YUYV/GRAY/MJPEG conversion,
  calibration flow, a graphical calibration window and terminal fallback. The
  demo targets the GEMBIRD Yet camera on `/dev/video2` (YUYV, 25.6 fps) and the
  portrait presenter. Linux hardware and the full window flow were exercised;
  macOS/Windows runtime and a human calibration RMSE remain.
- **S6 Presenter and console shell** — complete for static images: `yet-egui`
  (deferred monitor-targeted viewport, physical-pixel mapping, images, text,
  shapes, cached blur, texture reuse) and `yet-egui` (controls, progress,
  monitor selection, frame statistics, bounded log, errors). `yet-zero run`
  opens both windows and shares effect handling with the headless runner.
  Measured on the two-monitor X11 workstation: 12.0 s demo, 60 Hz paint rate,
  ~7% coalesced frames, max lateness 0.4 ms, clean shutdown. Readiness waits
  for fullscreen to settle and scenes recompose on resize. Sequences, audio,
  camera integration, console auto-placement and the KWin dim-inactive caveat
  are documented and deferred. 174 tests passed at the end of the sprint.
- **S7 Calibration UX and live preview** — implemented, pilot outstanding:
  `CalibrationRun` (UI-free settle/collect/report/quick/cancel state machine),
  console calibration panel with RMSE and drift, phase-aware gating, and a
  camera preview with eye ROI, capture rate and gaze map. The controller thread
  owns the camera and maps gaze to stimulus pixels for the CSV. 194 tests pass;
  two ignored tests need real camera hardware. The new tracker hardware test was
  run against the GEMBIRD Yet camera (10 frames, preview and quadrant means
  valid). The interactive desktop validation was blocked by a locked session,
  and the UX-4 pilot needs 2–3 people; the README documents the procedure.
- **S8 Media and audio** — implemented: `yet-stim` (`PngSequence`, `WavAudio`,
  `RodioAudioPlayer`), controller-thread frame decoding with texture reuse,
  audio-master pacing, pause/resume through the engine, console drift/drop/
  underrun display, `yet-zero media` validation, `tools/prepare_media.sh` and
  `examples/media-demo`. 221 tests passed at the end of the sprint; audio and
  sequences were exercised on the Linux workstation (`media 2.10 s · audio
  drift +24.9 ms` at 2.1 s). Windows/macOS runtime, a beep/flash A/V
  measurement and background prefetch remain.
- **S8.5 Seam hardening** — complete: `yet-core` (`no_std`, zero dependencies,
  `FeatureLayout`, `FeatureVector`, `ModelParameters`, `LinearPredictor`,
  `GazeInput`, `PoseSample`), predictor/trainer split with a `GazeModel`
  blanket alias, `QuadExtractor`, `CameraRole`/`CameraFrame`/`FrameSet`/
  `CameraRig`, and `docs/spikes/SPK-6.md` (ESP32-C design note, estimates not
  measured). A CI job checks both Cortex-M targets. 230 tests pass; v1 output,
  timing, CSV schema and the model equation are unchanged.
- **S9 Overlay core** — implemented: the new `yet-stim` crate with a
  layer-shell thread (`smithay-client-toolkit` + calloop + `wl_shm`), the
  `EguiOverlay` transparent viewport, `gaze_scene` composition, backend
  selection (`auto`/`off`/`egui`/`layer-shell`, explicit `xwayland` error; X11
  auto-selects best-effort egui with a warning), the console toggle, and
  `yet-zero overlay` for manual checks. 254 tests pass. X11 did not composite
  correctly on the local KWin session; GNOME is unsupported; the Windows/macOS
  and real KDE/Sway/naked visual matrix remains.
- **S9.5 Workspace reorganized (2026-10-26)** — the eight-crate layout was
  consolidated into `yet-core` (no_std gaze essentials, feature `yet-zero` for
  Quadbright training), `yet-stim` (engine, media and presentation protocols),
  `yet-egui` (presenter, console, egui overlay) and the `yet-zero` binary. The
  dependency direction is `yet-zero -> yet-egui -> yet-stim -> yet-core`; the
  three libraries carry publishable path+version dependencies. 254 tests pass;
  behavior, timing, CSV schema and the model equation are unchanged.
- **S10 Naked compositor and parity scaffolding (2026-10-26)** — implemented:
  `tools/run-naked.sh` and the two-output Sway profile (no bar/background,
  XWayland disabled, console/presenter app-ID rules), the GNOME/XWayland
  decision record, overlay `requested`/`painted`/`superseded`/`errors` counters,
  and a 60-minute-capable soak command with a summary. The platform matrix is
  scaffolded; Windows/macOS runtime and the 60-minute visual/focus soak remain
  hardware gates.
- **S10.5 Python parity increment (2026-10-26)** — a `yet_zero` Python
  workspace (`Config.csv` + `Stimuli/Stimuli.csv`) loads unchanged, including
  `SLIDE_TIME`, `SHUFFLE`/`SEED`, `STIM_FILE` and `Data/Yeta1_...` results;
  optional `config.toml` overrides machine settings. Added `yet-zero devices`
  and a console camera selector (Linux V4L2, Windows/macOS `nokhwa`) that
  reopens capture and invalidates calibration. Added `yet-zero present`, a
  presenter-only window with `F` follow, and a purely visual gaze circle in the
  console/presenter. Follow polls and paints while idle or paused, and the
  windowed presenter uses a stable logical size (the growth loop on `yet-zero
  run` is fixed).
- **S8.6 Python control-flow parity (2026-10-30)** — automatic per-trial quick
  recalibration over the blurred next stimulus, exactly like `main.py`: the
  controller pauses the clock, collects one center target, and resumes with the
  trial deadline shifted. The pure engine and headless runner stay
  deterministic. Added presenter camera PiP (`P`, `--pip-camera`), a console
  **Reset** (`F4`), an **Adjust** view (console `F3`, presenter step 2,
  `--adjust`), and a linear presenter flow
  Welcome → Adjust → Calibration → Stimuli → Debrief with Space/Backspace/F11.
  `Intro.md`/`Debrief.md` supply the welcome and debrief pages (built-in
  defaults otherwise). The console centers on its launch monitor and the
  presenter moves to another output when both would share one. The full flow,
  back-navigation into paused calibration, F11, adjust, PiP and dual-monitor
  placement were exercised on the X11 workstation with the StreamCam. Console
  button/key input could not be driven by XTest (window-manager focus), so those
  paths are covered by engine and UI-state tests.
- **Console workflow refinements (2026-10-31)** — 1.5× scale (75% of the former
  2×); controls ordered as Adjust → Calibration → Experiment; Start gated on a
  finished adjustment and a fitted calibration. The adjust view edits the eye
  frame live (`+`/`−` uniform scale, `Ctrl+←/→` width, `Ctrl+↑/↓` height, arrows
  move) and invalidates the calibration; the default is 2:1 with 90% width.
  Pause/Continue is one toggle button; Pause during a quick recalibration holds
  the session paused; Adjust, Calibrate and Quick are enabled only when not
  running (pause first); Exit is enabled only while paused (with the safeguard),
  and Reset while paused or terminal. The Quadbright view moved from the
  presenter PiP to the background of the console gaze-prediction viewer;
  presenter `Q` and `--pip-quad` were removed.
- **Publication preparation (2026-10-31)** — metadata, per-crate READMEs,
  license and Apache notice files, package excludes for repository-only tests,
  and the crates.io dry run. `cargo publish --workspace` publishes the four
  crates in dependency order.
- **Camera identity hardening (2026-12-07)** — `[camera] usb_id` selects a
  camera by USB vendor/product, so `/dev/videoN` renumbering cannot point a
  workspace at the wrong node. Python workspaces default to the reference
  GEMBIRD/AppoTech Yet identity (`1908:2311`); `usb_index` stays the fallback.
  On Linux, a UVC metadata node redirects to the capture node of the same
  physical camera. Verified on the lab machine: the legacy workspace with
  `USB,1` now opens the Yet on `/dev/video2`.
- **Next:** the 0.2.0 workspace release (camera identity and UVC metadata-node
  handling) is prepared; publish in the order `yet-core` → `yet-stim` →
  `yet-egui` → `yet-zero`. Windows/macOS runtime validation, the 60-minute
  overlay soak and the 2–3-person pilot remain hardware gates.

## Post-v1

- **E1:** a `no_std`/fixed-point Quadbright glance predictor with a versioned
  model file for a microcontroller.
- **E2:** Octabright (two eye cameras) and/or a world camera with role-tagged,
  timestamped frame sets.
- **E3:** motion/head/body sensors and a true gaze model; glance stays the
  fallback when pose is absent.
- Out-of-process presenter, GNOME Shell extension (only if XWayland fails),
  real-time AOIs, runtime video decode, experiment authoring UI, browser version.
