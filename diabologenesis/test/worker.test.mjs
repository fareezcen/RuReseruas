import test from "node:test";
import assert from "node:assert/strict";
import {writeFileSync} from "node:fs";
import worker,{DeviceSession} from "../src/worker.mjs";

const host="https://diabolo.example.workers.dev", sid="0123456789abcdef", otherSid="fedcba9876543210";
const resource=host+"/__mcp/"+sid, ownerToken="0123456789abcdef0123456789abcdef", attacker="a".repeat(32);
const deviceToken="d".repeat(64);
const verifier="x".repeat(64);
const challenge=Buffer.from(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(verifier))).toString("base64url");
class Storage {
  map=new Map();
  async get(key){return structuredClone(this.map.get(key));}
  async put(key,value){this.map.set(key,structuredClone(value));}
  async delete(keys){for(const key of [keys].flat())this.map.delete(key);}
  async list({prefix}){return new Map([...this.map].filter(([k])=>k.startsWith(prefix)).map(([k,v])=>[k,structuredClone(v)]));}
}
class Socket {
  readyState=1; frames=[]; attachment=null;
  constructor(relay,device=sid){this.relay=relay;this.attachment={sid:device,origin:host,registered:false};}
  serializeAttachment(a){this.attachment=structuredClone(a);}
  deserializeAttachment(){return structuredClone(this.attachment);}
  close(){this.readyState=3;}
  send(raw){
    const frame=JSON.parse(raw);this.frames.push(frame);
    if(frame.type==="request"&&this.auto!==false) {
      const {message}=frame;
      const result=message.method==="initialize"?{protocolVersion:"2025-03-26",serverInfo:{name:"rustudio"},capabilities:{tools:{}}}:message.method==="tools/list"?{tools:[{name:"session_info"}]}:{content:[{type:"text",text:"actual device response"}]};
      queueMicrotask(()=>this.relay.webSocketMessage(this,JSON.stringify({type:"response",id:frame.id,initialized:message.method==="initialize"?message.params?.clientInfo?.name:null,response:{jsonrpc:"2.0",id:message.id,result}})));
    }
  }
}
const make=()=>{
  const ctx={storage:new Storage(),sockets:[],getWebSockets(){return this.sockets.filter(w=>w.readyState===1);},blockConcurrencyWhile(fn){return fn();}};
  let relay=new DeviceSession(ctx,{});
  return {ctx,get relay(){return relay;},hibernate(){relay=new DeviceSession(ctx,{});for(const ws of ctx.sockets)ws.relay=relay;},socket(device=sid){const ws=new Socket(relay,device);ctx.sockets.push(ws);return ws;}};
};
const send=(relay,ws,value)=>relay.webSocketMessage(ws,JSON.stringify(value));
const register=async (h,ws=h.socket(),token=ownerToken,device=deviceToken)=>{await send(h.relay,ws,{type:"register",session:ws.attachment.sid,token,device_token:device,require_token:false});return ws;};
const request=(url,options={})=>new Request(url,options);
const post=(url,body,headers={})=>request(url,{method:"POST",headers:{"Content-Type":"application/json",...headers},body:JSON.stringify(body)});
const rpc=(h,message,token=ownerToken,session,headers={})=>h.relay.fetch(post(resource,{jsonrpc:"2.0",...message},{Authorization:"Bearer "+token,...(session?{"Mcp-Session-Id":session}:{}),...headers}));
const init=(h,token=ownerToken,name="Same AI")=>rpc(h,{id:1,method:"initialize",params:{clientInfo:{name},protocolVersion:"2025-03-26"}},token);
const form=(h,path,params)=>h.relay.fetch(request(resource+path,{method:"POST",headers:{"Content-Type":"application/x-www-form-urlencoded"},body:new URLSearchParams(params)}));

