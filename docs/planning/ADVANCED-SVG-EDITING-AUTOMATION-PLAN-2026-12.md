# Advanced SVG Editing & Automation — Audit, Architecture Plan, and Agent Handoff

**Repository:** \`aliasfoxkde/FireCraft\`  
**Branch:** \`feat/advanced-svg-editing-automation\`  
**Baseline:** \`main\` at \`532a98ef8a815b3a09e8c281ad563633ee84f303\`  
**Baseline commit:** \`chore(docker): add web and desktop container images (#278)\`  
**Prepared:** 2026-12-16  
**Status:** Planning and source audit only. No implementation changes are included in this commit.

## 1. Executive decision

FireCraft should become a fully scriptable, API-addressable graphics editor: every meaningful operation available through the GUI must have an equivalent, documented operation that can be invoked through the application operation layer, CLI, HTTP API, SDK, and MCP. The GUI and automation surfaces must be different clients of the same operation contract, not separate implementations.

Use the two reference projects selectively:

| Reference | Recommended role | Do not use it for |
|---|---|---|
| [Baidu Unlimited-SVG](https://github.com/baidu/Unlimited-SVG) | AI-assisted image-to-SVG workflow, image normalization, model endpoint integration, streamed inference, output extraction and validation lessons | A vector editor, editing engine, path-node model, history system, or core FireCraft document model |
| [SVG-Edit](https://github.com/SVG-Edit/svgedit) | SVG editor feature inventory, canvas API design, interaction patterns, path editing, selection, layers, history, extension concepts, and sanitizer reference | A wholesale second canvas/editor runtime alongside FireCraft's Rust engine |

**Recommended architecture:** one canonical document model, one session/history authority, one typed operation registry, one SVG import/export and preservation contract, and thin adapters for GUI, scripting, CLI, HTTP/OpenAPI, SDK, and MCP.

**Model hosting:** do not bundle or require an AI model. FireCraft should send image/document context to the configured AI provider endpoint already represented by its Intelligence settings. The provider may be a local server or a remote service. FireCraft owns request construction, validation, previews, permissions, and committing accepted changes—not model weights or inference runtime.

## 2. Audit scope, baseline, and limitations

This is a static source audit against the GitHub repository at the exact baseline SHA above. It inspected the repository tree, architecture and integration documents, operation and command registries, scripting host, standalone application MCP/API code, SVG import/export implementations, and the two requested reference repositories.

**Not performed:** a local clone, build, unit/integration test run, browser session, GUI interaction, fuzz run, package install, performance benchmark, or runtime security test. Findings below describe what the inspected source declares and implements; they are not a claim that the binaries were executed successfully.

Primary FireCraft source references:

- [AGENTS.md](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/AGENTS.md)
- [Command registry inventory, 2026-12-15](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/docs/planning/COMMAND-REGISTRY-INVENTORY-2026-12-15.md)
- [Application integration contract](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/docs/standards/APP-INTEGRATION-CONTRACT.md)
- [ADR-0134: canonical document model and format convergence](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/docs/decisions/0134-canonical-document-model-and-format-convergence.md)
- [ADR-0135: canonical session, command registry, and gesture lifecycle](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/docs/decisions/0135-canonical-session-command-registry-and-gesture-lifecycle.md)
- [ADR-0011: script mutation queue](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/docs/decisions/0011-script-mutation-queue.md)
- [ADR-0013: automation surfaces](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/docs/decisions/0013-automation-surfaces.md)
- [Two-tree editor audit](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/docs/audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md)
- [Two-tree editor consolidation plan](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/docs/planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md)

The older two-tree audit is dated December 7 and records its own older exact SHA. It is useful architectural history, not a substitute for rechecking current release workflows and current source selection before implementation. The December 15 command inventory is a more recent signal of the remaining dual-tree divergence.

## 3. FireCraft audit

### 3.1 Two application trees remain a first-order risk

The repository has two editor/application paths:

- The root Cargo workspace contains \`crates/*\`, \`xtask\`, and \`web\`; root \`Cargo.toml\` explicitly excludes \`app\`.
- The standalone \`app/\` directory has its own Cargo manifest and lockfile, and contains its own UI, document/editor state, menus, formats, CLI/MCP, and API implementation.

The current tree contains both \`app/src/commands.rs\` and \`crates/engine/src/command.rs\`. They are not interchangeable: the standalone app's \`CommandRegistry\` currently looks up its local \`mcp::COMMAND_CATALOG\` and executes \`mcp::execute_catalog_command\`; its test helper can instantiate the engine catalog, but that does not make the runtime GUI path identical to the root \`engine::Session\` path.

The current menu inventory reports 104 menu rows in \`app/src/menus.rs\` and 299 in \`crates/app/src/menus.rs\`. They have different action representations and different command authority. This is concrete evidence that an API parity target must name the exact shipped application tree and operation registry rather than counting commands across the repository.

**Required first gate:** re-verify which tree produces each current release artifact and choose the authoritative product operation/session path for this feature. Follow ADR-0134/0135 and the existing two-tree consolidation plan. Do not silently migrate releases, delete a shell, replace a lockfile, or create a third editing engine as part of this SVG feature branch.

### 3.2 Command and operation architecture

The root engine already has the right low-level design:

- \`crates/engine/src/command.rs\` defines typed command payloads, deserialization, validation, typed errors, and inverse \`Delta\` results.
- Root catalog modules include object, path, document, layer, text, style, filter, mask, symbol, bitmap, selection, arrangement, and related command families.
- \`crates/engine::Session\` is the session/history boundary; ADR-0011 and ADR-0013 require script and transport mutations to pass through the same session apply path.
- ADR-0135 calls for one session per document tab, one command registry, and an explicit Begin/Preview/Commit/Cancel lifecycle for interactive gestures.

The root path command family already includes boolean operations, simplify, expand stroke, inset, move/insert/delete path points, warp, reshape, redraw, fill variants, pattern fill, crop/split, and knife operations. Do not create duplicate algorithms before inventorying and mapping these capabilities to the GUI.

**Gap:** the public operation inventory, payload schemas, and transport exposure need to become first-class generated metadata. A list of IDs and descriptions is not enough for automation: callers need typed argument schemas, output schemas, error codes, mutation/read classification, preconditions, capability constraints, risk metadata, and compatibility rules.

### 3.3 Standalone GUI / MCP state

The inspected standalone \`app/src/mcp.rs\` defines its own command catalog and a smaller MCP surface:

- document summary and command discovery;
- command application;
- undo and redo;
- export;
- a \`runScript\` tool;
- a current-document summary resource.

Important differences and limitations:

1. The standalone \`firecraft.apply\` tool's input schema exposes a command string but not a typed \`args\` object equivalent to the root engine's typed command payloads.
2. The standalone \`runScript\` currently reads inline text or a file and splits it into command names by semicolon/newline. This is not equivalent to the full JavaScript scripting host in \`crates/scripting\`.
3. The standalone MCP request path includes hand-built string extraction for some values. Use typed \`serde_json::Value\` deserialization and validation for all protocol frames and arguments; do not expand the hand parser.
4. The standalone script/export handlers accept filesystem paths. They need explicit approved-root policy, path canonicalization, symlink handling, and a clear user grant model before being exposed to more agents or network clients.
5. A summary-only resource is insufficient for serious document automation. Agents need structured document, page/layer/object/path/selection metadata and a supported way to inspect capabilities without downloading or rewriting the whole document.

The root \`crates/app-cli/src/mcp.rs\` is structurally stronger: it is a pure dispatcher over a session, exposes typed command arguments, returns typed tool errors, supports the script host behind a feature, and routes mutations through \`Session::apply\`. The two paths must converge on the same contract rather than growing independently.

### 3.4 Standalone HTTP API

The inspected \`app/src/api_server.rs\` currently provides an opt-in loopback listener, bearer authorization, a health route, an OpenAPI JSON route, command listing, and a webhook test route.

The current router does **not** expose document inspection or mutation, path editing, object editing, selection, import, export jobs, or operation execution. Listing command IDs is not an editing API.

The webhook test handler echoes a payload and returns \`delivered: true\`; it does not perform actual webhook delivery. It must remain clearly identified as a local echo/test endpoint until real delivery, signing, retries, and security policy exist.

The custom socket loop is deliberately small and should not become the permanent public HTTP server implementation. The inspected implementation accepts a single bounded buffer read and parses an HTTP request manually. Before exposing mutating operations, replace or isolate this transport behind a well-tested HTTP implementation with explicit request-size, timeout, framing, header, host/origin, and body validation. The router should remain independently testable.

The current API authorization path includes an enable/revoke state and constant-time comparison, but the token regeneration method uses a caller-provided seed and a fixed XOR constant rather than a cryptographically secure random generator. The server starts with a configuration snapshot; confirm how live rotation/revocation is propagated before relying on it. Keep the API disabled by default and loopback-only until the full security contract is implemented.

The runtime OpenAPI generator currently documents only the few existing routes and does not describe a bearer \`securityScheme\` despite protected endpoints. There is also a separate checked-in OpenAPI design at \`docs/standards/firecraft-openapi-v1.yaml\`; reconcile these sources. The checked-in schema and runtime route behavior must never claim features that the actual server does not implement.

### 3.5 Scripting foundation

FireCraft already has a pure-Rust Boa scripting crate. Its intended model is sound for a WASM-first application:

- a reusable \`ScriptEngine\`;
- bounded loop iterations, recursion, stack size, and host calls;
- a document projection exposed to scripts;
- queued mutation intents;
- mutations drained through the same command/session mechanism after successful script execution;
- transactional treatment of failed/aborted scripts so their queued edits do not land.

ADR-0001 records the decision to use Boa because it builds for the browser/WASM target without introducing a C runtime dependency. ADR-0011 records the mutation queue and rollback model.

Do not replace this scripting runtime with unrestricted JavaScript evaluation in a web page, shell commands, or a second mutation API. Expand the host surface by mapping it to the canonical operation registry. Unsupported script methods should continue to return explicit typed refusals rather than silently doing nothing.

### 3.6 SVG import/export status and concrete fidelity gaps

The root \`crates/io\` has separate SVG import and export paths. Its use of \`usvg\` gives FireCraft a real SVG parsing/layout foundation, but the inspected source documents important fidelity limitations.

| SVG feature | Current inspected behavior | Planned direction |
|---|---|---|
| Paths and geometry | Imported to path objects; some transforms are baked into geometry | Preserve path data and transform semantics with stable identity |
| Quadratic curves | Raised to cubic geometry during import | Preserve original segment semantics where required for round-trip |
| Groups and opacity/blend | Imported into group/display model | Preserve all group attributes and hierarchy |
| Linear/radial gradients | Supported subset maps into FireCraft fill structures | Preserve units, transforms, spread mode, stops, and references |
| Raster-tile patterns | A limited single-raster pattern path is supported | Expand to a complete pattern model with explicit unsupported-feature reports |
| Vector patterns | Unsupported patterns can be dropped with report entries | Preserve unknown definitions; add model support where valuable |
| Clip paths and masks | Inspected importer reports that children are imported unmasked | Implement model/render/export support before claiming fidelity |
| SVG filters | Unmapped group filters are reported/dropped | Represent filter graphs or preserve unsupported filter XML losslessly |
| Text | Current root importer flattens glyphs to paths; editable text is lost | Import editable text spans/runs with font, style, layout and fallback metadata |
| Strokes | Importer notes that model limitations can flatten wider strokes to 1 px | Add width/cap/join/miter/dash semantics |
| Embedded images | Imported into raster/tile objects | Preserve references and embedded bytes with safe resource policy |
| Slices and symbols | Export path documents omissions/divergence for some nonstandard FireCraft objects | Define standards-compliant SVG output and explicit extension metadata where necessary |
| Filters/effects | Export maps a subset of FireCraft kernels to SVG filters; unmappable filters are reported/dropped | Add mapping coverage and preservation fallback |

Specific source references:
- [Root SVG importer](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/crates/io/src/svgimport.rs)
- [Root SVG exporter](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/crates/io/src/svg.rs)
- [Root IO crate manifest](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/crates/io/Cargo.toml)
- [Standalone SVG importer](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/app/src/formats/svg_import.rs)
- [Standalone path conversion helpers](https://github.com/aliasfoxkde/FireCraft/blob/532a98ef8a815b3a09e8c281ad563633ee84f303/app/src/formats/svg_paths.rs)

The key product requirement is **honest round-trip fidelity**. Unsupported SVG structures must not disappear silently. Preserve opaque nodes/definitions where possible, report every conversion loss, and refuse destructive saves when preservation cannot be guaranteed. The importer/exporter must be tested against each other and against a fixture corpus, not only against FireCraft-generated simple SVG.

### 3.7 Existing AI provider integration

The standalone application already has \`app/src/ai_models.rs\` for model discovery, endpoint normalization, and request construction. It recognizes OpenAI-compatible endpoints and Anthropic-style Messages APIs; its discovery parser also handles common OpenAI/vLLM/llama.cpp and Ollama model-list shapes. The Intelligence UI already stores a provider base URL, API key, and model selection.

This is a suitable foundation for SVG AI features. Extend the existing provider abstraction with multimodal image payloads and structured operation results. Do not create a separate hard-coded endpoint, separate model catalog, or bundled model runtime.

An important implementation distinction: the existing request builder should not be assumed to support image inputs merely because it supports chat text. Add explicit capability negotiation and image request encoding for the provider styles that support it.

## 4. Reference project assessment

### 4.1 Baidu Unlimited-SVG

Repository: [baidu/Unlimited-SVG](https://github.com/baidu/Unlimited-SVG)  
License: [MIT](https://github.com/baidu/Unlimited-SVG/blob/main/LICENSE)  
Primary implementation files: \`infer_hf.py\`, \`infer_vllm.py\`, and \`README.md\`.

The current repository is a compact inference release bundle, not an SVG manipulation framework. It publishes example Transformers and vLLM inference clients for a model that converts an input image into SVG. Its vLLM example uses an OpenAI-compatible HTTP endpoint, sends an image data URI, and streams text output. Its preprocessing illustrates EXIF orientation handling, alpha compositing, aspect-preserving padding to a square image, and a consistent image resolution. The example extracts an SVG candidate and parses it before writing the output.

**Useful insights to extract:**

1. **Provider endpoint boundary.** The model is called as a service. FireCraft only needs a provider adapter that sends image/document context and receives a candidate result. The model can run locally, remotely, or behind a proxy.
2. **Input normalization.** Normalize orientation, color mode, alpha, dimensions, and image size consistently before submitting a raster image. Preserve the user's original document and keep the normalized request copy transient.
3. **Streaming.** A streamed response can improve perceived latency for long SVG generation. Do not render partial unvalidated model output into the live canvas.
4. **Output validation.** Treat model output as untrusted. Parse it as XML/SVG with a hardened parser, enforce size and complexity limits, sanitize it, and only then construct a candidate.
5. **Prompt/task separation.** Image-to-SVG generation is a different task from editing an existing vector. Existing-document editing should prefer structured edit intents or patches against stable object IDs rather than regenerating the entire image.

**What not to take:** the model weights, model loading code, GPU setup, Hugging Face download behavior, trusted remote model code, vLLM patching, standalone inference CLI, or an independent model-serving process. The FireCraft user chooses and configures the model endpoint.

**Suggested AI interaction modes:**

- Raster/image → editable SVG candidate.
- Selected object(s) → propose path refinement, simplify, recolor, restyle, or convert.
- Selected region → generate new vector objects within a bounded region.
- Current SVG/document → inspect, explain, identify structural defects, or propose a constrained edit plan.
- Multi-step action → return a typed operation plan with explicit targets and parameters.

**Recommended response contract:** structured edit operations first; SVG fragments as an optional import path; complete-document SVG replacement only as a deliberate fallback. Every candidate goes through preview and validation before it mutates the document.

### 4.2 SVG-Edit

Repository: [SVG-Edit/svgedit](https://github.com/SVG-Edit/svgedit)  
License: [MIT](https://github.com/SVG-Edit/svgedit/blob/master/LICENSE-MIT.txt)  
The inspected main branch package manifest identifies \`@svgedit/svgcanvas\` version \`7.5.0\`.

SVG-Edit separates the canvas engine from the editor UI. The README documents embedding the editor into a host page, configuring it, and using \`@svgedit/svgcanvas\` independently to build another interface. This separation is valuable even if FireCraft never embeds the package.

The TypeScript declaration \`packages/svgcanvas/svgcanvas.d.ts\` provides a useful concrete API inventory:

| Capability | SVG-Edit API examples / reference |
|---|---|
| Document access | Get/set SVG string, get root/content, get resolution |
| Selection | Get selected elements, select only, clear selection |
| Element transforms | Move selected, change attributes, move z-order |
| Object structure | Group/ungroup, delete, cut/copy/paste |
| Path nodes | Select node, move node, clone/delete node, link handles, smooth polyline, set segment type, open/close subpath |
| Layers | List/get/set current layer, rename, reorder, visibility, clone/delete, move selected elements |
| History | Undo/redo and inspect stack sizes/labels |
| Events | Bind/unbind editor and canvas events |
| Extensibility | Add extensions, extension configuration, user extensions |
| Text | Text action surface |
| Paint and assets | Paint types, embedded images, import/export |

The repository's current extensions are also useful feature references: connector lines, eyedropper, grid, layer view, markers, open/save, overview, panning, polygon/star tools, shape libraries, and storage. Treat archived/untested extension folders as historical ideas, not as currently supported features.

Useful documentation:
- [SVG-Edit README and integration guide](https://github.com/SVG-Edit/svgedit/blob/master/README.md)
- [Canvas API tutorial](https://github.com/SVG-Edit/svgedit/blob/master/docs/tutorials/CanvasAPI.md)
- [Editor API tutorial](https://github.com/SVG-Edit/svgedit/blob/master/docs/tutorials/EditorAPI.md)
- [Configuration options](https://github.com/SVG-Edit/svgedit/blob/master/docs/tutorials/ConfigOptions.md)
- [SVG canvas TypeScript API](https://github.com/SVG-Edit/svgedit/blob/master/packages/svgcanvas/svgcanvas.d.ts)
- [SVG sanitizer](https://github.com/SVG-Edit/svgedit/blob/master/packages/svgcanvas/core/sanitize.js)

**Recommendation:** use the declared canvas API as a feature checklist and design reference. Use its separation between editor shell and canvas as an architectural lesson. Reuse a focused MIT-licensed helper only when it fills a measured gap and can be isolated behind a FireCraft-native interface with its notice and provenance recorded.

**Do not embed the entire SVG-Edit canvas into the current Rust/egui editor.** That would create two SVG DOMs, two selection systems, different object identity, two undo histories, separate rendering behavior, and a synchronization layer. It would make the API/MCP parity requirement harder, not easier. If a future Web-only proof-of-concept uses it, it must be isolated, disposable, and must not become the authoritative document engine.

### 4.3 Licensing and provenance

FireCraft is identified as Apache-2.0 in the current manifests. Both requested reference projects declare MIT. MIT code is generally compatible with inclusion in an Apache-2.0 project, provided copyright and license notices are preserved, but this is not a blanket approval to copy every repository file or asset.

For any copied or adapted material:

- record repository URL, exact commit SHA, original path, copyright holder, license, and adaptation;
- preserve required MIT notices in the relevant third-party notices/attribution file;
- inspect file-level headers and bundled asset licenses separately;
- do not import model weights, generated assets, or transitive code without reviewing their terms;
- prefer extracting behavior and implementing it against FireCraft's own Rust types over transplanting a large JavaScript subsystem.

No reference implementation should be copied before a focused code-level license/provenance review.

## 5. Target architecture

### 5.1 Canonical operation contract

Define one typed, transport-neutral operation model. Each operation should include:

| Field | Purpose |
|---|---|
| Stable operation ID | Durable identifier shared by GUI, script, CLI, HTTP, MCP, and journal |
| Description/category | User-facing and machine-discoverable documentation |
| Input schema | Typed parameters, ranges, enums, optional fields, and constraints |
| Output schema | Structured result, changed IDs, revision, warnings, or job handle |
| Scope | Read-only, document mutation, workspace/view state, file operation, or external side effect |
| Preconditions | Required selection, object kind, active page/layer, editability, format capability |
| Risk metadata | Destructive, irreversible, external I/O, expensive, or confirmation-required |
| Authorization | Required capability/scope and resource ownership |
| Transaction policy | Atomicity, history behavior, idempotency/retry behavior |
| Error contract | Stable typed error codes and structured details |
| Compatibility | Version/deprecation behavior and minimum application capabilities |

The root \`engine::TypedCommand\` / \`Session::apply\` model is the natural foundation for document mutations. It needs a higher-level operation description layer so discovery and transport schemas can be generated without maintaining a second registry.

Do not expose raw UI widget state or arbitrary internal Rust structures as the public API. Do not use array indices as durable object identity. Use stable document/object/page/layer IDs.

### 5.2 GUI and automation parity

Every meaningful GUI control must map to one of:

1. A canonical document operation.
2. A canonical read/query operation.
3. A documented workspace/view operation.
4. A local-only interaction that is genuinely presentation-only and does not claim to edit document state.

Examples:

- Properties inspector fill, stroke, opacity, blend, geometry, text, gradient, and effect edits map to typed operations.
- Layers panel visibility, locking, renaming, ordering, creation, grouping, and deletion map to operations.
- Path tool gestures map to one transaction with begin/preview/commit/cancel semantics.
- Toolbar tools map to tool-selection/view operations and the document mutations they produce.
- Menus, shortcuts, command palette, context menus, and panels dispatch through the same operation IDs.
- Undo/redo, import/export, save, page/state selection, and document metadata have documented operations.
- Workspace layout and application preferences are explicitly separated from document history.

No GUI mutation should directly edit a document field behind the operation/session authority. Avoid pixel-coordinate UI automation as a substitute for actual application operations.

### 5.3 Transport adapters

| Surface | Required behavior |
|---|---|
| GUI | Call the operation service directly; no second business-logic implementation |
| CLI | Expose the same IDs and typed arguments; support JSON output and predictable exit/error codes |
| Script host | Bind a safe, ergonomic JS API to the same operation service; preserve transactional queue/drain semantics |
| HTTP API | Versioned endpoints over the operation service, with OpenAPI generated or validated from the same schemas |
| SDK | Typed client generated from OpenAPI plus ergonomic helper methods; document authentication and errors |
| MCP | Tools/resources over the same operation service; tool input schemas derive from operation schemas |
| WebOS/browser bridge | Typed host messages into the same operations; no in-browser TCP listener |

The integration contract already in \`docs/standards/APP-INTEGRATION-CONTRACT.md\` describes this model and should be treated as the policy foundation.

### 5.4 MCP design

Expose capabilities at a useful level of abstraction rather than a single opaque command string. A generic \`apply_operation\` tool is useful for advanced agents, but it should coexist with discoverable focused tools where they materially improve use.

Recommended tool groups:

- \`document\`: inspect, create, duplicate, save, import, export, metadata.
- \`selection\`: inspect/select/clear/invert and resolve stable object IDs.
- \`objects\`: create, duplicate, delete, transform, group, reorder, style.
- \`paths\`: path geometry, nodes, handles, segment editing, boolean operations.
- \`layers\`: inspect, create, rename, reorder, visibility, locking.
- \`text\`: create/edit text, spans/runs, font and layout attributes, text-on-path.
- \`styles\`: fills, gradients, patterns, strokes, swatches, reusable styles.
- \`effects\`: apply/configure/remove live effects and SVG filter graphs.
- \`svg\`: import/export, inspect fidelity report, sanitize, validate, optimize.
- \`view/workspace\`: zoom, guides, grid, snapping, tool and panel state where useful.
- \`history\`: undo, redo, journal inspection, checkpoints.
- \`scripts\`: run approved scripts, inspect capabilities, dry-run, logs, cancellation.
- \`ai\`: propose vector operations, vectorize an image, explain/edit selected geometry.
- \`jobs\`: progress, results, cancellation for long-running import/export/AI tasks.

Provide structured resources for the current document, selection, layer tree, operation catalog, and active job. Resource reads must honor the requested URI and authorization; do not return the same summary regardless of URI.

MCP protocol handling must use typed JSON-RPC parsing, correct request/notification semantics, schema validation, bounded payloads, and typed error/result envelopes. A tool must never claim an operation succeeded until the session/engine confirms the commit.

### 5.5 HTTP API and SDK

At minimum, the versioned API should cover:

- operation/capability discovery, including each operation's input schema;
- document list/open/create/read/close as appropriate to the chosen session model;
- document/page/layer/object/selection/path/text/style/effect queries;
- operation execution with typed arguments and stable resource IDs;
- import/export and SVG validation as job-capable operations;
- job status/progress/cancellation;
- script execution with explicit grants and limits;
- AI proposal requests using the configured provider.

Prefer a stable resource API and an operation endpoint over endpoints that mirror individual widgets. A schema-backed endpoint such as \`POST /v1/documents/{documentId}/operations/{operationId}\` is reasonable for general operations, with focused resource endpoints for common reads.

Long-running work should return a job identity and expose progress/cancellation. Use idempotency keys for retryable mutations that could otherwise duplicate work. OpenAPI should describe real server behavior, auth, schemas, errors, pagination, limits, and operation safety metadata. Generate SDKs from this contract rather than hand-maintaining divergent interfaces.

### 5.6 Script API

Build on \`crates/scripting\` and Boa. The script API should offer a stable, ergonomic host vocabulary that maps to operation IDs, for example:

- \`fc.document\`, \`fc.selection\`, \`fc.objects\`, \`fc.paths\`, \`fc.layers\`, \`fc.text\`, \`fc.styles\`, \`fc.effects\`, \`fc.svg\`;
- stable object handles/IDs rather than relying on stale array indices;
- structured query results;
- queued typed mutations, one atomic commit by default;
- explicit \`dryRun\`, \`beginTransaction\`, \`commit\`, \`rollback\` only where the session semantics are well-defined;
- bounded script execution, cancellation, approved virtual filesystem roots, and capability grants;
- structured logs/results, including changed IDs, warnings, and history label.

Avoid unrestricted native filesystem access, shell execution, network access, dynamic module import, or unbounded evaluation from an MCP client.

## 6. SVG editing feature roadmap

This section is a feature target, not a claim that every item must ship in one release. Each feature needs an operation ID, typed schema, GUI affordance, automation test, SVG round-trip status, and documented format capability.

### Phase SVG-0 — Inventory and correctness baseline

- Enumerate every existing SVG GUI action and every current SVG codec capability.
- Map existing root engine path/object commands to the current GUI menu, inspector, and tools.
- Reconfirm which tree is the active release authority for each target.
- Establish an SVG fixture corpus covering real-world SVG features, including malformed and hostile inputs.
- Add import/export reports that identify preserved, approximated, flattened, and dropped content.
- Ensure unknown/unsupported XML nodes and definitions survive load/save where safe.
- Ensure a failed import or export leaves the current document/session untouched.

### Phase SVG-1 — SVG document fidelity

Prioritize data preservation before adding more editing controls.

- Preserve \`viewBox\`, units, width/height, namespaces, metadata, IDs, classes, inline styles, and stylesheet references subject to a safe policy.
- Preserve affine transforms rather than baking every transform into geometry when an editable transform model can retain them.
- Preserve element hierarchy and groups.
- Preserve editable text, font attributes, text spans/runs, anchor, baseline, and text layout; retain a glyph-outline fallback when the font is unavailable.
- Preserve full stroke semantics: width, line cap, line join, miter limit, dash array/offset, vector effect where supported.
- Preserve gradient definitions, coordinate units, transforms, spread method, and references.
- Add defs/use/symbol reference graphs and safe reference resolution.
- Add clipPath and mask data model and renderer support.
- Add markers and marker references.
- Add complete pattern data, including vector patterns and pattern transforms.
- Model SVG filter primitive chains or retain unsupported filter definitions losslessly.
- Preserve embedded images and external references according to a strict asset policy.
- Export with a machine-readable fidelity report and no silent drops.

### Phase SVG-2 — Professional path and node editing

- Select/multi-select path nodes and segments.
- Move nodes; move one or both Bézier handles; independently or symmetrically link handles.
- Convert nodes between corner, smooth, and symmetric modes.
- Insert/delete nodes and split/join path segments.
- Open/close subpaths; reverse path direction; reset path orientation.
- Edit line, quadratic, cubic, and arc segments without unnecessary lossy conversion.
- Numeric node/handle inspector with world/local coordinate modes.
- Pen tool with click, drag, continue, close, and curve preview.
- Live path redraw, reshape, simplify, smooth, and precision controls.
- Keep path editing undo as a single gesture transaction, not one undo record per pointer frame.

### Phase SVG-3 — Geometry and transforms

- Boolean union, subtract/punch, intersect, crop, split, join, weld, break apart.
- Offset/inset path, expand stroke, simplify with tolerance, and shape/path conversion.
- Full affine transform: translation, rotation, nonuniform scale, skew, reflection, transform origin, matrix editing.
- Bounding box, alignment, distribution, snapping, smart guides, and coordinate inspection.
- Robust handling of self-intersection, degenerate geometry, compound contours, and fill rules.
- Preserve source primitives/parametric shape metadata when edits remain representable; explicitly convert to paths when they do not.

### Phase SVG-4 — Paint, styles, text, structure, and effects

- Solid, linear/radial gradient, pattern, and no-fill paint models.
- Gradient stop editing, stop offsets, stop color/opacity, gradient handles, transforms, and presets.
- Stroke styling including dashes, caps, joins, width, alignment where supported, and markers.
- Layer/group/object tree with stable IDs, visibility, lock, rename, reorder, and nested editing.
- Reusable symbols, defs/use, instance overrides, and reference-aware editing.
- Editable text properties, spans/runs, font family/style/weight, letter spacing, text anchor, text-on-path.
- Clip and mask authoring/editing.
- SVG filter graph editor with a safe subset of primitives: blur, offset, blend, color matrix, composite, flood, morphology, merge, and related effects.
- Live effect and native FireCraft filter mapping with explicit loss/replacement reports.

### Phase SVG-5 — AI-assisted vector work

- Vectorize raster image to new SVG layers or objects.
- Trace selected raster regions and preserve scale/placement.
- Generate icon/illustration variants from a user-selected style and bounded canvas.
- Simplify/clean paths, reduce nodes, smooth curves, and repair disconnected contours.
- Restyle selected vectors using existing palette/styles.
- Explain document structure and propose targeted edits.
- Return structured edits against stable IDs wherever possible; use SVG fragments for insert/import tasks.

AI-generated content must remain a candidate until validated and accepted. Default behavior should show a preview and a structured diff. Policy-controlled auto-apply can be considered later for low-risk, explicitly authorized operations.

## 7. AI provider integration — no bundled model

### 7.1 Request path

1. User selects a provider/base URL/model from the existing Intelligence settings.
2. FireCraft checks provider capabilities (text, image input, JSON/structured output, streaming, context constraints).
3. FireCraft gathers only the requested context: image pixels, selected objects, SVG subset, selection bounds, relevant styles, and explicit user instruction.
4. The request goes to the configured endpoint using the provider adapter. Secrets stay in the credential store and are not placed into prompts/logs.
5. The response is parsed as a typed operation proposal or SVG candidate.
6. FireCraft validates every referenced object ID and operation schema.
7. Candidate SVG is parsed with the hardened importer, sanitized, and checked against resource/complexity limits.
8. UI presents a before/after preview and a list of operations, targets, and warnings.
9. User accepts or a configured policy permits auto-apply.
10. Accepted mutations go through the canonical registry/session in one undoable transaction and enter the document journal.

### 7.2 Model output contract

Prefer a constrained response shape conceptually similar to:

- task and model/provider metadata;
- proposed operation list;
- stable target object IDs;
- typed parameters for each operation;
- optional SVG fragment for newly generated vector content;
- assumptions, warnings, and confidence annotations;
- optional rendered preview/reference image.

Do not trust a model to return valid object IDs, valid paths, safe XML, permitted file paths, or authorized commands. The host validates all of them.

### 7.3 Unlimited-SVG-derived input handling

Adopt the useful image preparation lessons as a reusable adapter:

- EXIF orientation normalization;
- alpha compositing using an explicit background choice;
- color-space/mode normalization;
- aspect-preserving resize/pad with user-configurable target dimensions;
- clear accounting of any rasterization or resolution loss;
- streaming response assembly with maximum output size and cancellation.

Do not hard-code 2048×2048 for all providers. The preprocessing resolution must be derived from provider capability and task settings. Preserve the original source image and document coordinates.

## 8. SVG safety and document integrity

SVG is active XML content, not an inert bitmap. Sanitization must happen before preview, import, or document insertion.

Minimum policy:

- Reject XML entities/DOCTYPE and unsafe parser features.
- Disallow \`script\`, event-handler attributes (\`onload\`, \`onclick\`, etc.), executable URL schemes, and embedded arbitrary HTML by default.
- Disallow \`foreignObject\` by default; permit only through an explicit, separately reviewed capability if ever needed.
- Restrict external URLs, CSS imports, external fonts, linked images, and recursive \`use\` references. Prefer embedded, bounded, approved assets.
- Enforce limits on bytes, XML depth, element count, path command count, defs/reference depth, filter primitive count, image dimensions, embedded data size, and total document memory.
- Detect cyclic or excessively deep references.
- Keep import work cancellable and bounded.
- Never evaluate SVG scripts or CSS as host code.
- Preserve unknown data only as inert opaque content; re-check it before any export or render that could activate it.
- Validate model output the same way as user-supplied SVG. AI origin does not reduce the threat.
- Run parser/serializer/import/export and operation fuzzers in CI.

SVG-Edit's whitelist sanitizer is a useful reference for thinking in terms of allowed elements/attributes, but FireCraft needs a policy suited to its own resource model and supported renderer. Do not copy a whitelist blindly.

## 9. Security requirements for API, MCP, and scripts

The existing integration contract already establishes the intended posture: local network integrations are optional, off by default, loopback-only, and remote deployments use standard TLS and OAuth/OIDC controls.

Before enabling document mutation over HTTP or exposing broad MCP tools:

- use a cryptographically secure random token generator and revocable per-client credentials;
- propagate token rotation/revocation to a running server immediately;
- validate Host and Origin, prevent DNS rebinding, and configure strict CORS;
- use a maintained HTTP implementation with complete request framing and bounded headers/body/timeouts;
- validate JSON and operation schemas; reject unknown or malformed parameters;
- use resource-level permissions and operation scopes, not a single all-powerful token;
- distinguish safe reads from mutations, destructive edits, external I/O, script execution, and network access;
- support user confirmation or pre-approved policy for destructive/high-impact operations;
- sandbox filesystem access to approved roots and defend against traversal and symlink escapes;
- add rate, concurrency, file-size, execution-time, and memory quotas;
- attach request IDs and audit outcomes while excluding secrets and unnecessary user content;
- implement idempotency for repeatable API mutation requests;
- return actual webhook delivery status only when delivery has taken place;
- test disabled-by-default, revocation, malformed requests, host/origin rejection, and permission boundaries.

MCP stdio is the preferred default for desktop agent integrations; it should not require enabling a network listener. Stdio is not itself a sandbox: operation authorization and filesystem restrictions still apply.

## 10. Phased implementation and atomic work packages

The assigned agent should not begin by implementing a large SVG feature bundle. Complete the architecture and capability inventory first, then work in small independently reviewable tasks.

| Work package | Deliverable | Exit condition |
|---|---|---|
| SVG-A0 — Baseline revalidation | Current release-source map, active editor tree, document/session/command authority decision, SVG feature inventory | Exact current SHA and target platform paths verified; no duplicated authority introduced |
| SVG-A1 — Operation catalog | Typed operation metadata, input/output schemas, scope/risk/precondition fields, GUI-to-operation mapping | Every existing SVG-related GUI action is mapped or explicitly marked presentation-only/missing |
| SVG-A2 — Transport parity | CLI/HTTP/MCP discovery and invocation generated from the same operation metadata | Same operation ID/schema/validation/result across all surfaces |
| SVG-A3 — SVG round-trip harness | Fixture corpus, fidelity report schema, importer/exporter round-trip tests, sanitizer tests | No silent drops; every limitation is reported or preserved |
| SVG-A4 — SVG model gap closure | Selected document-model and codec changes for transforms, text, strokes, defs/use, clip/mask, markers/pattern/filter | Versioned, tested model changes with migration/preservation behavior |
| SVG-A5 — Path authoring | Node/handle/subpath operations and gesture transactions | Stable IDs, deterministic undo/redo, native/WASM tests |
| SVG-A6 — GUI parity | Menus, tools, panels, inspector and command palette dispatch through operation service | GUI and automation execute identical operations and outcomes |
| SVG-A7 — Script host | Boa bindings for the operation catalog, safe file grants, dry-run/transaction/logs/cancellation | Script command parity and rollback/limit tests |
| SVG-A8 — AI vector adapter | Configured provider integration, image input, structured proposals, SVG candidate validation, preview | No bundled model; no unvalidated model output is committed |
| SVG-A9 — Hardening and release gates | Auth, rate/resource limits, fuzzing, cross-surface tests, docs, capability matrix | All enabled surfaces pass the same operation and security acceptance suite |

### Atomic task expectations

Each package should be decomposed into narrow tasks with:

- exact source files and responsibilities;
- stable operation IDs and payload schemas;
- preconditions and failure behavior;
- one focused regression test per behavior;
- cross-surface conformance tests where applicable;
- explicit migration and compatibility notes;
- no unrelated formatting or UI redesign;
- a small commit with a conventional message.

Do not mark unsupported format features as implemented based on a menu item, enum variant, or model response alone.

## 11. Required verification

### Operation parity

- Every document-mutating GUI control maps to a registered operation.
- The API and MCP operation catalogs expose the same operation identifiers and schemas as the GUI/CLI registry.
- Every operation has a valid schema, precondition tests, a stable typed result, and error mapping.
- A GUI-triggered operation and an MCP/CLI-triggered operation produce equivalent document state and journal/history outcomes.
- No document mutation bypasses the canonical session/transaction authority.
- UI-only workspace/view operations are explicitly classified and do not contaminate document undo history.

### SVG quality

- Round-trip tests: import → edit → export → re-import.
- Compare vector structure and rendered output; record expected normalization and any documented losses.
- Test gradients, patterns, text, strokes, transforms, groups, symbols, clipping, masks, markers, filter graphs, embedded images, and unknown nodes.
- Verify that unsupported constructs remain preserved or generate an explicit report and safe refusal.
- Use golden render comparisons for representative features, with deterministic rendering setup.
- Fuzz parser, sanitizer, operation payloads, and serializer with hostile/malformed inputs.
- Confirm both native and WASM targets build and behave consistently.

### AI

- Test endpoint normalization, authentication, model discovery, image payloads, streaming, cancellation, structured output, provider refusals, malformed output, and oversized output.
- Test invalid object IDs, forbidden operations, malicious SVG, external references, and unsafe file access in model proposals.
- Ensure preview/cancel leaves document and history unchanged.
- Ensure accept applies one transaction with a single sensible undo step.

### API/MCP/scripts

- Protocol parsing tests for duplicate keys, escaped strings, null IDs, notifications, malformed JSON, oversized frames, and unknown tools/operations.
- OpenAPI schema validation against actual handlers.
- MCP tool schemas generated from the same operation definitions.
- Script rollback on throw, budget exhaustion, cancellation, and command failure.
- File sandbox tests for traversal, symlinks, disallowed roots, and nonexistent paths.
- Revocation/rotation tests against a live server, not only a pure router function.
- Native and WASM conformance where the surface is supported.

## 12. Agent handoff instructions

**Branch:** \`feat/advanced-svg-editing-automation\`  
**Baseline SHA:** \`532a98ef8a815b3a09e8c281ad563633ee84f303\`

### Before changing code

1. Read \`AGENTS.md\`, \`docs/standards/APP-INTEGRATION-CONTRACT.md\`, ADR-0134, ADR-0135, ADR-0011, ADR-0013, and this plan.
2. Read the current two-tree audit/consolidation plan and verify their status against this exact baseline.
3. Trace the actual release workflow source for Linux, Windows, macOS, GitHub Pages, and Cloudflare Pages. Record the exact manifest and binary used for each.
4. Build an authoritative operation map across \`crates/engine\`, \`crates/app\`, \`crates/app-cli\`, and standalone \`app/\`. Do not combine similarly named operations until their semantics and document targets are proven equivalent.
5. Audit every SVG-related GUI entry point: menus, context menus, tools, properties panels, layers, text, filters/effects, import/export, command palette, shortcuts, and preferences.
6. Audit the current engine SVG fixture tests and identify which fidelity gaps are already partially addressed by current main.
7. Present the source-backed operation map, risk list, and proposed atomic task breakdown before any cross-tree migration or destructive change.

### Implementation constraints

- Preserve the existing canonical-model/session/command decisions.
- Do not create a second SVG canvas or another command registry.
- Do not wholesale embed SVG-Edit.
- Do not bundle Unlimited-SVG model weights or inference runtime.
- Do not put AI credentials in logs, generated SVG, or command history.
- Do not let model output bypass validation, authorization, preview policy, or session history.
- Do not claim SVG support when import/export is lossy without a report.
- Do not modify release workflows or retire either editor tree without passing the existing consolidation gates.
- Keep work isolated to this branch/worktree. Do not merge or publish a release.

### Local worktree setup

The remote branch is based on the exact baseline recorded above. From the existing FireCraft clone:

\`\`\`bash
git fetch origin feat/advanced-svg-editing-automation
git worktree add --track -b feat/advanced-svg-editing-automation ../FireCraft-svg-automation origin/feat/advanced-svg-editing-automation
cd ../FireCraft-svg-automation
\`\`\`

PowerShell uses the same Git commands; the final path may be written as \`..\\FireCraft-svg-automation\`.

If the branch is already present locally, use:

\`\`\`bash
git worktree add ../FireCraft-svg-automation feat/advanced-svg-editing-automation
\`\`\`

Do not reuse the same branch in two worktrees simultaneously. Keep the original checkout on its existing branch.

### Suggested first commits

1. \`docs(audit): map SVG GUI operations and automation parity\`
2. \`docs(plan): define canonical SVG operation schemas and transport mapping\`
3. \`test(svg): add import export fidelity fixtures and reports\`

The first implementation commit should not begin until SVG-A0 and SVG-A1 establish the target code path and registry authority.

## 13. Definition of done

The program is complete when:

- FireCraft has one canonical document operation/session authority for the shipped editor.
- Every meaningful GUI document edit can be invoked with the same validated operation through CLI, script, HTTP API, and MCP.
- The API, SDK, CLI, and MCP describe the same operation catalog and schemas.
- SVG import/export preserves supported SVG semantics and reports/retains unsupported content without silent data loss.
- Professional path/node editing, transforms, paint, text, structure, and effects are available in the GUI and through the same automation contract.
- AI vectorization/editing calls only the user's configured endpoint and produces validated, previewable, undoable operations.
- Security, cancellation, idempotency, sandboxing, fuzz, round-trip, golden, native, and WASM gates pass.
- Documentation and capability matrices reflect tested behavior, not planned behavior.

**Final recommendation:** treat this as an editor-platform architecture program with SVG as its first deep vertical slice. Unlimited-SVG supplies the AI generation pattern; SVG-Edit supplies a mature SVG editor feature/API reference; FireCraft's own typed document, command, session, and scripting architecture must remain the authority.
