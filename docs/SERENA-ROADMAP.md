# RuReseruas Serena v0.8 — Anhilator Edition

<div align="center">
<img src="../assets/branding/rureseruas-serena.webp" alt="Serena app icon" width="180"/>

**Built for execution. Engineered for autonomy.**

**Beta 2 target launch: Tuesday, 5 January 2027 · 9:00–11:00 PM WIB (21.00–23.00, UTC+7).**

</div>

> **Status: planned patch notes / pre-development roadmap.** All unchecked items are proposed work, not shipped functionality. Launch is a target contingent on passing release gates; do not publish a broken or unverified APK to meet the date.

## Product direction

- **RuReseruas Classic** stays available with its original identity, download links, and low-resource-oriented workflow.
- **RuReseruas Serena** is a separately branded Android edition oriented toward high development throughput, not low-end phones as its primary target. Preserve Classic projects and APKs; evaluate a distinct Android application ID, independent signing and migration/side-by-side installation before shipping.
- Branding: the supplied pink eye artwork is the Serena application identity. The supplied red/black emblem is reserved for DiaboloGenesis MCP. Do not overwrite Classic icon assets.
- Keep native Rust/editor foundations where working; do not blindly rebuild tested tools. Audit the v0.7 preview branch first.
- Success means faster **correct, verified work**, not merely higher FPS or CPU use.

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

### 03A — NEW: Serena Frame Engine (SFE) — Beta 2 experimental target

- [ ] Show SFE settings only while **Diablo Mode** is enabled; default to **Off** (native rendering). Disable SFE when leaving Diablo Mode. Persist the user's selection, but revalidate GPU capabilities before activation.
- [ ] Replace the earlier Lite/Performance/Anhilator menu with **Off, Instant, Default, Minimum, Maximum and Breakers** presets. Select the OpenGL ES or Vulkan implementation automatically for the active renderer and supported GPU capabilities; keep backend-specific quality paths internal. Off is the initial setting; Default is a named preset, not automatic activation. Unsupported presets must be disabled or explicitly fall back to a lower supported target with an honest effective-mode indicator.

| SFE preset | Presentation target | Strategy |
| :--- | :--- | :--- |
| Off | 1× native | No interpolation |
| Instant | Up to 2× | Prioritize responsiveness; low-latency motion-aware prediction/reprojection where validated, bypass when latency or image quality worsens |
| Default | 2× | Balanced motion-aware interpolation and frame pacing |
| Minimum | Up to 2× | Lightweight shader, reduced-resolution motion estimation and bounded memory for compatible low-end GPUs (OpenGL ES 3.0+ target) |
| Maximum | Up to 3× | Two distinct synthesized temporal samples between native frames at 1/3 and 2/3 |
| Breakers | Up to 4× (experimental) | Three distinct synthesized temporal samples between native frames at 1/4, 1/2 and 3/4; capability-, quality-, refresh-rate- and GPU-budget-gated |

- [ ] Implement **Breakers 4×** as actual multi-sample temporal generation: for two consecutive native scene frames A and B, generate G25, G50 and G75 at 25%, 50% and 75% of the native interval, then pace real presentation in order A → G25 → G50 → G75 → B. Each generated image must be produced from valid motion/history information for its own temporal sample, not repeated midpoints, duplicated native frames, simple FPS-counter multiplication or fake display events. Reuse motion estimation and buffers when practical; handle the delay implied by interpolation. A 4× output target requires enough display refresh rate and GPU headroom; otherwise explicitly cap or fall back and report the effective rate. Do not promise Breakers on every GPU.
- [ ] Implement real temporal frame synthesis in both the existing **OpenGL ES and Vulkan** viewport rendering backends. Retain adjacent native scene frames in reusable GPU textures; synthesize and present the preset's distinct intermediate scene images at paced presentation timestamps. Start with a low-cost motion-aware reprojection/interpolation shader on OpenGL ES; use a Vulkan shader path with motion/depth inputs where available. Handle camera cuts, invalid history, occlusion and disocclusion; fall back rather than showing stale/corrupt imagery.
- [ ] Apply frame generation only to the 3D scene in RuStudio and RuMeshier where their renderer integration supports it. Composite UI, text, cursor and overlays independently at presentation time. Keep input handling, simulation, MCP and AI execution independent of synthetic frame count.
- [ ] Use capability checks, bounded reusable framebuffers, optional lower-resolution motion estimation, frame pacing, and thermal/memory/GPU-budget safeguards. Reset history on resize, pause/resume, renderer changes and scene cuts. Automatically bypass on invalid history or sustained GPU pressure; avoid promising higher FPS on GPU-bound or low-refresh devices.
- [ ] Report **native rendered FPS**, **generated frames actually presented**, **total presented FPS**, frame time and fallback state separately, sourced from renderer/presentation events. Never multiply a displayed counter, count dropped frames as presented, or substitute repeated/duplicated frames for interpolation.

