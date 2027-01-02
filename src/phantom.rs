//! Compact Android control deck; uses the existing MCP permission model.
use crate::app::Editor;
use egui::{Color32, RichText};
use rustudio_core::rustudio_settings::{self as rs, PhantomProfile};

pub fn profiles(ui: &mut egui::Ui) {
    let mut current = rs::phantom_profile();
    let mut diablo = rs::diablo_mode();
    ui.horizontal_wrapped(|ui| {
        for p in PhantomProfile::ALL {
            if ui.selectable_label(!diablo && current == p, p.label()).clicked() {
                rs::set_phantom_profile(p);
                current = p;
                diablo = false;
                ui.ctx().request_repaint();
            }
        }
        #[cfg(target_os = "android")]
        if ui.selectable_label(diablo, "Diablo").clicked() {
            rs::set_diablo_mode();
            diablo = true;
            ui.ctx().request_repaint();
        }
    });
    if diablo {
        ui.label(RichText::new("DIABLO MODE · active FPS follows limits; idle viewport capped at 15 FPS; decorative animations disabled").small());
        ui.separator();
        ui.label("Serena Frame Engine (SFE)");
        let mut mode=rs::sfe_preset();
        ui.horizontal_wrapped(|ui| {
            for (i,preset) in ["Off", "Instant", "Default", "Minimum", "Maximum", "Breakers"].into_iter().enumerate() {
                if ui.selectable_label(mode==i as u8,preset).clicked() {mode=i as u8;rs::set_sfe_preset(mode);ui.ctx().request_repaint();}
            }
        });
        let c=rustudio_render::sfe::counters();
        ui.label(format!("Experimental · effective preset: {} · native renders {} · generated {} · surface present returns native {} / generated {}",["Off","Instant","Default","Minimum","Maximum","Breakers"][rustudio_render::sfe::effective_mode() as usize],c[0],c[1],c[2],c[3]));
        ui.label(RichText::new("Off by default. Scene resolution capped at 640×480 while active; upper presets require available refresh rate. Physical-device validation pending.").small());
        return;
    }
    ui.label(RichText::new(match current {
        PhantomProfile::Potato => "Low graphics · 30 FPS ceiling · no decoration",
        PhantomProfile::Balanced => "Automatic device quality · adaptive FPS",
        PhantomProfile::Overdrive => "Interactive FPS follows your performance settings",
        PhantomProfile::Phantom => "MCP priority · 3D viewport sleeps until needed",
    }).small().color(Color32::LIGHT_GRAY));
}

#[cfg(target_os = "android")]
#[derive(Clone)]
struct Sample { at: f64, ram: Option<(u64,u64)>, keep_alive: bool, music: String }
#[cfg(target_os = "android")]
fn sample(ctx: &egui::Context) -> Sample {
    let now = ctx.input(|i| i.time);
    let id = egui::Id::new("phantom-health-sample");
    if let Some(s) = ctx.data_mut(|d| d.get_temp::<Sample>(id)) {
        if now-s.at < 1.5 { return s; }
    }
    let s = Sample { at: now, ram: rustudio_core::android_ffi::memory_stats_mb(),
        keep_alive: rustudio_core::android_ffi::phantom_keep_alive(),
        music: rustudio_core::android_ffi::phantom_music_status() };
    ctx.data_mut(|d| d.insert_temp(id,s.clone()));
    s
}

#[cfg(target_os = "android")]
pub fn music_status(ctx:&egui::Context)->String {
    sample(ctx).music
}

pub fn status(ed: &Editor, ui: &mut egui::Ui) {
    let (color, status) = ed.mcp_status_text();
    let clients = ed.mcp.clients().len();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("● {status}")).color(color).strong());
        ui.label(format!("{clients} client(s)"));
        ui.label(format!("{} pending", ed.mcp.pending.len() + ed.mcp.confirm.len()));
    });
    #[cfg(target_os = "android")]
    {
        let s = sample(ui.ctx());
        let pressure = rustudio_core::thermal::pressure().as_str();
        let low_ram = rustudio_render::gpu_caps::android_is_low_ram();
        let fps_cap = rs::phantom_frame_cap(low_ram);
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("UI {:.0} FPS", ed.fps));
            ui.label(format!("Cap {}", fps_cap.map_or("system".into(), |f| format!("{f:.0}"))));
            ui.label(format!("Thermal: {pressure}"));
        });
        ui.horizontal_wrapped(|ui| {
            if let Some((used, available)) = s.ram {
                ui.label(format!("RAM {used} MiB · free {available} MiB"));
            } else { ui.label("RAM unavailable"); }
            ui.label(if low_ram { "Low-RAM device" } else { "Standard device" });
        });
        ui.label(RichText::new(if s.keep_alive {
            "Background service active"
        } else { "Background service inactive · Android may suspend MCP" }).small());
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(1500));
    }
}

