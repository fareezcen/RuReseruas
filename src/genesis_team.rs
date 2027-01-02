//! Bounded, project-scoped agent coordination and CPU-only mesh workspace.
//! Authenticated agent identity comes from the MCP transport, never tool arguments.
use serde_json::{json, Value as J};
use std::collections::{BTreeMap, VecDeque};
use std::io::Cursor;
use super::mcp::server::ToolResult;

const MAX_AGENTS: usize = 24;
const MAX_MESSAGES: usize = 160;
const MAX_TASKS: usize = 64;
const MAX_WORKFLOW_STAGES: usize = 8;
const MAX_VERTICES: usize = 4096;
const MAX_TRIANGLES: usize = 8192;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct Agent {
    role: String,
    editor: String,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Task {
    id: u64,
    from: String,
    to: String,
    text: String,
    status: String,
    #[serde(default)]
    after: Option<u64>,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct WorkflowStage {
    role: String,
    text: String,
}
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Workflow {
    stages: VecDeque<WorkflowStage>,
    active: Option<u64>,
    total: usize,
    completed: usize,
    state: String,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Mesh {
    vertices: Vec<[f32; 3]>,
    triangles: Vec<[usize; 3]>,
    yaw: f32,
    pitch: f32,
    revision: u64,
}
impl Default for Mesh {
    fn default() -> Self {
        Self { vertices: Vec::new(), triangles: Vec::new(), yaw: 0.7, pitch: 0.5, revision: 0 }
    }
}
#[derive(Default)]
pub(crate) struct Team {
    agents: BTreeMap<String, Agent>,
    messages: VecDeque<J>,
    tasks: VecDeque<Task>,
    next: u64,
    meshes: BTreeMap<String, Mesh>,
    draft: String,
    target: String,
    workflow: Workflow,
    workflow_draft: String,
    workflow_notice: String,
    snapshot: Option<(String, Vec<u8>)>,
    preview: Option<egui::TextureHandle>,
    notes: BTreeMap<String,String>,
    saved_assets: BTreeMap<String,BTreeMap<String,Mesh>>,
}
fn field<'a>(a: &'a J, k: &str) -> Result<&'a str, String> {
    a[k].as_str().filter(|s| !s.is_empty() && s.len() <= 2048).ok_or_else(|| format!("Invalid {k}"))
}
pub(crate) fn group_name(name: &str) -> &str {
    name.rsplit_once(" · #").map_or(name, |(name, _)| name)
}
pub(crate) fn session_valid(id: &str) -> bool {
    id.rsplit_once(" · #").is_some_and(|(_, s)| s.len() == 24 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}
impl Team {
    pub(crate) fn checkpoint(&self) -> J {
        json!({"schema":1,"agents":self.agents,"tasks":self.tasks,"messages":self.messages,"next":self.next,"workflow":self.workflow,"notes":self.notes,"meshes":self.meshes,"saved_assets":self.saved_assets})
    }
    pub(crate) fn restore(v:J)->Result<Self,String>{
        fn parse<T:serde::de::DeserializeOwned>(v:&J,k:&str)->Result<T,String>{serde_json::from_value(v[k].clone()).map_err(|e|e.to_string())}
        if v["schema"]!=1 {return Err("Unknown checkpoint version".into());}
        let mut t=Self::default();
        t.agents=parse(&v,"agents")?;t.tasks=parse(&v,"tasks")?;t.messages=parse(&v,"messages")?;t.next=parse(&v,"next")?;
        t.workflow=parse(&v,"workflow")?;t.notes=parse(&v,"notes")?;t.meshes=parse(&v,"meshes")?;
        if v.get("saved_assets").is_some(){t.saved_assets=parse(&v,"saved_assets")?;}
        if t.agents.len()>MAX_AGENTS || t.tasks.len()>MAX_TASKS || t.messages.len()>MAX_MESSAGES ||
           t.notes.len()>64 || t.saved_assets.values().map(|a|a.len()).sum::<usize>()>32 || t.saved_assets.values().flat_map(|a|a.values()).any(|m|m.vertices.len()>MAX_VERTICES||m.triangles.len()>MAX_TRIANGLES||m.triangles.iter().flatten().any(|i|*i>=m.vertices.len())) || t.meshes.len()>MAX_AGENTS || t.workflow.stages.len()>MAX_WORKFLOW_STAGES ||
           t.meshes.values().any(|m|m.vertices.len()>MAX_VERTICES||m.triangles.len()>MAX_TRIANGLES||
               m.triangles.iter().flatten().any(|i|*i>=m.vertices.len())) {return Err("Invalid checkpoint bounds".into());}
        // A crashed process may have applied a write before reporting completion.
        // Recover blocked, never replay mutations automatically.
        if t.workflow.active.is_some() || t.workflow.state=="running" {
            t.workflow.state="blocked".into();
            t.workflow_notice="Recovered workflow. Verify existing edits before resuming or releasing its task.".into();
        }
        Ok(t)
    }
    pub(crate) fn brain(&mut self,id:&str,a:&J,write:bool)->ToolResult{
        if let Err(e)=self.enroll(id){return ToolResult::error(e);}
        let action=a["action"].as_str().unwrap_or("list");
        match action {
            "list"|"search"=>{
                let q=a["query"].as_str().unwrap_or("").to_lowercase();
                ToolResult::json(&json!({"notes":self.notes.iter().filter(|(k,v)|q.is_empty()||k.to_lowercase().contains(&q)||v.to_lowercase().contains(&q)).map(|(k,v)|json!({"key":k,"text":v})).collect::<Vec<_>>()}))
            },
            "remember" if write=>{
                let k=match field(a,"key"){Ok(k) if k.len()<=100=>k,_=>return ToolResult::error("Key must be 1–100 bytes".to_string())};
                let v=match field(a,"text"){Ok(v)=>v,Err(e)=>return ToolResult::error(e)};
                if self.notes.len()>=64 && !self.notes.contains_key(k){return ToolResult::error("Project memory full; owner may remove old notes".to_string());}
                self.notes.insert(k.into(),v.into());
                ToolResult::json(&json!({"saved":k}))
            },
            _=>ToolResult::error("Unsupported memory action or permission".to_string()),
        }
    }
    pub(crate) fn brain_ui(&mut self,ui:&mut egui::Ui){
        ui.heading("Serena Brain");
        ui.label("Project notes · shared with authorized agents. Never store credentials.");
        let mut remove=None;
        egui::ScrollArea::vertical().max_height(220.).show(ui,|ui|{
            for (key,text) in &self.notes {
                ui.horizontal(|ui|{ui.strong(key);if ui.small_button("Delete").clicked(){remove=Some(key.clone());}});
                ui.label(text);
            }
        });
        if let Some(key)=remove{self.notes.remove(&key);}
        if ui.button("Copy notes as JSON").clicked(){ui.ctx().copy_text(serde_json::to_string_pretty(&self.notes).unwrap_or_default());}
    }

    fn enroll(&mut self, id: &str) -> Result<(), String> {
        if !session_valid(id) { return Err("Unique MCP session required; initialize with the updated Genesis relay.".into()); }
        if !self.agents.contains_key(id) {
            if self.agents.len() >= MAX_AGENTS { return Err("Agent limit reached; remove inactive agents in RuOrganize.".into()); }
            self.agents.insert(id.into(), Agent { role: "Worker".into(), editor: "RuStudio".into() });
        }
        Ok(())
    }
    fn push(&mut self, from: &str, to: &str, text: &str) {
        self.next += 1;
        if self.messages.len() >= MAX_MESSAGES { self.messages.pop_front(); }
        self.messages.push_back(json!({"id":self.next,"from":from,"to":to,"text":text}));
    }
    fn assign(&mut self, from: &str, to: &str, text: &str) -> Result<u64,String> {self.assign_after(from,to,text,None)}
    fn assign_after(&mut self, from:&str,to:&str,text:&str,after:Option<u64>)->Result<u64,String>{
        if after.is_some_and(|id|!self.tasks.iter().any(|t|t.id==id)){return Err("Unknown dependency task".into());}
        if !self.agents.contains_key(to) { return Err("Unknown agent".into()); }
        if self.tasks.len() >= MAX_TASKS {
            if let Some(i) = self.tasks.iter().position(|t| (t.status == "done" || t.status == "failed") && !self.tasks.iter().any(|q|q.after==Some(t.id))) { self.tasks.remove(i); }
            else { return Err("Task queue full".into()); }
        }
        self.next += 1;
        let id = self.next;
        self.tasks.push_back(Task { id, from: from.into(), to: to.into(), text: text.into(), status: "queued".into(),after });
        self.push(from, to, text);
        Ok(id)
    }
    fn start_workflow(&mut self, input: &str) -> Result<(), String> {
        if matches!(self.workflow.state.as_str(), "running" | "paused" | "blocked") {
            return Err("Stop or finish the current workflow first".into());
        }
        let mut stages = VecDeque::new();
        for line in input.lines().filter(|line| !line.trim().is_empty()) {
            let (role, text) = line.split_once('|').ok_or("Use Role | task on each line")?;
            let (role, text) = (role.trim(), text.trim());
            if !["Any","Director","Worker","Modeler","Builder","Programmer","QA"].contains(&role)
                || text.is_empty() || text.len() > 2048 || stages.len() >= MAX_WORKFLOW_STAGES {
                return Err("Invalid stage: choose a role, use 1–2048 bytes, max 8 stages".into());
            }
            stages.push_back(WorkflowStage {role:role.into(),text:text.into()});
        }
        if stages.is_empty() { return Err("Add at least one stage".into()); }
        self.workflow = Workflow {total:stages.len(), stages, active:None, completed:0,state:"running".into()};
        self.push("Owner","*","Autonomous workflow started. Poll genesis_team action claim between work steps.");
        Ok(())
    }
    fn workflow_status(&self) -> J {
        json!({"state":self.workflow.state,"completed":self.workflow.completed,
            "total":self.workflow.total,"active_task":self.workflow.active,
            "next_role":self.workflow.stages.front().map(|s|s.role.as_str())})
    }
    fn claim_workflow(&mut self, id: &str) -> Result<J,String> {
        if self.workflow.state != "running" { return Ok(json!({"task":null,"workflow":self.workflow_status()})); }
        if let Some(active) = self.workflow.active {
            let task = self.tasks.iter().find(|t|t.id==active);
            if let Some(t) = task.filter(|t|t.to==id) {
                return Ok(json!({"task":{"id":t.id,"text":t.text,"status":t.status},"workflow":self.workflow_status()}));
            }
            return Ok(json!({"task":null,"workflow":self.workflow_status()}));
        }
        let Some(stage) = self.workflow.stages.front().cloned() else {
            return Ok(json!({"task":null,"workflow":self.workflow_status()}));
        };
        if stage.role != "Any" && stage.role != self.agents[id].role {
            return Ok(json!({"task":null,"workflow":self.workflow_status()}));
        }
        if self.tasks.iter().any(|t|t.to==id && (t.status=="queued" || t.status=="working")) {
            return Ok(json!({"task":null,"workflow":self.workflow_status(),"notice":"Finish your existing task first"}));
        }
        let task = self.assign("Workflow",id,&stage.text)?;
        self.tasks.back_mut().unwrap().status="working".into();
        self.workflow.active=Some(task);
        Ok(json!({"task":{"id":task,"text":stage.text,"status":"working"},"workflow":self.workflow_status()}))
    }
    fn finish_workflow_task(&mut self, task:u64, status:&str) {
        if self.workflow.active != Some(task) {return;}
        match status {
            "done" => {
                self.workflow.active=None;
                self.workflow.stages.pop_front();
                self.workflow.completed+=1;
                if self.workflow.stages.is_empty() {self.workflow.state="completed".into();}
                self.push("Workflow","*", "Stage completed. Poll claim for the next eligible stage.");
            }
            "failed" => {
                self.workflow.active=None;
                self.workflow.state="blocked".into();
                self.push("Workflow","*", "Stage failed; owner must retry or stop the workflow.");
            }
            _ => {}
        }
    }
    fn offline_workflow_owner(&self, connected:&[String]) -> Option<u64> {
        self.workflow.active.filter(|active|self.tasks.iter().any(|t|
            t.id==*active && t.status=="working" && !connected.contains(&t.to)))
    }
    fn release_offline_workflow(&mut self, connected:&[String]) -> bool {
        let Some(active)=self.offline_workflow_owner(connected) else {return false;};
        if let Some(t)=self.tasks.iter_mut().find(|t|t.id==active) {t.status="failed".into();}
        self.finish_workflow_task(active,"failed");
        true
    }
    fn stop_workflow(&mut self) {
        if let Some(id)=self.workflow.active.take() {
            let owner=self.tasks.iter_mut().find(|t|t.id==id).map(|t|{
                t.status="failed".into(); t.to.clone()
            });
            if let Some(owner)=owner {self.push("Workflow",&owner,"Owner stopped workflow. Stop work on this task.");}
        }
        self.workflow.state="stopped".into();
        self.workflow.stages.clear();
    }
    pub(crate) fn location(&self, id: &str) -> &str {
        self.agents.get(id).map_or("RuStudio", |a| a.editor.as_str())
    }
    pub(crate) fn touch_studio(&mut self, id: &str) {
        if let Some(a) = self.agents.get_mut(id) { a.editor = "RuStudio".into(); }
    }
    pub(crate) fn call(&mut self, id: &str, args: &J) -> ToolResult {
        match self.call_inner(id, args) { Ok(j) => ToolResult::json(&j), Err(e) => ToolResult::error(e) }
    }
    fn call_inner(&mut self, id: &str, a: &J) -> Result<J, String> {
        self.enroll(id)?;
        match field(a,"action")? {
            "register" | "list" => Ok(json!({"self":id,"role":self.agents[id].role,"agents":self.agents.iter().map(|(id,a)|json!({"id":id,"role":a.role,"editor":a.editor})).collect::<Vec<_>>()})),
            "switch" => {
                let editor = field(a,"editor")?;
                if !["RuStudio","RuMeshier","RuOrganize"].contains(&editor) { return Err("Unknown editor".into()); }
                self.agents.get_mut(id).unwrap().editor = editor.into();
                Ok(json!({"editor":editor}))
            }
            "message" => {
                let to = field(a,"to")?;
                if to != "*" && !self.agents.contains_key(to) { return Err("Unknown recipient".into()); }
                self.push(id,to,field(a,"text")?);
                Ok(json!({"sent":true}))
            }
            "inbox" => {
                let after = a["after"].as_u64().unwrap_or(0);
                Ok(json!({"messages":self.messages.iter().filter(|m|m["id"].as_u64().unwrap_or(0)>after && (m["to"]==id || m["to"]=="*" || m["from"]==id)).collect::<Vec<_>>(),"cursor":self.next}))
            }
            "assign" => {
                if self.agents[id].role != "Director" { return Err("Only the user-selected Director may delegate".into()); }
                let task = self.assign_after(id,field(a,"to")?,field(a,"text")?,a["after_task"].as_u64())?;
                Ok(json!({"task":task}))
            }
            "workflow" => Ok(self.workflow_status()),
            "claim" => self.claim_workflow(id),
            "tasks" => Ok(json!({"tasks":self.tasks.iter().filter(|t| t.to==id || t.from==id || self.agents[id].role=="Director").map(|t|json!({"id":t.id,"from":t.from,"to":t.to,"text":t.text,"status":t.status,"after_task":t.after})).collect::<Vec<_>>()})),
            "update" => {
                let task = a["task"].as_u64().ok_or("Missing task ID")?;
                let status = field(a,"status")?;
                if !["working","done","failed"].contains(&status) {return Err("Invalid status".into());}
                let dependency=self.tasks.iter().find(|t|t.id==task&&t.to==id).ok_or("Task not assigned to this agent")?.after;
                if status!="failed" && dependency.is_some_and(|d|!self.tasks.iter().any(|t|t.id==d&&t.status=="done")){return Err("Dependency is not complete".into());}
                let t = self.tasks.iter_mut().find(|t| t.id==task && t.to==id).ok_or("Task not assigned to this agent")?;
                // A lost completion response must not advance the workflow twice.
                // Only the assigned agent may idempotently retry the same terminal update.
                if t.status=="done" || t.status=="failed" {
                    if t.status==status {return Ok(json!({"updated":task,"already_reported":true}));}
                    return Err("Task closed".into());
                }
                t.status=status.into();
                self.finish_workflow_task(task,status);
                Ok(json!({"updated":task}))
            }
            _ => Err("Unknown action".into()),
        }
    }
    pub(crate) fn mesh(&mut self, id: &str, a: &J) -> ToolResult {
        match self.mesh_inner(id,a) { Ok(r)=>r, Err(e)=>ToolResult::error(e) }
    }
    fn mesh_inner(&mut self, id: &str, a: &J) -> Result<ToolResult,String> {
        self.enroll(id)?;
        self.agents.get_mut(id).unwrap().editor = "RuMeshier".into();
        let action=field(a,"action")?;
        if action=="list_assets" {
            return Ok(ToolResult::json(&json!({"assets":self.saved_assets.get(id).map(|a|a.keys().collect::<Vec<_>>()).unwrap_or_default()})));
        }
        if matches!(action,"save_asset"|"load_asset"|"delete_asset"){
            let name=field(a,"name")?;
            if name.len()>64 {return Err("Asset name too long".into());}
            match action {
                "save_asset"=>{
                    let count=self.saved_assets.values().map(|a|a.len()).sum::<usize>();
                    let list=self.saved_assets.entry(id.into()).or_default();
                    if (count>=32 || list.len()>=8) && !list.contains_key(name){return Err("Saved asset budget exceeded".into());}
                    let mesh=self.meshes.get(id).filter(|m|!m.triangles.is_empty()).ok_or("No mesh to save")?;
                    list.insert(name.into(),mesh.clone());
                },
                "load_asset"=>{
                    let mesh=self.saved_assets.get(id).and_then(|a|a.get(name)).ok_or("Unknown asset")?.clone();
                    self.meshes.insert(id.into(),mesh);
                },
                _=>{if let Some(list)=self.saved_assets.get_mut(id){list.remove(name);}}
            }
            return Ok(ToolResult::json(&json!({"asset":name,"action":action})));
        }
        let mesh = self.meshes.entry(id.into()).or_default();
        match action {
            "cube" => {
                mesh.vertices=vec![[-1.,-1.,-1.],[1.,-1.,-1.],[1.,1.,-1.],[-1.,1.,-1.],[-1.,-1.,1.],[1.,-1.,1.],[1.,1.,1.],[-1.,1.,1.]];
                mesh.triangles=vec![[0,2,1],[0,3,2],[4,5,6],[4,6,7],[0,1,5],[0,5,4],[1,2,6],[1,6,5],[2,3,7],[2,7,6],[3,0,4],[3,4,7]];
            }
            "set" => {
                let vs = a["vertices"].as_array().ok_or("vertices must be an array")?;
                let ts = a["triangles"].as_array().ok_or("triangles must be an array")?;
                if vs.is_empty() || vs.len()>MAX_VERTICES || ts.is_empty() || ts.len()>MAX_TRIANGLES { return Err("Geometry exceeds mobile mesh limits or is empty".into()); }
                let vertices = vs.iter().map(|v| {
                    let arr=v.as_array().filter(|v|v.len()==3).ok_or("Vertex must have three coordinates")?;
                    let mut p=[0.;3];
                    for i in 0..3 {p[i]=arr[i].as_f64().filter(|n| n.is_finite() && n.abs()<=10000.).ok_or("Invalid coordinate")? as f32;}
                    Ok::<_,&str>(p)
                }).collect::<Result<Vec<_>,_>>()?;
                let triangles = ts.iter().map(|t| {
                    let arr=t.as_array().filter(|v|v.len()==3).ok_or("Triangle must have three indices")?;
                    let mut p=[0;3];
                    for i in 0..3 {p[i]=arr[i].as_u64().filter(|n|*n<vertices.len() as u64).ok_or("Invalid vertex index")? as usize;}
                    if p[0]==p[1] || p[0]==p[2] || p[1]==p[2] {return Err("Degenerate triangle");}
                    Ok(p)
                }).collect::<Result<Vec<_>,_>>()?;
                mesh.vertices=vertices; mesh.triangles=triangles;
            }
            "pyramid" => {
                mesh.vertices=vec![[-1.,0.,-1.],[1.,0.,-1.],[1.,0.,1.],[-1.,0.,1.],[0.,2.,0.]];
                mesh.triangles=vec![[0,2,1],[0,3,2],[0,1,4],[1,2,4],[2,3,4],[3,0,4]];
            }
            "transform" => {
                let vec3=|key:&str,default:[f32;3]|->Result<[f32;3],String>{
                    if a.get(key).is_none(){return Ok(default);}
                    let xs=a[key].as_array().filter(|v|v.len()==3).ok_or("Expected three coordinates")?;
                    let mut out=[0.;3];for i in 0..3{out[i]=xs[i].as_f64().filter(|v|v.is_finite()&&v.abs()<=10000.).ok_or("Invalid transform")? as f32;}Ok(out)
                };
                let offset=vec3("offset",[0.;3])?;let scale=vec3("scale",[1.;3])?;
                if scale.iter().any(|x|x.abs()<0.00001){return Err("Scale must be nonzero".into());}
                let mut transformed=mesh.vertices.clone();
                for v in &mut transformed {for i in 0..3{v[i]=v[i]*scale[i]+offset[i];if !v[i].is_finite()||v[i].abs()>10000.{return Err("Transformed mesh exceeds coordinate bounds".into());}}}
                mesh.vertices=transformed;
                if scale[0]*scale[1]*scale[2]<0. {for t in &mut mesh.triangles {t.swap(1,2);}}
            }
            "extrude" => {
                let face=a["face"].as_u64().filter(|n|*n<mesh.triangles.len() as u64).ok_or("Invalid face index")? as usize;
                let distance=a["distance"].as_f64().filter(|n|n.is_finite()&&n.abs()>=0.00001&&n.abs()<=10000.).ok_or("Invalid distance")? as f32;
                if mesh.vertices.len()+3>MAX_VERTICES||mesh.triangles.len()+6>MAX_TRIANGLES{return Err("Extrusion exceeds mesh budget".into());}
                let [x,y,z]=mesh.triangles[face];let [a,b,c]=[mesh.vertices[x],mesh.vertices[y],mesh.vertices[z]];
                let u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];let v=[c[0]-a[0],c[1]-a[1],c[2]-a[2]];
                let n=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
                let len=(n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();if len<0.00001{return Err("Degenerate face".into());}
                let top=[a,b,c].map(|p|[p[0]+n[0]/len*distance,p[1]+n[1]/len*distance,p[2]+n[2]/len*distance]);
                if top.iter().flatten().any(|v|!v.is_finite()||v.abs()>10000.){return Err("Extrusion exceeds coordinate bounds".into());}
                let k=mesh.vertices.len();mesh.vertices.extend(top);
                let [aa,bb,cc]=[k,k+1,k+2];mesh.triangles[face]=[aa,bb,cc];
                mesh.triangles.extend([[x,y,bb],[x,bb,aa],[y,z,cc],[y,cc,bb],[z,x,aa],[z,aa,cc]]);
            }
            "subdivide" => {
                if mesh.triangles.len()*4>MAX_TRIANGLES || mesh.vertices.len()+mesh.triangles.len()*3>MAX_VERTICES{return Err("Subdivision exceeds mobile mesh budget".into());}
                let mut v=mesh.vertices.clone();let mut out=Vec::new();
                let mut mids=BTreeMap::new();
                for &[x,y,z] in &mesh.triangles {
                    let mut midpoint=|a:usize,b:usize|->usize{
                        let key=(a.min(b),a.max(b));
                        *mids.entry(key).or_insert_with(||{let i=v.len();v.push([(v[a][0]+v[b][0])*0.5,(v[a][1]+v[b][1])*0.5,(v[a][2]+v[b][2])*0.5]);i})
                    };
                    let ab=midpoint(x,y);let bc=midpoint(y,z);let ca=midpoint(z,x);
                    out.extend([[x,ab,ca],[ab,y,bc],[ca,bc,z],[ab,bc,ca]]);
                }
                mesh.vertices=v;mesh.triangles=out;
            }
            "camera" => {
                let yaw=a["yaw"].as_f64().filter(|v|v.is_finite()).ok_or("Missing yaw (radians)")?.rem_euclid(std::f64::consts::TAU) as f32;
                let pitch=a["pitch"].as_f64().filter(|v|v.is_finite()).ok_or("Missing pitch (radians)")?.clamp(-1.57,1.57) as f32;
                mesh.yaw=yaw; mesh.pitch=pitch;
            }
            "snapshot" => {
                let bytes=mesh.snapshot()?;
                let metadata=json!({"renderer":"cpu-solid-orthographic","scene_revision":mesh.revision,"yaw":mesh.yaw,"pitch":mesh.pitch,"width":256,"height":256});
                let data=crate::mcp::exec_base64_for_genesis(&bytes);
                self.snapshot=Some((id.into(),bytes));
                self.preview=None;
                return Ok(ToolResult {content:vec![json!({"type":"image","data":data,"mimeType":"image/png"}),json!({"type":"text","text":metadata.to_string()})],is_error:false});
            }
            "inspect" => return Ok(ToolResult::json(&json!({"vertices":mesh.vertices,"triangles":mesh.triangles,"yaw":mesh.yaw,"pitch":mesh.pitch}))),
            _ => return Err("Unknown mesh action".into()),
        }
        if matches!(a["action"].as_str(), Some("cube" | "set" | "pyramid" | "transform" | "subdivide" | "extrude")) { mesh.revision=mesh.revision.saturating_add(1); }
        Ok(ToolResult::json(&json!({"vertices":mesh.vertices.len(),"triangles":mesh.triangles.len(),"scene_revision":mesh.revision})))
    }
    pub(crate) fn obj(&self,id:&str)->Result<String,String>{
        let m=self.meshes.get(id).filter(|m|!m.triangles.is_empty()).ok_or("No mesh to import")?;
        let mut out=String::from("o RuMeshier\n");
        for v in &m.vertices {out.push_str(&format!("v {} {} {}\n",v[0],v[1],v[2]));}
        for t in &m.triangles {out.push_str(&format!("f {} {} {}\n",t[0]+1,t[1]+1,t[2]+1));}
        Ok(out)
    }
    pub(crate) fn organize_ui(&mut self, ui:&mut egui::Ui, connected:&[String]) {
        ui.heading("RuOrganize 2.0");
        self.brain_ui(ui);
        ui.separator();
        ui.label("Assign roles and tasks. Agents poll inbox/tasks; no local model is required.");
        ui.collapsing("Autonomous workflow",|ui|{
            ui.label("One stage per line: Role | task. Up to 8 stages, sequential; connected agents poll claim.");
            ui.add(egui::TextEdit::multiline(&mut self.workflow_draft).hint_text("Builder | Build the map\nQA | Test the map and report issues").desired_rows(4));
            ui.label(format!("{} · {}/{} complete",if self.workflow.state.is_empty() {"idle"} else {&self.workflow.state},self.workflow.completed,self.workflow.total));
            if let Some(stage)=self.workflow.stages.front() {ui.label(format!("Next: {} · {}",stage.role,stage.text));}
            ui.horizontal_wrapped(|ui|{
                if ui.button("Start workflow").clicked() {
                    let draft=self.workflow_draft.clone();
                    self.workflow_notice=match self.start_workflow(&draft) {Ok(())=>"Workflow started".into(),Err(e)=>e};
                }
                if self.workflow.state=="running" && ui.button("Pause").clicked() {self.workflow.state="paused".into();}
                if self.workflow.state=="paused" && ui.button("Resume").clicked() {self.workflow.state="running".into();}
                if self.workflow.state=="blocked" && ui.button("Retry stage").clicked() {self.workflow.state="running".into();}
                if matches!(self.workflow.state.as_str(),"running"|"paused"|"blocked") && ui.button("Stop").clicked() {self.stop_workflow();}
            });
            if !self.workflow_notice.is_empty() {ui.label(&self.workflow_notice);}
            if self.offline_workflow_owner(connected).is_some() {
                ui.label("Assigned agent is offline. Inspect the project before retrying; its editor changes may already exist.");
                if ui.button("Release offline task").clicked() {
                    if self.release_offline_workflow(connected) {
                        self.workflow_notice="Task released. Verify existing changes, then Retry stage.".into();
                    }
                }
            }
            ui.label("Pause prevents new claims. Stop sends a cancellation notice; agents must honor it. No AI is launched by the app.");
        });
        let ids:Vec<_>=self.agents.keys().cloned().collect();
        for id in ids {
            ui.push_id(&id,|ui|{
                ui.horizontal_wrapped(|ui|{
                    ui.label(&id);
                    ui.label(if connected.contains(&id) {"Online"} else {"Offline"});
                    let role=&mut self.agents.get_mut(&id).unwrap().role;
                    egui::ComboBox::from_id_salt("role").selected_text(role.as_str()).show_ui(ui,|ui|{
                        for r in ["Director","Worker","Modeler","Builder","Programmer","QA"] {ui.selectable_value(role,r.to_string(),r);}
                    });
                    if ui.selectable_label(self.target==id,"Target").clicked(){self.target=id.clone();}
                    if !connected.contains(&id) && ui.button("Remove").clicked(){
                        self.agents.remove(&id); self.meshes.remove(&id); self.saved_assets.remove(&id);
                        if self.target==id {self.target.clear();}
                        let mut active_failed=None;
                        for t in &mut self.tasks {if t.to==id && t.status!="done" {t.status="failed".into();if self.workflow.active==Some(t.id){active_failed=Some(t.id);}}}
                        if let Some(task)=active_failed {self.finish_workflow_task(task,"failed");}
                    }
                });
            });
        }
        ui.label(format!("Target: {}",self.target));
        ui.text_edit_multiline(&mut self.draft);
        ui.horizontal_wrapped(|ui|{
            if ui.button("Assign task").clicked() && !self.draft.trim().is_empty() && self.draft.len()<=2048 {
                let target=self.target.clone(); let text=self.draft.clone();
                if self.assign("Owner",&target,&text).is_ok(){self.draft.clear();}
            }
            if ui.button("Send message").clicked() && self.agents.contains_key(&self.target) && !self.draft.trim().is_empty() && self.draft.len()<=2048 {
                let target=self.target.clone(); let text=std::mem::take(&mut self.draft); self.push("Owner",&target,&text);
            }
            if ui.button("Broadcast").clicked() && !self.draft.trim().is_empty() && self.draft.len()<=2048 {
                let text=std::mem::take(&mut self.draft);self.push("Owner","*",&text);
            }
        });
        egui::ScrollArea::vertical().max_height(200.).show(ui,|ui|{
            for t in self.tasks.iter().rev().take(20){ui.label(format!("#{} · {} · {}: {}",t.id,t.status,t.to,t.text));}
            ui.separator();
            for m in self.messages.iter().rev().take(30){ui.label(format!("{} → {}: {}",m["from"].as_str().unwrap_or(""),m["to"].as_str().unwrap_or(""),m["text"].as_str().unwrap_or("")));}
        });
    }
    pub(crate) fn mesh_ui(&mut self, ui:&mut egui::Ui) {
        ui.heading("RuMeshier");
        ui.label("AI Only · no live viewport");
        ui.label("CPU geometry workspace · snapshots on demand");
        for (id,m) in &self.meshes {
            ui.horizontal_wrapped(|ui|{ui.label(format!("{} · {} vertices · {} triangles",id,m.vertices.len(),m.triangles.len()));});
        }
        if let Some((id,bytes))=&self.snapshot {
            ui.label(format!("Latest AI camera snapshot: {id}"));
            if self.preview.is_none() {
                if let Ok(img)=image::load_from_memory(bytes) {
                    let rgba=img.to_rgba8();
                    self.preview=Some(ui.ctx().load_texture("mesh-snapshot",egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize,rgba.height() as usize],rgba.as_raw()),egui::TextureOptions::LINEAR));
                }
            }
            if let Some(tex)=&self.preview {ui.image((tex.id(),egui::vec2(256.,256.)));}
        }
    }
}
impl Mesh {
    fn snapshot(&self)->Result<Vec<u8>,String>{
        if self.vertices.is_empty(){return Err("No geometry".into());}
        let (sy,cy)=self.yaw.sin_cos(); let (sp,cp)=self.pitch.sin_cos();
        // Actual model geometry projected from the authenticated agent's orbit
        // camera; depth buffer resolves hidden surfaces without a GPU surface.
        let points:Vec<_>=self.vertices.iter().map(|v|{
            let x=cy*v[0]-sy*v[2]; let z=sy*v[0]+cy*v[2];
            [x,cp*v[1]-sp*z,sp*v[1]+cp*z]
        }).collect();
        let min=points.iter().fold([f32::INFINITY;2],|a,p|[a[0].min(p[0]),a[1].min(p[1])]);
        let max=points.iter().fold([f32::NEG_INFINITY;2],|a,p|[a[0].max(p[0]),a[1].max(p[1])]);
        let scale=220./(max[0]-min[0]).max(max[1]-min[1]).max(0.001);
        let screen:Vec<_>=points.iter().map(|p|[128.+(p[0]-(min[0]+max[0])*0.5)*scale,128.-(p[1]-(min[1]+max[1])*0.5)*scale,p[2]]).collect();
        let mut img=image::RgbImage::from_pixel(256,256,image::Rgb([18,20,24]));
        let mut depth=vec![f32::NEG_INFINITY;256*256];
        let edge=|a:[f32;3],b:[f32;3],x:f32,y:f32| (b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);
        let mut work=0usize;
        for t in &self.triangles {
            let [a,b,c]=[screen[t[0]],screen[t[1]],screen[t[2]]];
            let area=edge(a,b,c[0],c[1]);
            if area.abs()<0.0001 {continue;}
            let lo_x=a[0].min(b[0]).min(c[0]).floor().clamp(0.,255.) as usize;
            let hi_x=a[0].max(b[0]).max(c[0]).ceil().clamp(0.,255.) as usize;
            let lo_y=a[1].min(b[1]).min(c[1]).floor().clamp(0.,255.) as usize;
            let hi_y=a[1].max(b[1]).max(c[1]).ceil().clamp(0.,255.) as usize;
            work+=(hi_x-lo_x+1)*(hi_y-lo_y+1);
            if work>8_000_000 {return Err("Mesh snapshot exceeded CPU raster budget; simplify geometry".into());}
            // Camera-space triangle normal, diffuse two-sided shading.
            let u=[b[0]-a[0],b[1]-a[1],(b[2]-a[2])*scale];
            let v=[c[0]-a[0],c[1]-a[1],(c[2]-a[2])*scale];
            let n=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
            let len=(n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt().max(0.001);
            let light=0.40+0.60*((n[0]*0.3-n[1]*0.4+n[2]*0.866)/len).abs().min(1.);
            let color=image::Rgb([(100.*light) as u8,(219.*light) as u8,(200.*light) as u8]);
            for y in lo_y..=hi_y { for x in lo_x..=hi_x {
                let px=x as f32+0.5; let py=y as f32+0.5;
                let w0=edge(b,c,px,py)/area; let w1=edge(c,a,px,py)/area; let w2=edge(a,b,px,py)/area;
                if w0<0. || w1<0. || w2<0. {continue;}
                let z=w0*a[2]+w1*b[2]+w2*c[2]; let i=y*256+x;
                if z>depth[i] { depth[i]=z; img.put_pixel(x as u32,y as u32,color); }
            }}
        }
        let mut out=Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(img).write_to(&mut out,image::ImageFormat::Png).map_err(|e|e.to_string())?;
        Ok(out.into_inner())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn autonomous_workflow_orders_and_blocks() {
        let mut t=Team::default();
        let a="Agent · #aaaaaaaaaaaaaaaaaaaaaaaa";
        let b="Agent · #bbbbbbbbbbbbbbbbbbbbbbbb";
        t.enroll(a).unwrap();t.enroll(b).unwrap();
        t.agents.get_mut(a).unwrap().role="Builder".into();
        t.agents.get_mut(b).unwrap().role="QA".into();
        assert!(t.start_workflow("Unknown | nope").is_err());
        t.start_workflow("Builder | Build\nQA | Test").unwrap();
        assert!(t.claim_workflow(b).unwrap()["task"].is_null());
        let first=t.claim_workflow(a).unwrap()["task"]["id"].as_u64().unwrap();
        assert_eq!(t.claim_workflow(a).unwrap()["task"]["id"],first);
        assert!(t.claim_workflow(b).unwrap()["task"].is_null());
        assert!(t.call_inner(b,&json!({"action":"update","task":first,"status":"done"})).is_err());
        t.call_inner(a,&json!({"action":"update","task":first,"status":"done"})).unwrap();
        let second=t.claim_workflow(b).unwrap()["task"]["id"].as_u64().unwrap();
        t.call_inner(b,&json!({"action":"update","task":second,"status":"failed"})).unwrap();
        assert_eq!(t.workflow.state,"blocked");
        assert!(t.claim_workflow(b).unwrap()["task"].is_null());
        t.workflow.state="running".into();
        let retry=t.claim_workflow(b).unwrap()["task"]["id"].as_u64().unwrap();
        assert_ne!(second,retry);
        t.call_inner(b,&json!({"action":"update","task":retry,"status":"done"})).unwrap();
        assert_eq!(t.workflow.state,"completed");assert_eq!(t.workflow.completed,2);
        t.start_workflow("Any | Another task").unwrap();
        let next=t.claim_workflow(a).unwrap()["task"]["id"].as_u64().unwrap();
        t.stop_workflow();
        assert!(t.call_inner(a,&json!({"action":"update","task":next,"status":"done"})).is_err());
        assert!(t.claim_workflow(b).unwrap()["task"].is_null());
    }
    #[test]
    fn serena_001_real_team_workflow_three_of_three() {
        // CI supplies the actual identities forwarded by the real worker
        // over nine different MCP sessions (including OAuth refresh).
        let frames: Vec<J> = match std::env::var("SERENA_IDENTITY_FIXTURE") {
            Ok(path) => serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap(),
            Err(_) => (0..9).map(|i|json!({"stage":i/3,"step":i%3,"name":"OpenAI MCP (Codex)","agent":"verified-grant"})).collect(),
        };
        assert_eq!(frames.len(),9);
        let mut team=Team::default();
        let other=crate::mcp::server::genesis_identity("OpenAI MCP (Codex)","another-approved-grant");
        team.enroll(&other).unwrap();
        let workflow="Worker | Create 3 colored cubes on the baseplate.\nWorker | Inspect the cubes and report their properties.\nWorker | Arrange the cubes into a staircase.";
        team.start_workflow(workflow).unwrap();
        let identity=|i:usize|crate::mcp::server::genesis_identity(frames[i]["name"].as_str().unwrap(),frames[i]["agent"].as_str().unwrap());
        for stage in 0..3 {
            for step in 0..3 {
                assert_eq!(frames[stage*3+step]["stage"].as_u64().unwrap(),stage as u64);
                assert_eq!(frames[stage*3+step]["step"].as_u64().unwrap(),step as u64);
            }
            let claim=identity(stage*3);
            let execute=identity(stage*3+1);
            let update=identity(stage*3+2);
            assert_eq!(claim,execute);assert_eq!(claim,update);
            if stage==0 {
                team.enroll(&claim).unwrap();
                team.agents.get_mut(&claim).unwrap().role="Director".into();
                team.call_inner(&claim,&json!({"action":"switch","editor":"RuOrganize"})).unwrap();
                assert_eq!(team.call_inner(&execute,&json!({"action":"register"})).unwrap()["role"],"Director");
                assert_eq!(team.location(&update),"RuOrganize");
                team.agents.get_mut(&claim).unwrap().role="Worker".into();
            }
            let task=team.call_inner(&claim,&json!({"action":"claim"})).unwrap();
            assert_eq!(task["task"]["text"],workflow.lines().nth(stage).unwrap().split_once('|').unwrap().1.trim());
            let id=task["task"]["id"].as_u64().unwrap();
            // The independent grant cannot take ownership or report completion.
            assert!(team.claim_workflow(&other).unwrap()["task"].is_null());
            assert!(team.call_inner(&other,&json!({"action":"update","task":id,"status":"done"})).is_err());
            assert_eq!(team.call_inner(&execute,&json!({"action":"claim"})).unwrap()["task"]["id"],id);
            // Same production team editor handoff used by run_luau.
            team.touch_studio(&execute);
            team.call_inner(&update,&json!({"action":"update","task":id,"status":"done"})).unwrap();
            assert_eq!(team.workflow.completed,stage+1);
            assert_eq!(team.call_inner(&update,&json!({"action":"update","task":id,"status":"done"})).unwrap()["already_reported"],true);
            assert_eq!(team.workflow.completed,stage+1);
        }
        assert_eq!(team.workflow_status()["state"],"completed");
        assert_eq!(team.workflow_status()["completed"],3);
        assert_eq!(team.workflow_status()["total"],3);
        assert_eq!(team.agents.len(),2); // one worker across nine sessions + independent agent
        println!("SERENA-001: actual RuOrganize Team completed 3/3 stages");
    }
    #[test]
    fn offline_task_recovery_is_owner_controlled_and_late_done_is_rejected() {
        let mut t=Team::default();
        let a="Agent · #aaaaaaaaaaaaaaaaaaaaaaaa";
        t.enroll(a).unwrap();t.start_workflow("Worker | Verify changes").unwrap();
        let task=t.claim_workflow(a).unwrap()["task"]["id"].as_u64().unwrap();
        assert!(!t.release_offline_workflow(&[a.into()]));
        assert!(t.release_offline_workflow(&[]));
        assert_eq!(t.workflow.state,"blocked");
        assert!(t.call_inner(a,&json!({"action":"update","task":task,"status":"done"})).is_err());
        t.workflow.state="running".into();
        let retry=t.claim_workflow(a).unwrap()["task"]["id"].as_u64().unwrap();
        assert_ne!(task,retry);
        t.call_inner(a,&json!({"action":"update","task":retry,"status":"done"})).unwrap();
        assert_eq!(t.workflow.completed,1);
    }
    #[test]
    fn checkpoint_restores_private_mesh_and_blocks_interrupted_workflow(){
        let id="Agent · #aaaaaaaaaaaaaaaaaaaaaaaa";
        let mut t=Team::default();
        assert!(!t.mesh(id,&json!({"action":"pyramid"})).is_error);
        assert!(!t.mesh(id,&json!({"action":"subdivide"})).is_error);
        assert_eq!(t.meshes[id].triangles.len(),24);
        assert!(!t.mesh(id,&json!({"action":"save_asset","name":"pyramid"})).is_error);
        assert!(!t.mesh(id,&json!({"action":"extrude","face":0,"distance":0.5})).is_error);
        assert_eq!(t.meshes[id].triangles.len(),30);
        assert!(!t.mesh(id,&json!({"action":"load_asset","name":"pyramid"})).is_error);
        assert_eq!(t.meshes[id].triangles.len(),24);
        assert!(!t.brain(id,&json!({"action":"remember","key":"style","text":"blocky"}),true).is_error);
        t.start_workflow("Worker | build").unwrap();t.claim_workflow(id).unwrap();
        let recovered=Team::restore(t.checkpoint()).unwrap();
        assert_eq!(recovered.workflow.state,"blocked");
        assert_eq!(recovered.notes["style"],"blocky");
        assert_eq!(recovered.meshes[id].triangles.len(),24);
    }
    #[test]
    fn solid_snapshot_is_fresh_and_camera_isolated() {
        let mut t=Team::default();
        let a="AI · #aaaaaaaaaaaaaaaaaaaaaaaa";
        let b="AI · #bbbbbbbbbbbbbbbbbbbbbbbb";
        for id in [a,b] { assert!(!t.mesh(id,&json!({"action":"cube"})).is_error); }
        let before=t.meshes[a].snapshot().unwrap();
        assert!(!t.mesh(a,&json!({"action":"camera","yaw":1.2,"pitch":0.2})).is_error);
        let after=t.meshes[a].snapshot().unwrap();
        assert_ne!(before,after);
        assert_eq!(before,t.meshes[b].snapshot().unwrap());
        let decoded=image::load_from_memory(&after).unwrap().to_rgb8();
        assert_ne!(*decoded.get_pixel(128,128),image::Rgb([18,20,24]));
        assert!(!t.mesh(a,&json!({"action":"set","vertices":[[0,0,0],[1,0,0],[0,1,0]],"triangles":[[0,1,2]]})).is_error);
        assert_eq!(t.meshes[a].revision,2);
        assert_ne!(after,t.meshes[a].snapshot().unwrap());
    }
    #[test]
    fn two_agents_delegate_and_create_mesh() {
        let mut t=Team::default(); let a="Codex · #aaaaaaaaaaaaaaaaaaaaaaaa";let b="Codex · #bbbbbbbbbbbbbbbbbbbbbbbb";
        assert!(!t.call(a,&json!({"action":"register"})).is_error);
        assert!(!t.call(b,&json!({"action":"register"})).is_error);
        assert!(t.call(a,&json!({"action":"assign","to":b,"text":"Make cube"})).is_error);
        t.agents.get_mut(a).unwrap().role="Director".into();
        assert!(!t.call(a,&json!({"action":"assign","to":b,"text":"Make cube"})).is_error);
        assert!(!t.mesh(b,&json!({"action":"cube"})).is_error);
        assert!(!t.mesh(b,&json!({"action":"snapshot"})).is_error);
        assert_eq!(t.obj(b).unwrap().lines().filter(|l|l.starts_with("v ")).count(),8);
        assert!(t.mesh(b,&json!({"action":"set","vertices":[[0,0,0]],"triangles":[[0,1,2]]})).is_error);
        assert_eq!(group_name(a),group_name(b));
    }
}

