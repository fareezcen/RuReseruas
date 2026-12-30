//! RuReseruas mobile-only decoration. No render targets, blur, or background jobs.
use egui::{Color32, Context, FontId, Id, Pos2, Rect, Shape, Stroke};
use std::time::Duration;

pub fn enabled() -> bool { cfg!(target_os = "android") }
pub fn animated() -> bool {
    enabled() && !rustudio_core::rustudio_settings::royal_potato_mode()
        && rustudio_core::rustudio_settings::phantom_profile() != rustudio_core::rustudio_settings::PhantomProfile::Potato
}
pub fn ink() -> Color32 { Color32::from_white_alpha(191) }

#[derive(Clone, Copy)]
struct Pulse { from: f32, target: f32, start: f64 }
pub fn capsule(ui: &egui::Ui, rect: Rect, id: Id, active: bool) {
    let p = ui.painter();
    let radius = rect.height().min(rect.width()) * 0.5;
    p.rect_filled(rect, radius, Color32::from_black_alpha(204));
    if active {
        // Static highlight, not a blur or an additional render pass.
        p.rect_filled(Rect::from_min_max(rect.min + egui::vec2(2., 2.),
            egui::pos2(rect.max.x - 2., rect.center().y)), radius.min(8.), Color32::from_white_alpha(17));
    }
    let r = rect.shrink(1.5);
    if !r.is_positive() { return; }
    p.rect_stroke(r, radius, Stroke::new(1.5, Color32::from_gray(82)), egui::StrokeKind::Inside);
    let target = if active { 1. } else { 0. };
    let now = ui.input(|i| i.time);
    let key = id.with("royal-pulse");
    let mut s = ui.ctx().data_mut(|d| d.get_temp::<Pulse>(key)).unwrap_or(Pulse {
        from: 0., target, start: now,
    });
    let value = |s: Pulse| {
        let elapsed = ((now - s.start) * 15.).floor() / 15.;
        let t = (elapsed / 1.4).clamp(0., 1.) as f32;
        s.from + (s.target - s.from) * t
    };
    if s.target != target {
        s = Pulse { from: value(s), target, start: now };
    }
    let progress = if animated() { value(s) } else { target };
    ui.ctx().data_mut(|d| d.insert_temp(key, s));
    if animated() && (progress - target).abs() > 0.001 {
        ui.ctx().request_repaint_after(Duration::from_millis(67));
    }
    if progress <= 0. { return; }
    // Trace both halves from bottom center, round the ends and meet at top center.
    // Inactive tabs run the exact same path in reverse.
    let rad = r.height().min(r.width()) * 0.5;
    let half_straight = (r.width() * 0.5 - rad).max(0.);
    let length = 2. * half_straight + std::f32::consts::PI * rad;
    for sign in [-1., 1.] {
        let mut points = Vec::with_capacity(33);
        for i in 0..=32 {
            let d = length * progress * i as f32 / 32.;
            let (x, y) = if d <= half_straight {
                (d, rad)
            } else if d <= half_straight + std::f32::consts::PI * rad {
                let theta = (d - half_straight) / rad.max(0.01);
                (half_straight + rad * theta.sin(), rad * theta.cos())
            } else {
                ((length - d).max(0.), -rad)
            };
            points.push(r.center() + egui::vec2(sign * x, y));
        }
        p.add(Shape::line(points, Stroke::new(2.2, Color32::WHITE)));
    }
}

#[derive(Clone, Copy)]
struct Tide { started: f64, reveal: Option<f64>, doc: u64, playing: bool, sleeping: bool }
fn key() -> Id { Id::new("rureseruas-tidal-state") }
pub fn sleep(ctx: &Context) {
    ctx.data_mut(|d| d.remove::<Tide>(key()));
}
fn state(ctx: &Context, now: f64, doc: u64, playing: bool) -> Tide {
    ctx.data_mut(|d| d.get_temp::<Tide>(key())).unwrap_or(Tide {
        started: now, reveal: None, doc, playing, sleeping: true,
    })
}

// Hand-authored ASCII letter masks: the same indexed wave particles form these
// points and then return to their diagonal flow. No raster wordmark.
const LETTERS: [[u8; 7]; 8] = [
    [30,17,17,30,20,18,17], // R
    [0,0,14,17,31,16,14], // e
    [0,0,15,16,14,1,30], // s
    [0,0,14,17,31,16,14], // e
    [0,0,22,25,16,16,16], // r
    [0,0,17,17,17,19,13], // u
    [0,0,14,1,15,17,15], // a
    [0,0,15,16,14,1,30], // s
];
fn targets() -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for (letter, rows) in LETTERS.iter().enumerate() {
        for (y, bits) in rows.iter().enumerate() {
            for x in 0..5 {
                if *bits & (1 << (4 - x)) != 0 {
                    out.push(((letter * 6 + x) as f32 - 23., y as f32 - 3.));
                }
            }
        }
    }
    out
}
fn smooth(t: f32) -> f32 { let t = t.clamp(0.,1.); t*t*(3.-2.*t) }

