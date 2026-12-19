# FireCraft Image Processing & Optimization Extension Plan

- **Repository:** aliasfoxkde/FireCraft
- **Implementation branch:** feat/image-processing-extension
- **Base branch:** main
- **Base commit:** 532a98ef8a815b3a09e8c281ad563633ee84f303
- **Baseline version:** 0.4.5
- **Status:** Approved planning/branch setup; implementation has not started
- **Product shell:** app/ (per accepted ADR-0133)
- **Scope:** Optional, bundled, replaceable image-processing and image-optimization extension
- **Primary constraint:** The baseline feature set must work without AI models, model downloads, CUDA, or a network connection.

## 1. Objective

Add a cohesive **Image Processing & Optimization** extension to FireCraft. It should provide reliable enlargement, conventional image restoration, image enhancement, and export optimization while remaining isolated from the editor's core document model.

The extension is shipped in normal FireCraft bundles, but users can enable or disable it. Its processing operations are always explicit user actions; it must never silently alter an image during import, open, save, or export.

The extension must be replaceable at the processing-provider boundary. FireCraft UI, commands, settings, job handling, and document integration must not depend on a specific resampling library, shader implementation, codec, or future AI runtime. A backend may be improved, replaced, or removed without rewriting those surfaces.

The first release is **model-free by default**. Traditional algorithms provide the usable baseline. Optional accelerated or learned providers may be added later, but they must not make the baseline extension larger, less portable, or dependent on model assets.

## 2. Repository facts and integration constraints

The plan is based on the current main tree at the base commit above.

