//! The intro: a short pixel animation with music. Shown on the first launch, and from the
//! tray menu ("Show the intro"). Esc or "Skip" closes it.
//! `takecaredev intro [--lang ru|en] [--mute]`; `--frames <dir>` writes still frames instead.
use super::intro_art::{self as art, Canvas, H, W};
use super::{ACCENT, INK, PAPER, Sprite};
use crate::i18n::{resolve_language, system_locale, tr};
use crate::sprite::Raster;
use crate::{music, png, sound};
use eframe::egui::{self, Align2, Color32, FontId, Rect, RichText, Stroke, ViewportCommand, pos2, vec2};
use std::time::{Duration, Instant};

/// Window pixels per canvas pixel: 192×120 → 960×600.
const SCALE: f32 = 5.0;
const LAVENDER: Color32 = Color32::from_rgb(0xb7, 0xac, 0xff);

struct IntroApp {
    lang: String,
    sprite: Sprite,
    born: Option<Instant>,
    /// The decoded track arrives here: decoding takes a moment, the animation does not wait for it.
    tune_rx: std::sync::mpsc::Receiver<Vec<i16>>,
    tune: Vec<i16>,
    /// Intro time at which the track's 0:00 played.
    tune_at: Option<f32>,
    music_on: bool,
    player: Option<sound::Player>,
    placed: bool,
    /// Developer option `--auto-close <seconds>`: finishes by itself, to test a clean exit.
    auto_close: Option<f32>,
}

fn value(args: &[String], flag: &str) -> Option<String> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned()
}

pub fn run(args: &[String]) {
    if let Some(dir) = value(args, "--frames") {
        return dump_frames(&dir);
    }
    let lang = value(args, "--lang").unwrap_or_else(|| resolve_language("auto", &system_locale()).to_string());
    let music_on = !args.iter().any(|a| a == "--mute");
    let viewport = egui::ViewportBuilder::default()
        .with_title("TakeCareDev")
        .with_inner_size([W as f32 * SCALE, H as f32 * SCALE])
        .with_resizable(false);
    let auto_close = value(args, "--auto-close").and_then(|v| v.parse().ok());
    let (tx, tune_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || drop(tx.send(music::render())));
    super::run("TakeCareDev", viewport, false, move |_| {
        Box::new(IntroApp { lang, sprite: Sprite::default(), born: None, tune_rx, tune: vec![], tune_at: None, music_on, player: None, placed: false, auto_close })
    });
}

/// Developer helper: stills of the animation, for looking at it without watching it.
fn dump_frames(dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    for t in [0.3, 1.5, 4.0, 7.5, 10.0, 11.8, 12.3, 14.0, 17.0, 19.0, 21.0, 24.0, 27.0, 29.0, 31.0] {
        let mut r = Raster::new(W, H, 4);
        art::frame(&mut Canvas::new(&mut r), t);
        let file = format!("{dir}/t{:05.1}.png", t);
        if let Err(e) = std::fs::write(&file, png::encode_rgba(r.width as u32, r.height as u32, &r.data)) {
            eprintln!("cannot write {file}: {e}");
        }
    }
}

impl IntroApp {
    fn t(&self, key: &str) -> String {
        tr(&self.lang, key, &[])
    }

    /// Plays the track from intro time `t`; its 0:00 is the moment it first started.
    fn start_music(&mut self, t: f32) {
        if self.tune.is_empty() {
            return; // still decoding: it starts by itself once ready
        }
        let at = *self.tune_at.get_or_insert(t);
        let from = ((t - at).max(0.0) * sound::RATE as f32) as usize;
        self.player = self.tune.get(from..).filter(|rest| !rest.is_empty()).and_then(|rest| sound::play(&sound::encode_wav(rest)));
    }

    fn finish(&mut self, ctx: &egui::Context) {
        self.player = None; // stops the sound
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

impl eframe::App for IntroApp {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.placed {
            self.placed = true;
            if let Some(center) = ViewportCommand::center_on_screen(&ctx) {
                ctx.send_viewport_cmd(center);
            }
        }
        let t = self.born.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        if let Ok(tune) = self.tune_rx.try_recv() {
            self.tune = tune;
            if self.music_on {
                self.start_music(t);
            }
        }
        let auto = self.auto_close.is_some_and(|limit| t >= limit);
        if auto || ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.viewport().close_requested()) {
            return self.finish(&ctx);
        }

        self.sprite.update(&ctx, vec![(t * 20.0) as i32], W, H, |r| art::frame(&mut Canvas::new(r), t));
        let mut action = None;
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
            let rect = ui.max_rect();
            self.sprite.paint(ui.painter(), rect, Color32::WHITE);
            let at = |x: f32, y: f32| rect.min + vec2(x / W as f32 * rect.width(), y / H as f32 * rect.height());

            // Caption: a subtitle pill that fades in with each phase.
            let (key, started) = art::caption(t);
            let fade = ((t - started) / 0.3).clamp(0.0, 1.0);
            let painter = ui.painter();
            let galley = painter.layout_no_wrap(self.t(key), FontId::monospace(30.0), with_alpha(PAPER, fade));
            let center = pos2(rect.center().x, rect.bottom() - 46.0);
            painter.rect_filled(Rect::from_center_size(center, galley.size() + vec2(36.0, 18.0)), 12.0, with_alpha(INK, 0.78 * fade));
            painter.galley(center - galley.size() / 2.0, galley, with_alpha(PAPER, fade));

            if art::show_share_label(t) {
                painter.text(at(130.0, 77.0), Align2::LEFT_TOP, self.t("intro.of100"), FontId::monospace(22.0), LAVENDER);
                painter.text(
                    pos2(rect.right() - 14.0, rect.bottom() - 100.0),
                    Align2::RIGHT_BOTTOM,
                    "Holden et al., Ophthalmology, 2016",
                    FontId::monospace(12.0),
                    with_alpha(PAPER, 0.5),
                );
            }

            // Skip and music buttons, top right.
            let small = |text: String| egui::Button::new(RichText::new(text).size(13.0).color(INK)).fill(with_alpha(PAPER, 0.92)).stroke(Stroke::new(2.0, INK)).corner_radius(8.0);
            let skip = ui.put(Rect::from_min_size(pos2(rect.right() - 120.0, rect.top() + 10.0), vec2(108.0, 28.0)), small(self.t("intro.skip")));
            let music_label = self.t(if self.music_on { "intro.musicOn" } else { "intro.musicOff" });
            let music = ui.put(Rect::from_min_size(pos2(rect.right() - 262.0, rect.top() + 10.0), vec2(130.0, 28.0)), small(music_label));
            if skip.clicked() {
                action = Some("skip");
            } else if music.clicked() {
                action = Some("music");
            }

            if t >= art::CTA_AT {
                let go = egui::Button::new(RichText::new(self.t("intro.start")).size(20.0).strong().color(Color32::WHITE))
                    .fill(ACCENT)
                    .stroke(Stroke::new(2.0, INK))
                    .corner_radius(10.0);
                if ui.put(Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 118.0), vec2(190.0, 44.0)), go).clicked() {
                    action = Some("skip");
                }
            }
        });
        match action {
            Some("skip") => return self.finish(&ctx),
            Some("music") => {
                self.music_on = !self.music_on;
                if self.music_on {
                    self.start_music(t);
                } else {
                    self.player = None;
                }
            }
            _ => {}
        }
        ctx.request_repaint_after(Duration::from_millis(40));
    }
}