fn wave(p: &egui::Painter, r: Rect, elapsed: f32, reveal: Option<f32>, genesis: bool) {
    if !r.is_positive() { return; }
    let p = p.with_clip_rect(r);
    let t = (elapsed * 15.).floor() / 15.;
    let reveal = reveal.map(|v| smooth(((v*15.).floor()/15.) / 0.85));
    let edge = |y: f32| {
        let f = reveal.unwrap_or(0.);
        let bend = ((y-r.top())*0.045 + f*5.).sin() * 18. * (std::f32::consts::PI*f).sin();
        let open = f*(r.width()*0.5 + 24.);
        (r.center().x-open+bend, r.center().x+open-bend)
    };
    if reveal.is_none() {
        p.rect_filled(r, 0., Color32::from_gray(8));
    } else {
        let n = (r.height()/12.).ceil() as usize;
        for row in 0..n {
            let y = r.top()+row as f32*12.;
            let (l, rr) = edge(y);
            if l > r.left() {
                p.rect_filled(Rect::from_min_max(egui::pos2(r.left(),y),egui::pos2(l.min(r.right()),(y+12.).min(r.bottom()))),0.,Color32::from_gray(8));
            }
            if rr < r.right() {
                p.rect_filled(Rect::from_min_max(egui::pos2(rr.max(r.left()),y),egui::pos2(r.right(),(y+12.).min(r.bottom()))),0.,Color32::from_gray(8));
            }
        }
    }
    let points = if genesis {
        let mut out = Vec::new();
        for (y,bits) in LETTERS[0].iter().enumerate() {
            for x in 0..5 { if *bits & (1 << (4-x)) != 0 {
                for dy in 0..2 { for dx in 0..2 {
                    out.push(((x*2+dx) as f32-4.5,(y*2+dy) as f32-6.5));
                }}
            }}
        }
        out
    } else { targets() };
    let scale = if genesis { (r.width()/18.).min(r.height()/26.).clamp(5.,16.) }
        else { (r.width()/52.).min(r.height()/13.).clamp(2.,12.) };
    let cols = if r.width() >= r.height() { 32 } else { 22 };
    let rows = 384 / cols;
    let phase = t.rem_euclid(7.);
    let form = if reveal.is_none() { smooth((phase-1.3)/1.5)*smooth((5.8-phase)/1.5) } else { 0. };
    let glyphs = ["@", "#", "O", "+", ":", "."];
    for i in 0..cols*rows {
        // Every particle has a stable glyph and a deterministic position. Moving
        // targets do not allocate new particles or paint a text overlay.
        let x = r.left()+((i%cols) as f32/cols as f32*r.width()-t*32.).rem_euclid(r.width());
        let y = r.top()+((i/cols) as f32/rows as f32*r.height()+t*23.).rem_euclid(r.height());
        let a = ((x-y)*0.065+t*1.8).sin()*0.5+0.5;
        let mut pos = egui::pos2(x,y);
        let mut alpha = 32. + 180.*a*a*a;
        if let Some(&(tx,ty)) = points.get(i) {
            pos = pos.lerp(r.center()+egui::vec2(tx*scale, ty*scale+(t*3.+tx*0.15).sin()*0.9), form);
            alpha = alpha*(1.-form)+255.*form;
        } else { alpha *= 1.-0.8*form; }
        if reveal.is_some() {
            let (l, rr) = edge(pos.y);
            if pos.x > l && pos.x < rr { continue; }
            let dist = (pos.x-l).abs().min((pos.x-rr).abs());
            alpha *= (1.-dist/70.).clamp(0.,1.);
        }
        if alpha < 20. { continue; }
        p.text(pos, egui::Align2::CENTER_CENTER, glyphs[i%6],FontId::monospace((scale*1.25).clamp(6.,13.)),Color32::from_white_alpha(alpha as u8));
    }
}
pub fn loading(ctx: &Context, p: &egui::Painter, r: Rect, doc: u64, playing: bool) {
    if !animated() { return; }
    let now = ctx.input(|i| i.time);
    let mut s = state(ctx, now, doc, playing);
    if s.reveal.is_some() || s.sleeping { s.started = now; }
    s.reveal = None; s.sleeping = false; s.doc = doc; s.playing = playing;
    ctx.data_mut(|d| d.insert_temp(key(),s));
    wave(p,r,(now-s.started) as f32,None,false);
    ctx.request_repaint_after(Duration::from_millis(67));
}
pub fn viewport(ctx: &Context, p: &egui::Painter, r: Rect, doc: u64, playing: bool, pending: bool) {
    if !animated() { sleep(ctx); return; }
    if pending { loading(ctx,p,r,doc,playing); return; }
    let now = ctx.input(|i| i.time);
    let mut s = state(ctx,now,doc,playing);
    if s.sleeping || s.doc != doc || s.playing != playing || s.reveal.is_none() {
        s.reveal = Some(now); s.sleeping = false; s.doc=doc; s.playing=playing;
    }
    ctx.data_mut(|d| d.insert_temp(key(),s));
    let elapsed = (now-s.reveal.unwrap_or(now)) as f32;
    if elapsed >= 0.85 { return; }
    wave(p,r,(now-s.started) as f32,Some(elapsed),false);
    ctx.request_repaint_after(Duration::from_millis(67));
}

