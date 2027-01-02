# DiaboloGenesis MCP Worker — v0.1.1 (Serena Beta 1.1 Hotfix)

Independent Cloudflare Worker for RuReseruas Serena. It does **not** forward requests to the Rustudio public relay. The Android editor remains the actual tool executor; this Worker transports authenticated MCP requests and real device responses, and exposes the device's inherited tools.

## Architecture

```text
AI MCP client A ─┐
AI MCP client B ─┴── HTTPS Streamable HTTP ── DiaboloGenesis Worker
                                                  │
                                      per-device Durable Object
                                                  │
                                      authenticated outbound WSS
                                                  │
                                          Serena native editor
                                         RuStudio / Genesis tools
```

- Separate device enrollment credential and client bearer token, both random and hashed at rest; AI clients never need the device credential.
- OAuth authorization-code + S256 PKCE, dynamic **public** client registration, one-use codes, access expiry, rotating refresh tokens and approval/revocation through Serena's existing native approval UI.
- Device-scoped Durable Object, isolated client sessions, reconnect handshake, persisted MCP sessions across Worker hibernation, stable logical identities per approved OAuth grant (including refresh/reinitialization), and independent identities for genuinely distinct approvals with identical display names.
- Tool discovery delegates to the actual editor. SSE keep-alives for tool calls; 16 in-flight calls maximum and 120-second response timeout. No automatic replay of uncertain writes.
- 4 MiB MCP HTTP body limit, 16 MiB device frame limit, 32 initialized transport sessions per device (up to eight per OAuth grant; oldest idle sessions for that grant are evicted). A 15-second presence refresh and 10-minute inactivity threshold prevent stale active indicators. Reject browser cross-origin access and anonymous control. Native tool permissions and approval settings still apply.
- Local-only mode retains the existing loopback server. Serena Android source does not silently fall back to the inherited RuStudio public cloud relay.

## Test and deploy

Requires Node.js 24 and a Cloudflare account that supports Workers and SQLite-backed Durable Objects. The repo does not contain any Cloudflare credentials. Check the account's current limits and billing before public usage.

```bash
cd diabologenesis
npm ci
npm test
npx --no-install wrangler deploy --dry-run
# Only when signed into your own Cloudflare account:
npx --no-install wrangler login
npm run deploy
```

The deployment command provides the actual HTTPS Worker origin; do not guess the hostname. Confirm `GET /health` returns `{"service":"DiaboloGenesis",...}`. The workflow `.github/workflows/diabologenesis.yml` verifies tests and the dry run; its optional manual deploy job requires account-owned GitHub environment secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`. The workflow must be available to GitHub Actions for manual dispatch (normally on the default branch); alternatively deploy directly with Wrangler from this branch. Never put a Cloudflare token into a public issue, README, APK or chat.

## Connect Serena

1. Build the Serena-only Android preview (`id.rureseruas.serena`) from the Serena development branch. It has an independent launcher identity and data directory; Classic remains installable separately. APK availability depends on successful CI verification.
2. Open MCP Settings → Transport → **DiaboloGenesis Worker**. The official production origin, `https://diabologenesis.egaaajekiiz.workers.dev`, is preconfigured for new Android settings. Choose **Use official worker** to restore it after opting out or using another worker.
3. Turn on MCP Server explicitly. Use **Local only** to disconnect from the cloud; the local-only selection persists. The optional custom Worker field accepts HTTPS origins only.
4. The Android editor opens `wss://<worker-origin-host>/__mcp_ws/<device-session-id>`, sends separate device and AI credentials over TLS, then waits for registration. The MCP panel exposes `https://<worker-origin-host>/__mcp/<device-session-id>`.
5. Use that MCP URL in an authorized compatible client. Public OAuth clients can dynamically register and request approval; bearer-capable clients use **Copy Token**. Never share the private enrollment credential.
6. Two independent OAuth approvals retain different logical identities even if their names match. Reinitializing a transport session or refreshing a token under the same approved grant preserves that agent's identity and task ownership. Legacy grants upgrade without requiring a new approval. Shared manual bearer credentials cannot identify a distinct logical client reliably, so bearer-only sessions intentionally remain session-scoped; use OAuth for reconnect-stable RuOrganize workflows. The Worker does not itself run models or initiate agent work.

### SERENA-001 — Identity recovery

The server sends the stable logical agent ID in `agent_id` and the legacy `agent_session` alias so Beta 1 native transport remains compatible. Transport IDs still bind to the authenticated principal and are never used as grant proof. The hotfix also removes offline viewport markers, supports idempotent status completion and adds an owner-controlled release/retry path for offline workflow tasks. Existing tasks assigned to old session-scoped IDs may require owner recovery or a newly started workflow after updating. Check the project for already-applied work before retrying. The workflow and roles remain in app memory, not persisted across application restarts.

Changing worker origins rotates the device identity and client credentials. Bearer token rotation revokes old grants after the device reconnects/syncs with the Worker. Disabling MCP disconnects the editor. In-flight operations may have executed before a timeout or disconnect; **inspect the actual project state before retrying a write**.

## Verified and unverified

- Eight tests: seven protocol/state tests and one real Cloudflare workerd/Miniflare test. The latter exercises WebSocket upgrades, two isolated Durable Objects, MCP initialization and SSE/live-response forwarding against simulated native editors.
- Wrangler deployment dry run verifies bundling and the Durable Object binding.
- Production Worker deployed with `GET /health` verified: [health endpoint](https://diabologenesis.egaaajekiiz.workers.dev/health). The Serena branch is linked to Cloudflare Builds. Initial deployment was verified against commit `6f1e818`.
- The npm audit reported three high-severity entries caused by transitive `ws`; the override and lockfile resolve `ws@8.23.4`. CI now gates build/deployment verification on `npm audit --audit-level=high`.
- Android source integration is present with the official Worker and separate package. APK compilation/artifact status is tracked by the Serena preview workflow; physical-device approval, ChatGPT connector compatibility, public-scale and throughput benchmarks are **not verified** yet.
- Preview supports native bearer clients and OAuth DCR public clients (not confidential clients or client metadata documents). GET SSE subscriptions, resumable event logs, true tool cancellation, event notifications and cross-project scheduling are not implemented.
- The open enrollment endpoint is for a small preview. Configure Cloudflare edge rate limits and abuse controls, tenant quotas, token lifecycle/audit and retention controls before making it a public service. The per-device limits are not an account-wide abuse protection system.
- This is the transport foundation; full Serena tool parity, desktop UI, production signing, Anhilator scheduling and physical-device release gates remain in the roadmap.
