// DiaboloGenesis: independent native MCP transport. One Durable Object per
// Android device/session. No third-party relay, model, or Roblox credentials.
const DEVICE = /^[a-zA-Z0-9_-]{16,64}$/;
const TOKEN = /^[a-zA-Z0-9_-]{32,256}$/;
const OPAQUE = /^[a-f0-9]{64}$/;
const MAX_BODY = 4 * 1024 * 1024;
const MAX_FRAME = 16 * 1024 * 1024;
const MAX_PENDING = 16;
const MAX_CLIENTS = 32;
const MAX_SESSIONS_PER_AGENT = 8;
const PRESENCE_INTERVAL = 15_000;
const ONLINE_TTL = 10 * 60_000;
const MAX_OAUTH = 64;
const CLIENT_TTL = 24 * 60 * 60_000;
const AUTH_TTL = 5 * 60_000;
const ACCESS_TTL = 60 * 60_000;
const REFRESH_TTL = 30 * 24 * 60 * 60_000;
const CALL_TIMEOUT = 120_000;
const encoder = new TextEncoder();
const random = () => [...crypto.getRandomValues(new Uint8Array(32))].map(x => x.toString(16).padStart(2, "0")).join("");
const digest = async value => [...new Uint8Array(await crypto.subtle.digest("SHA-256", encoder.encode(value)))].map(x => x.toString(16).padStart(2, "0")).join("");
const equal = (a, b) => {
  if (typeof a !== "string" || typeof b !== "string" || a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
};
const pkce = async value => btoa(String.fromCharCode(...new Uint8Array(await crypto.subtle.digest("SHA-256", encoder.encode(value))))).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
const baseHeaders = { "Cache-Control": "no-store", "X-Content-Type-Options": "nosniff", "Referrer-Policy": "no-referrer" };
const json = (value, status = 200, headers = {}) => new Response(JSON.stringify(value), {status, headers: {...baseHeaders, "Content-Type": "application/json", ...headers}});
const empty = (status, headers = {}) => new Response(null, {status, headers: {...baseHeaders, ...headers}});
const problem = (status, error) => json({error}, status);
const rpcError = (id, code, message, status = 200) => json({jsonrpc:"2.0", id:id ?? null, error:{code,message}}, status);
const send = (ws, data) => ws.send(JSON.stringify(data));
const label = value => String(value || "AI Client").replace(/[\u0000-\u001f\u007f]/g, "").slice(0, 120);
const html = (body, status=200) => new Response(body, {status, headers:{...baseHeaders,"Content-Type":"text/html; charset=utf-8","Content-Security-Policy":"default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"}});
const redirect = (uri, params) => {
  const url = new URL(uri);
  for (const [key, value] of Object.entries(params)) if (value !== undefined && value !== null) url.searchParams.set(key, value);
  return empty(302, {Location:url.href});
};
const object = x => x !== null && typeof x === "object" && !Array.isArray(x);
// Identity belongs to an approved OAuth grant, not a transport session or
// display name. Pre-hotfix grants retain their original registration principal
// through refresh; new approvals are independently scoped even if names match.
const oauthPrincipal = record => "oauth:"+record.client+(record.grant?":"+record.grant:"");
const logicalAgent = (principal, session) => principal.startsWith("oauth:")
  ? digest("diabologenesis-agent-v1:"+principal) : Promise.resolve(session);
const validRedirect = raw => {
  try {
    const u = new URL(raw);
    return raw.length <= 2048 && !u.username && !u.password && !u.hash && (u.protocol === "https:" || (u.protocol === "http:" && ["127.0.0.1","localhost","[::1]"].includes(u.hostname)));
  } catch { return false; }
};
function route(url) {
  const m = url.pathname.match(/^\/(__mcp_ws|__mcp)\/([a-zA-Z0-9_-]+)(?:\/(register|authorize|token|revoke))?\/?$/);
  if (m && DEVICE.test(m[2]) && !(m[1] === "__mcp_ws" && m[3])) return {sid:m[2],action:m[1] === "__mcp_ws" ? "socket" : m[3] || "mcp"};
  const meta = url.pathname.match(/^\/\.well-known\/(oauth-protected-resource|oauth-authorization-server)\/__mcp\/([a-zA-Z0-9_-]+)\/?$/);
  if (meta && DEVICE.test(meta[2])) return {sid:meta[2],action:meta[1]};
  return null;
}
function urls(url, sid) {
  const resource = url.origin + "/__mcp/" + sid;
  return {resource, metadata:url.origin + "/.well-known/oauth-protected-resource/__mcp/" + sid};
}
async function readText(request, limit=MAX_BODY) {
  if (Number(request.headers.get("content-length")) > limit) throw new Error("too_large");
  const reader = request.body?.getReader();
  if (!reader) return "";
  let size = 0;
  const decoder = new TextDecoder("utf-8", {fatal:true});
  let output = "";
  try {
    for (;;) {
      const {value, done} = await reader.read();
      if (done) break;
      size += value.byteLength;
      if (size > limit) { await reader.cancel(); throw new Error("too_large"); }
      output += decoder.decode(value, {stream:true});
    }
    return output + decoder.decode();
  } finally { reader.releaseLock(); }
}
const bodyError = error => problem(error.message === "too_large" ? 413 : 400,"Invalid or oversized request");
function originAllowed(request,url) {
  const origin = request.headers.get("Origin");
  return !origin || origin === url.origin;
}
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === "/health" && request.method === "GET") return json({service:"DiaboloGenesis",version:"0.1.1",transport:"MCP Streamable HTTP",status:"ok"});
    const r = route(url);
    if (!r) return problem(404,"Not found");
    // Browser cross-origin requests are not part of this native transport.
    if (!originAllowed(request,url)) return problem(403,"Origin not allowed");
    if (r.action === "oauth-protected-resource") {
      const {resource} = urls(url,r.sid);
      return json({resource,authorization_servers:[resource],bearer_methods_supported:["header"],scopes_supported:["mcp"]});
    }
    if (r.action === "oauth-authorization-server") {
      const {resource} = urls(url,r.sid);
      return json({issuer:resource,authorization_endpoint:resource+"/authorize",token_endpoint:resource+"/token",registration_endpoint:resource+"/register",revocation_endpoint:resource+"/revoke",response_types_supported:["code"],grant_types_supported:["authorization_code","refresh_token"],code_challenge_methods_supported:["S256"],token_endpoint_auth_methods_supported:["none"],revocation_endpoint_auth_methods_supported:["none"],scopes_supported:["mcp"]});
    }
    return env.DEVICE_SESSIONS.get(env.DEVICE_SESSIONS.idFromName(r.sid)).fetch(request);
  }
};

