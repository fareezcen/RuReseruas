//! RuGENESIS: lightweight Android desktop, with original editor retained as a
//! single full-screen application. Hidden Studio never draws its viewport.
use crate::app::{Editor, PendingAction};
use egui::{Color32, Context, FontId, Id, Rect, RichText, Ui};
use rustudio_core::rustudio_settings as rs;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page { Boot, Desktop, Studio }
#[derive(Clone, Copy, PartialEq, Eq)]
enum App { Web, Agents, Music, Performance, Wallpaper, Files }
#[derive(Clone)]
struct State {
    page: Page,
    started: f64,
    reveal: Option<f64>,
    window: Option<App>,
    maximized: bool,
    wallpaper: Option<(String, egui::TextureHandle)>,
    dim: f32,
    selected: Option<String>,
}
fn key() -> Id { Id::new("genesis-shell-v05") }
fn frame() -> egui::Frame {
    egui::Frame::new().fill(Color32::from_black_alpha(204))
        .stroke(egui::Stroke::new(1.,Color32::from_gray(100)))
        .corner_radius(18.).inner_margin(12.)
}
fn name(a: App) -> &'static str {
    match a { App::Web => "RuWeb", App::Agents => "AI Hub", App::Music => "Music",
        App::Performance => "Performance", App::Wallpaper => "Wallpaper", App::Files => "Files" }
}
fn button(ui: &mut Ui, title: &str, active: bool) -> bool {
    let (r,response) = ui.allocate_exact_size(egui::vec2((title.chars().count() as f32*7.+24.).max(52.),34.),egui::Sense::click());
    crate::royal_glass::capsule(ui,r,response.id,active || response.hovered());
    ui.painter().text(r.center(),egui::Align2::CENTER_CENTER,title,FontId::proportional(13.),crate::royal_glass::ink());
    response.clicked()
}
fn icon_button(ui:&mut Ui,title:&str,icon:&str,active:bool)->bool{
    let (r,response)=ui.allocate_exact_size(egui::vec2(96.,40.),egui::Sense::click());
    crate::royal_glass::capsule(ui,r,response.id,active||response.hovered());
    crate::royal_glass::paint_icon(ui.painter(),Rect::from_center_size(r.left_center()+egui::vec2(17.,0.),egui::vec2(20.,20.)),icon,Color32::LIGHT_GRAY);
    ui.painter().text(r.left_center()+egui::vec2(31.,0.),egui::Align2::LEFT_CENTER,title,FontId::proportional(12.),crate::royal_glass::ink());
    response.clicked()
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
        let decoded = data.as_deref().and_then(|b|image::load_from_memory(b).ok())
            .or_else(||image::load_from_memory(fallback).ok());
        s.wallpaper = decoded.map(|img|{
            let img=img.to_rgba8();
            let ci=egui::ColorImage::from_rgba_unmultiplied([img.width() as usize,img.height() as usize],img.as_raw());
            (id,ctx.load_texture(filename,ci,egui::TextureOptions::LINEAR))
        });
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
fn open_studio(s: &mut State) {
    s.page=Page::Studio;
    s.wallpaper=None;
    rs::set_genesis_minimized(false);
}
fn toggle(s: &mut State,a: App) {
    s.window=if s.window==Some(a) {None} else {Some(a)};
    s.maximized=false;
}
/// True when the shell takes the frame. A pending visual MCP request gets the
/// existing native Studio renderer, never a second render target.
pub fn shell(ed: &mut Editor,ui: &mut Ui,ctx: &Context) -> bool {
    if rustudio_core::android_ffi::is_test_loop() {return false;}
    let now=ctx.input(|i|i.time);
    let mut s=ctx.data_mut(|d|d.get_temp::<State>(key())).unwrap_or_else(||{
        crate::android_bridge::set_orientation(2);
        rs::set_setup_done(true);
        rs::set_mobile_ui_session(true);
        State { page:Page::Boot,started:now,reveal:None,window:None,maximized:false,wallpaper:None,
            dim:rs::saved_value("genesis_dim").and_then(|v|v.as_f64()).unwrap_or(0.36) as f32,selected:None }
    });
    if s.page==Page::Studio {
        egui::Area::new(key().with("minimize")).order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_TOP,egui::vec2(-12.,10.))
            .show(ctx,|ui|{
                if ed.mcp.genesis_pov.is_some() && button(ui,"My POV",true) {ed.mcp.genesis_pov=None;}
                if button(ui,"− RuGENESIS",false) {
                    s.page=Page::Desktop;
                    s.window=None;
                    rs::set_genesis_minimized(true);
                    ctx.request_repaint();
                }
            });
        ctx.data_mut(|d|d.insert_temp(key(),s));
        return false;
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
            crate::royal_glass::genesis_wave(&p,r,((now-s.started) as f32).min(3.9),None);
        } else {
            paint_wallpaper(ctx,&p,r,&mut s);
            p.text(r.center(),egui::Align2::CENTER_CENTER,"R",FontId::monospace(90.),Color32::WHITE);
        }
        p.text(egui::pos2(r.center().x,r.top()+r.height()*0.69),egui::Align2::CENTER_CENTER,
            "RuGENESIS",FontId::proportional(29.),Color32::WHITE);
        egui::Area::new(key().with("enter")).anchor(egui::Align2::CENTER_BOTTOM,egui::vec2(0.,-42.))
            .show(ctx,|ui|{
                if button(ui,"ENTER RuGENESIS",true) {
                    s.page=Page::Desktop;
                    s.wallpaper=None;
                    s.reveal=Some(now);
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
    let (color,status)=ed.mcp_status_text();
    let insets=crate::android_bridge::safe_insets_for(ctx);
    egui::Area::new(key().with("desktop-apps"))
        .anchor(egui::Align2::LEFT_TOP,egui::vec2(insets[0]+14.,insets[1]+10.))
        .show(ctx,|ui|{
            ui.label(RichText::new("RuGENESIS").size(24.).strong().color(Color32::WHITE));
            ui.label(RichText::new("OVERMIND AWAKENING").size(10.).color(Color32::LIGHT_GRAY));
            ui.add_space(8.);
            if icon_button(ui,"Studio","package",false) {open_studio(&mut s);}
            if icon_button(ui,"Files","folders",s.window==Some(App::Files)){toggle(&mut s,App::Files);}
            if icon_button(ui,"Wallpaper","mountain",s.window==Some(App::Wallpaper)){toggle(&mut s,App::Wallpaper);}
        });
    egui::Area::new(key().with("taskbar"))
        .anchor(egui::Align2::CENTER_BOTTOM,egui::vec2(0.,-insets[3]-8.))
        .show(ctx,|ui|{
            frame().show(ui,|ui|{ui.horizontal_wrapped(|ui|{
                if button(ui,"Studio",false){open_studio(&mut s);}
                for a in [App::Web,App::Agents,App::Music,App::Performance] {
                    if button(ui,name(a),s.window==Some(a)){toggle(&mut s,a);}
                }
                ui.label(RichText::new(format!("● {status}")).color(color).small());
                ui.label(RichText::new("AI ONLY").small());
            });});
        });
    if s.page==Page::Desktop {
        if let Some(a)=s.window {
            let mut open=true;
            let mut minimize=false;
            let mut maximize=false;
            let mut win=egui::Window::new(name(a)).id(key().with((name(a),s.maximized))).frame(frame())
                .open(&mut open).resizable(true).collapsible(false)
                .default_size(egui::vec2((r.width()*0.64).min(540.),(r.height()*0.60).max(100.)))
                .max_size(egui::vec2((r.width()-24.).max(120.),(r.height()-80.).max(100.)))
                .default_pos(egui::pos2(r.left()+r.width()*0.25,r.top()+24.));
            if s.maximized { win=win.fixed_rect(r.shrink2(egui::vec2(12.,48.))); }
            win.show(ctx,|ui|{
                ui.horizontal(|ui|{
                    if button(ui,"Minimize",false){minimize=true;}
                    if button(ui,if s.maximized {"Restore"} else {"Maximize"},false){maximize=true;}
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
                        presence_controls(ed,ui,&mut s);
                        if ui.button("MCP settings").clicked(){ed.mcp.panel_open=true;}
                    }
                    App::Music => crate::phantom::music(ui),
                    App::Performance => {crate::phantom::profiles(ui); crate::phantom::status(ed,ui);}
                    App::Files => {
                        ui.label("Open existing project or project folder in Studio.");
                        if ui.button("Project library").clicked(){ed.show_start_page();open_studio(&mut s);}
                        if ui.button("Open folder").clicked(){open_studio(&mut s);ed.request(PendingAction::OpenFolder);}
                    }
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
                        ui.label("Static photos: JPG, PNG, WebP. Video playback is not supported in this build.");
                    }
                }
            });
            if minimize || !open {s.window=None;s.maximized=false;}
            if maximize{s.maximized=!s.maximized;}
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
    ctx.request_repaint_after(Duration::from_millis(250));
    ctx.data_mut(|d|d.insert_temp(key(),s));
    true
}

fn presence_controls(ed: &mut Editor,ui: &mut Ui,s: &mut State){
    let clients=ed.mcp.clients();
    if clients.is_empty(){ui.label("No connected MCP clients.");}
    for client in clients {
        ui.horizontal(|ui|{
            ui.label(&client.name);
            if ui.add_enabled(!ed.start.visible && ed.mcp.genesis_cameras.contains_key(&client.name),egui::Button::new("AI POV")).clicked(){
                s.selected=Some(client.name.clone());
                ed.mcp.genesis_pov=Some(client.name);
                open_studio(s);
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
    let t=(p.ctx().input(|i|i.time)*15.).floor() as f32 / 15.;
    for (i,(name,cam)) in ed.mcp.genesis_cameras.iter().enumerate() {
        if ed.mcp.genesis_pov.as_ref()==Some(name){continue;}
        let pos=cam.pos+glam::Vec3::Y*0.9;
        let Some(center)=ed.game.cam.project(r,pos) else{continue;};
        if !r.shrink(22.).contains(center){continue;}
        let center=center+egui::vec2(0.,(t*2.+i as f32).sin()*2.);
        let head=Rect::from_center_size(center,egui::vec2(30.,26.));
        let p=p.with_clip_rect(r);
        p.rect_filled(head,4.,Color32::from_black_alpha(204));
        p.rect_stroke(head,4.,egui::Stroke::new(1.5,Color32::LIGHT_GRAY),egui::StrokeKind::Inside);
        p.line_segment([head.left_top(),head.left_top()+egui::vec2(6.,-5.)],egui::Stroke::new(1.,Color32::GRAY));
        p.line_segment([head.left_top()+egui::vec2(6.,-5.),head.right_top()+egui::vec2(6.,-5.)],egui::Stroke::new(1.,Color32::GRAY));
        p.line_segment([head.right_top()+egui::vec2(6.,-5.),head.right_top()],egui::Stroke::new(1.,Color32::GRAY));
        for x in [-6.,6.] {p.circle_filled(center+egui::vec2(x,-1.),2.,Color32::WHITE);}
        p.text(center-egui::vec2(0.,24.),egui::Align2::CENTER_BOTTOM,name,FontId::proportional(11.),Color32::WHITE);
    }
}