- **app/** is the accepted, user-facing product shell. Integrate the extension there; do not build a second editor shell or move the UI to crates/app.
- The root workspace is layered and contains reusable crates. **crates/filters** already provides deterministic CPU kernels for point operations, convolutions, sharpening, blur, edge detection, and noise. Reuse and extend this capability where the behavior belongs in the existing filter engine; do not fork duplicate implementations.
- **app/Cargo.toml** already depends on shared crates by path and is excluded from workspace membership. A new extension crate under crates/ can follow the same shared-crate dependency pattern.
- The existing application has an **Image Size** dialog and an **Optimize** panel. Extend those established entry points where appropriate rather than adding duplicate controls or a competing optimization panel.
- The current Optimize panel is associated with document export settings. The extension must preserve that workflow and add processing capabilities through a clear boundary.
- FireCraft is WASM-first as well as native. The CPU baseline must compile for supported native targets and wasm32; native-only acceleration must be optional and must have a correct CPU fallback.
- Preserve the repository's clean-room, Apache-2.0, Rust lint, error-handling, CI, attribution, and no-regression requirements.

## 3. Product behavior and extension lifecycle

### 3.1 Bundled, optional, and user-controlled

1. Official desktop and web bundles include the extension's metadata, UI integration, and model-free CPU provider. Users should not need a separate extension download to get the baseline feature set.
2. Expose an extension-level setting in Preferences: **Image Processing & Optimization** enabled/disabled. When disabled, hide or disable its entry points and do not schedule its jobs. Re-enabling restores its settings.
3. Keep each operation opt-in. Importing an image, opening a document, changing export format, or saving a file must never automatically invoke restoration, sharpening, or resampling.
4. The extension can be omitted from specialized/minimal builds through an explicit Cargo feature, but official release configurations include it. Runtime preference is not a substitute for a build feature; both boundaries must be defined.
5. No model weights, model registry, ONNX Runtime, Python, FFmpeg subprocess, or remote service is required by the model-free provider.

### 3.2 User entry points

- Add an **Image Processing** entry point with operation categories for Upscale, Restore, Enhance, and Optimize.
- Extend **Modify > Canvas > Image Size…** so its resampling selector uses the extension's resampling service when the extension is enabled. Preserve existing proportional scaling and bitmap-resample behavior.
- Extend the existing **Optimize** panel and relevant export dialogs/previews with optimization options supplied by the extension. Keep output-format capability and encoder settings authoritative in the existing codec/I/O layer.
- Provide a processing preview with before/after comparison, zoom at 100%, operation summary, output dimensions, estimated memory/work, and a way to compare algorithms/settings before applying.
- Long operations use the application's job facilities: visible progress, cancellation, clear errors, and no UI-thread blocking.

### 3.3 Non-destructive application

- Preview is non-mutating.
- Applying an operation must be undoable and must preserve original pixels until the user commits.
- Prefer applying to a duplicated bitmap/layer or creating a new result layer. Do not silently replace an entire document or flatten vector/text/layer structure.
- Selection/mask-aware operations must respect the active selection and alpha; pixels outside the effective mask remain unchanged.
- Export optimization creates an output artifact and must not mutate the source document's stored pixels or metadata unless the user explicitly selects a metadata-editing command.
- Do not introduce a new native document-format chunk or persist provider-specific settings in the Fireworks PNG format without a separate reviewed format decision. Versioned user preferences and ordinary undoable commands are sufficient for the first release.

## 4. Architecture: stable extension contract, replaceable providers

### 4.1 Proposed crate boundary

Create a focused workspace crate, provisionally named **image-processing**, under crates/image-processing/.

Responsibilities:

- Public, versioned operation and configuration types.
- Provider registration and capability discovery.
- Processing-pipeline planning and validation.
- Image-frame/buffer contract, memory limits, progress, and cancellation.
- Stable error/result/diagnostic types.
- Dispatch to providers without exposing provider implementation types to the UI.

The crate must not depend on egui, eframe, application state, menus, dialogs, file pickers, or platform shell code.

The first CPU implementation may live behind an internal module or in a separate image-processing-cpu crate. Choose the smallest design that keeps the public provider boundary real and testable. Split it into a distinct crate when that materially improves build isolation or provider replacement; do not create crates merely for naming.

The app integrates it through a narrow adapter under app/src/extensions/image_processing/ (or the nearest cohesive module boundary established by the current source audit). Avoid adding more image-processing state to the already-large app.rs or canvas.rs.

### 4.2 Provider interface

Define a provider contract that is independent of the algorithm vendor. The contract should cover:

- Stable provider ID, display name, semantic version, and contract/API version.
- Supported operation IDs, parameter schemas, quality/performance presets, scale limits, pixel formats, color spaces, alpha modes, and target platforms.
- Capability discovery and an explicit explanation when an operation is unavailable.
- Processing input, operation configuration, validated output, diagnostics, and optional timing/quality metadata.
- Progress reporting and cooperative cancellation.
- Deterministic operation declaration where applicable.
- Resource estimates and bounded-memory behavior for large images.

The UI addresses stable operation IDs and normalized settings, never backend-specific function names. For example, it requests a resampling operation with a filter identifier and quality settings; the registered provider decides how to execute it.

Use typed Rust interfaces inside the process. Keep provider registration static/feature-gated for the first implementation. Do **not** introduce unsafe dynamic-library loading or an ad hoc binary plugin ABI. A future external provider can use a separately designed, versioned WASM/sidecar protocol with explicit permissions and resource limits.

### 4.3 Image data and processing invariants

Before implementing algorithms, establish and test the frame contract:

- Explicit width/height validation, checked allocation arithmetic, maximum dimensions, and memory budgets.
- Explicit pixel layout, channel depth, color space/transfer function, ICC-profile handling, and straight-versus-premultiplied alpha.
- No accidental color shifts when decoding, processing, previewing, or exporting.
- Correct alpha-edge handling: transparent RGB values must not create fringes; use a documented premultiplication/compositing policy for each operation.
- High-quality resampling should offer linear-light processing where appropriate, with clearly documented behavior for legacy gamma-encoded paths.
- Tiled execution must use operation-specific halo/border policies and seam tests. Global operations must not be naively split into independent tiles.
- Preserve source metadata and ICC profiles unless the user changes them or the output format cannot represent them; report any unavoidable loss.
- Handle grayscale, RGB, RGBA, 8-bit and supported higher-bit-depth inputs according to discovered codec and buffer capabilities.

Reuse **crates/filters** kernels through a thin adapter when their premultiplied RGBA8 contract is suitable. Do not expose its internal Surface representation as the permanent extension ABI if that would constrain higher bit depth, color-managed processing, or future GPU buffers.

### 4.4 Backend strategy

- **CPU provider:** Required, deterministic where feasible, model-free, and available on native and WASM builds.
- **GPU provider:** Optional and capability-detected. Investigate the existing crates/gpu and renderer architecture before selecting wgpu, Vulkan, OpenGL, or shader integration. A GPU failure must fall back to CPU without losing the job or source image.
- **FSR 1 provider:** Evaluate EASU/RCAS as a separate spatial-upscaling provider, not as a universal photographic default. It was designed for rendered frames; benchmark it against photographs, illustrations, and UI graphics. Keep shader source, attribution, and MIT notices isolated.
- **Third-party CPU algorithms:** Evaluate OpenImageIO-style reconstruction filters, image crate primitives, and other Rust-compatible implementations. Prefer small Rust-native dependencies over shipping a large unrelated imaging runtime. Any library adoption requires version, platform, WASM, license, maintenance, and security review.
- **Optional AI providers (future):** May expose Real-ESRGAN, GFPGAN, LaMa, BiRefNet, DDColor, or other engines behind the same contract. Model weights must be optional, downloaded only with explicit user consent, checksummed, size-reported, removable, and never needed for ordinary operations. AI providers are outside the first model-free delivery gate.

## 5. Feature scope

### 5.1 Upscaling and resampling — first delivery

Provide practical scale-factor and exact-dimension workflows, aspect-ratio lock, resampling preview, and presets.

Initial filters to benchmark and offer:

- Nearest-neighbor (pixel-perfect mode).
- Bilinear.
- Bicubic / Catmull-Rom.
- Mitchell-Netravali.
- Lanczos (at least a well-defined 3-lobe implementation).
- Spline-family filter if quality/performance tests justify it.

Keep filter choices descriptive in the UI. Explain that interpolation reconstructs samples from existing information and does not recover authentic detail absent from the source.

Add optional sharpening as a separate post-process, never inseparably baked into the resampling filter:

- None.
- Unsharp Mask with radius, amount, and threshold.
- Contrast-adaptive sharpening (CAS) if the chosen implementation passes artifact and alpha tests.
- Optional edge-aware/shader upscaling through a separate provider when supported.

### 5.2 Model-free restoration and enhancement — staged delivery

Implement conventional operations as independently configurable pipeline steps. Prioritize:

1. **Denoise:** median and bilateral filtering; evaluate non-local means for useful quality/performance. Preserve edges and alpha.
2. **Deblur / deconvolution:** Wiener and Richardson–Lucy variants where the user can provide or select a blur-kernel assumption. Clearly communicate that blind deblurring is not guaranteed.
3. **JPEG/block artifact reduction:** deblocking and deringing methods with conservative defaults and before/after inspection.
4. **Dust and scratch repair:** selection/mask-driven repair first; provide classical local interpolation/inpainting options. Automatic defect detection may be heuristic and must expose its mask for correction.
5. **Tone and color restoration:** white balance, exposure, levels, curves, contrast, saturation, faded-image correction, and channel-specific adjustments. Automatic suggestions may be offered, but no claim of historically accurate colorization.
6. **Edge and detail controls:** high-pass, unsharp, edge-preserving sharpening, and controlled grain where useful.
7. **Pixel-art enlargement:** xBRZ/HQx-style edge-aware scaling as a dedicated mode, subject to license and portability review; never apply it as a general photo filter.

Do not describe traditional denoise, deblur, or scratch repair as equivalent to neural reconstruction. The UI must identify assumptions, source limitations, and any operation that can remove genuine detail.

### 5.3 Image optimization — staged delivery

Extend the existing Optimize/export workflow rather than duplicating it.

- Lossless optimization and metadata/profile preservation where supported by the codec.
- Lossy quality controls with file-size estimates and preview.
- Palette reduction and dithering for indexed PNG/GIF where supported.
- JPEG quality, chroma subsampling, and progressive output where the encoder supports them.
- WebP and other codecs according to the existing I/O capability registry.
- AVIF/HEIC support only when the codec layer confirms that the decoder/encoder is built and licensed for the target. Do not claim that an output format is available merely because it appears in a UI list.
- Batch export with per-item status and consistent naming/no-overwrite guarantees.
- Compare quality and file size; allow users to choose the size/quality trade-off rather than silently reducing quality.

Optimization is an export operation, not a destructive image filter. The original document remains unchanged.

### 5.4 Explicitly deferred / optional AI functionality

These are not required to ship the model-free extension:

- Generative super-resolution and semantic detail synthesis.
- Face identity restoration/reconstruction.
- Fully automatic object removal and semantic inpainting.
- Automatic photo colorization.
- AI background segmentation and subject isolation.
- AI-only denoise/deblur/restoration tiers.

If supported later, each must be a separate optional provider and disclose model size, license, hardware requirements, offline behavior, and that generated detail may be plausible rather than historically or photographically authentic.

## 6. UI and workflow requirements

- One consistent extension surface with categories: **Upscale**, **Restore**, **Enhance**, **Optimize**.
- Context-sensitive operations: bitmap/layer selection, whole image, selected region, or export target.
- Presets such as Photo, Illustration, UI/Screenshot, Pixel Art, and Custom. Presets are starting points, not hidden processing behavior.
- Advanced controls are available without overwhelming the default view.
- Before/after split or wipe comparison; synchronized zoom and scroll; Fit and 100% controls.
- Preview quality and final render must use the same operation settings and compatible processing path. Do not show a preview from a different algorithm.
- Non-destructive preview and apply/cancel semantics.
- Clear operation descriptions and provider labels (for example, CPU / GPU); do not advertise a GPU mode unless capability detection confirms it.
- Persist extension preferences separately from document content, with a schema version and migrations.
- Accessibility: keyboard navigation, labels, focus, high-contrast states, and no color-only status communication.
- Responsive behavior for desktop, narrow windows, and WASM layouts.

## 7. Performance, reliability, and safety requirements

- No blocking work in the UI frame/update loop.
- Use bounded job queues, cancellation tokens, progress events, and deterministic cleanup.
- Use checked arithmetic and explicit allocation limits for hostile or malformed image dimensions.
- Avoid unbounded whole-image copies. Reuse buffers where safe and process tiles/stripes with correct halos.
- Benchmark warm and cold execution, peak memory, output quality, CPU utilization, and GPU fallback.
- Do not assume more threads always improve throughput; benchmark concurrency and enforce a memory-aware limit.
- Cancellation must leave the source document unchanged and must not leak temporary buffers/files.
- Errors identify the failed stage and preserve the original input.
- No network requests from the baseline provider.
- No unsafe Rust in the extension; conform to workspace lint policy.
- Do not reduce current CI, test, format, WASM, or release gates to make the extension pass.

## 8. Phased implementation work packages

The following work packages are dependency-ordered. They are the execution breakdown for this branch; docs/TASKS.md remains the repository's only active checkbox ledger.

### IPX-00 — Phase 0: source audit and baselines

Inventory current resampling, bitmap mutation, filters, Image Size, Optimize/export, codec capability, job/cancellation, preferences, undo/redo, CLI/MCP, native packaging, and WASM paths at the branch head. Identify duplicate behavior and the narrowest integration seam. Record functional, visual, performance, memory, and build baselines. Do not start broad UI changes before the audit is complete.

**Exit:** source map, dependency map, affected tests, baseline results, and a clear list of reused versus new behavior.

### IPX-01 — Extension contract and architecture decision

Write the extension API, frame/color/alpha contract, provider capability model, settings schema, operation identifiers, error/progress/cancellation semantics, build features, and runtime enable/disable behavior. Record an ADR after validating dependencies and current engine convergence state.

**Exit:** UI and algorithms can be developed independently against a stable contract; no vendor/backend types leak into UI or document state.

### IPX-02 — CPU core and resampling foundation

Create the extension crate and built-in CPU provider. Implement validated frame/buffer handling, memory limits, pipeline planning, deterministic tests, and the initial resampling filter set. Reuse existing crates/filters kernels via adapters when appropriate. Add optional independent sharpening stages.

**Exit:** tested nearest, bilinear, bicubic/Catmull-Rom, Mitchell, and Lanczos paths; alpha/color regression coverage; large-image memory tests; native and WASM builds.

### IPX-03 — Application integration and non-destructive workflow

Add the extension lifecycle/settings, app adapter, Image Processing surface, Image Size integration, before/after preview, result layer/duplicate behavior, undo/redo, and cancellable background jobs. Keep app.rs and canvas.rs as orchestration surfaces, not processing implementations.

**Exit:** operations can be previewed, cancelled, applied and undone without changing unrelated layers or document metadata.

### IPX-04 — Model-free restoration suite

Implement the staged classical restoration operations in §5.2, with parameterized and mask-aware behavior. Start with denoise, deblock/dering, manual-mask scratch/dust repair, tone/color restoration, then constrained deconvolution. Expose assumptions and limitations.

**Exit:** each operation has focused unit/property tests, representative golden fixtures, visual review at 100%, artifact checks, and cancellation/memory tests.

### IPX-05 — Optimization and export integration

Extend the current Optimize panel and export workflows with lossless optimization, quality/size preview, palette/dither options, batch export, metadata/profile policy, and codec capability checks. Keep encoding in the authoritative I/O layer.

**Exit:** output is validated, format support is capability-derived, file-size/quality behavior is tested, and the source document remains unchanged.

### IPX-06 — Optional acceleration provider

Benchmark CPU baseline first. Evaluate the existing GPU crate and renderer constraints, then implement an optional GPU provider only where it produces a measurable improvement without compromising portability or output correctness. Evaluate FSR 1 EASU/RCAS as a separate candidate, not a required dependency.

**Exit:** capability detection, deterministic fallback behavior where feasible, GPU-vs-CPU comparison tests, and native/WASM builds with acceleration both enabled and omitted.

### IPX-07 — Packaging, documentation, automation, and release gate

Add official feature configuration so bundles include the extension while runtime users can disable it. Verify desktop, Linux, Windows, macOS, and WASM packaging paths. Expose safe CLI/MCP operations only through the existing command authority if the operation contract is stable and the feature is useful for automation. Update user docs, attribution, settings migration docs, and troubleshooting.

**Exit:** official bundles include the model-free extension; minimal builds can omit it; no required model/runtime/network setup; CI, quality, security, accessibility, and platform acceptance gates pass.

### IPX-08 — Independent review and completion evidence

Run separate architecture, implementation, security/license, visual, and performance reviews. Verify that the extension can be disabled and that a provider can be replaced without UI or document-model changes. Record exact source SHA, build matrix, test results, sample-image results, performance and memory evidence, and limitations.

**Exit:** no open P0/P1 defects; evidence-backed acceptance; plan and task ledger updated; branch ready for PR review.

## 9. Verification and acceptance matrix

| Area | Required evidence |
|---|---|
| Correctness | Unit/property tests, known-image fixtures, alpha/color tests, exact dimensions |
| Image quality | Before/after captures at Fit and 100%, edge/halo/ringing inspection, representative photos/illustrations/UI/pixel art |
| Reliability | Cancellation, errors, malformed files, huge dimensions, memory-budget and tile-seam tests |
| Non-destructive behavior | Undo/redo, layer isolation, source preservation, metadata preservation |
| Performance | CPU throughput, peak RSS, cold/warm timing, job concurrency, preview/final parity |
| Portability | Windows, Linux, macOS, WASM build/test; CPU-only fallback |
| Optionality | Runtime disable/enable; minimal build without extension; no mandatory model/runtime/network |
| Replaceability | Provider contract tests and a test provider demonstrating that UI/commands do not depend on a specific implementation |
| Optimization | Output dimensions, format validation, file-size measurements, quality/metadata trade-offs |
| Supply chain | Dependency/license review, attribution, no unapproved native binaries or subprocess requirement |
| Integration | Image Size, Optimize/export, document undo/redo, command authority, CLI/MCP scope review |

### Required representative fixtures

Maintain a small, license-cleared test corpus covering:

- Natural photographs with fine texture, skin, hair, foliage, and gradients.
- Illustration, line art, typography, UI screenshots, and icons.
- Pixel art with hard pixel boundaries.
- Transparent PNG assets with colored and fully transparent edge pixels.
- Grayscale, 16-bit where supported, and wide-gamut/ICC-tagged samples.
- JPEG ringing/blocking, sensor noise, motion blur, faded color, dust, and scratches.
- Large landscape and portrait dimensions, plus narrow/tall and wide/short cases.

Do not use a single synthetic gradient as proof of image quality. Synthetic fixtures test math; representative images test artifacts and subjective quality.

## 10. Licensing and upstream reference policy

Potential references to evaluate (not automatic dependencies or permission to copy code):

- [NextGenUp](https://github.com/riponcm/nextgenUp) — MIT; useful reference for a model-free FFmpeg Lanczos + CAS + unsharp chain, job workflows, batch processing, progress/cancellation, and AI/model separation. Its denoise, deblur, face, colorization, inpainting, and segmentation features use AI models.
- [AMD FidelityFX FSR 1](https://github.com/GPUOpen-Effects/FidelityFX-FSR) — MIT; evaluate EASU/RCAS as optional shader algorithms.
- [OpenImageIO](https://github.com/AcademySoftwareFoundation/OpenImageIO) — BSD-3-Clause; reference for reconstruction-filter choices and image pipeline behavior; assess whether a dependency is justified versus native Rust implementations.
- [Anime4K](https://github.com/bloc97/Anime4K) — MIT; evaluate only verified non-CNN shader passes for specialized line-art/anime content.
- [xBRZ standalone](https://github.com/Treeki/libxbr-standalone) — verify the exact upstream license and provenance before any implementation or vendoring.

Before adopting any code, algorithm implementation, shader, asset, or dependency: verify the exact upstream license at the selected revision, platform/WASM support, maintenance, security posture, transitive dependency impact, and attribution obligations. Record adopted material in docs/ATTRIBUTION.md and keep required license notices adjacent to vendored material. Research references alone do not authorize copying.

## 11. Explicit non-goals for the first delivery

- No mandatory AI models, model downloads, ONNX Runtime, Python, FFmpeg, cloud APIs, or account.
- No automatic destructive edits during import/open/save/export.
- No replacement of FireCraft's existing filter/live-effects architecture.
- No second document model, history stack, or command registry.
- No general-purpose dynamic native plugin loader.
- No promise that conventional algorithms can regenerate authentic missing detail, infer historically correct colors, identify every scratch, or remove arbitrary objects automatically.
- No unverified claim of AVIF/HEIC support; availability follows the codec layer and platform build.
- No performance claims without repeatable measurements on representative hardware and images.

## 12. Completion definition

The branch is ready for merge only when the extension is genuinely optional at runtime, included in official bundles, independently testable, provider-replaceable, model-free for its baseline operations, non-destructive, documented, and accepted across native and WASM targets with evidence for image quality, correctness, resource use, and reliability.

The first implementation milestone is the model-free CPU resampling and restoration foundation. Optional GPU and AI providers are later additions, not prerequisites for delivering useful functionality.
