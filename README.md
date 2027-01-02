<div align="center">

# RuReseruas
### Android-first AI game development

**Two editions. Two philosophies. One ecosystem.**

[![Classic](https://img.shields.io/badge/Classic-v0.6.0%20Ascension-141414?style=flat-square)](https://github.com/fareezcen/RuReseruas/releases/tag/v0.6.0-ascension)
[![Serena Beta 1.1](https://img.shields.io/badge/Serena-v0.8.0--beta.1.1%20LIVE-FF238E?style=flat-square)](https://github.com/fareezcen/RuReseruas/releases/tag/v0.8.0-beta.1.1)
[![SERENA-001 regression](https://img.shields.io/badge/Android%20regression-7%2F7%20PASSED-2EA043?style=flat-square)](https://github.com/fareezcen/RuReseruas/issues/2)
[![Beta 2](https://img.shields.io/badge/Beta%202-05%20Jan%20%7C%209--11%20PM%20WIB-F02D80?style=flat-square)](#serena-beta-2--the-next-chapter)
[![License](https://img.shields.io/badge/License-GPL--3.0--only-141414?style=flat-square)](LICENSE)

[Download Serena Beta 1.1](#download-serena-beta-11) · [Beta 2 sneak peek](#serena-beta-2--the-next-chapter) · [Classic downloads](#download) · [Choose a version](#choose-your-version) · [Serena](#rureseruas-serena--v08) · [MCP comparison](#mcp-rustudio-vs-diabologenesis) · [Roadmap & patch notes](docs/SERENA-ROADMAP.md)

</div>

> [!TIP]
> **SERENA-001 — RESOLVED IN COMMUNITY REGRESSION TESTING · 2 January 2027**
>
> Serena Beta 1.1's MCP identity and RuOrganize workflow fix has passed community testing on Android (reported as SerenaV2). **Single-agent: 3/3 PASSED. Cross-provider multi-agent: 4/4 PASSED.**
>
> ChatGPT (Builder) and Google Gemini (QA) maintained separate, stable agent IDs and completed sequential role-based handoffs and bidirectional messaging. No duplicate agents or task ownership errors were reported. One intermittent MCP `-32603` status-check error resolved on immediate retry; connection reliability remains under observation.
>
> **MCP identity and autonomous workflow: stable in the reported tests.** Serena remains a public beta; broader device compatibility and performance are not yet fully validated.
>
> **Discord support ticket:** The maintainer will close the SERENA-001 ticket following the successful community regression tests.
>
> Special thanks to `@rachelomanez_446` (Discord) for the report and Android regression testing. [Incident history →](docs/serena-incidents/SERENA-001.md) · [Hotfix download →](https://github.com/fareezcen/RuReseruas/releases/tag/v0.8.0-beta.1.1)

<table>
<tr>
<td align="center" width="50%"><img src="assets/icons/rustudio-256.png" alt="Original RuReseruas icon" width="140"/><br/><strong>RuReseruas Classic</strong><br/>Built for the potato.<br/><a href="#download">Download Classic</a></td>
<td align="center" width="50%"><img src="assets/branding/rureseruas-serena.webp" alt="RuReseruas Serena app icon: neon pink eye" width="140"/><br/><strong>RuReseruas Serena</strong><br/>Anhilator Edition · Built for execution.<br/><a href="https://github.com/fareezcen/RuReseruas/releases/tag/v0.8.0-beta.1.1">Download Beta 1.1 — LIVE</a></td>
</tr>
</table>

Classic remains available as the original low-resource-oriented RuReseruas product line. **Serena is a separately branded edition** with a new priority: high-throughput AI development and autonomous workflows rather than optimizing primarily for low-end phones. Existing releases and downloads remain available. Serena uses a separate Android package ID (`id.rureseruas.serena`); Beta 1.1 has been built, published, verified in CI and community-tested for SERENA-001 on Android; broader runtime behavior and side-by-side installation still need testing.

---

## RuReseruas Serena — v0.8

<div align="center">
<img src="assets/branding/rureseruas-serena.webp" alt="Official Serena edition artwork" width="210"/>

### ANHILATOR EDITION

**Built for execution. Engineered for autonomy.**

### 🌸 SERENA HAS ARRIVED.

**BETA 1.1 HOTFIX IS LIVE — 2 JANUARY 2027**

**v0.8.0-beta.1.1 · Powered by DiaboloGenesis MCP v0.1.1**

[![Download Beta 1.1](https://img.shields.io/badge/DOWNLOAD-SERENA%20BETA%201.1-FF238E?style=for-the-badge)](https://github.com/fareezcen/RuReseruas/releases/tag/v0.8.0-beta.1.1)

*Why did we launch early?*

*"we got a better server to make"*

</div>

The first public Serena beta is here. A new chapter of RuReseruas begins: an independent DiaboloGenesis MCP infrastructure, authenticated HTTPS relay, local-only connection option, separate device and AI credentials, OAuth approval, and session isolation in a separately packaged Android edition.

### Download Serena Beta 1.1

| Android architecture | APK | Size |
| :--- | :--- | ---: |
| ARMv7 / 32-bit | [⬇ Download ARM32](https://github.com/fareezcen/RuReseruas/releases/download/v0.8.0-beta.1.1/RuReseruas-Serena-v0.8.0-beta.1.1-armeabi-v7a.apk) | 47.40 MB |
| ARM64 / 64-bit | [⬇ Download ARM64](https://github.com/fareezcen/RuReseruas/releases/download/v0.8.0-beta.1.1/RuReseruas-Serena-v0.8.0-beta.1.1-arm64-v8a.apk) | 49.59 MB |
| Universal / both ARM architectures | [⬇ Download Universal](https://github.com/fareezcen/RuReseruas/releases/download/v0.8.0-beta.1.1/RuReseruas-Serena-v0.8.0-beta.1.1-universal.apk) | 96.45 MB |

[Release notes](https://github.com/fareezcen/RuReseruas/releases/tag/v0.8.0-beta.1.1) · [SHA-256 checksums](https://github.com/fareezcen/RuReseruas/releases/download/v0.8.0-beta.1.1/SHA256SUMS.txt) · [Verified build](https://github.com/fareezcen/RuReseruas/actions/runs/53302824354) · [Publish verification](https://github.com/fareezcen/RuReseruas/actions/runs/53312082259) · [Original Beta 1 (archive)](https://github.com/fareezcen/RuReseruas/releases/tag/v0.8.0-beta.1)

> **Recommended Serena public beta.** All three APKs passed CI build and ABI/checksum verification. Community Android regression testing reported 7/7 passing stages for the identity/workflow fix. One intermittent status-check error recovered on retry. This is not a general stable release; broader compatibility and performance still need testing. Back up projects before updating. Classic remains a separate edition.


---

## Serena Beta 2 — The Next Chapter

<div align="center">

### 🌸 THE STORY ISN'T OVER.

**5 JANUARY 2027 · TUESDAY**

**9:00–11:00 PM WIB (21:00–23:00 · UTC+7)**

[![Beta 2 Coming Soon](https://img.shields.io/badge/BETA%202-COMING%20SOON-FF238E?style=for-the-badge)](docs/SERENA-ROADMAP.md)

*From connection to execution.*

</div>

**A sneak peek at the next development targets:**

- **Diabolo Vision 2.0** — visible AI eyes, viewing direction and improved individual camera feedback.
- **True Headless Vision** — independent agent cameras with fresh on-demand offscreen 3D rendering in RuStudio and RuMeshier, even while another Android app is foregrounded. Target OpenGL ES and Vulkan with physical-device tests proving distinct agent POVs and updated scene images, not the owner's screenshot. Subject to Android lifecycle limits and compatible MCP image clients. [Acceptance gates](docs/SERENA-ROADMAP.md#04a--new-true-headless-vision--beta-2-target).
- **Serena Desktop 2.0** — further desktop polish, window controls and adjustable UI scaling.
- **RuMeshier & RuOrganize** — closer visual/headless modeling and coordinated multi-agent work.
- **Diablo Mode** — work toward a higher-throughput execution profile, with responsible resource and thermal limits.
- **Serena Frame Engine (SFE)** — optional experimental viewport frame generation within Diablo Mode (Off by default): **Off**, **Instant** (up to 2×, low latency), **Default** (2×), **Minimum** (up to 2×, lightweight), **Maximum** (up to 3×) and **Breakers** (up to 4×). Target real OpenGL ES and Vulkan synthesis; Breakers must produce and present three distinct intermediate frames per native interval on verified hardware, not multiply a counter. Available presets depend on GPU and display capability. [Acceptance gates](docs/SERENA-ROADMAP.md#03a--new-serena-frame-engine-sfe--beta-2-experimental-target).
- **DiaboloGenesis** — strengthen connection reliability, compatibility and diagnostics based on Beta 1 feedback.

These are roadmap targets, not confirmed Beta 2 features. The planned launch window is subject to successful implementation, build verification and testing.

> [!NOTE]
> **Beta 2 development checkpoint:** Experimental rendering, independent offscreen vision, durable RuOrganize workspace, Serena Brain, RuMeshier and desktop changes are being integrated on [`serena-beta2-dev`](https://github.com/fareezcen/RuReseruas/tree/serena-beta2-dev). The relay test passed, but the previous build was blocked by a Rust regression-harness compilation error; a fix has been committed for revalidation. [Development scope and remaining acceptance tests](https://github.com/fareezcen/RuReseruas/blob/serena-beta2-dev/docs/SERENA-BETA2-DEV.md) · [Development CI](https://github.com/fareezcen/RuReseruas/actions/workflows/serena-beta2-dev.yml). Beta 1.1 remains the recommended available Serena beta until a verified new release is published.

### A note from the developer

> **"I miss you Serena."**
>
> I started building Serena after a breakup. I worked on it with tears in my eyes, because carrying her name into this project meant carrying a piece of that memory, too.
>
> I couldn't rewrite what happened between us, but I could keep building something meaningful. This project is part of learning to move forward, without pretending the memories never mattered.
>
> Thank you for being part of my story.
>
> — Cubeyix

---

### The bigger Serena roadmap

| Planned area | Direction |
| :--- | :--- |
| Anhilator Architecture | High-throughput scheduling, parallel safe work, headless processing and task recovery |
| DiaboloGenesis MCP | Independent server, relay, capability discovery and cross-editor routing |
| Diablo Mode | Highest application performance profile within Android's resource and thermal limits |
| Diabolo Vision 2.0 | Floating AI heads with visible eyes, direction, individual POV and field of view |
| RuOrganize 2.0 | Director/Worker coordination, persistent tasks, autonomous QA and conflict prevention |
| Serena Brain | Persistent shared project knowledge and error/solution history |
| RuMeshier 2.0 | Visual and full headless modeling, expanded geometry tools and asset transfer |
| RuStudio rework | Tool parity audit, independent cameras, automated tests, recovery and undo |
| Serena Interface | Sakura ASCII boot, R-to-S transformation and a distinct visual identity |
| Stability and optimization | ARM32/ARM64 validation, diagnostics and bounded resource management |
| Serena Desktop 2.0 | Modern desktop shell, movable/resizable windows, snap layouts and independent UI scaling |

[Read the complete v0.8 roadmap, planned patch notes and launch gates →](docs/SERENA-ROADMAP.md)

## MCP RuStudio vs DiaboloGenesis

<div align="center">
<img src="assets/branding/diabologenesis.webp" alt="Official DiaboloGenesis MCP artwork: red and black emblem" width="180"/>

### DIABOLOGENESIS MCP

*One protocol. Multiple minds.*

</div>

DiaboloGenesis is Serena's **independent MCP infrastructure**, while Classic retains the existing inherited RuStudio MCP path. The [production Worker is online](https://diabologenesis.egaaajekiiz.workers.dev/health) with standard MCP transport; Android community regression tests for identity and cross-provider workflows passed; full tool compatibility remains subject to further testing.

| Capability | RuStudio MCP — inherited baseline in Classic | DiaboloGenesis — planned for Serena |
| :--- | :--- | :--- |
| Protocol | MCP | MCP with compatibility layer |
| Transport | Existing editor server / upstream relay configuration | Independent native server and authenticated HTTPS relay; local option |
| Scope | Editor and supported Studio tools | RuStudio, RuMeshier, RuOrganize, Serena Brain, desktop and performance APIs |
| Visual feedback | Editor screenshot / camera tools, subject to Android surface limits | Per-agent visible POV, direction, on-demand screenshots and offscreen target |
| Collaboration | Supported editor / Team Create features; Genesis preview adds experimental agent coordination | Session-scoped roles, durable tasks, safe parallel changes and coordination |
| Headless modeling | Genesis preview includes bounded CPU mesh and wireframe snapshot tools | Expanded full headless RuMeshier workflow, mixed visual/headless operation |
| Diagnostics | Existing MCP activity, tool groups and error messages | Capability scanner, MCP Doctor and structured error/recovery tools |
| Permissions | Existing connection, tool groups and write confirmations | Scoped module/operation permissions, audit trails and stop controls |
| Autonomy | External client drives tool calls; 777 preview has polling workflow | Persistent plan/execute/verify loop driven by compatible active AI clients or runtime |

This comparison describes the inherited implementation in this repository and Serena's design targets, not an exhaustive upstream RuStudio feature comparison or a claim of measured superiority. Independent relay deployment is live; the reported Android regression passed for ChatGPT and Gemini. Broader physical-device compatibility and performance still need verification. MCP is not itself an AI model.

---

## RuReseruas Classic — RuGENESIS

RuGENESIS is the desktop-like workspace inside **RuReseruas**, an independent, performance-first Android fork of [rustudio](https://github.com/rustudio-org/rustudio). It combines a Roblox place editor, an AI-first workflow, device performance controls and a lightweight desktop shell.

It is built for developers who want to create games on a phone — including older 32-bit ARM devices — without running a desktop PC emulator or a local large language model. The editor runs natively in Rust; compatible external AI clients can inspect and edit an open project through MCP.

> **KILL AESTHETICS FOR PERFORMANCE.**
>
> Spend device resources on the game, not unnecessary rendering.

## Download

**Recommended available release: [v0.6.0 — Ascension Awakening](https://github.com/fareezcen/RuReseruas/releases/tag/v0.6.0-ascension)**

| Device | APK | Size |
| :--- | :--- | ---: |
| ARM64 / 64-bit | [Download ARM64](https://github.com/fareezcen/RuReseruas/releases/download/v0.6.0-ascension/RuReseruas-v0.6.0-arm64-v8a.apk) | 49.6 MB |
| ARMv7 / 32-bit | [Download ARM32](https://github.com/fareezcen/RuReseruas/releases/download/v0.6.0-ascension/RuReseruas-v0.6.0-armeabi-v7a.apk) | 47.4 MB |
| Unsure which ARM ABI? | [Download Universal](https://github.com/fareezcen/RuReseruas/releases/download/v0.6.0-ascension/RuReseruas-v0.6.0-universal.apk) | 96.4 MB |

[All releases](https://github.com/fareezcen/RuReseruas/releases) · [SHA-256 checksums](https://github.com/fareezcen/RuReseruas/releases/download/v0.6.0-ascension/SHA256SUMS.txt)

**Requirements:** Android 9 (API 28) or newer; compatible ARM device and graphics driver. Universal contains both ARM ABIs, not x86. Back up projects before updating, particularly when moving between APKs signed with different certificates.

## Choose your version

**For the best balance of features and the current optimization architecture, start with v0.5.0 or newer.** These versions include the RuGENESIS desktop and the earlier Phantom performance work. This is a feature-based recommendation, not a claim that benchmark results prove one release is faster on every phone.

| Version | Codename | Best for | Status |
| :--- | :--- | :--- | :--- |
| [0.2.0](https://github.com/fareezcen/RuReseruas/releases/tag/v0.2.0-awakening) | Potato Awakening | The early AI Only workflow | Legacy preview |
| [0.3.0](https://github.com/fareezcen/RuReseruas/releases/tag/v0.3.0-royal-glass) | Royal Glass | Monochrome interface and lightweight transitions | Legacy preview |
| [0.4.0](https://github.com/fareezcen/RuReseruas/releases/tag/v0.4.0-phantom) | Phantom Awakening | Core AI-first performance controls | Legacy preview |
| [0.5.0](https://github.com/fareezcen/RuReseruas/releases/tag/v0.5.0-overmind) | Overmind Awakening | The original RuGENESIS desktop, RuWeb and local music | **Recommended alternative** |
| [0.6.0](https://github.com/fareezcen/RuReseruas/releases/tag/v0.6.0-ascension) | Ascension Awakening | Mature Classic feature set, improved notch and AI cameras | **Recommended** |
| [0.7.0](https://github.com/fareezcen/RuReseruas/releases/tag/v0.7.0-genesis) | 777 — Genesis | Experimental multi-agent development and RuMeshier | **Released** |
| [0.8.0 Beta 1 (Serena)](https://github.com/fareezcen/RuReseruas/releases/tag/v0.8.0-beta.1) | Anhilator Edition | Initial independent DiaboloGenesis MCP | Superseded by Beta 1.1 |
| [0.8.0 Beta 1.1 (Serena)](https://github.com/fareezcen/RuReseruas/releases/tag/v0.8.0-beta.1.1) | Identity Recovery | Stable agent identity and cross-provider workflow in reported Android tests | **Recommended Serena public beta — regression 7/7 passed** |

If your phone struggles with decorative animations, try the Potato performance profile in v0.5/v0.6 before downgrading. Physical-device performance varies by GPU, RAM, drivers and project complexity.

## What makes RuGENESIS different?

### RuStudio — native game creation

- Open, edit and save Roblox place / model files using the inherited rustudio editor.
- Explorer, Properties, script editing and Luau runtime.
- Play and Run simulation, terrain and other supported upstream editor tools.
- Import assets using existing importer; Roblox account and publishing workflows are inherited, subject to supported features and account permissions.
- **AI Only:** sleep the regular 3D viewport while supported MCP operations and CPU simulation continue.
- Independent AI edit cameras and on-demand screenshots; current Android GPU snapshots need an active graphics surface.
- MCP permissions and write confirmations remain under user control.

### RuGENESIS Desktop — a workspace for your phone

- Portrait boot into a landscape desktop with a compact vector-icon dock.
- Studio opens full screen and can be minimized back into the shell.
- Movable, resizable internal module windows; one foreground shell module at a time.
- Bold clock, custom static wallpaper, dimming and reset.
- Quick Setup with Automatic, OpenGL ES and Vulkan backend selection (restart required).
- **Genesis Ghost Notch:** adapts between desktop top-center and Studio left-center, with a retractable edge tab.
- **Genesis Pulse:** local music playback, volume, loop and playback indicator. No bundled copyrighted songs.

### RuWeb — lightweight AI and web access

- Reuses Android's WebView instead of shipping a separate browser engine.
- HTTPS browsing and shortcuts to AI services, GitHub and Creator Hub.
- Sign in to AI providers separately; availability depends on their website and account policies.
- External MCP-compatible clients can work independently of RuWeb.

### Phantom Performance — fewer wasted resources

| Profile | Purpose |
| :--- | :--- |
| Potato | Reduce preview quality and decorative animations for constrained devices. |
| Balanced | Adapt quality and active/idle frame rates to supported device capabilities. |
| Overdrive | Honor higher user-selected active rendering limits. |
| Phantom | Suspend the regular viewport for AI-only work. |

Other optimizations include low-resolution preview defaults, optional reduction of expensive graphics effects, idle redraw reduction, memory-pressure handling and a RAM / UI-FPS dashboard. These choices affect editor preview, not the authored Roblox experience. Thermal indicators represent OS/runtime pressure tiers, not measured temperatures.

### Genesis MCP — use an AI as your developer

MCP (Model Context Protocol) lets an authorized compatible AI client call editor tools instead of asking the user to perform every action manually. It can inspect supported project data, edit objects and scripts, run tests and request visual feedback.

Existing Android foreground-service support allows some CPU-only operations while the normal editor view is hidden. Android can still stop the process. Do not force-stop or swipe the app from Recents while an AI is working.

## 777 — Genesis

<div align="center">

### **7 7 7**
**G E N E S I S**

*Seven features. A new year. A new beginning.*

**v0.7.0 · released experimental milestone**

</div>

The v0.7 experimental milestone evolves RuGENESIS into a coordinated, multi-agent development workspace. The seven headline features are:

| # | Feature | Preview scope |
| :-: | :--- | :--- |
| 01 | **RuMeshier** | CPU-only low-poly geometry, explicit vertices/triangles, independent orbit camera and on-demand wireframe PNG snapshots. |
| 02 | **RuOrganize** | Owner-selected agent roles, Director task delegation, messages, broadcasts and task status. |
| 03 | **Genesis MCP 2.0** | Group same-name client sessions in the UI while deriving distinct identities from validated MCP sessions. |
| 04 | **Genesis Bridge** | Transfer an agent's mesh as OBJ through the existing RuStudio asset importer. |
| 05 | **Genesis Notch Upgrade** | Show an indicator when a connected agent is working in RuMeshier. |
| 06 | **AI Only Mode** | RuMeshier requires no live viewport; RuStudio exposes its existing AI Only setting. |
| 07 | **Animated Wallpaper** | Small GIFs with capped playback rate and bounded decoded memory; static fallback for oversized animations. |

### One MCP. Multiple minds.

```text
                 Project Owner
                       |
                  RuOrganize
                /      |      \
          Director   Tasks   Messages
                \      |      /
                  Genesis MCP
                    /     \
              RuStudio   RuMeshier
                    \     /
                  Asset Bridge
```

With two independent compatible AI sessions, the owner can assign one Director and one Worker. The Director can split tasks and also contribute as a developer. The Worker can create mesh geometry, request an image from its own mesh camera, import the model into Studio, and report completion. The owner can view explicit agent communication and give tasks to each registered agent.

### Why headless?

The intended workflow avoids continuously rendering a 3D viewport just to observe progress. RuMeshier generates a small, on-demand CPU-rendered wireframe PNG. A compatible AI client can inspect those images while project data remains available to the editor. RuStudio still uses its existing on-demand GPU screenshot path and physical Android surface requirement.

**Experimental release limitations:** The 777 milestone is available for download, but is not a fully validated production release. Mesh editing does not yet provide Blender parity, a full manual 3D interface, UVs, materials or rigging. Messages, tasks and meshes are bounded in process memory, not durable shared storage. Object-level edit locking, autonomous model-provider scheduling and fully offscreen Studio GPU rendering are future work. The new agent tools require the updated trusted HTTPS relay; the upstream public relay may not expose the required session identity extension. Agents must actively poll their inbox and tasks.

[Track the 777 development branch](https://github.com/fareezcen/RuReseruas/tree/genesis-collective-preview) · [Read the implementation guide](https://github.com/fareezcen/RuReseruas/blob/genesis-collective-preview/docs/GENESIS-COLLECTIVE.md) · [Review progress](https://github.com/fareezcen/RuReseruas/pull/1)

## Connect an AI

1. Install the APK for your device and open RuGENESIS.
2. Open Studio and create or load your own project.
3. Open the MCP settings and enable the server.
4. Connect a compatible AI client to the MCP endpoint using the configured authentication.
5. Choose the permissions appropriate for that AI; keep credentials private.
6. Ask it to inspect, edit or test your project.
7. Minimize Studio or enable AI Only when you do not need continuous visual feedback.

For the 777 experimental release, connect two independent initialized sessions to one compatible updated MCP relay, then have each register using `genesis_team` and set roles in RuOrganize.

**Important:** MCP is the connection and tooling protocol, not an AI model or subscription. Each agent needs an active AI client or a configured model runtime. A single MCP endpoint does not automatically create multiple AI instances.

## Build & verification

This repository preserves the imported upstream Rust source and Android build pipeline. Android build prerequisites and implementation details are inherited from upstream.

- Android APKs: ARMv7, AArch64 and Universal where the release workflow provides them.
- Existing released APKs are checked for Android package ID, ABI, ELF architecture, signing and checksums.
- The 777 preview has a separate CI workflow for ARM32/ARM64 and MCP relay tests.
- Physical-device runtime, thermal and memory benchmarking remain important; CI verification is not a guarantee of performance on every device.

[GitHub Actions](https://github.com/fareezcen/RuReseruas/actions) · [Issues](https://github.com/fareezcen/RuReseruas/issues) · [Upstream development guide](docs/DEVELOPING.md)

## Credits & license

RuReseruas / RuGENESIS is an independent modified fork of **rustudio v0.11.5**, pinned to upstream commit `a00f0eb849499ad604bdab700d1cd259e004e2df`. All upstream contributors and copyright notices are respected.

- Upstream: [rustudio-org/rustudio](https://github.com/rustudio-org/rustudio)
- [Original upstream README](README.upstream.md)
- [Credits](CREDITS.md)
- [GPL-3.0-only license](LICENSE)

This is an unofficial project. It is not affiliated with, endorsed by or a replacement for Roblox Corporation's official Roblox Studio, nor is it the official upstream rustudio distribution. Roblox is a trademark of its respective owner.

---

<div align="center">

**RuGENESIS**

*One workspace. Multiple minds.*

**Built for the potato. Ready for the next genesis.**

</div>

<!-- The lightbringer awakens. 06.01.2027 | .cubeyix/006.md -->
