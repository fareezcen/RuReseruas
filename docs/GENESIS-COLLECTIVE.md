# Genesis Collective preview
This first integration is deliberately small, bounded and Android-first. It does not bundle Blender or a local LLM.

## Setup
The mobile HTTPS MCP relay must run the updated scripts/mcp-relay.mjs for unique session identities. If you use the upstream hosted relay, multi-agent coordination is unavailable until that relay supports this extension; existing Studio tools remain usable. Configure a trusted self-hosted relay using the existing relay configuration. The relay uses its existing authentication and sends the validated MCP session ID internally, while the app displays only a hash-derived identifier. Do not share MCP session IDs. Clients must initialize and retain Mcp-Session-Id; new sessions require fresh role assignment.

## Agent workflow
1. Connect two independent clients to one MCP endpoint. Both call genesis_team action register. 
2. In RuOrganize, the owner selects one Director and the other Worker or Modeler. 
3. Director calls genesis_team with action list, then assign with to and text. Workers poll tasks and inbox (provide after cursor); send message to an agent or "*" for broadcast. Update own task with working, done, failed.
4. Modeler calls genesis_mesh action cube, or set with explicit vertices and zero-based triangles. Camera uses yaw and pitch radians. snapshot returns a 256px PNG wireframe generated on demand without the Studio viewport. inspect returns geometry.
5. genesis_mesh_import sends the agent's own geometry as OBJ through the existing Studio importer. The regular MCP Edit/Live group and write confirmation gate stays in effect. Studio stays at the existing renderer limitation: fresh screenshots need the visible Android graphics surface, even when its normal viewport is sleeping.
6. Open RuOrganize and RuMeshier from the desktop dock; expand same-name client groups in AI Hub. The notch indicates mesh activity when a connected agent is in RuMeshier. Studio AI Only toggle uses the existing engine setting.
7. GIF wallpapers animate only on desktop with animations enabled; picker preserves GIFs <=512px and <=2 MiB, cache <=8 MiB, up to 60 frames at <=320px and ~6.7 fps. Oversized GIFs display static first frames.

## Limitations
This is an initial preview, not Blender parity. Meshes, messages and tasks are kept only in device process memory, capped to 24 agents, 160 messages, 64 tasks, and 4096 vertices/8192 triangles per agent. Role labels other than Director are informational; Director-only delegation is enforced. No autonomous provider runtime or wake-up push, durable shared storage, object-level locking, rigging, UV, materials, live manual mesh viewport, or full offscreen Studio capture is included. Agent communication is application-local and reflects explicit messages sent through tools, not hidden model reasoning. Agents must remain active and poll tasks/inbox. Android background execution remains subject to OS limits. Compatibility and performance need physical-device verification.

The preview workflow builds test APKs for ARM32 and ARM64 and runs relay tests; test artifacts are not stable signed upgrades or production releases.


## RuOrganize autonomous workflow (777 — Genesis)
The owner opens RuOrganize → Autonomous workflow, enters up to eight sequential role/task lines (e.g. `Builder | Build the map` then `QA | Test the map`), selects agent roles, and presses Start workflow. Use Any for a role-independent stage. Connected MCP agents call `genesis_team` with `action: claim`; the first eligible idle session receives one assigned task. On completion call update with its ID and done/failed, then claim again. `action: workflow` shows progress; existing tasks and inbox remain available. Stages advance only on the assigned agent's successful completion. Failed stages block until the owner retries or stops. Pause blocks new claims, not work already claimed; Stop marks the active task closed and sends a cancellation message, which the external agent must honor. If an agent disconnects, the owner may remove it and retry the blocked stage. All state remains in memory and disappears on app restart; no provider is launched, no hidden reasoning is exposed, and no polling/rendering loop is added on the phone. Agents must be active and poll periodically. Existing MCP edit authorization remains in force.