test("health, discovery routes, routing isolation, origin validation",async()=>{
  const ns={idFromName:x=>x,get:id=>({fetch:()=>new Response(id)})};
  const env={DEVICE_SESSIONS:ns};
  assert.equal((await (await worker.fetch(request(host+"/health"),env)).json()).service,"DiaboloGenesis");
  const metadata=await (await worker.fetch(request(host+"/.well-known/oauth-protected-resource/__mcp/"+sid),env)).json();
  assert.equal(metadata.resource,resource);assert.deepEqual(metadata.authorization_servers,[resource]);
  const as=await (await worker.fetch(request(host+"/.well-known/oauth-authorization-server/__mcp/"+sid),env)).json();
  assert.equal(as.token_endpoint,resource+"/token");assert.deepEqual(as.code_challenge_methods_supported,["S256"]);
  assert.equal(await (await worker.fetch(request(resource),env)).text(),sid);
  assert.equal(await (await worker.fetch(request(host+"/__mcp/"+otherSid),env)).text(),otherSid);
  assert.equal(await (await worker.fetch(request(host+"/__mcp_ws/"+sid),env)).text(),sid);
  assert.equal((await worker.fetch(request(resource,{headers:{Origin:"https://evil.example"}}),env)).status,403);
  assert.equal((await worker.fetch(request(host+"/__mcp/short"),env)).status,404);
});
test("registration proves ownership; no anonymous access and no session takeover",async()=>{
  const h=make();
  const first=await register(h);
  assert.equal(first.frames[0].mcp_url,resource);
  assert.equal((await h.relay.fetch(post(resource,{jsonrpc:"2.0",id:1,method:"initialize"}))).status,401);
  assert.equal((await init(h,attacker)).status,401);
  const evil=await register(h,h.socket(),ownerToken,attacker);
  assert.equal(evil.readyState,3);assert.equal(first.readyState,1);
  const invalid=h.socket(otherSid);
  await send(h.relay,invalid,{type:"register",session:sid,token:ownerToken,device_token:deviceToken});assert.equal(invalid.readyState,3);
  const second=await register(h);
  assert.equal(first.readyState,3);assert.equal(second.readyState,1);
  assert.notEqual((await h.ctx.storage.get("owner")).hash,ownerToken);
  assert.notEqual((await h.ctx.storage.get("owner")).deviceHash,deviceToken);
  const impostor=await register(h,h.socket(),ownerToken,ownerToken);
  assert.equal(impostor.readyState,3);
});
test("MCP initialize, native discovery, two same-name agent identities, hibernation, delete",async()=>{
  const h=make(),ws=await register(h);
  const first=await init(h), second=await init(h);
  assert.equal(first.status,200);
  assert.equal((await first.json()).result.serverInfo.name,"diabologenesis");
  const a=first.headers.get("Mcp-Session-Id"), b=second.headers.get("Mcp-Session-Id");
  assert.ok(a&&b&&a!==b);
  const list=await rpc(h,{id:2,method:"tools/list"},ownerToken,a);
  assert.equal((await list.json()).result.tools[0].name,"session_info");
  assert.equal((await rpc(h,{method:"notifications/initialized"},ownerToken,a)).status,202);
  await rpc(h,{id:3,method:"tools/call",params:{name:"session_info"}},ownerToken,b);
  const calls=ws.frames.filter(f=>f.type==="request"&&f.agent_session);
  assert.equal(calls[0].agent_session,a);assert.equal(calls[1].agent_session,b);
  assert.notEqual(calls[0].agent_session,calls[1].agent_session);
  h.hibernate();
  assert.equal((await rpc(h,{id:4,method:"tools/list"},ownerToken,a)).status,200);
  assert.equal((await h.relay.fetch(request(resource,{method:"DELETE",headers:{Authorization:"Bearer "+ownerToken,"Mcp-Session-Id":a}}))).status,200);
  assert.equal((await rpc(h,{id:4,method:"tools/list"},ownerToken,a)).status,404);
  assert.equal((await rpc(h,{id:4,method:"tools/list"},ownerToken)).status,400);
});
test("SSE forwards real result; pending call is bounded and reports disconnect without replay",async()=>{
  const h=make(),ws=await register(h),res=await init(h),session=res.headers.get("Mcp-Session-Id");
  const stream=await rpc(h,{id:2,method:"tools/call",params:{name:"session_info"}},ownerToken,session,{Accept:"application/json, text/event-stream"});
  assert.match(stream.headers.get("Content-Type"),/text\/event-stream/);
  assert.match(await stream.text(),/actual device response/);
  ws.auto=false;
  const awaitResult=rpc(h,{id:3,method:"tools/call",params:{name:"edit"}},ownerToken,session);
  // Authentication includes async hashing; do not assume it completes in 5ms
  // on a loaded CI runner. Wait for dispatch, with a bounded deadline.
  const deadline=Date.now()+5000;
  while(h.relay.pending.size===0&&Date.now()<deadline) {
    await new Promise(resolve=>setTimeout(resolve,10));
  }
  assert.equal(h.relay.pending.size,1);
  ws.close();h.relay.webSocketClose(ws);
  assert.match((await (await awaitResult).json()).error.message,/outcome may be unknown/);
  assert.equal(h.relay.pending.size,0);
  assert.equal((await rpc(h,{id:4,method:"tools/list"},ownerToken,session)).status,503);
});
test("OAuth registration, device approval, PKCE, one-use code, refresh rotation, cross-principal session isolation and revoke",async()=>{
  const h=make(),ws=await register(h),uri="https://ai.example/callback";
  const reg=await h.relay.fetch(post(resource+"/register",{client_name:"AI Agent",redirect_uris:[uri],token_endpoint_auth_method:"none"}));
  assert.equal(reg.status,201);const client=(await reg.json()).client_id;
  const query=new URLSearchParams({client_id:client,redirect_uri:uri,response_type:"code",code_challenge:challenge,code_challenge_method:"S256",state:"test-state",resource,scope:"mcp"});
  const auth=await h.relay.fetch(request(resource+"/authorize?"+query));assert.equal(auth.status,302);
  const pending=auth.headers.get("location");assert.match(pending,/pending=/);
  const frame=ws.frames.findLast(m=>m.type==="auth_request");assert.equal(frame.client_id,client);
  const wait=await h.relay.fetch(request(pending));assert.match(await wait.text(),/Approve the connection/);
  await send(h.relay,ws,{type:"auth_decision",auth_id:frame.auth_id,approved:true});
  const approved=await h.relay.fetch(request(pending));assert.equal(approved.status,302);
  const callback=new URL(approved.headers.get("location")),code=callback.searchParams.get("code");
  assert.equal(callback.searchParams.get("state"),"test-state");
  const params={grant_type:"authorization_code",client_id:client,code,redirect_uri:uri,code_verifier:verifier,resource};
  assert.equal((await form(h,"/token",{...params,code_verifier:"z".repeat(64)})).status,400);
  const issued=await form(h,"/token",params);assert.equal(issued.status,200);
  const tokens=await issued.json();
  assert.equal((await form(h,"/token",params)).status,400);
  const oauthInit=await init(h,tokens.access_token),a=oauthInit.headers.get("Mcp-Session-Id");
  assert.ok(a);assert.equal((await rpc(h,{id:2,method:"tools/list"},ownerToken,a)).status,404);
  const refreshed=await form(h,"/token",{grant_type:"refresh_token",client_id:client,refresh_token:tokens.refresh_token,resource});
  assert.equal(refreshed.status,200);const next=await refreshed.json();
  assert.equal((await form(h,"/token",{grant_type:"refresh_token",client_id:client,refresh_token:tokens.refresh_token})).status,400);
  assert.equal((await rpc(h,{id:2,method:"tools/list"},next.access_token,a)).status,200);
  await send(h.relay,ws,{type:"revoke_client",client_id:client});
  assert.equal((await init(h,next.access_token)).status,401);
  assert.equal((await init(h,tokens.access_token)).status,401);
  assert.equal((await init(h)).status,200);
});
test("reject invalid redirect, malformed RPC and mismatched protocol",async()=>{
  const h=make();await register(h);
  assert.equal((await h.relay.fetch(post(resource+"/register",{redirect_uris:["http://evil.example"]}))).status,400);
  const session=(await init(h)).headers.get("Mcp-Session-Id");
  assert.equal((await rpc(h,{id:2,method:"tools/list"},ownerToken,session,{"Mcp-Protocol-Version":"bad"})).status,400);
  assert.equal((await h.relay.fetch(post(resource,[{jsonrpc:"2.0",id:1,method:"initialize"}],{Authorization:"Bearer "+ownerToken}))).status,400);
});
test("token rotation revokes old owner credentials and initialized sessions",async()=>{
  const h=make(),ws=await register(h);
  const session=(await init(h)).headers.get("Mcp-Session-Id");
  await send(h.relay,ws,{type:"settings",token:attacker,require_token:false});
  assert.equal((await init(h,ownerToken)).status,401);
  assert.equal((await rpc(h,{id:2,method:"tools/list"},attacker,session)).status,404);
  assert.equal((await init(h,attacker)).status,200);
  // Rotation while offline succeeds with the original private device credential.
  ws.close();
  await register(h,h.socket(),ownerToken);
  assert.equal((await init(h,attacker)).status,401);
  assert.equal((await init(h,ownerToken)).status,200);
});

