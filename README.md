# RuReseruas 👑

**HP KENTANG JUGA BISA GORENG GORENG BIKIN GAME ROBLOX**

**KILL AESTHETICS FOR PERFORMANCE.** — IN RURESERUAS, SEMUA PAKAI AI DAN PECUT AI.

An independent performance-first Android Roblox place editor derived from [rustudio](https://github.com/rustudio-org/rustudio), v0.11.5, upstream commit `a00f0eb849499ad604bdab700d1cd259e004e2df`.

## Development status

Foundation APKs passed CI; Potato Awakening is in development. The upstream editor, Roblox browser sign-in, Luau runtime, Play/Run and MCP protocol are preserved. The bootstrap workflow imports the pinned source and applies the initial Android-specific patch.

### Initial defaults
- ARMv7 (32-bit) and ARM64 (64-bit); Android 9+.
- Separate app ID: `id.rureseruas.studio`, user-provided monochrome launcher artwork.
- Manual low shading, 50% 3D resolution, 30 FPS default, SSAO/shadows/grass/bloom off, idle grass redraws paused. User settings can override.
- Local project and browser authentication flows retained. Automatic upstream updates and upstream automatic mobile telemetry disabled.
- Performance settings change preview, not authored Roblox place properties.

### v0.2.0 — Potato Awakening (CI in progress)
- Enable **AI Only** in MCP Server > General, or in the original Web/Tab drawer. The mobile 3D viewport sleeps unless a visual MCP operation needs it; choose Resume 3D preview to return.
- Play/Run simulates without the regular viewport in AI Only; visual requests wake the viewport.
- Separate AI edit camera in AI Only while the app is visible; background GPU screenshots still require a future offscreen renderer.
- Existing web browser preserved: Google home, HTTPS address bar, ChatGPT, Claude, Gemini and DeepSeek shortcuts, reused WebView.
- Background MCP CPU operations use existing Android foreground service. Auto-close is attempted after 60 minutes with no client activity in AI Only, only if the project can safely be recovered and no Play/Team Create session is active.
- Android seasonal decorative overlay disabled. Physical-device verification remains pending.

### Planned
- Fully independent offscreen rendering and durable service separate from the Activity (force stop and swipe-to-close currently terminate the session).
- RuReseruas Radio; lightweight full UI redesign and performance dashboard.
- ARM32 memory and thermal benchmarks.

## RuGENESIS Collective preview
Development branch adds RuMeshier CPU mesh editing, RuOrganize task/message coordination, session grouping, and bounded GIF wallpaper playback. See [setup and limitations](docs/GENESIS-COLLECTIVE.md).

## Building
The upstream source is pinned and imported. The **RuReseruas Potato Awakening** workflow builds both ARM APKs and publishes a prerelease only after verification. Stable signing requires a configured signing keystore; back up projects before upgrade or reinstall.

## Credits and license
Based on rustudio by the upstream contributors. Preserve their copyright, notices, CREDITS and GPL-3.0-only license. See the imported LICENSE and upstream README. This independent project is not affiliated with Roblox or the original rustudio project.
