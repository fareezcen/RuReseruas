import test from "node:test";
import assert from "node:assert/strict";
import {Miniflare,convertV4MiniflareOptions} from "miniflare";
import {fileURLToPath} from "node:url";

const host="https://diabologenesis.test";
const deviceSecret="d".repeat(64),bearer="b".repeat(32);
test("Cloudflare workerd: WebSocket upgrade, isolated Durable Objects, MCP initialization and live tool result", {timeout:20_000}, async()=>{
  const mf=new Miniflare(convertV4MiniflareOptions({
    modules:true,
    scriptPath:fileURLToPath(new URL("../src/worker.mjs",import.meta.url)),
    compatibilityDate:"2025-10-01",
    durableObjects:{DEVICE_SESSIONS:{className:"DeviceSession",useSQLite:true}},
  }));
  const sockets=[];
  try {
    const health=await mf.dispatchFetch(host+"/health");
    assert.equal((await health.json()).service,"DiaboloGenesis");
    const enroll=async(sid,toolText)=>{
      const response=await mf.dispatchFetch(host+"/__mcp_ws/"+sid,{headers:{Upgrade:"websocket"}});
      assert.equal(response.status,101);
      const ws=response.webSocket;assert.ok(ws);ws.accept();sockets.push(ws);
      const registered=new Promise((resolve,reject)=>{
        const timeout=setTimeout(()=>reject(Error("Device registration timed out")),5000);
        ws.addEventListener("message",event=>{
          const frame=JSON.parse(event.data);
          if(frame.type==="registered"){clearTimeout(timeout);resolve(frame);}
          if(frame.type==="error"){clearTimeout(timeout);reject(Error(frame.message));}
          if(frame.type==="request"){
            const {message}=frame;
            const result=message.method==="initialize"?{protocolVersion:"2025-03-26",serverInfo:{name:"simulated-native-editor"},capabilities:{tools:{}}}:{content:[{type:"text",text:toolText}]};
            ws.send(JSON.stringify({type:"response",id:frame.id,initialized:message.method==="initialize"?"AI Runtime":null,response:{jsonrpc:"2.0",id:message.id,result}}));
          }
        });
      });
      ws.send(JSON.stringify({type:"register",session:sid,token:bearer,device_token:deviceSecret}));
      assert.equal((await registered).mcp_url,host+"/__mcp/"+sid);
    };
    const a="a".repeat(16),b="b".repeat(16);
    await enroll(a,"editor A");
    await enroll(b,"editor B");
    const rpc=(device,body,session,credential=bearer,accept="application/json")=>mf.dispatchFetch(host+"/__mcp/"+device,{method:"POST",headers:{Authorization:"Bearer "+credential,"Content-Type":"application/json",Accept:accept,...(session?{"Mcp-Session-Id":session}:{})},body:JSON.stringify({jsonrpc:"2.0",...body})});
    const initA=await rpc(a,{id:1,method:"initialize",params:{clientInfo:{name:"AI Runtime"}}});
    const initB=await rpc(b,{id:1,method:"initialize",params:{clientInfo:{name:"AI Runtime"}}});
    assert.equal(initA.status,200);assert.equal(initB.status,200);
    const sa=initA.headers.get("Mcp-Session-Id"),sb=initB.headers.get("Mcp-Session-Id");
    assert.ok(sa&&sb&&sa!==sb);
    assert.equal((await rpc(b,{id:2,method:"tools/list"},sa)).status,404);
    assert.equal((await rpc(a,{id:2,method:"tools/list"},sa,"z".repeat(32))).status,401);
    const call={id:3,method:"tools/call",params:{name:"session_info"}};
    const ra=await rpc(a,call,sa,bearer,"text/event-stream, application/json");
    assert.match(ra.headers.get("Content-Type"),/text\/event-stream/);
    assert.match(await ra.text(),/editor A/);
    const rb=await rpc(b,call,sb);
    assert.equal((await rb.json()).result.content[0].text,"editor B");
  } finally {
    for(const ws of sockets)try{ws.close(1000,"test done");}catch{}
    await mf.dispose();
  }
});