async function registerOAuth(h,name="OpenAI MCP (Codex)"){
  const uri="https://ai.example/callback";
  const res=await h.relay.fetch(post(resource+"/register",{client_name:name,redirect_uris:[uri],token_endpoint_auth_method:"none"}));
  assert.equal(res.status,201);
  return {client:(await res.json()).client_id,uri};
}
async function approveOAuth(h,ws,registration){
  const {client,uri}=registration;
  const query=new URLSearchParams({client_id:client,redirect_uri:uri,response_type:"code",code_challenge:challenge,code_challenge_method:"S256",state:"test-state",resource,scope:"mcp"});
  const auth=await h.relay.fetch(request(resource+"/authorize?"+query));
  assert.equal(auth.status,302);
  const pending=auth.headers.get("location");
  const frame=ws.frames.findLast(m=>m.type==="auth_request");assert.equal(frame.client_id,client);
  await send(h.relay,ws,{type:"auth_decision",auth_id:frame.auth_id,approved:true});
  const approved=await h.relay.fetch(request(pending));assert.equal(approved.status,302);
  const code=new URL(approved.headers.get("location")).searchParams.get("code");
  const issued=await form(h,"/token",{grant_type:"authorization_code",client_id:client,code,redirect_uri:uri,code_verifier:verifier,resource});
  assert.equal(issued.status,200);return issued.json();
}
async function openSession(h,token,name){
  const res=await init(h,token,name); assert.equal(res.status,200);
  const id=res.headers.get("Mcp-Session-Id");assert.ok(id);return id;
}
function toolFrame(ws,id){return ws.frames.findLast(f=>f.type==="request"&&f.message.id===id);}
function visible(ws){return ws.frames.findLast(f=>f.type==="clients").clients;}
const closeSession=(h,token,session)=>h.relay.fetch(request(resource,{method:"DELETE",headers:{Authorization:"Bearer "+token,"Mcp-Session-Id":session}}));

