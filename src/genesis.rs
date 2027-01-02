//! RuGENESIS: lightweight Android desktop, with original editor retained as a
//! single full-screen application. Hidden Studio never draws its viewport.
use crate::app::{Editor, PendingAction};
use egui::{Color32, Context, FontId, Id, Rect, RichText, Ui};
use rustudio_core::rustudio_settings as rs;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Boot, Desktop, Studio }
#[derive(Clone, Copy, PartialEq, Eq)]
enum App { Web, Agents, Meshier, Organize, Music, Performance, Wallpaper, Files, Settings }
#[derive(Clone)]
struct State {
    page: Page,
    started: f64,
    reveal: Option<f64>,
    window: Option<App>,
    maximized: bool,
    snap: i8,
    scale: f32,
    opacity: f32,
    wallpaper: Option<(String, egui::TextureHandle)>,
    gif_frames: Option<std::sync::Arc<Vec<(egui::ColorImage,f64)>>>,
    gif_index: usize,
    gif_next: f64,
    dim: f32,
    selected: Option<String>,
    notch_hidden: bool,
    notch_progress: f32,
    notch_at: f64,
    notch_studio: bool,
    music_panel: bool,
    welcome_until: f64,
    setup: bool,
    backend: u32,
    profile: rs::PhantomProfile,
}
fn key() -> Id { Id::new("genesis-shell-v05") }
fn frame() -> egui::Frame {
    egui::Frame::new().fill(Color32::from_black_alpha(204))
        .stroke(egui::Stroke::new(1.,Color32::from_gray(100)))
        .corner_radius(18.).inner_margin(12.)
}
fn name(a: App) -> &'static str {
    match a { App::Web => "RuWeb", App::Agents => "AI Hub", App::Meshier => "RuMeshier", App::Organize => "RuOrganize", App::Music => "Music",
        App::Performance => "Performance", App::Wallpaper => "Wallpaper", App::Files => "Files", App::Settings => "Settings" }
}
fn button(ui: &mut Ui, title: &str, active: bool) -> bool {
    let (r,response) = ui.allocate_exact_size(egui::vec2((title.chars().count() as f32*7.+24.).max(52.),34.),egui::Sense::click());
    crate::royal_glass::capsule(ui,r,response.id,active || response.hovered());
    ui.painter().text(r.center(),egui::Align2::CENTER_CENTER,title,FontId::proportional(13.),crate::royal_glass::ink());
    response.clicked()
}
fn dock_icon(ui: &mut Ui, title:&str, icon:&str, active:bool, size:f32)->bool {
    let (r,response)=ui.allocate_exact_size(egui::vec2(size,size+7.),egui::Sense::click());
    let tile=Rect::from_min_size(r.min,egui::vec2(size,size));
    ui.painter().rect_filled(tile,12.,Color32::from_white_alpha(if active {56} else if response.hovered(){32}else{14}));
    crate::royal_glass::paint_icon(ui.painter(),tile.shrink(size*0.25),icon,Color32::from_gray(226));
    if active {ui.painter().circle_filled(r.center_bottom()-egui::vec2(0.,2.),2.,Color32::WHITE);}
    response.on_hover_text(title).clicked()
}
fn setup_ui(ui:&mut Ui,s:&mut State) {
    use crate::studio_settings as ss;
    ui.heading("Device rendering");
    ui.label("Backend selection is saved for the next app launch.");
    for (mode,label) in [(ss::GRAPHICS_MODE_AUTOMATIC,"Automatic · recommended"),(ss::GRAPHICS_MODE_OPENGL,"OpenGL ES · compatibility"),(ss::GRAPHICS_MODE_VULKAN,"Vulkan · supported GPUs")] {
        ui.radio_value(&mut s.backend,mode,label);
    }
    ui.separator();
    ui.label("Performance profile");
    if ui.button("Auto-detect device profile").clicked() {
        s.backend=ss::GRAPHICS_MODE_AUTOMATIC;
        s.profile=if rustudio_render::gpu_caps::android_is_low_ram(){rs::PhantomProfile::Potato}else{rs::PhantomProfile::Balanced};
    }
    ui.horizontal_wrapped(|ui| {for p in rs::PhantomProfile::ALL {ui.radio_value(&mut s.profile,p,p.label());}});
    ui.label("The existing Android graphics recovery remains enabled. Restart the app to apply backend changes.");
    if ui.button("Save & continue").clicked(){
        ss::set("RenderSettings","GraphicsMode",ss::Val::Enum(s.backend));
        ss::flush();
        rs::set_phantom_profile(s.profile);
        rs::set("genesis_setup_v06",Some(serde_json::json!(true)));
        rs::flush();
        s.setup=false;
    }
}
fn notch(ed:&mut Editor,ctx:&Context,s:&mut State,studio:bool) {
    // One shared notch state follows the shell. A cropped pill leaves a
    // physical tab at the edge; the tab itself owns the tap/swipe hit area.
    let now=ctx.input(|i|i.time);
    if s.notch_studio!=studio {s.notch_studio=studio;s.notch_progress=0.;s.notch_at=now;}
    let dt=(now-s.notch_at).clamp(0.,0.1) as f32;
    s.notch_at=now;
    let target=if s.notch_hidden{0.}else{1.};
    let step=dt/0.42;
    if crate::royal_glass::animated(){
        s.notch_progress=if target>s.notch_progress{(s.notch_progress+step).min(target)}
        else{(s.notch_progress-step).max(target)};
    }else{s.notch_progress=target;}
    if (s.notch_progress-target).abs()>0.001{ctx.request_repaint_after(Duration::from_millis(67));}
    let f=s.notch_progress*s.notch_progress*(3.-2.*s.notch_progress);
    let scr=ctx.content_rect();
    let insets=crate::android_bridge::safe_insets_for(ctx);
    let extent=12.+30.*f;
    let span=if studio {58.+156.*f} else {64.+142.*f};
    let size=if studio{egui::vec2(extent,span)}else{egui::vec2(span,extent)};
    let pos=if studio{egui::pos2(scr.left()+insets[0],scr.center().y-span/2.)}
        else{egui::pos2(scr.center().x-span/2.,scr.top()+insets[1])};
    let playing=crate::phantom::music_status(ctx).starts_with("Playing:");
    let clients=ed.mcp.clients();
    let connected=!clients.is_empty();
    let mesh_active=clients.iter().any(|c|ed.mcp.genesis_team.location(&c.name)=="RuMeshier");
    let mut hide=false;
    let mut minimize=false;
    let mut music=false;
    let mut mcp=false;
    let mut pov=false;
    egui::Area::new(key().with("ghost-notch")).order(egui::Order::Foreground)
        .fixed_pos(pos).movable(false).constrain(false)
        .show(ctx,|ui|{
            let (r,drag)=ui.allocate_exact_size(size,egui::Sense::click_and_drag());
            let d=drag.drag_delta();
            let axis=if studio{d.x}else{d.y};
            if drag.dragged() && axis.abs()>12. {s.notch_hidden=axis<0.;}
            if s.notch_hidden && drag.clicked(){s.notch_hidden=false;}
            let p=ui.painter().with_clip_rect(r);
            let outer=if studio {Rect::from_min_max(r.min-egui::vec2(30.,0.),r.max)}
                else {Rect::from_min_max(r.min-egui::vec2(0.,30.),r.max)};
            p.rect_filled(outer,21.,Color32::from_black_alpha(230));
            p.rect_stroke(outer,21.,egui::Stroke::new(1.,Color32::from_gray(155)),egui::StrokeKind::Inside);
            if f<0.96 {
                let c=r.center();
                if playing {
                    let dot=if studio{c+egui::vec2(0.,16.)}else{c+egui::vec2(19.,0.)};
                    p.circle_filled(dot,2.,Color32::WHITE);
                }
                if studio{p.line_segment([c+egui::vec2(-2.,-4.),c+egui::vec2(2.,0.)],egui::Stroke::new(1.3,Color32::LIGHT_GRAY));p.line_segment([c+egui::vec2(2.,0.),c+egui::vec2(-2.,4.)],egui::Stroke::new(1.3,Color32::LIGHT_GRAY));}
                else{p.line_segment([c+egui::vec2(-4.,-2.),c+egui::vec2(0.,2.)],egui::Stroke::new(1.3,Color32::LIGHT_GRAY));p.line_segment([c+egui::vec2(0.,2.),c+egui::vec2(4.,-2.)],egui::Stroke::new(1.3,Color32::LIGHT_GRAY));}
                return;
            }
            // The first icon folds the notch; minimize is separate from it.
            let controls=if studio {["chevron-left","minus","camera","sparkles","music"]}else{["chevron-up","package","activity","sparkles","music"]};
            for (i,icon) in controls.into_iter().enumerate(){
                let c=if studio{egui::pos2(r.center().x+2.,r.top()+21.+i as f32*42.)}
                    else{egui::pos2(r.left()+21.+i as f32*40.,r.center().y+2.)};
                let tile=Rect::from_center_size(c,egui::vec2(34.,34.));
                let hit=ui.interact(tile,key().with(("notch-control",i)),egui::Sense::click_and_drag());
                let axis=if studio{hit.drag_delta().x}else{hit.drag_delta().y};
                if hit.dragged()&&axis.abs()>12.{s.notch_hidden=axis<0.;}
                if hit.hovered(){p.rect_filled(tile,10.,Color32::from_white_alpha(24));}
                if i==4 && playing {
                    let t=(now*10.).floor() as f32*0.1;
                    for b in 0..5{let h=4.+12.*(t*6.+b as f32*1.4).sin().abs();
                        p.rect_filled(Rect::from_center_size(c+egui::vec2((b as f32-2.)*4.,0.),egui::vec2(2.,h)),1.,Color32::WHITE);}
                    if crate::royal_glass::animated(){ctx.request_repaint_after(Duration::from_millis(100));}
                }else{
                    crate::royal_glass::paint_icon(&p,tile.shrink(7.),if i==3 && mesh_active {"package"}else{icon},Color32::from_gray(225));
                }
                if i==3{p.circle_filled(c+egui::vec2(10.,-10.),2.5,if connected{Color32::LIGHT_GREEN}else{Color32::GRAY});}
                if hit.on_hover_text(match i{0=>"Hide notch",1=>if studio{"Minimize Studio"}else{"Open Studio"},2=>if studio{"My camera"}else{"Performance"},3=>if mesh_active{"AI in RuMeshier"}else{"AI in RuStudio"},_=>"Music"}).clicked(){
                    match i{0=>hide=true,1=>minimize=true,2=>pov=true,3=>mcp=true,_=>music=true}
                }
            }
        });
    if hide{s.notch_hidden=true;}
    if minimize {
        if studio {s.page=Page::Desktop;s.window=None;s.music_panel=false;rs::set_genesis_minimized(true);}
        else {open_studio(s);}
    }
    if pov {if studio{ed.mcp.genesis_pov=None;}else{toggle(s,App::Performance);}}
    if mcp {
        if studio {ed.mcp.panel_open=!ed.mcp.panel_open;}
        else {toggle(s,App::Organize);}
    }
    if music {if studio{s.music_panel=!s.music_panel;}else{toggle(s,App::Music);}}
    if studio && s.music_panel && s.page==Page::Studio {
        let mut open=true;
        egui::Window::new("Genesis Pulse").id(key().with("music-panel")).open(&mut open)
            .frame(frame()).default_width(240.).show(ctx,|ui|crate::phantom::music(ui));
        s.music_panel=open;
    }
    ctx.request_repaint_after(Duration::from_secs(1));
}
fn paint_wallpaper(ctx: &Context,p: &egui::Painter,r: Rect,s: &mut State) {
    let portrait = r.height() > r.width();
    let filename = if portrait {"genesis-portrait.jpg"} else {"genesis-landscape.jpg"};
    let custom = rustudio_core::android_ffi::files_dir().map(|d|d.join(filename));
    // Only reload on file change, not every frame. The picker already downsamples.
    let marker = custom.as_ref().and_then(|p|std::fs::metadata(p).ok())
        .and_then(|m|m.modified().ok().map(|t|format!("{t:?}-{}",m.len()))).unwrap_or_default();
    let id = format!("{filename}-{marker}");
    if s.wallpaper.as_ref().is_none_or(|(old,_)| old != &id) {
        let fallback = if portrait { include_bytes!("../assets/genesis-portrait.jpg").as_slice() }
            else { include_bytes!("../assets/genesis-landscape.jpg").as_slice() };
        let data = custom.as_ref().and_then(|p|std::fs::read(p).ok());
        s.gif_frames = data.as_deref().and_then(decode_wallpaper_gif).map(std::sync::Arc::new);
        s.gif_index=0;s.gif_next=ctx.input(|i|i.time);
        let decoded = data.as_deref().and_then(|b|image::load_from_memory(b).ok())
            .or_else(||image::load_from_memory(fallback).ok());
        s.wallpaper = decoded.map(|img|{
            let img=img.to_rgba8();
            let ci=egui::ColorImage::from_rgba_unmultiplied([img.width() as usize,img.height() as usize],img.as_raw());
            (id,ctx.load_texture(filename,ci,egui::TextureOptions::LINEAR))
        });
    }
    if let (Some(frames),Some((_,tex)))=(&s.gif_frames,&mut s.wallpaper) {
        if s.page==Page::Desktop && crate::royal_glass::animated() {
            let now=ctx.input(|i|i.time);
            if now>=s.gif_next {
                let (frame,delay)=&frames[s.gif_index];
                tex.set(frame.clone(),egui::TextureOptions::LINEAR);
                s.gif_index=(s.gif_index+1)%frames.len();
                s.gif_next=now+delay;
            }
            ctx.request_repaint_after(Duration::from_secs_f64((s.gif_next-now).max(0.05)));
        }
    }
    p.rect_filled(r,0.,Color32::BLACK);
    if let Some((_,tex))=&s.wallpaper {
        let v=tex.size_vec2();
        let scale=(r.width()/v.x).max(r.height()/v.y);
        let uvsize=egui::vec2(r.width()/(v.x*scale),r.height()/(v.y*scale));
        let uv=Rect::from_center_size(egui::pos2(0.5,0.5),uvsize);
        p.image(tex.id(),r,uv,Color32::WHITE);
    }
    p.rect_filled(r,0.,Color32::from_black_alpha((s.dim.clamp(0.,0.9)*255.) as u8));
}
fn decode_wallpaper_gif(bytes:&[u8])->Option<Vec<(egui::ColorImage,f64)>> {
    use image::{AnimationDecoder,ImageDecoder};
    if bytes.len()>2*1024*1024 || !bytes.starts_with(b"GIF") {return None;}
    let decoder=image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).ok()?;
    let (w,h)=decoder.dimensions();
    if w>512 || h>512 {return None;}
    let mut frames=Vec::new();
    let mut budget=0usize;
    for f in decoder.into_frames() {
        if frames.len()>=60 {return None;}
        let f=f.ok()?;
        let (n,d)=f.delay().numer_denom_ms();
        let delay=(n as f64/d.max(1) as f64/1000.).clamp(0.15,10.);
        let img=image::DynamicImage::ImageRgba8(f.into_buffer()).thumbnail(320,320).to_rgba8();
        budget+=img.as_raw().len();
        if budget>8*1024*1024{return None;}
        frames.push((egui::ColorImage::from_rgba_unmultiplied([img.width() as usize,img.height() as usize],img.as_raw()),delay));
    }
    if frames.len()>1 {Some(frames)} else {None}
}
fn open_studio(s: &mut State) {
    s.page=Page::Studio;
    s.wallpaper=None;
    s.gif_frames=None;
    rs::set_genesis_minimized(false);
}
fn toggle(s: &mut State,a: App) {
    s.window=if s.window==Some(a) {None} else {Some(a)};
    s.maximized=false;s.snap=0;
}
/// True when the shell takes the frame. A pending visual MCP request gets the
/// existing native Studio renderer, never a second render target.
pub fn shell(ed: &mut Editor,ui: &mut Ui,ctx: &Context) -> bool {
    if rustudio_core::android_ffi::is_test_loop() {return false;}
    ed.serena_sync_project(false);
    let now=ctx.input(|i|i.time);
    let mut s=ctx.data_mut(|d|d.get_temp::<State>(key())).unwrap_or_else(||{
        crate::android_bridge::set_orientation(2);
        rs::set_setup_done(true);
        rs::set_mobile_ui_session(true);
        State { page:Page::Boot,started:now,reveal:None,window:None,maximized:false,snap:0,scale:rs::saved_value("serena_ui_scale").and_then(|v|v.as_f64()).unwrap_or(1.).clamp(0.75,1.35) as f32,opacity:rs::saved_value("serena_window_opacity").and_then(|v|v.as_f64()).unwrap_or(0.86).clamp(0.6,1.) as f32,wallpaper:None,
            gif_frames:None,gif_index:0,gif_next:0.,
            dim:rs::saved_value("genesis_dim").and_then(|v|v.as_f64()).unwrap_or(0.36) as f32,selected:None,
            notch_hidden:false,notch_progress:0.,notch_at:now,notch_studio:false,music_panel:false,
            welcome_until:0.,setup:!rs::saved_value("genesis_setup_v06").and_then(|v|v.as_bool()).unwrap_or(false),
            backend:crate::studio_settings::graphics_mode(),profile:if !rs::saved_value("genesis_setup_v06").and_then(|v|v.as_bool()).unwrap_or(false) && rustudio_render::gpu_caps::android_is_low_ram(){rs::PhantomProfile::Potato}else{rs::preferred_phantom_profile()} }
    });
    if s.page==Page::Studio {
        notch(ed,ctx,&mut s,true);
        if s.page==Page::Studio {
            ctx.data_mut(|d|d.insert_temp(key(),s));
            return false;
        }
    }
    if s.page==Page::Desktop && ed.mcp.needs_visual_frame() && !ed.start.visible {
        rs::set_mobile_ui_session(true);
        // Keep forced AI Only and use the original temporary visual request path.
        ctx.data_mut(|d|d.insert_temp(key(),s));
        return false;
    }
    let r=ui.available_rect_before_wrap();
    if s.page==Page::Boot {
        let p=ui.painter_at(r);
        if crate::royal_glass::animated() && now-s.started<4.0 {
            p.rect_filled(r,0.,Color32::from_rgb(13,9,19));
            let time=(now-s.started) as f32;
            let tree=r#"       *  .  *       *
   . *  ╱\   * .  *
      ╱  \╱╲     .
  * ╱╲ ╱╲ ╱  ╲ *
     ╲ ╲╱ ╱
       ╲ ╱
        ║
       ╱║╲"#;
            p.text(r.center()-egui::vec2(0.,r.height()*0.13),egui::Align2::CENTER_CENTER,tree,
                FontId::monospace((r.width()*0.045).clamp(12.,24.)),Color32::from_rgb(255,132,192));
            for i in 0..22 {
                let x=r.left()+r.width()*((i as f32*0.618+time*0.016).fract());
                let y=r.top()+r.height()*((i as f32*0.371+time*0.15).fract());
                p.circle_filled(egui::pos2(x,y),2.2,Color32::from_rgba_unmultiplied(255,152,204,138));
            }
            let alpha=((time-1.9)*1.5).clamp(0.,1.);
            p.text(r.center()+egui::vec2(0.,r.height()*0.17),egui::Align2::CENTER_CENTER,
                if time<2.7 {"R"}else{"S"},FontId::monospace(62.),Color32::from_white_alpha((alpha*255.) as u8));
        } else {
            paint_wallpaper(ctx,&p,r,&mut s);
            p.text(r.center(),egui::Align2::CENTER_CENTER,"S",FontId::monospace(90.),Color32::WHITE);
        }
        p.text(egui::pos2(r.center().x,r.top()+r.height()*0.69),egui::Align2::CENTER_CENTER,
            "SERENA",FontId::proportional(29.),Color32::WHITE);
        egui::Area::new(key().with("enter")).anchor(egui::Align2::CENTER_BOTTOM,egui::vec2(0.,-42.))
            .show(ctx,|ui|{
                if button(ui,"ENTER RuGENESIS",true) {
                    s.page=Page::Desktop;
                    s.wallpaper=None;
                    s.reveal=Some(now);
                    s.welcome_until=now+2.1;
                    crate::android_bridge::set_orientation(1);
                    rs::set_genesis_minimized(true);
                    ctx.request_repaint();
                }
            });
        if now-s.started<4. && crate::royal_glass::animated() {ctx.request_repaint_after(Duration::from_millis(67));}
        ctx.data_mut(|d|d.insert_temp(key(),s));
        return true;
    }
    rs::set_genesis_minimized(true);
    let p=ui.painter_at(r);
    paint_wallpaper(ctx,&p,r,&mut s);
    let insets=crate::android_bridge::safe_insets_for(ctx);
    let clock=chrono::Local::now();
    let at=egui::pos2(r.right()-insets[2]-16.,r.bottom()-insets[3]-14.);
    p.text(at,egui::Align2::RIGHT_BOTTOM,clock.format("%a, %d %b").to_string(),FontId::proportional(12.),Color32::LIGHT_GRAY);
    egui::Area::new(key().with("clock")).anchor(egui::Align2::RIGHT_BOTTOM,egui::vec2(-insets[2]-16.,-insets[3]-30.))
        .interactable(false).show(ctx,|ui|{ui.label(RichText::new(clock.format("%H:%M").to_string()).strong().size(30.).color(Color32::WHITE));});
    let size=((r.width()-32.)/10.-9.).clamp(20.,44.);
    let clock_overlap=r.width()<710.;
    egui::Area::new(key().with("taskbar"))
        .anchor(egui::Align2::CENTER_BOTTOM,egui::vec2(0.,-insets[3]-if clock_overlap{68.}else{8.}))
        .show(ctx,|ui|{
            egui::Frame::new().fill(Color32::from_black_alpha(204)).corner_radius(20.)
                .stroke(egui::Stroke::new(1.,Color32::from_gray(85))).inner_margin(8.).show(ui,|ui| {
                    ui.horizontal(|ui|{
                        ui.spacing_mut().item_spacing.x=5.;
                        if dock_icon(ui,"Studio","package",false,size){open_studio(&mut s);}
                        for (a,icon) in [(App::Web,"world"),(App::Agents,"sparkles"),(App::Meshier,"package"),(App::Organize,"activity"),(App::Files,"folders"),(App::Music,"music"),(App::Wallpaper,"mountain"),(App::Performance,"activity"),(App::Settings,"settings")]{
                            if dock_icon(ui,name(a),icon,s.window==Some(a),size){toggle(&mut s,a);}
                        }
                    });
                });
        });
    notch(ed,ctx,&mut s,false);
    if now<s.welcome_until {
        let alpha=((s.welcome_until-now).min(now-(s.welcome_until-2.1))*3.).clamp(0.,1.) as f32;
        p.text(r.center(),egui::Align2::CENTER_CENTER,"Welcome to RuGENESIS",FontId::proportional(28.),Color32::from_white_alpha((alpha*255.) as u8));
        ctx.request_repaint_after(Duration::from_millis(67));
    } else if s.setup && s.page==Page::Desktop {
        egui::Window::new("Quick Setup").id(key().with("quick-setup")).collapsible(false).resizable(false)
            .anchor(egui::Align2::CENTER_CENTER,egui::Vec2::ZERO).frame(frame()).show(ctx,|ui|setup_ui(ui,&mut s));
    }
    if s.page==Page::Desktop {
        if let Some(a)=s.window {
            let mut open=true;
            let mut minimize=false;
            let mut maximize=false;
            let mut snap=s.snap;
            let mut win=egui::Window::new(name(a)).id(key().with((name(a),s.maximized,s.snap))).frame(frame().fill(Color32::from_black_alpha((s.opacity*255.) as u8)))
                .open(&mut open).resizable(true).collapsible(false)
                .default_size(egui::vec2((r.width()*0.64).min(540.),(r.height()*0.60).max(100.)))
                .max_size(egui::vec2((r.width()-24.).max(120.),(r.height()-80.).max(100.)))
                .default_pos(egui::pos2(r.left()+r.width()*0.25,r.top()+24.));
            if s.maximized { win=win.fixed_rect(r.shrink2(egui::vec2(12.,48.))); }
            else if s.snap!=0 {
                let left=if s.snap<0 {r.left()+8.}else{r.center().x+4.};
                win=win.fixed_rect(Rect::from_min_size(egui::pos2(left,r.top()+14.),egui::vec2((r.width()*0.5-12.).max(120.),(r.height()-92.).max(100.))));
            }
            win.show(ctx,|ui|{
                for font in ui.style_mut().text_styles.values_mut(){font.size*=s.scale;}
                ui.horizontal_wrapped(|ui|{
                    if button(ui,"Minimize",false){minimize=true;}
                    if button(ui,if s.maximized {"Restore"} else {"Maximize"},false){maximize=true;}
                    if button(ui,"Left",s.snap<0){snap=if snap<0{0}else{-1};}
                    if button(ui,"Right",s.snap>0){snap=if snap>0{0}else{1};}
                });
                ui.separator();
                match a {
                    App::Web => {
                        crate::mobile_ui::browser::show(ui);
                        let page=ui.available_rect_before_wrap();
                        if page.is_positive() {ui.allocate_rect(page,egui::Sense::hover());}
                    },
                    App::Agents => {
                        crate::phantom::status(ed,ui);
                        let mut only=rs::ai_only_mode();
                        if ui.checkbox(&mut only,"RuStudio AI Only").changed(){rs::set_ai_only_mode(only);}
                        presence_controls(ed,ui,&mut s);
                        if ui.button("RuOrganize").clicked(){toggle(&mut s,App::Organize);}
                        if ui.button("MCP settings").clicked(){ed.mcp.panel_open=true;}
                    }
                    App::Meshier => ed.mcp.genesis_team.mesh_ui(ui),
                    App::Organize => {
                        let clients=ed.mcp.clients().into_iter().map(|c|c.name).collect::<Vec<_>>();
                        ed.mcp.genesis_team.organize_ui(ui,&clients);
                    },
                    App::Music => crate::phantom::music(ui),
                    App::Performance => {crate::phantom::profiles(ui); crate::phantom::status(ed,ui);}
                    App::Files => {
                        ui.label("Open existing project or project folder in Studio.");
                        if ui.button("Project library").clicked(){ed.show_start_page();open_studio(&mut s);}
                        if ui.button("Open folder").clicked(){open_studio(&mut s);ed.request(PendingAction::OpenFolder);}
                    }
                    App::Settings => {
                        ui.label("Serena Desktop");
                        if ui.add(egui::Slider::new(&mut s.scale,0.75..=1.35).text("Window text scale")).changed(){
                            rs::set("serena_ui_scale",Some(serde_json::json!(s.scale)));rs::flush();
                        }
                        if ui.add(egui::Slider::new(&mut s.opacity,0.6..=1.).text("Window opacity")).changed(){
                            rs::set("serena_window_opacity",Some(serde_json::json!(s.opacity)));rs::flush();
                        }
                        if ui.button("Reset desktop appearance").clicked(){s.scale=1.;s.opacity=0.86;rs::set("serena_ui_scale",None);rs::set("serena_window_opacity",None);rs::flush();}
                        setup_ui(ui,&mut s);
                    },
                    App::Wallpaper => {
                        if ui.add(egui::Slider::new(&mut s.dim,0.0..=0.9).text("Dark overlay")).changed(){
                            rs::set("genesis_dim",Some(serde_json::json!(s.dim)));rs::flush();
                        }
                        if ui.button("Choose landscape wallpaper").clicked(){
                            rustudio_core::android_ffi::genesis_pick_wallpaper(1);
                        }
                        if ui.button("Choose portrait wallpaper").clicked(){
                            rustudio_core::android_ffi::genesis_pick_wallpaper(2);
                        }
                        if ui.button("Restore defaults").clicked(){
                            if let Some(base)=rustudio_core::android_ffi::files_dir(){
                                for f in ["genesis-landscape.jpg","genesis-portrait.jpg"]{let _=std::fs::remove_file(base.join(f));}
                            }
                            s.wallpaper=None;
                        }
                        ui.label("JPG, PNG and small GIFs. GIF animation pauses in Studio and low-power profiles; oversized GIFs use a static frame.");
                    }
                }
            });
            if minimize || !open {s.window=None;s.maximized=false;s.snap=0;}
            else if maximize{s.maximized=!s.maximized;s.snap=0;}
            else if snap!=s.snap{s.snap=snap;s.maximized=false;}
            ed.serena_sync_project(false);
        }
        if let Some(start)=s.reveal {
            let elapsed=(now-start) as f32;
            if elapsed<0.85 && crate::royal_glass::animated(){
                let painter=ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground,key().with("reveal")));
                crate::royal_glass::genesis_wave(&painter,r,3.9,Some(elapsed));
                ctx.request_repaint_after(Duration::from_millis(67));
            } else {s.reveal=None;}
        }
    }
    ctx.request_repaint_after(Duration::from_secs(1));
    ctx.data_mut(|d|d.insert_temp(key(),s));
    true
}