#[cfg(target_os = "android")]
pub fn music(ui: &mut egui::Ui) {
    use rustudio_core::android_ffi as a;
    let s = sample(ui.ctx());
    ui.label(RichText::new("Local soundtrack").strong());
    ui.label(RichText::new(s.music).small());
    ui.horizontal_wrapped(|ui| {
        if ui.button("Choose audio").clicked() { a::phantom_music_pick(); }
        if ui.button("Play / Pause").clicked() { a::phantom_music_toggle(); }
        if ui.button("Stop").clicked() { a::phantom_music_stop(); }
    });
    let key = egui::Id::new("phantom-music-volume");
    let mut volume = ui.ctx().data_mut(|d| d.get_temp::<i32>(key)).unwrap_or(35);
    if ui.add(egui::Slider::new(&mut volume, 0..=100).text("Volume %")).changed() {
        ui.ctx().data_mut(|d| d.insert_temp(key,volume));
        a::phantom_music_volume(volume);
    }
    ui.label(RichText::new("Optional local file. Pauses when the app is hidden.").small());
}

pub fn ai_first_dock(ed: &mut Editor) {
    use rustudio_core::mobile_layout::{MenuItem, MobileAction, WidgetKind};
    let old = ed.mobile_ui.layout.clone();
    let Some(widget) = ed.mobile_ui.layout.widgets.iter_mut().find(|w| w.id == "drawers") else { return; };
    let WidgetKind::Bar { items, .. } = &mut widget.kind else { return; };
    for action in [MobileAction::DrawerBrowser, MobileAction::DrawerAssistant] {
        if let Some(i) = items.iter().position(|item| matches!(item, MenuItem::Action { action: a } if *a == action)) {
            let item = items.remove(i); items.insert(0,item);
        }
    }
    ed.mobile_ui.layout_undo = Some(old);
    ed.mobile_ui.layout.save_to_disk();
}

pub fn workspace(ed: &mut Editor, ui: &mut egui::Ui) {
    let area = ui.available_rect_before_wrap();
    let safe = area.shrink(12.);
    let pad: f32 = if area.height() > area.width() { 110. } else { 44. };
    let top = pad.min((area.height()*0.22).max(4.));
    ui.add_space(top);
    egui::ScrollArea::vertical().id_salt("phantom-workspace-scroll")
        .max_height((area.height()-top-48.).max(80.)).show(ui, |ui| {
    ui.vertical_centered(|ui| {
        egui::Frame::new().fill(Color32::from_black_alpha(204))
            .corner_radius(20.).stroke(egui::Stroke::new(1.,Color32::from_gray(77)))
            .inner_margin(14.).show(ui, |ui| {
                ui.set_max_width(safe.width().min(500.).max(100.));
                ui.label(RichText::new("PHANTOM WORKSPACE").size(20.).strong().color(Color32::WHITE));
                ui.label(RichText::new("Viewport sleeping · AI editing remains available").small());
                status(ed,ui);
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Resume viewport").clicked() { rs::set_phantom_profile(PhantomProfile::Balanced); }
                    if ui.button("MCP dashboard").clicked() { ed.mcp.panel_open = true; ed.mcp.tab = crate::mcp::ui::Tab::Settings; }
                    if ui.button("Web AI").clicked() { ed.mobile_open_drawer(crate::mobile_ui::MobileDrawer::Browser); }
                    if ui.button("Activity").clicked() { ed.mcp.tab = crate::mcp::ui::Tab::Activity; ed.mcp.panel_open = true; }
                });
                if ed.mcp.wanted() && ui.add(egui::Button::new(RichText::new("Disconnect AI").color(Color32::LIGHT_RED))).clicked() {
                    ed.mcp.phantom_stop();
                }
            });
    });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_caps_respect_device_class_and_idle() {
        assert_eq!(PhantomProfile::Balanced.fps_cap(true,true),Some(45.));
        assert_eq!(PhantomProfile::Balanced.fps_cap(true,false),Some(60.));
        assert_eq!(PhantomProfile::Balanced.fps_cap(false,false),Some(30.));
        assert_eq!(PhantomProfile::Overdrive.fps_cap(true,true),None);
        assert_eq!(PhantomProfile::Phantom.fps_cap(false,true),Some(15.));
    }
}