test("SERENA-001: three-stage workflow/agent identity survives session churn, refresh and hibernation",async()=>{
  const h=make(),ws=await register(h),reg=await registerOAuth(h);
  let tokens=await approveOAuth(h,ws,reg);
  const frames=[],transportSessions=new Set();
  for(let stage=0;stage<3;stage++){
    for(const [step,name,args] of [[0,"genesis_team",{action:"claim"}],[1,"run_luau",{code:"return 1"}],[2,"genesis_team",{action:"update",task:stage+1,status:"done"}]]){
      const session=await openSession(h,tokens.access_token,"Different initialize display "+stage+"-"+step);
      transportSessions.add(session);
      const id=100+stage*3+step;
      const response=await rpc(h,{id,method:"tools/call",params:{name,arguments:args}},tokens.access_token,session,step===1?{Accept:"text/event-stream"}:{});
      assert.equal(response.status,200);await response.text();
      const f=toolFrame(ws,id);assert.equal(f.agent_id,f.agent_session);assert.match(f.agent_id,/^[a-f0-9]{64}$/);
      frames.push({stage,step,name:f.client,agent:f.agent_id});
      assert.equal(visible(ws).length,1);
      if(stage===0&&step===0){
        const refreshed=await form(h,"/token",{grant_type:"refresh_token",client_id:reg.client,refresh_token:tokens.refresh_token,resource});
        assert.equal(refreshed.status,200);tokens=await refreshed.json();
        h.hibernate();
        assert.equal((await rpc(h,{id:99,method:"tools/list"},tokens.access_token,session)).status,200);
      }
    }
  }
  assert.equal(transportSessions.size,9);
  assert.equal(new Set(frames.map(f=>f.agent)).size,1);
  assert.equal(new Set(frames.map(f=>f.name)).size,1);
  assert.equal(visible(ws)[0].id,frames[0].agent);
  // CI hands these actual forwarded identities to Rust's real Team state test.
  if(process.env.SERENA_IDENTITY_FIXTURE) writeFileSync(process.env.SERENA_IDENTITY_FIXTURE,JSON.stringify(frames));
  // A frequently reinitialized client does not exhaust the device's room.
  for(let i=0;i<40;i++)await openSession(h,tokens.access_token);
  assert.ok(h.relay.clients.size<=8);assert.equal(visible(ws).length,1);
});