fn presence_controls(ed: &mut Editor,ui: &mut Ui,s: &mut State){
    let clients=ed.mcp.clients();
    if clients.is_empty(){ui.label("No connected MCP clients.");}
    let mut groups=std::collections::BTreeMap::<String,Vec<String>>::new();
    for client in clients {
        groups.entry(crate::genesis_team::group_name(&client.name).to_string()).or_default().push(client.name);
    }
    for (group, sessions) in groups {
        egui::CollapsingHeader::new(format!("{group} · {} sessions",sessions.len())).id_salt(&group).show(ui,|ui|{
            for id in sessions {
                ui.horizontal_wrapped(|ui|{
                    ui.label(&id);
                    ui.label(ed.mcp.genesis_team.location(&id));
                    if ui.add_enabled(!ed.start.visible && ed.mcp.genesis_cameras.contains_key(&id),egui::Button::new("AI POV")).clicked(){
                        s.selected=Some(id.clone());
                        ed.mcp.genesis_pov=Some(id.clone());
                        open_studio(s);
                    }
                });
            }
        });
    }
    if ui.button("Return to my camera").clicked(){ed.mcp.genesis_pov=None;s.selected=None;}
}


// Editor-only cyber-glass markers. Their positions are camera poses, never
// Roblox instances; no physics, lighting pass, per-agent render targets or
// saved project mutations. Unknown identity is the transport's client label.
pub fn paint_presence(ed:&Editor,p:&egui::Painter,r:Rect) {
    if ed.game.is_playing() || rs::ai_only_mode() {return;}
    let mode=rustudio_render::sfe::effective_mode();
    if mode!=0 {
        let f=rustudio_render::sfe::rates();
        let text=format!("SFE EXP · Native {:.0}/s · Generated {:.0}/s · Present {:.0}/s",f[0],f[1],f[2]+f[3]);
        let at=r.left_top()+egui::vec2(12.,12.);
        p.text(at,egui::Align2::LEFT_TOP,text,FontId::monospace(10.),Color32::from_rgb(255,143,203));
    }
    let t=(p.ctx().input(|i|i.time)*15.).floor() as f32 / 15.;
    let online:std::collections::HashSet<_>=ed.mcp.clients().into_iter().map(|c|c.name).collect();
    for (i,(name,cam)) in ed.mcp.genesis_cameras.iter().enumerate() {
        // Keep a short camera cache for reconnects, but never render offline markers.
        if !online.contains(name)||ed.mcp.genesis_pov.as_ref()==Some(name){continue;}
        let center=cam.pos+glam::Vec3::Y*(0.7+(t*2.+i as f32).sin()*0.12);
        let Some(c)=ed.game.cam.project(r,center) else{continue;};
        if !r.expand(40.).contains(c){continue;}
        let right=cam.right()*0.50;
        let up=cam.up()*0.50;
        let front=cam.forward()*0.50;
        let world=[center-right-up-front,center+right-up-front,center+right+up-front,center-right+up-front,
            center-right-up+front,center+right-up+front,center+right+up+front,center-right+up+front];
        let Some(points)=world.iter().map(|v|ed.game.cam.project(r,*v)).collect::<Option<Vec<_>>>() else{continue;};
        let mut faces=[[0,1,2,3],[4,5,6,7],[0,1,5,4],[3,2,6,7],[0,3,7,4],[1,2,6,5]];
        let depth=|face:&[usize;4]|face.iter().map(|&j|(world[j]-ed.game.cam.pos).dot(ed.game.cam.forward())).sum::<f32>();
        faces.sort_by(|a,b|depth(b).total_cmp(&depth(a)));
        let painter=p.with_clip_rect(r);
        for (j,face) in faces.iter().enumerate() {
            let v=face.iter().map(|&n|points[n]).collect();
            painter.add(egui::Shape::convex_polygon(v,Color32::from_rgba_unmultiplied(12+j as u8*8,12+j as u8*8,15+j as u8*8,185),
                egui::Stroke::new(0.9,Color32::from_gray(170))));
        }
        let face=center+front*1.03;
        if (ed.game.cam.pos-face).dot(cam.forward())>0. {
            for eye in [face-right*0.42+up*0.16,face+right*0.42+up*0.16] {
                if let Some(e)=ed.game.cam.project(r,eye){painter.circle_filled(e,3.8,Color32::from_rgb(255,95,175));painter.circle_filled(e,1.5,Color32::WHITE);}
            }
        }
        if let (Some(a),Some(b))=(ed.game.cam.project(r,center+front),ed.game.cam.project(r,center+cam.forward()*4.0)) {
            painter.line_segment([a,b],egui::Stroke::new(1.4,Color32::from_rgb(255,95,175)));
        }
        let top=points.iter().map(|p|p.y).fold(f32::INFINITY,f32::min);
        painter.text(egui::pos2(c.x,top-3.),egui::Align2::CENTER_BOTTOM,name,FontId::proportional(11.),Color32::WHITE);
    }
}