export class DeviceSession {
  constructor(ctx,env) {
    this.ctx = ctx;
    this.env = env;
    this.pending = new Map();
    this.clients = new Map();
    this.serial = Promise.resolve();
    this.failures = {start:0,count:0};
    this.lastPresenceAt = 0;
    // Hibernation can discard JavaScript state while the device socket stays
    // connected. Preserve initialized clients (not in-flight calls).
    this.ready = ctx.blockConcurrencyWhile(async()=>{
      const stored = await ctx.storage.get("mcp_clients");
      this.clients = new Map(Array.isArray(stored)?stored:[]);
    });
  }
  // Serialize credential mutations. Calls themselves can be in flight in parallel.
  locked(fn) {
    const result = this.serial.then(fn,fn);
    this.serial = result.catch(()=>{});
    return result;
  }
  async saveClients() { await this.ctx.storage.put("mcp_clients",[...this.clients]); }
  async owner() { return await this.ctx.storage.get("owner"); }
  socket() { return this.ctx.getWebSockets().find(ws=>ws.deserializeAttachment()?.registered === true && ws.readyState === 1); }
  async fetch(request) {
    await this.ready;
    const url = new URL(request.url), r = route(url);
    if (!r || !originAllowed(request,url)) return problem(403,"Invalid route or origin");
    if (r.action === "socket") {
      if (request.method !== "GET" || request.headers.get("Upgrade")?.toLowerCase() !== "websocket") return problem(426,"WebSocket required");
      if (this.ctx.getWebSockets().length >= 4) return problem(429,"Too many sockets");
      const pair = new WebSocketPair();
      this.ctx.acceptWebSocket(pair[1]);
      pair[1].serializeAttachment({sid:r.sid,origin:url.origin,registered:false});
      setTimeout(()=>{if(!pair[1].deserializeAttachment()?.registered)try{pair[1].close(1008,"Registration timed out");}catch{}},15_000);
      return new Response(null,{status:101,webSocket:pair[0]});
    }
    if (r.action === "mcp") return this.mcp(request,url,r.sid);
    if (r.action === "register" && request.method === "POST") return this.registerClient(request);
    if (r.action === "authorize" && request.method === "GET") return this.authorize(url,r.sid);
    if (r.action === "token" && request.method === "POST") return this.token(request,url,r.sid);
    if (r.action === "revoke" && request.method === "POST") return this.revoke(request);
    return problem(405,"Method not allowed");
  }
  fail(ws,message) {
    try { send(ws,{type:"error",message}); ws.close(1008,"Protocol rejected"); } catch {}
  }
  abortSocket(ws, reason) {
    for (const [id,p] of this.pending) if (p.ws === ws) {
      this.pending.delete(id); clearTimeout(p.timer); p.resolve({error:reason});
    }
  }
  async webSocketMessage(ws, raw) {
    await this.ready;
    if (typeof raw !== "string" || encoder.encode(raw).byteLength > MAX_FRAME) return this.fail(ws,"Invalid frame");
    let m; try {m=JSON.parse(raw);} catch {return this.fail(ws,"Invalid JSON");}
    if (!object(m)) return this.fail(ws,"Invalid frame");
    const info=ws.deserializeAttachment();
    if (!info) return this.fail(ws,"Missing device session");
    if (m.type === "register") {
      if (info.registered || m.session !== info.sid || (!TOKEN.test(m.token || "") || !TOKEN.test(m.device_token || "") || m.token === m.device_token)) return this.fail(ws,"Invalid registration");
      return this.locked(async ()=>{
        const deviceHash=await digest(m.device_token), hash=await digest(m.token);
        const owner=await this.owner();
        if (owner && !equal(owner.deviceHash,deviceHash)) return this.fail(ws,"Session id is already in use");
        if (!owner || !equal(owner.hash,hash)) {
          await this.ctx.storage.put("owner",{deviceHash,hash,epoch:random()});
          this.clients.clear();
          await this.purgeGrants();
        }
        // Only the credential owner may replace a previous stale socket.
        for (const other of this.ctx.getWebSockets()) if (other!==ws && other.deserializeAttachment()?.registered) {
          this.abortSocket(other,"Device reconnected; outcome may be unknown");
          other.serializeAttachment({...other.deserializeAttachment(),registered:false});
          try {other.close(1000,"Replaced");} catch {}
        }
        ws.serializeAttachment({...info,registered:true});
        send(ws,{type:"registered",session:info.sid,mcp_url:info.origin+"/__mcp/"+info.sid});
        await this.presence();
        for (const [id,p] of await this.ctx.storage.list({prefix:"pending:"})) if (!p.decision && p.expires>Date.now()) send(ws,{type:"auth_request",auth_id:id.slice(8),client_name:p.name,client_id:p.client});
      });
    }
    if (!info.registered || this.socket()!==ws) return this.fail(ws,"Must register first");
    if (m.type === "ping") {
      send(ws,{type:"pong"});
      if (Date.now()-this.lastPresenceAt>=PRESENCE_INTERVAL) await this.presence();
      return;
    }
    if (m.type === "settings" && TOKEN.test(m.token || "")) {
      return this.locked(async ()=>{
        if (this.socket()!==ws) return;
        const hash=await digest(m.token), owner=await this.owner();
        if (!owner || equal(owner.deviceHash,hash)) return this.fail(ws,"Invalid bearer token");
        if (!equal(owner.hash,hash)) {
          await this.ctx.storage.put("owner",{deviceHash:owner.deviceHash,hash,epoch:random()});
          this.clients.clear(); this.abortSocket(ws,"Credentials rotated");
          await this.purgeGrants(); await this.presence();
        }
      });
    }
    if (m.type === "response") {
      const p=this.pending.get(m.id);
      if (p?.ws!==ws) return;
      this.pending.delete(m.id); clearTimeout(p.timer);
      p.resolve({response:m.response,initialized:m.initialized}); return;
    }
    if (m.type === "auth_decision" && OPAQUE.test(m.auth_id || "")) {
      return this.locked(async ()=>{
        if (this.socket()!==ws) return;
        const key="pending:"+m.auth_id, p=await this.ctx.storage.get(key);
        if (p && !p.decision && p.expires>Date.now()) await this.ctx.storage.put(key,{...p,decision:m.approved===true?"approved":"denied"});
      });
    }
    if (m.type === "revoke_all" || m.type === "revoke_client") {
      if (m.type==="revoke_client" && !OPAQUE.test(m.client_id || "")) return;
      return this.locked(async ()=>{
        if (this.socket()!==ws) return;
        await this.purgeGrants(m.type==="revoke_client"?m.client_id:null); await this.presence();
      });
    }
  }
  webSocketClose(ws) {
    this.abortSocket(ws,"Device disconnected; outcome may be unknown");
    // Hibernating sockets need an explicit close acknowledgement.
    try {ws.close(1000,"Closed");} catch {}
  }
  webSocketError(ws) { this.webSocketClose(ws); }
  async purgeGrants(client=null) {
    for (const prefix of ["pending:","code:","access:","refresh:"]) {
      const records=await this.ctx.storage.list({prefix});
      const keys=[...records].filter(([,v])=>!client||v.client===client).map(([key])=>key);
      if (keys.length) await this.ctx.storage.delete(keys);
    }
    for (const [id,c] of this.clients) if (c.oauth && (!client||c.oauth===client)) this.clients.delete(id);
    await this.saveClients();
  }
  async presence() {
    const ws=this.socket(); if (!ws) return;
    const now=Date.now();
    this.lastPresenceAt=now;
    for (const [id,c] of this.clients) if (now-c.lastSeen>CLIENT_TTL) this.clients.delete(id);
    const grants=await this.ctx.storage.list({prefix:"refresh:"});
    const names=new Map(), principalNames=new Map();
    for (const p of grants.values()) if (p.expires>now) {
      names.set(p.client,{client_id:p.client,name:p.name});
      principalNames.set(oauthPrincipal(p),label(p.name));
    }
    const agents=new Map();
    for (const [id,c] of this.clients) {
      // Migrate saved Beta 1 sessions without exposing or changing their
      // transport IDs. OAuth-approved names are canonical across reconnects.
      const agent=c.agent || await logicalAgent(c.principal,id);
      if (this.clients.get(id)!==c) continue;
      c.agent=agent;
      c.name=principalNames.get(c.principal)||c.name;
      if (now-c.lastSeen>=ONLINE_TTL) continue;
      const prior=agents.get(agent);
      if (!prior||prior.lastSeen<c.lastSeen) agents.set(agent,c);
    }
    await this.saveClients();
    // Do not publish identities revoked or removed during an async migration.
    const current=[...agents].filter(([id])=>[...this.clients.values()].some(c=>c.agent===id));
    if (this.socket()!==ws) return;
    try {send(ws,{type:"clients",agent_identity:true,clients:current.map(([id,c])=>({id,name:c.name,last_seen_ms:Math.max(0,now-c.lastSeen)})),oauth_clients:[...names.values()]});} catch {}
  }
  // Reinitialization must not exhaust the room. Retain several transport
  // sessions per grant for concurrency; evict only its oldest idle session.
  sessionRoom(principal, oauth, now) {
    for (const [id,c] of this.clients) if(now-c.lastSeen>CLIENT_TTL) this.clients.delete(id);
    if (oauth) {
      const own=[...this.clients].filter(([,c])=>c.principal===principal).sort((a,b)=>a[1].lastSeen-b[1].lastSeen);
      while (own.length>=MAX_SESSIONS_PER_AGENT || (this.clients.size>=MAX_CLIENTS&&own.length>0)) {
        const i=own.findIndex(([id])=>![...this.pending.values()].some(p=>p.transportSession===id));
        if (i<0) return false;
        this.clients.delete(own.splice(i,1)[0][0]);
      }
    }
    return this.clients.size<MAX_CLIENTS;
  }
  unauth(url,sid) {return json({error:"Authentication required"},401,{"WWW-Authenticate":'Bearer resource_metadata="'+urls(url,sid).metadata+'"'});}
  async authenticate(request) {
    const match=request.headers.get("Authorization")?.match(/^Bearer ([a-zA-Z0-9_-]{32,256})$/i);
    if (!match) return null;
    const hash=await digest(match[1]), owner=await this.owner();
    if (!owner) return null;
    if (equal(owner.hash,hash)) return {principal:"device:"+owner.epoch};
    const access=await this.ctx.storage.get("access:"+hash);
    if (access?.expires>Date.now() && access.epoch===owner.epoch) return {principal:oauthPrincipal(access),oauth:access.client,name:access.name};
    return null;
  }
  async dispatch(msg, client, agent, transportSession=null) {
    const ws=this.socket();
    if (!ws) return {error:"Device offline"};
    if (this.pending.size>=MAX_PENDING) return {error:"Worker queue full"};
    const id=random();
    return new Promise(resolve=>{
      const timer=setTimeout(()=>{this.pending.delete(id);resolve({error:"Device response timed out; outcome may be unknown"});},CALL_TIMEOUT);
      this.pending.set(id,{ws,resolve,timer,transportSession});
      // agent_session is kept as a compatibility alias for Beta 1 native
      // clients; it now carries the authenticated logical agent identity.
      try {send(ws,{type:"request",id,client,agent_id:agent,agent_session:agent,message:msg});}
      catch {clearTimeout(timer);this.pending.delete(id);resolve({error:"Device disconnected"});}
    });
  }
  async mcp(request,url,sid) {
    const now=Date.now();
    if(now-this.failures.start>60_000) this.failures={start:now,count:0};
    const auth=await this.authenticate(request);
    if(!auth){if(this.failures.count++>=60)return json({error:"Too many authentication failures"},429,{"Retry-After":"60"});return this.unauth(url,sid);}
    if(request.method==="HEAD") return empty(this.socket()?200:503);
    if(request.method==="GET") return empty(405,{Allow:"POST, DELETE, HEAD"});
    const id=request.headers.get("Mcp-Session-Id");
    const active=id?this.clients.get(id):null;
    if(id && (!active||active.principal!==auth.principal||now-active.lastSeen>CLIENT_TTL)) return problem(404,"MCP session expired; initialize again");
    if(request.method==="DELETE") {
      if(!active) return problem(400,"MCP session required");
      this.clients.delete(id);await this.saveClients();await this.presence();return empty(200);
    }
    if(request.method!=="POST") return problem(405,"Method not allowed");
    if(!request.headers.get("Content-Type")?.toLowerCase().startsWith("application/json")) return problem(415,"JSON required");
    let msg;try {msg=JSON.parse(await readText(request));} catch(e){return bodyError(e);}
    if(!object(msg)||msg.jsonrpc!=="2.0"||typeof msg.method!=="string"||(msg.id!==undefined&&typeof msg.id!=="number"&&typeof msg.id!=="string"))return rpcError(null,-32600,"Invalid request",400);
    const initialize=msg.method==="initialize";
    if(initialize&&(active||msg.id===undefined))return rpcError(msg.id,-32600,"Initialize without a session",400);
    if(!initialize&&!active)return problem(400,"Initialize an MCP session first");
    if(active) {
      const wasOffline=now-active.lastSeen>=ONLINE_TTL;
      active.lastSeen=now;
      active.agent=active.agent || await logicalAgent(active.principal,id);
      if (auth.oauth) active.name=label(auth.name);
      if (this.clients.get(id)!==active) return problem(404,"MCP session expired; initialize again");
      if (wasOffline||now-this.lastPresenceAt>=PRESENCE_INTERVAL) await this.presence();
      if (this.clients.get(id)!==active) return problem(404,"MCP session expired; initialize again");
    }
    if(msg.id===undefined)return empty(202);
    if(!this.socket())return rpcError(msg.id,-32001,"Device offline",503);
    if(initialize) {
      const result=await this.dispatch(msg,auth.name||"AI Client",null);
      if(result.error)return rpcError(msg.id,-32001,result.error,503);
      if(!object(result.response)||result.response.id!==msg.id)return rpcError(msg.id,-32603,"Invalid device response",502);
      if(!result.response.result)return json(result.response);
      // Do not resurrect a session if credentials were revoked during initialization.
      return this.locked(async()=>{
        const current=await this.authenticate(request);
        if(!current||current.principal!==auth.principal)return this.unauth(url,sid);
        if(!this.sessionRoom(auth.principal,auth.oauth,Date.now()))return rpcError(msg.id,-32002,"Client capacity reached",429);
        const session=random(),version=result.response.result.protocolVersion;
        const agent=await logicalAgent(auth.principal,session);
        const name=label(auth.oauth?auth.name:result.initialized||msg.params?.clientInfo?.name);
        this.clients.set(session,{name,agent,principal:auth.principal,oauth:auth.oauth,lastSeen:Date.now(),version});
        result.response.result.serverInfo={name:"diabologenesis",title:"DiaboloGenesis MCP",version:"0.1.1"};
        await this.presence();
        return json(result.response,200,{"Mcp-Session-Id":session,...(typeof version==="string"?{"Mcp-Protocol-Version":version}:{})});
      });
    }
    const version=request.headers.get("Mcp-Protocol-Version");
    if(version&&active.version&&version!==active.version)return problem(400,"MCP protocol version mismatch");
    // SSE keep-alives keep proxies and clients from timing out on editor work.
    if(msg.method==="tools/call"&&request.headers.get("Accept")?.includes("text/event-stream")) {
      const task=this.dispatch(msg,active.name,active.agent,id);
      let timer;
      const stream=new ReadableStream({
        start:controller=>{
          const write=text=>{try{controller.enqueue(encoder.encode(text));}catch{}};
          write(": DiaboloGenesis\n\n");
          timer=setInterval(()=>write(": keepalive\n\n"),8000);
          task.then(r=>{clearInterval(timer);const response=this.toRpc(msg,r);write("event: message\ndata: "+JSON.stringify(response)+"\n\n");try{controller.close();}catch{};});
        },
        cancel(){clearInterval(timer);}
      });
      return new Response(stream,{headers:{...baseHeaders,"Content-Type":"text/event-stream"}});
    }
    return json(this.toRpc(msg,await this.dispatch(msg,active.name,active.agent,id)));
  }
  toRpc(msg,r) {
    if(r.error||!object(r.response)||r.response.id!==msg.id)return {jsonrpc:"2.0",id:msg.id,error:{code:-32001,message:r.error||"Invalid device response"}};
    return r.response;
  }
  async room(prefix,cap=MAX_OAUTH) {
    const records=await this.ctx.storage.list({prefix}), now=Date.now();
    const expired=[...records].filter(([,v])=>v.expires<=now).map(([key])=>key);
    if(expired.length)await this.ctx.storage.delete(expired);
    return records.size-expired.length<cap;
  }
  async registerClient(request) {
    let m;try{m=JSON.parse(await readText(request,16_384));}catch(e){return bodyError(e);}
    if(!object(m)||!Array.isArray(m.redirect_uris)||m.redirect_uris.length<1||m.redirect_uris.length>8||!m.redirect_uris.every(x=>typeof x==="string"&&validRedirect(x))||(m.token_endpoint_auth_method&&m.token_endpoint_auth_method!=="none"))return problem(400,"invalid_client_metadata");
    return this.locked(async()=>{
      if(!await this.owner())return problem(503,"Device not registered");
      if(!await this.room("registration:"))return problem(429,"Client registration limit reached");
      const id=random(),name=label(m.client_name);
      await this.ctx.storage.put("registration:"+id,{name,redirects:m.redirect_uris,expires:Date.now()+REFRESH_TTL});
      return json({client_id:id,client_name:name,redirect_uris:m.redirect_uris,token_endpoint_auth_method:"none",grant_types:["authorization_code","refresh_token"],response_types:["code"],scope:"mcp"},201);
    });
  }
  authorize(url,sid) {
    return this.locked(async()=>{
      const q=url.searchParams, now=Date.now(), {resource}=urls(url,sid);
      const pending=q.get("pending");
      if(pending) {
        if(!OPAQUE.test(pending))return problem(400,"Invalid approval");
        const key="pending:"+pending,p=await this.ctx.storage.get(key);
        if(!p||p.expires<=now)return html("<h1>Approval expired</h1><p>Reconnect from your AI client.</p>",400);
        if(!p.decision)return html('<meta http-equiv="refresh" content="3"><h1>DiaboloGenesis</h1><p>Approve the connection in Serena on your phone. This page will update automatically.</p>');
        await this.ctx.storage.delete(key);
        if(p.decision!=="approved")return redirect(p.redirect,{error:"access_denied",state:p.state});
        if(!await this.room("code:"))return redirect(p.redirect,{error:"temporarily_unavailable",state:p.state});
        const code=random();
        await this.ctx.storage.put("code:"+await digest(code),{...p,expires:now+AUTH_TTL});
        return redirect(p.redirect,{code,state:p.state});
      }
      const client=q.get("client_id"),uri=q.get("redirect_uri"),challenge=q.get("code_challenge"),state=q.get("state");
      const c=OPAQUE.test(client||"")?await this.ctx.storage.get("registration:"+client):null;
      if(!c||c.expires<=now||!c.redirects.includes(uri))return problem(400,"Invalid client or redirect URI");
      if(q.get("response_type")!=="code"||q.get("code_challenge_method")!=="S256"||!/^[-_a-zA-Z0-9]{43}$/.test(challenge||"")||(q.has("resource")&&q.get("resource")!==resource)||(q.has("scope")&&q.get("scope")!=="mcp")||(state&&state.length>2048))return redirect(uri,{error:"invalid_request",state});
      const ws=this.socket(),owner=await this.owner();
      if(!ws||!owner)return redirect(uri,{error:"temporarily_unavailable",state});
      if(!await this.room("pending:",16))return redirect(uri,{error:"temporarily_unavailable",state});
      const id=random(),key="pending:"+id;
      await this.ctx.storage.put(key,{client,name:c.name,redirect:uri,challenge,state,epoch:owner.epoch,expires:now+AUTH_TTL});
      try{send(ws,{type:"auth_request",auth_id:id,client_name:c.name,client_id:client});}
      catch{await this.ctx.storage.delete(key);return redirect(uri,{error:"temporarily_unavailable",state});}
      return redirect(resource+"/authorize",{pending:id});
    });
  }
  async form(request) {
    if(!request.headers.get("Content-Type")?.toLowerCase().startsWith("application/x-www-form-urlencoded"))throw new Error("invalid_form");
    return new URLSearchParams(await readText(request,16_384));
  }
  async token(request,url,sid) {
    let form;try{form=await this.form(request);}catch(e){return bodyError(e);}
    return this.locked(async()=>{
      const grant=form.get("grant_type"),client=form.get("client_id"),owner=await this.owner(),now=Date.now(),{resource}=urls(url,sid);
      if(!owner||!OPAQUE.test(client||""))return problem(400,"invalid_grant");
      if(form.has("resource")&&form.get("resource")!==resource)return problem(400,"invalid_target");
      if(grant!=="authorization_code"&&grant!=="refresh_token")return problem(400,"unsupported_grant_type");
      const value=form.get(grant==="authorization_code"?"code":"refresh_token");
      if(!OPAQUE.test(value||""))return problem(400,"invalid_grant");
      const key=(grant==="authorization_code"?"code:":"refresh:")+await digest(value),record=await this.ctx.storage.get(key);
      if(!record||record.client!==client||record.expires<=now||record.epoch!==owner.epoch)return problem(400,"invalid_grant");
      if(grant==="authorization_code"){
        const verifier=form.get("code_verifier");
        if(!/^[a-zA-Z0-9._~-]{43,128}$/.test(verifier||"")||record.redirect!==form.get("redirect_uri")||!equal(record.challenge,await pkce(verifier)))return problem(400,"invalid_grant");
      }
      // Single-use authorization code and refresh rotation, serialized with revocation.
      await this.ctx.storage.delete(key);
      if(!await this.room("access:")||!await this.room("refresh:"))return problem(429,"Token capacity reached");
      const access=random(),refresh=random(),base={client,name:record.name,epoch:owner.epoch,
        // Refresh preserves the exact approval lineage. Older approvals
        // without a grant field remain on their legacy registration identity.
        ...(grant==="authorization_code"?{grant:random()}:record.grant?{grant:record.grant}:{})};
      await this.ctx.storage.put("access:"+await digest(access),{...base,expires:now+ACCESS_TTL});
      await this.ctx.storage.put("refresh:"+await digest(refresh),{...base,expires:now+REFRESH_TTL});
      const registration=await this.ctx.storage.get("registration:"+client);
      if(registration)await this.ctx.storage.put("registration:"+client,{...registration,expires:now+REFRESH_TTL});
      await this.presence();
      return json({access_token:access,token_type:"Bearer",expires_in:ACCESS_TTL/1000,refresh_token:refresh,scope:"mcp"});
    });
  }
  async revoke(request) {
    let form;try{form=await this.form(request);}catch(e){return bodyError(e);}
    return this.locked(async()=>{
      const token=form.get("token"),client=form.get("client_id");
      if(OPAQUE.test(token||"")&&OPAQUE.test(client||"")){
        const hash=await digest(token);
        const record=await this.ctx.storage.get("refresh:"+hash)||await this.ctx.storage.get("access:"+hash);
        if(record?.client===client){await this.purgeGrants(client);await this.presence();}
      }
      return empty(200);
    });
  }
}