test("SERENA-001: independent approved grants stay isolated, including same OAuth registration and name",async()=>{
  const h=make(),ws=await register(h),reg=await registerOAuth(h);
  const a=await approveOAuth(h,ws,reg),b=await approveOAuth(h,ws,reg);
  const sa=await openSession(h,a.access_token),sb=await openSession(h,b.access_token);
  assert.equal((await rpc(h,{id:10,method:"tools/list"},b.access_token,sa)).status,404);
  await rpc(h,{id:11,method:"tools/call",params:{name:"genesis_team",arguments:{action:"claim"}}},a.access_token,sa);
  await rpc(h,{id:12,method:"tools/call",params:{name:"genesis_team",arguments:{action:"claim"}}},b.access_token,sb);
  assert.notEqual(toolFrame(ws,11).agent_id,toolFrame(ws,12).agent_id);
  assert.equal(visible(ws).length,2);
  assert.equal((await closeSession(h,a.access_token,sa)).status,200);
  assert.equal(visible(ws).length,1);assert.equal(visible(ws)[0].id,toolFrame(ws,12).agent_id);
});

test("SERENA-001: legacy grant migration, multi-session disconnect and stale presence",async()=>{
  const h=make(),ws=await register(h),reg=await registerOAuth(h);
  let t=await approveOAuth(h,ws,reg);
  // Simulate pre-hotfix stored credentials that have no grant field.
  for(const prefix of ["access:","refresh:"]){for(const [key,record] of await h.ctx.storage.list({prefix})){delete record.grant;await h.ctx.storage.put(key,record);}}
  const a=await openSession(h,t.access_token,"Legacy agent label");
  const legacy=await h.ctx.storage.get("mcp_clients");
  for(const [,record] of legacy){delete record.agent;record.name="Legacy agent label";}
  await h.ctx.storage.put("mcp_clients",legacy);h.hibernate();
  const b=await openSession(h,t.access_token,"New initialize label");
  assert.equal(visible(ws).length,1);
  const stable=visible(ws)[0].id;assert.equal(visible(ws)[0].name,"OpenAI MCP (Codex)");
  const refreshed=await form(h,"/token",{grant_type:"refresh_token",client_id:reg.client,refresh_token:t.refresh_token,resource});
  assert.equal(refreshed.status,200);t=await refreshed.json();
  assert.equal((await rpc(h,{id:21,method:"tools/call",params:{name:"genesis_team"}},t.access_token,a)).status,200);
  assert.equal(toolFrame(ws,21).agent_id,stable);
  assert.equal((await closeSession(h,t.access_token,a)).status,200);
  assert.equal(visible(ws).length,1);
  h.relay.clients.get(b).lastSeen=Date.now()-11*60_000;h.relay.lastPresenceAt=0;
  await send(h.relay,ws,{type:"ping"});
  assert.equal(visible(ws).length,0);
  assert.equal((await rpc(h,{id:22,method:"tools/call",params:{name:"genesis_team"}},t.access_token,b)).status,200);
  assert.equal(visible(ws).length,1);assert.equal(visible(ws)[0].id,stable);
  assert.equal((await closeSession(h,t.access_token,b)).status,200);assert.equal(visible(ws).length,0);
});
