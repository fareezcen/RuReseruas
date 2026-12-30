# RuReseruas 👑

**HP KENTANG JUGA BISA GORENG GORENG BIKIN GAME ROBLOX**

**KILL AESTHETICS FOR PERFORMANCE.** — IN RURESERUAS, SEMUA PAKAI AI DAN PECUT AI.

An independent performance-first Android Roblox place editor derived from [rustudio](https://github.com/rustudio-org/rustudio), v0.11.5, upstream commit `a00f0eb849499ad604bdab700d1cd259e004e2df`.

## Development status

Early foundation, not a tested APK release. The upstream editor, Roblox browser sign-in, Luau runtime, Play/Run and MCP protocol are preserved. The bootstrap workflow imports the pinned source and applies the initial Android-specific patch.

### Initial defaults
- ARMv7 (32-bit) and ARM64 (64-bit); Android 9+.
- Separate app ID: `id.rureseruas.studio`, user-provided monochrome launcher artwork.
- Manual low shading, 50% 3D resolution, 30 FPS default, SSAO/shadows/grass/bloom off, idle grass redraws paused. User settings can override.
- Local project and browser authentication flows retained. Automatic upstream updates and upstream automatic mobile telemetry disabled.
- Performance settings change preview, not authored Roblox place properties.

### Planned, not implemented yet
- True AI Only mode with event-driven/headless MCP processing independent of the Android surface.
- Independent agent camera and on-demand screenshot rendering.
- Connection-aware foreground service with checkpoint and shutdown after one hour without a connection.
- Lazy playtest rendering decoupled from simulation, input and script update; preview on demand, not a blind physics slowdown.
- Minimal black/white 80%-opacity capsule UI, ARM32 memory benchmarks and thermal tests.

## Building
Import the pinned upstream via **Actions → Initialize RuReseruas** if not already imported.
Once source exists, run **Actions → RuReseruas Android APK** to build ARM32 and ARM64 independently. CI outputs are test artifacts, not a stable signed public release.

## Credits and license
Based on rustudio by the upstream contributors. Preserve their copyright, notices, CREDITS and GPL-3.0-only license. See the imported LICENSE and upstream README. This independent project is not affiliated with Roblox or the original rustudio project.
