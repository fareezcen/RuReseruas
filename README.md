<div align="center">

<img src="assets/icons/rustudio-256.png" alt="RuGENESIS Android app icon" width="144" />

# RuGENESIS

### The Android-first, AI-native game development workspace

**HP KENTANG JUGA BISA GORENG GORENG BIKIN GAME ROBLOX.**

[![Android](https://img.shields.io/badge/Android-9%2B-141414?style=flat-square&logo=android&logoColor=white)](https://github.com/fareezcen/RuReseruas/releases)
[![ARM](https://img.shields.io/badge/ARM-32bit%20%7C%2064bit-141414?style=flat-square)](https://github.com/fareezcen/RuReseruas/releases)
[![Latest preview](https://img.shields.io/badge/Available-v0.6.0%20Ascension-141414?style=flat-square)](https://github.com/fareezcen/RuReseruas/releases/tag/v0.6.0-ascension)
[![Next](https://img.shields.io/badge/In%20development-777%20Genesis-30B5A5?style=flat-square)](https://github.com/fareezcen/RuReseruas/pull/1)
[![Upcoming](https://img.shields.io/badge/Coming%20soon-v0.8%20Serena%20RuReseruas-E8A5B8?style=flat-square)](#coming-soon-v08--serena-rureseruas)
[![License](https://img.shields.io/badge/License-GPL--3.0--only-141414?style=flat-square)](LICENSE)

[Download](#download) · [Choose a version](#choose-your-version) · [Features](#what-makes-rugenesis-different) · [777 — Genesis](#777--genesis) · [Serena v0.8](#coming-soon-v08--serena-rureseruas) · [MCP guide](#connect-an-ai) · [Credits](#credits--license)

</div>

---

## Coming soon: v0.8 — Serena RuReseruas

<div align="center">

### 🌸 SERENA RURESERUAS
**v0.8 · THE REWORK · COMING SOON**

*Beyond Genesis. A new chapter begins.*

</div>

RuReseruas v0.8 is officially announced under the codename **Serena RuReseruas**. This upcoming milestone is planned as a major rework of the Android-first AI-native workspace, building on the foundations of RuGENESIS and the 777 — Genesis initiative.

The rework will focus on refining the user experience, developer workflows, AI collaboration, stability and performance for low-end Android devices.

**Launch status:** Upcoming — the release date and final feature list will be announced when ready. v0.8 is not yet available to download.

---

## What is RuGENESIS?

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
| [0.6.0](https://github.com/fareezcen/RuReseruas/releases/tag/v0.6.0-ascension) | Ascension Awakening | Most feature-complete available release, improved notch and AI cameras | **Recommended** |
| [0.7.0](https://github.com/fareezcen/RuReseruas/pull/1) | 777 — Genesis | Experimental multi-agent development and RuMeshier | **In development; not released** |
| 0.8 | Serena RuReseruas | Major workspace rework | **Coming soon; not released** |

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

**v0.7.0 · development preview**

</div>

The next milestone evolves RuGENESIS into a coordinated, multi-agent development workspace. The seven headline features are:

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

**Preview limitations:** The 777 source is not a production release. Mesh editing does not yet provide Blender parity, a full manual 3D interface, UVs, materials or rigging. Messages, tasks and meshes are bounded in process memory, not durable shared storage. Object-level edit locking, autonomous model-provider scheduling and fully offscreen Studio GPU rendering are future work. The new agent tools require the updated trusted HTTPS relay; the upstream public relay may not expose the required session identity extension. Agents must actively poll their inbox and tasks.

[Track the 777 development branch](https://github.com/fareezcen/RuReseruas/tree/genesis-collective-preview) · [Read the implementation guide](https://github.com/fareezcen/RuReseruas/blob/genesis-collective-preview/docs/GENESIS-COLLECTIVE.md) · [Review progress](https://github.com/fareezcen/RuReseruas/pull/1)

## Connect an AI

1. Install the APK for your device and open RuGENESIS.
2. Open Studio and create or load your own project.
3. Open the MCP settings and enable the server.
4. Connect a compatible AI client to the MCP endpoint using the configured authentication.
5. Choose the permissions appropriate for that AI; keep credentials private.
6. Ask it to inspect, edit or test your project.
7. Minimize Studio or enable AI Only when you do not need continuous visual feedback.

For the future 777 preview, connect two independent initialized sessions to one compatible updated MCP relay, then have each register using `genesis_team` and set roles in RuOrganize.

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
