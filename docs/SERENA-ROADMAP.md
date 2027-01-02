# RuReseruas Serena v0.8 — Anhilator Edition

<div align="center">
<img src="../assets/branding/rureseruas-serena.webp" alt="Serena app icon" width="180"/>

**Built for execution. Engineered for autonomy.**

**Target launch: Monday, 4 January 2027 (WIB).**

</div>

> **Status: planned patch notes / pre-development roadmap.** All unchecked items are proposed work, not shipped functionality. Launch is a target contingent on passing release gates; do not publish a broken or unverified APK to meet the date.

## Product direction

- **RuReseruas Classic** stays available with its original identity, download links, and low-resource-oriented workflow.
- **RuReseruas Serena** is a separately branded Android edition oriented toward high development throughput, not low-end phones as its primary target. Preserve Classic projects and APKs; evaluate a distinct Android application ID, independent signing and migration/side-by-side installation before shipping.
- Branding: the supplied pink eye artwork is the Serena application identity. The supplied red/black emblem is reserved for DiaboloGenesis MCP. Do not overwrite Classic icon assets.
- Keep native Rust/editor foundations where working; do not blindly rebuild tested tools. Audit the v0.7 preview branch first.
- Success means faster **correct, verified work**, not merely higher FPS or CPU use.

## Development checkpoint — DiaboloGenesis Worker