**Beta 2 SFE acceptance gates (required before claiming support):**

| Gate | Evidence required |
| :--- | :--- |
| OpenGL ES | Real Android OpenGL ES device (including a low-end/ARM32 device where supported); moving camera and moving geometry produce distinct intermediate frames from the actual GL render/present path. Verify Off, Minimum, other supported presets, unsupported-device fallback and UI clarity. |
| Vulkan | Real compatible Android Vulkan device; test the actual Vulkan render/present path, intermediate frames and motion/depth handling; verify Off vs each supported preset (including 3×/4× where capable) and fallback. |
| Visual correctness | Capture native A/B and presented synthetic midpoint with deterministic moving test geometry; demonstrate intermediate object position (not merely a repeated frame or an FPS counter change), with scene-cut/resize/camera-motion checks. Inspect captures and screen recording for ghosting, pacing and overlay artifacts. |
| Breakers 4× (per backend where claimed) | On a physical Android device with sufficient refresh rate, use deterministic moving geometry and capture A/B plus G25/G50/G75 from the real render/present pipeline. Verify the three intermediates have distinct expected object positions at 25%, 50%, 75% of the interval within a documented tolerance (not repeated or blended copies with no motion reconstruction). Verify frame IDs, presentation timestamps and actual display delivery: for N consecutive valid intervals, target 3N generated presentations; report delivered vs dropped frames and native/presented FPS separately. Demonstrate a sustained ~4:1 presented-to-native ratio when the mode is active and not capped, with corroborating high-refresh capture/presentation telemetry. Compare latency and image quality; when limited, show the actual effective multiplier instead. Do not call 4× verified without passing this gate; test OpenGL ES and Vulkan separately and expose Breakers only on verified combinations. |
| Performance and stability | Compare native/presented FPS, frame time, input latency, GPU workload, memory and temperature against Off on the same scene/device. Test sustained load, suspend/resume and safe fallback; no unacceptable core-workflow regression. |
| Release | Record renderer, device/GPU, Android version, ABI, mode, measured results and capture evidence. Pass both backend gates before advertising dual-backend SFE. If either backend is unverified or fails, mark it unsupported/experimental or defer the feature; never ship fake FPS. |

**Scope:** optional experimental viewport smoothness, not faster simulation or AI execution. 2×, 3× and 4× modes are presentation targets, not guaranteed FPS multipliers or simulation speed gains. SFE is not system-wide frame generation and does not require root.

### 04 — REWORK: Diabolo Vision 2.0
- [ ] Floating 3D agent heads with two visible animated eyes, role/name, distinct role colors and action state.
- [ ] Direction and optional field-of-view visualization must follow the true per-agent camera, not the owner's camera.
- [ ] Independent camera position, rotation, look-at, orbit, raycast, object tracking and visual inspection; planned tools: vision_move, vision_rotate, vision_look_at, vision_raycast, vision_capture, vision_orbit and vision_inspect.
- [ ] Capture each agent's real POV; avoid moving the user's camera or another agent's.
- [ ] Support on-demand captures in AI Only/headless modes; implement and validate offscreen capture where needed. Existing Android Studio GPU screenshots need a visible graphics surface; do not advertise full offscreen support until verified.
- [ ] Preserve an observable preview for owner and AI without tying core execution to the view.

### 04A — NEW: True Headless Vision — Beta 2 target

**Goal:** An authenticated AI agent can observe the current 3D project from its own independent camera even while RuReseruas is minimized, another Android app is in the foreground, or the internal RuStudio/RuMeshier viewport is closed. No dependence on the owner's camera, display surface or screen capture.