#[cfg(test)]
mod tests {
    #[test]
    fn logo_fits_particle_pool() {
        let p = super::targets();
        assert!(p.len() > 80 && p.len() < 384);
        assert!(p.iter().all(|(x,y)| x.abs() <= 24. && y.abs() <= 3.));
    }
}

pub fn palette(p: &mut rustudio_engine::theme::UiThemePalette) {
    if !enabled() { return; }
    use rustudio_engine::theme::Appearance;
    p.appearance = Appearance::Dark;
    p.bg = Color32::from_gray(12);
    p.panel = Color32::from_gray(16);
    p.panel_alt = Color32::from_gray(31);
    p.panel_dark = Color32::from_gray(19);
    p.menu_bar = Color32::from_gray(10);
    p.active_tab = Color32::from_gray(48);
    p.divider = Color32::from_gray(62);
    p.text = Color32::from_gray(191);
    p.text_dim = Color32::from_gray(145);
    p.accent = Color32::from_gray(105);
    p.select_bg = Color32::from_gray(65);
    p.hover_bg = Color32::from_gray(41);
    p.faint_bg = Color32::from_gray(24);
    p.corner_radius_window = 18;
    p.corner_radius_widget = 12;
}

// SVG polyline icons are compiled to simple vector strokes once. Less memory
// than an icon atlas, with no separate SVG parser/renderer dependency.
const SVG: &str = include_str!("../assets/royal-icons.svg");
type Paths = std::collections::HashMap<&'static str, Vec<Vec<Pos2>>>;
fn svg_paths() -> &'static Paths {
    static PATHS: std::sync::OnceLock<Paths> = std::sync::OnceLock::new();
    PATHS.get_or_init(|| {
        let mut map = Paths::new();
        let mut icon = "";
        for line in SVG.lines().map(str::trim) {
            if let Some(v) = line.strip_prefix("<g id=\"") {
                icon = v.split('"').next().unwrap_or("");
            } else if let Some(v) = line.strip_prefix("<polyline points=\"") {
                let points = v.split('"').next().unwrap_or("").split_whitespace().filter_map(|xy| {
                    let (x,y)=xy.split_once(',')?;
                    Some(egui::pos2(x.parse::<f32>().ok()?,y.parse::<f32>().ok()?))
                }).collect::<Vec<_>>();
                if points.len()>1 { map.entry(icon).or_default().push(points); }
            }
        }
        map
    })
}
pub fn paint_icon(p: &egui::Painter, rect: Rect, name: &str, color: Color32) {
    if enabled() {
        if let Some(paths) = svg_paths().get(name) {
            let sz=rect.width().min(rect.height());
            for path in paths {
                let points=path.iter().map(|pt| rect.center()+egui::vec2(pt.x-12.,pt.y-12.)*(sz/24.)).collect();
                p.add(Shape::line(points,Stroke::new((sz/12.).max(1.), color)));
            }
            return;
        }
    }
    rustudio_engine::ti::paint(p,rect,name,color);
}

#[cfg(target_os = "android")]
pub fn genesis_wave(p: &egui::Painter, r: Rect, elapsed: f32, reveal: Option<f32>) {
    wave(p,r,elapsed,reveal,true);
}
#[cfg(target_os = "android")]
pub fn map_wave(ui: &mut egui::Ui, width: f32, height: f32, doc: u64) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(width,height), egui::Sense::hover());
    if animated() { loading(ui.ctx(),ui.painter(),r,doc,false); }
    else { ui.painter().text(r.center(),egui::Align2::CENTER_CENTER,"Reseruas",FontId::monospace(20.),Color32::WHITE); }
}