Independent Worker v0.1.0 is deployed on the [production Worker](https://diabologenesis.egaaajekiiz.workers.dev/health) from the Serena development branch; see [worker implementation and deployment](../diabologenesis/README.md). Local protocol and real workerd tests pass. Device enrollment credentials are separate from AI client bearer/OAuth credentials; session identity, bounded requests, reconnect and native approval frames are implemented. Android source defaults to the verified official Worker, allows an owner-configured HTTPS origin and persistent local-only mode without falling back to the Classic public relay. Beta 1 (`v0.8.0-beta.1`) builds use a separate package `id.rureseruas.serena`, supplied Serena artwork, and an audit gate. The three high-severity npm warnings were traced to `ws` and resolved by pinning the fixed 8.23.4 release.

These are **preview implementation results** with a live Worker, not a public-scale service: physical Android and actual external-client tests, full compatibility/permission audit, account-wide rate limits, side-by-side installation and APK verification remain release gates. Do not mark the full Core + Relay milestone complete yet.

## Planned patch notes

### 01 — NEW: Anhilator Architecture
- [ ] Dependency-aware scheduler, bounded parallel tasks, priorities, backpressure and safe serialized writes where required.
- [ ] Persistent workflow, idempotent retries, recovery and headless processing.
- [ ] Batch operations with clear results, cancellations and checkpoint/rollback; profile throughput, memory, latency and completed-task correctness.
- [ ] Maintain Android thermal and OS protections; avoid unsupported overclocking or forced root.

### 02 — NEW: DiaboloGenesis MCP

<img src="../assets/branding/diabologenesis.webp" alt="DiaboloGenesis MCP logo" width="150"/>

- [ ] Independent native MCP server and separately operated authenticated HTTPS relay, with a local connection option and compatibility layer for existing RuStudio tools.
- [ ] Core, Relay, Router, Vision, Memory, Queue, Recovery, Guard, Doctor and Bridge modules.
- [ ] Discover available tools and their schemas, versions, editor/module, permission and operational status; expose a capability report to the AI.
- [ ] Granular module and read/write permissions; use authenticated transport/session identities, not agent-supplied identity. Keep secrets out of logs; use secure session renewal and access revocation.
- [ ] Structured errors, MCP Doctor, trace IDs, diagnostics, reconnect and health checks; support standard client initialization and session refresh.
- [ ] Batch execution, bounded queue, event notifications where supported, cancellation and progress. Keep destructive/publishing/irreversible actions subject to owner approval.
- [ ] Route cross-editor actions through one MCP endpoint; keep approved operations available without requiring decorative UI windows.
- [ ] Audit client compatibility and relay availability. No model/provider scheduling is implied by MCP alone; autonomy requires active compatible clients or an explicitly integrated runtime.

### 03 — NEW: Diablo Mode
- [ ] Preserve Potato, Balanced, Overdrive and Phantom; add Diablo as the highest internal application performance profile.
- [ ] Flexible FPS/render limits, worker-priority tuning, reduced unused module work and queue optimization.
- [ ] Thermal, memory and battery pressure protections remain active. No claims of CPU/GPU overclocking without device-supported mechanisms.
- [ ] Benchmark against Balanced with real tasks, not just FPS.

### 04 — REWORK: Diabolo Vision 2.0
- [ ] Floating 3D agent heads with two visible animated eyes, role/name, distinct role colors and action state.
- [ ] Direction and optional field-of-view visualization must follow the true per-agent camera, not the owner's camera.
- [ ] Independent camera position, rotation, look-at, orbit, raycast, object tracking and visual inspection; planned tools: vision_move, vision_rotate, vision_look_at, vision_raycast, vision_capture, vision_orbit and vision_inspect.
- [ ] Capture each agent's real POV; avoid moving the user's camera or another agent's.
- [ ] Support on-demand captures in AI Only/headless modes; implement and validate offscreen capture where needed. Existing Android Studio GPU screenshots need a visible graphics surface; do not advertise full offscreen support until verified.
- [ ] Preserve an observable preview for owner and AI without tying core execution to the view.

### 05 — REWORK: RuOrganize 2.0
- [ ] Manual, Autonomous and Collective agent modes; two-agent Director/Worker workflow and optional specialist roles.
- [ ] Plan → Execute → Observe → Test → Repair → Verify → Save. Assign tasks according to dependencies, availability and scoped permissions.
- [ ] Shared messages, project memory, explicit work status, persistent task queue, checkpoints and conflict locks.
- [ ] Reconnect/resume with leases, ownership reconciliation and bounded retry; pause/stop, global emergency cancellation, and owner review on failures.
- [ ] QA handoff and peer evaluation of artifacts; no hidden reasoning exposure. External agents must actively handle messages and poll or support event-driven execution.

### 06 — NEW: Serena Brain
- [ ] Persist project index, preferences, conventions, decisions, error/solution history, task state, and artifact references.
- [ ] Shared searchable knowledge, scoped per project and agent permissions, with stale-entry detection and update controls.
- [ ] Adaptive learning from recorded project experience, not training a local foundation model.
- [ ] User-visible memory management and export/delete controls; never persist credentials as general project memory.

### 07 — REWORK: RuMeshier 2.0
- [ ] Fix reported MCP accessibility failures before adding complexity: reproduce on phone, verify tool registration and permissions, relay identity, discovery cache and each action's result.
- [ ] Split read-only inspect/snapshot from write operations; retain appropriate write confirmations and validate all geometry.
- [ ] Visual Mode plus **Full Headless Mode**: model without a live editor viewport, including when owner uses RuStudio. Core modeling must not depend on desktop rendering.
- [ ] Primitive creation, vertex/edge/face editing, extrude, bevel, subdivide, Boolean, transforms, materials/colors and geometry validation; scope each to reliable mobile-compatible implementations.
- [ ] Independent agent cameras, on-demand wireframe preview, then offscreen solid/material previews when validated.
- [ ] Multiple model assets, persistence, autosave, import/export and direct RuStudio transfer via Bridge; bounded geometry/memory and safe failure behavior.
- [ ] Validate end-to-end create → modify → inspect → save → export/import while desktop and RuMeshier view are closed/minimized, including Android background constraints.

### 08 — REWORK: RuStudio
- [ ] Inventory supported Explorer, Properties, scripting, animation, simulation, terrain, asset import and editor actions; preserve working inherited tools.
- [ ] Batch edits, undo/redo transactions, autosave, crash recovery and explicit project state.
- [ ] Independent cameras, AI Only mode, on-demand screenshots and offscreen capture where verified.
- [ ] Automated Run/Playtest with logs, assertions, controlled repair loops and a verification report; no publishing without permission.

### 09 — REWORK: Serena Interface
- [ ] Use the provided pink eye asset for Serena's branding and app icon; keep red/black DiaboloGenesis artwork separate.
- [ ] Sakura ASCII boot with falling leaves/petals, R-to-S transition, Serena theme, refined transitions and consolidated settings.
- [ ] Genesis Ghost Notch with agent activity and compact/retractable layout; animation intensity and reduced-motion options.

### 10 — Stability and optimization
- [ ] Audit v0.7 branch, its CI, existing editor tool behavior and reported failures before integrating.
- [ ] Android lifecycle, session persistence, resource caps, crash handling, performance telemetry and graceful degradation under OS memory/thermal pressure.
- [ ] Compatibility, integration and regression tests across ARMv7/ARM64, with real-device verification; universal APK target.
- [ ] Check package identifiers and upgrade behavior separately for Classic and Serena; preserve original releases.

### 11 — NEW: Serena Desktop 2.0
- [ ] Original desktop visual design inspired by modern desktop conventions: centered dock/taskbar, start-style launcher, quick settings, notification panel, wallpaper and clear running-module indicators.
- [ ] Move, resize, minimize, maximize and close internal windows; snap/multitasking layout with graceful fallback on small screens.
- [ ] Landscape workspace with independent scaling for desktop, RuStudio, RuMeshier, taskbar, font and notch; test smaller/larger scale with touch and accessibility.
- [ ] Window opacity setting, saved preferences, accessible reset UI scale and safe fallback if settings make controls difficult to reach.
- [ ] Headless tasks continue when window is closed/minimized only within permissions and Android execution limits.

## MCP comparison

See the [README's side-by-side comparison](../README.md#mcp-rustudio-vs-diabologenesis). Our baseline is the inherited RuStudio implementation in Classic; DiaboloGenesis capabilities above are proposed, not already deployed. Preserve standard protocol interoperability.

## Implementation sequence and release gates

| Priority | Milestone | Exit criteria |
| :--- | :--- | :--- |
| P0 | Genesis audit & product separation | Existing branch/tool behavior understood; Classic assets and downloads intact; distinct Serena package strategy decided |
| P0 | DiaboloGenesis Core + Relay | Standard MCP initialization, discovery, authenticated session identity, permission and reconnect tests pass |
| P0 | RuMeshier access & headless | Reproduce/fix reported issue; complete create/inspect/import flow without live viewport; read-only operations properly scoped |
| P0 | Vision + Studio | Two independent agent cameras capture distinct correct POVs; Run/Playtest and safe edits verified |
| P1 | RuOrganize + Brain | Task persistence, conflict prevention, cancellation and two-agent end-to-end workflow pass |
| P1 | Desktop & branding | Serena icon, distinct identity, window controls and scalable UI work on devices |
| P1 | Diablo & stability | Measured throughput compared with baseline; memory/thermal protection verified; no regressions in core workflow |
| Release | Packaging and QA | ARM32, ARM64 and Universal builds signed and validated, install/coexistence checked, real-device smoke tests completed, release notes report actual shipped features |

The 4 January date is the public launch target, not a guarantee. Defer unfinished features or reschedule if essential tests fail. Do not label planned features as shipped. Publish only verified packages.

---

**Phantom was built for efficiency. Genesis united multiple minds. Serena was built to accomplish more.**

*RuReseruas Serena — powered by DiaboloGenesis.*
