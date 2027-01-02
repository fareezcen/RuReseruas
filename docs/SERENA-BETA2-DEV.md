# Serena Beta 2 — development checkpoint 2

Isolated branch based on Beta 1.1. Classic, the production DiaboloGenesis relay and published releases remain unchanged.
Development APKs are named `0.8.0-beta.2-dev.2`, not the public Beta 2 launch.

## Development implementation

| Area | Scope in this commit |
|---|---|
| Anhilator / Diablo | Persisted Diablo profile, reduced idle viewport and decorative work, bounded 128-call FIFO and higher per-tick dispatch budget. Existing editor thread remains the sole document writer. |
| Serena Frame Engine | Off, Instant, Default, Minimum, Maximum and Breakers settings; experimental actual GPU temporal sampling using retained adjacent native scene textures, block motion search, confidence fallback and distinct temporal phases. Uses WGPU render passes compatible in principle with GLES/Vulkan. 3D only; no simulation-speed or counter multiplication. |
| True Headless Vision | New `vision_capture` uses an independent camera, fixed offscreen monitor target, fresh scene synchronization, GPU readback with a bounded wait and PNG + pose/document/revision metadata. No owner-screen fallback. Rate-limited and edit mode only. |
| Diabolo Vision 2.0 | Visible eyes and direction indicators projected from each agent camera. Bounded camera cache retains poses through transient reconnects. |
| RuOrganize | Existing verified sequential workflow plus dependency-linked Director tasks, persistent checkpoint with interrupted-workflow block on recover, owner controls and no automatic replay of ambiguous writes. |
| Serena Brain | Project-scoped searchable shared notes with explicit read/write permission, owner deletion and JSON export. Local app-private file checkpoints for saved local/cloud projects. Unsaved projects remain in memory until saved. Never store credentials. |
| RuMeshier | Solid CPU-rendered agent POV, private persisted mesh and named asset slots, cube/pyramid, explicit geometry, transforms, triangle extrusion, subdivide, inspect/import; read-only MCP tool separated. |
| Desktop / branding | Sakura ASCII boot with falling petals, R/S transition, adjustable window opacity/text scale, snap left/right, minimize/maximize. |
| DiaboloGenesis / Studio | Existing authenticated relay preserved; new `serena_doctor`, tool discovery and permissions; offscreen GPU path and queue. |

## SFE testing and safeguards

The preset selector is visible only in Diablo mode and defaults to Off. Minimum uses
a 480×270-or-smaller scene target; other active modes cap at 640×480. UI stays native
resolution. Upper presets fall back on insufficient refresh information or low-RAM
devices. Thermal pressure, invalid/expired history, camera cuts, resize, project
change, background viewport suspension and MCP visual work bypass or reset history.
The engine alternates actual native render submissions and synthesized scene images;
the 4× sequence targets the fractions 0.25, 0.50 and 0.75. The shader's approximate
motion estimation can produce artifacts and adds interpolation delay.

Telemetry separately measures native render work, generated render work and
surface present returns. These are not corroborated display delivery/vblank counts.
Do not claim a verified 2×/3×/4× rate, an increase in simulation speed, or a
validated OpenGL ES/Vulkan device matrix until physical-device acceptance passes.

## Remaining validation and scope

- Android builds, package verification and physical-device installations.
- SFE moving geometry capture/latency/refresh/thermal tests independently on GLES
  and Vulkan. GPU driver context survival and actual background screenshots on
  Android need physical-device tests; an unavailable capture returns an error.
- The RuMeshier CPU path is not a full GPU editor renderer. Bevel, Boolean, UVs,
  richer materials and rigging are not implemented in this checkpoint.
- Parallel read scheduling, fully generalized workflow graphs/locks, automated
  playtest repair, independent scaling of every Studio subpanel, and benchmarked
  throughput/latency remain roadmap work.
- No production deployment, public release, or guarantee of full autonomy after
  process termination. External agents must actively poll/execute, and Android
  may suspend or terminate the process.

See the main-branch [Serena roadmap](https://github.com/fareezcen/RuReseruas/blob/main/docs/SERENA-ROADMAP.md)
for the complete acceptance criteria.
