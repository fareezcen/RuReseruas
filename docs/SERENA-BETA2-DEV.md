# Serena Beta 2 — development checkpoint 1

This is an isolated development branch based on the Beta 1.1 hotfix; Classic, production relay and published releases are unchanged.

## Implemented in this checkpoint (pending CI and Android verification)
- Diablo power profile in Performance. Persists on Android; active rendering uses the existing Overdrive policy and honors existing performance/thermal limits; idle rendering is capped at 15 FPS, and optional Royal Glass transitions are suppressed. Existing Phantom/AI Only viewport suspension takes precedence.
- SFE menu appears in Diablo mode only. Off is the only functional mode; Instant, Default, Minimum, Maximum and Breakers are explicitly disabled until a real rendering/presentation implementation and validation exist.
- RuMeshier snapshot rasterizes current agent-owned geometry on demand with an orthographic camera, depth buffer and diffuse shading. Returns PNG plus pose, renderer, resolution and geometry revision. Independent agent cameras remain isolated. Work is capped; complex snapshots fail explicitly instead of returning stale images.
- Added regression test for camera isolation, fresh geometry and filled surfaces.
- Dedicated CI builds development APKs for ARM32, ARM64 and Universal after existing relay and RuOrganize tests and verifies APK manifests, ABI and signatures.

## Still required
- True background Android lifecycle tests and offscreen GPU rendering in RuStudio and RuMeshier (OpenGL ES and Vulkan). The CPU RuMeshier snapshot is not proof of this matrix.
- SFE actual motion-aware temporal synthesis and hardware presentation for all supported presets, including distinct quarter/midpoint/three-quarter frames in Breakers. No FPS multiplication.
- Diablo scheduling, performance and thermal benchmarking; remaining Desktop 2.0, Vision 2.0, RuOrganize, Brain and editor roadmap work.
- Real-device install/upgrade and background workflow verification before public release.

Development artifacts are not the public Beta 2 release.
