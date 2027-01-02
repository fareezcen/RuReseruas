//! Experimental scene-only frame interpolation. Native/synthetic counters track
//! renderer work; the root surface observer separately tracks present returns.
use egui_wgpu::{wgpu, RenderState};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;
use wgpu::util::DeviceExt;

static NATIVE: AtomicU32 = AtomicU32::new(0);
static SYNTH: AtomicU32 = AtomicU32::new(0);
static PRESENT_NATIVE: AtomicU32 = AtomicU32::new(0);
static PRESENT_SYNTH: AtomicU32 = AtomicU32::new(0);
static REFRESH: AtomicU32 = AtomicU32::new(60_000);
static EFFECTIVE: AtomicU32 = AtomicU32::new(0);
static NEXT: AtomicU32 = AtomicU32::new(0);
pub fn set_refresh_mhz(mhz:u32) {if mhz>0 {REFRESH.store(mhz,Ordering::Relaxed);}}
pub fn mark_unavailable(){EFFECTIVE.store(0,Ordering::Relaxed);}
pub fn effective_mode()->u8 {EFFECTIVE.load(Ordering::Relaxed) as u8}
pub fn choose_mode(request:u8)->u8 {
    use rustudio_core::thermal::{pressure,ThermalPressure};
    let refresh=REFRESH.load(Ordering::Relaxed);
    let mode=if pressure()>=ThermalPressure::Moderate || crate::gpu_health::oom_seen() {0}
        else if request>=4 && (refresh<90_000 || crate::gpu_caps::android_is_low_ram()) {3} else {request};
    EFFECTIVE.store(mode as u32,Ordering::Relaxed);
    mode
}
pub fn present_returned() {
    match NEXT.swap(0, Ordering::Relaxed) {
        1 => { PRESENT_NATIVE.fetch_add(1, Ordering::Relaxed); }
        2 => { PRESENT_SYNTH.fetch_add(1, Ordering::Relaxed); }
        _ => {}
    }
}
pub fn clear_present_hint() { NEXT.store(0, Ordering::Relaxed); }
pub fn counters() -> [u32;4] {
    [NATIVE.load(Ordering::Relaxed), SYNTH.load(Ordering::Relaxed),
     PRESENT_NATIVE.load(Ordering::Relaxed), PRESENT_SYNTH.load(Ordering::Relaxed)]
}
pub fn rates()->[f32;4] {
    static SAMPLE: std::sync::Mutex<Option<(Instant,[u32;4],[f32;4])>>=std::sync::Mutex::new(None);
    let mut sample=SAMPLE.lock().unwrap_or_else(|p|p.into_inner());
    let now=Instant::now();let counts=counters();
    if let Some((at,old,prev))=*sample {
        let dt=now.duration_since(at).as_secs_f32();
        if dt<1.0 {return prev;}
        let rate=std::array::from_fn(|i|counts[i].wrapping_sub(old[i]) as f32/dt);
        *sample=Some((now,counts,rate));rate
    } else {*sample=Some((now,counts,[0.;4]));[0.;4]}
}
fn classify(generated: bool) { NEXT.store(if generated {2} else {1},Ordering::Relaxed); }