- [ ] Maintain independent camera position, orientation, projection and visibility state per authenticated agent ID and editor/scene, including reconnects. Bind each vision request to the authorized agent and project; never trust a caller-supplied identity to select another agent's camera.
- [ ] Implement a genuine offscreen scene renderer using the existing renderer resources: EGL pbuffer/surfaceless context plus framebuffer targets for OpenGL ES where supported, and offscreen images/render targets with synchronized readback for Vulkan. Audit device/driver support and isolate rendering from visible Android surfaces or swapchains. Recreate resources safely after graphics context loss.
- [ ] Render the current committed scene from the requesting agent's actual POV on demand; return a real image through MCP with camera ID, pose, scene revision, capture timestamp, resolution and renderer. Never return the owner's screenshot, a cached frame portrayed as fresh, a placeholder, or a description as proof of vision. Report explicit errors when a fresh render is unavailable.
- [ ] Keep camera motion, look-at, raycast, capture and inspect tools functional in background, with per-agent isolation, authorized project access and bounded concurrent requests; render after relevant scene/camera updates are applied.
- [ ] Support RuStudio and RuMeshier independently, including hidden/minimized editor windows and headless modeling where implemented. AI Only mode should not depend on desktop rendering.
- [ ] Use a user-started, appropriately declared Android foreground service where OS rules permit, with visible status, pause/stop and explicit user control. Respect Android background, battery, memory, thermal and process lifecycle limits. Persist safe state for resume/reconnect; no promise of continued local execution after force-stop, process termination, device reboot or OS restrictions.
- [ ] Render only on demand, with adaptive capture resolution, reusable buffers, paced requests and resource caps; turn off SFE presentation interpolation when no visible viewport is being presented. Do not capture other apps, private notifications, or the device screen.
- [ ] Verify compatible MCP clients actually receive and can use the agent-specific image; where a client cannot consume image responses, report the limitation explicitly. No claim of autonomous vision without an active compatible client/runtime.

**Beta 2 True Headless Vision acceptance gates (required before claiming support):**

| Gate | Evidence required |
| :--- | :--- |
| Real background lifecycle | On a physical Android device, connect an AI agent, press Home, open another app and leave RuReseruas offscreen. Issue camera move/look-at/capture remotely without bringing RuReseruas forward; confirm a new rendered image is received while it remains backgrounded. |
| Two independent POVs | Two authenticated agents look at different sides of a deterministic 3D test scene with distinct visible markers. Request both captures while backgrounded; verify distinct expected images and camera metadata. Moving one agent must not change the other agent's or owner's camera. |
| Fresh scene and camera | Modify a scene object while backgrounded, then capture the updated scene from each agent's camera; verify the expected change, new scene revision and timestamp. Reject stale/duplicate screenshots and synthetic placeholders as evidence. |
| Backend and editor matrix | Test OpenGL ES and Vulkan offscreen capture separately on supported physical Android devices, in RuStudio and RuMeshier. Record device/GPU/Android/ABI, editor, backend and actual image artifacts; mark untested combinations unsupported rather than claiming universal coverage. |
| Workflow + recovery | Demonstrate remote build/model → observe image → inspect/fix → recapture from each agent, while UI remains hidden; test reconnect, app foreground/background transitions and context loss. Verify authorization, stop control, bounded memory/temperature and graceful failure after OS process termination. |

Release as verified capability only for the backend/editor/device combinations that pass. If physical-device evidence is missing, defer the claim or clearly mark the feature experimental/unsupported.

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
| P0 · Beta 2 | True Headless Vision | Fresh independent agent-camera captures and remote observe/edit/recapture verified while another Android app is foregrounded; physical-device backend/editor matrix and safe recovery evidence required |
| P1 | RuOrganize + Brain | Task persistence, conflict prevention, cancellation and two-agent end-to-end workflow pass |
| P1 | Desktop & branding | Serena icon, distinct identity, window controls and scalable UI work on devices |
| P1 | Diablo & stability | Measured throughput compared with baseline; memory/thermal protection verified; no regressions in core workflow |
| P1 · Beta 2 | Serena Frame Engine | Actual generated-frame presentation verified independently on OpenGL ES and Vulkan with physical-device capture evidence, true FPS telemetry and safe fallback; see SFE acceptance gates above |
| Release | Packaging and QA | ARM32, ARM64 and Universal builds signed and validated, install/coexistence checked, real-device smoke tests completed, release notes report actual shipped features |

The 5 January, 9–11 PM WIB window is the Beta 2 launch target, not a guarantee. Defer unfinished features or reschedule if essential tests fail. Do not label planned features as shipped. Publish only verified packages.

---

**Phantom was built for efficiency. Genesis united multiple minds. Serena was built to accomplish more.**

*RuReseruas Serena — powered by DiaboloGenesis.*
