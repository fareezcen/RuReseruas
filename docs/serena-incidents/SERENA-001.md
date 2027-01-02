# Serena Beta 1 — Important known-issue announcement

**Incident:** SERENA-001 — Agent identity persistence and autonomous workflow failure  
**Date:** 2 January 2027 (WIB)  
**Affected release:** `v0.8.0-beta.1` (Android)  
**Severity:** High (P1)  
**Status:** Confirmed in source and relay regression test; fix pending  
**Reported by:** `@rachelomanez_446` (Discord)

## To all Serena Beta 1 testers

Thank you for testing the first public Serena beta. A community tester has reported a significant issue affecting DiaboloGenesis's agent identities, RuOrganize and the autonomous workflow system. The development investigation confirms an underlying identity mismatch when an MCP client reinitializes its transport session.

We are treating this as a high-priority stability issue. The Beta 1 release remains available for public testing, but please do not depend on unattended autonomous workflows until a fix is verified.

## What happens

- One connected ChatGPT / OpenAI MCP (Codex) 1.0.0 client can appear as multiple agents in RuOrganize.
- Overlapping ghost agent camera indicators and labels can clutter the 3D viewport.
- A claimed workflow task may execute successfully in RuStudio, yet its completion can be rejected with `Task not assigned to this agent`.
- In the reported three-stage workflow, the cubes were created but progress remained at **0/3**.

The reporter verified that MCP connection, workspace inspection, Luau execution, instance creation, editor switching, workflow status retrieval and task claiming were working in their test. This is not a general outage of MCP execution.

## Community evidence

Screenshots provided by `@rachelomanez_446` (Discord), from the affected Beta 1 session. The first shows overlapping viewport agent labels; the second shows multiple online entries from the same MCP client. The second screenshot shows the workflow panel idle, not the reported 0/3 failure itself.

<table>
<tr>
<td align="center"><img src="viewport-ghost-agents.webp" width="290" alt="Serena Beta 1 viewport filled with duplicated agent indicators and overlapping labels"/><br/><strong>Ghost agents in the 3D viewport</strong></td>
<td align="center"><img src="ruorganize-duplicated-agents.webp" width="290" alt="RuOrganize listing multiple OpenAI MCP Codex agent identities"/><br/><strong>Duplicated RuOrganize agent entries</strong></td>
</tr>
</table>

## Technical investigation

The released APK comes from commit [`8380011`](https://github.com/fareezcen/RuReseruas/commit/8380011d9556020279e67b036839a15247c468f1). DiaboloGenesis currently forwards a temporary MCP session ID as the agent identity. Native relay code hashes it to form an agent identifier, and RuOrganize uses that identifier to enforce task ownership.

The same authenticated OAuth connection can initialize separate MCP transport sessions. If a claim is made under one session and completion is reported under another, they are treated as different agents. This explains the reported failure without weakening task authorization.

Relevant source: [DiaboloGenesis worker](https://github.com/fareezcen/RuReseruas/blob/8380011d9556020279e67b036839a15247c468f1/diabologenesis/src/worker.mjs#L289-L324), [agent identity hashing](https://github.com/fareezcen/RuReseruas/blob/8380011d9556020279e67b036839a15247c468f1/src/mcp/server.rs#L36-L41), [RuOrganize task ownership](https://github.com/fareezcen/RuReseruas/blob/8380011d9556020279e67b036839a15247c468f1/src/genesis_team.rs#L215-L223).

**Investigation result:** Seven existing relay tests and one reproduction test ran successfully in a local test harness. The reproduction used one valid OAuth grant and three independently initialized MCP sessions, which produced three forwarded agent identities and three presence entries. The claim and completion calls had different identities. The reproduction deliberately demonstrates the defect; it is not a passing fix. A physical-device end-to-end test of a corrected APK is still required.

## What we're prioritizing

- [ ] Stable authenticated logical agent identity, independent of temporary MCP session IDs.
- [ ] Reconnection and session resumption while preserving role, editor, camera and task ownership.
- [ ] Duplicate prevention without merging genuinely distinct agents with the same display name.
- [ ] Heartbeat, offline detection and stale viewport indicator cleanup.
- [ ] Owner-directed recovery for blocked workflow tasks.
- [ ] Regression tests for reconnects, token refresh, independent agent isolation and the reported three-stage workflow.
- [ ] Physical Android verification before publishing a fix.

## Until a fix is available

Use manual tasks and verify editor changes before proceeding. If a workflow gets stuck, review the existing objects before retrying: successful editor changes may already have been applied, and blindly repeating a task can create duplicates. RuOrganize currently offers removal of inactive agents and retry of a blocked stage; these are temporary recovery controls, not an identity fix. Preserve project backups.

A fix is being prioritized as a potential Beta 1 hotfix; its version, release date and availability will be confirmed only after implementation and testing. The planned Beta 2 window is not a guarantee of delivery of this fix.

## Community credit

**A special thank you to `@rachelomanez_446` for the detailed reproduction steps, screenshots and accurate initial root-cause hypothesis.** Reports like this make Serena better and help us build a more reliable AI development ecosystem.

— Cubeyix / RuReseruas development