pub(crate) struct Engine {
    size: [u32;2], mode: u8, document: u64, old: wgpu::Texture,
    new: wgpu::Texture, out: wgpu::Texture, id: egui::TextureId,
    pipeline: wgpu::RenderPipeline, sampler: wgpu::Sampler,
    valid: bool, phase: u8, last: Instant,
}
fn factor(mode:u8)->u8 { match mode {4=>3,5=>4,1..=3=>2,_=>1} }
fn phase_time(phase:u8, factor:u8)->f32 { f32::from(phase)/f32::from(factor) }
impl Engine {
    pub(crate) fn matches(&self,size:[u32;2],mode:u8,document:u64)->bool {
        self.size==size && self.mode==mode && self.document==document && self.last.elapsed().as_millis()<250
    }
    pub(crate) fn new(rs:&RenderState,size:[u32;2],mode:u8,document:u64)->Option<Self> {
        // Budget keeps the experimental shader bounded on mobile GPUs.
        if size[0].saturating_mul(size[1]) > 640*480 || size.contains(&0) { return None; }
        let d=&rs.device;
        let oom=d.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let validation=d.push_error_scope(wgpu::ErrorFilter::Validation);
        let tex=|label| d.create_texture(&wgpu::TextureDescriptor {
            label:Some(label),size:wgpu::Extent3d{width:size[0],height:size[1],depth_or_array_layers:1},
            mip_level_count:1,sample_count:1,dimension:wgpu::TextureDimension::D2,
            format:wgpu::TextureFormat::Rgba8Unorm,
            usage:wgpu::TextureUsages::COPY_DST|wgpu::TextureUsages::TEXTURE_BINDING|wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats:&[],
        });
        let old=tex("SFE history A"); let new=tex("SFE history B"); let out=tex("SFE generated");
        let shader=d.create_shader_module(wgpu::include_wgsl!("sfe.wgsl"));
        let pipeline=d.create_render_pipeline(&wgpu::RenderPipelineDescriptor{
            label:Some("Serena temporal synthesis"),layout:None,
            vertex:wgpu::VertexState{module:&shader,entry_point:Some("vs"),buffers:&[],compilation_options:Default::default()},
            fragment:Some(wgpu::FragmentState{module:&shader,entry_point:Some("fs"),
                targets:&[Some(wgpu::TextureFormat::Rgba8Unorm.into())],compilation_options:Default::default()}),
            primitive:Default::default(),depth_stencil:None,multisample:Default::default(),multiview_mask:None,cache:None,
        });
        let sampler=d.create_sampler(&wgpu::SamplerDescriptor{min_filter:wgpu::FilterMode::Linear,mag_filter:wgpu::FilterMode::Linear,..Default::default()});
        let invalid=crate::gpu_caps::pop_error_scope(validation).is_some();
        let exhausted=crate::gpu_caps::pop_error_scope(oom).is_some();
        if invalid||exhausted {return None;}
        let id=rs.renderer.write().register_native_texture(d,&out.create_view(&Default::default()),wgpu::FilterMode::Linear);
        Some(Self{size,mode,document,old,new,out,id,pipeline,sampler,valid:false,phase:0,last:Instant::now()})
    }
    pub(crate) fn free(self,rs:&RenderState) { rs.renderer.write().free_texture(&self.id); }
    fn copy(&self,rs:&RenderState,src:&wgpu::Texture,dst:&wgpu::Texture) {
        let mut e=rs.device.create_command_encoder(&Default::default());
        e.copy_texture_to_texture(wgpu::TexelCopyTextureInfo{texture:src,mip_level:0,origin:wgpu::Origin3d::ZERO,aspect:wgpu::TextureAspect::All},wgpu::TexelCopyTextureInfo{texture:dst,mip_level:0,origin:wgpu::Origin3d::ZERO,aspect:wgpu::TextureAspect::All},wgpu::Extent3d{width:self.size[0],height:self.size[1],depth_or_array_layers:1});
        rs.queue.submit([e.finish()]);
    }
    pub(crate) fn native(&mut self,rs:&RenderState,src:&wgpu::Texture,native_id:egui::TextureId)->egui::TextureId {
        self.last=Instant::now(); NATIVE.fetch_add(1,Ordering::Relaxed);
        if !self.valid {
            self.copy(rs,src,&self.old); self.valid=true; classify(false); return native_id;
        }
        self.copy(rs,src,&self.new);
        self.phase=1;
        self.generate(rs)
    }
    pub(crate) fn pending(&mut self,rs:&RenderState,native_id:egui::TextureId)->Option<egui::TextureId> {
        if self.phase==0 {return None;}
        self.last=Instant::now();
        if self.phase==factor(self.mode) {
            self.phase=0; std::mem::swap(&mut self.old,&mut self.new); classify(false); return Some(native_id);
        }
        Some(self.generate(rs))
    }
    fn generate(&mut self,rs:&RenderState)->egui::TextureId {
        let phase=phase_time(self.phase,factor(self.mode));
        let search=match self.mode {1|3=>2.0,2=>3.0,_=>4.0};
        let uniform=[phase,search,self.size[0] as f32,self.size[1] as f32];
        let p=rs.device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
            label:Some("SFE phase"),contents:bytemuck::cast_slice(&uniform),usage:wgpu::BufferUsages::UNIFORM,
        });
        let a=self.old.create_view(&Default::default()); let b=self.new.create_view(&Default::default());
        let bind=rs.device.create_bind_group(&wgpu::BindGroupDescriptor{
            label:Some("SFE adjacent frames"),layout:&self.pipeline.get_bind_group_layout(0),entries:&[
                wgpu::BindGroupEntry{binding:0,resource:wgpu::BindingResource::TextureView(&a)},
                wgpu::BindGroupEntry{binding:1,resource:wgpu::BindingResource::TextureView(&b)},
                wgpu::BindGroupEntry{binding:2,resource:wgpu::BindingResource::Sampler(&self.sampler)},
                wgpu::BindGroupEntry{binding:3,resource:p.as_entire_binding()},
            ],
        });
        let view=self.out.create_view(&Default::default());
        let mut e=rs.device.create_command_encoder(&Default::default());
        {
            let mut pass=e.begin_render_pass(&wgpu::RenderPassDescriptor{
                label:Some("SFE synthesized scene"),color_attachments:&[Some(wgpu::RenderPassColorAttachment{
                    view:&view,resolve_target:None,depth_slice:None,ops:wgpu::Operations{
                        load:wgpu::LoadOp::Clear(wgpu::Color::BLACK),store:wgpu::StoreOp::Store,
                    },
                })],depth_stencil_attachment:None,timestamp_writes:None,occlusion_query_set:None,multiview_mask:None,
            });
            pass.set_pipeline(&self.pipeline);pass.set_bind_group(0,&bind,&[]);pass.draw(0..3,0..1);
        }
        rs.queue.submit([e.finish()]);
        self.phase+=1; SYNTH.fetch_add(1,Ordering::Relaxed); classify(true); self.id
    }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn breakers_temporal_samples() {
        assert_eq!(factor(5),4);
        assert_eq!([phase_time(1,4),phase_time(2,4),phase_time(3,4)],[0.25,0.5,0.75]);
        assert_eq!(factor(4),3);assert_eq!(factor(3),2);
    }
}
