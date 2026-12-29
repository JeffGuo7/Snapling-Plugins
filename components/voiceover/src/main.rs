#![cfg_attr(windows, windows_subsystem = "windows")]
mod download;
mod engine;
mod lexicon;
mod packs;
mod project;
mod proxy;
mod selection;
mod sources;
mod worker;
use eframe::egui::{self, Color32, RichText, Ui};
use engine::{RATE, Reference};
use packs::Pack;
use project::Line;
use sources::Mode;
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, atomic::Ordering},
};
use worker::{Event, Work, Worker};
const GREEN: Color32 = Color32::from_rgb(0, 119, 110);
#[derive(Clone, Copy)]
struct Locale(usize);
impl Locale {
    fn text(self, k: &str) -> &'static str {
        if k.is_empty() {
            return "";
        }
        include_str!("copy.tsv")
            .lines()
            .find_map(|l| {
                let mut fields = l.split('\t');
                if fields.next()? == k {
                    fields.nth(self.0)
                } else {
                    None
                }
            })
            .unwrap_or("—")
    }
}
fn fonts(ctx: &egui::Context, lang: Locale) {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    let mut defs = egui::FontDefinitions::default();
    let families = [
        &[
            "Microsoft YaHei UI",
            "Microsoft YaHei",
            "PingFang SC",
            "Noto Sans CJK SC",
            "WenQuanYi Micro Hei",
            "SimHei",
            "Songti SC",
        ][..],
        &[
            "Yu Gothic UI",
            "Meiryo",
            "Hiragino Sans",
            "Noto Sans CJK JP",
            "Yu Gothic",
        ][..],
        &[
            "Malgun Gothic",
            "Apple SD Gothic Neo",
            "Noto Sans CJK KR",
            "NanumGothic",
        ][..],
    ];
    for i in match lang.0 {
        2 => [1, 0, 2],
        3 => [2, 0, 1],
        _ => [0, 1, 2],
    } {
        let names: Vec<_> = families[i]
            .iter()
            .map(|s| fontdb::Family::Name(s))
            .collect();
        if let Some(face) = db.query(&fontdb::Query {
            families: &names,
            ..Default::default()
        }) && let Some(font) = db.with_face_data(face, |data, index| {
            let mut f = egui::FontData::from_owned(data.to_vec());
            f.index = index;
            f
        }) {
            let id = format!("cjk{i}");
            defs.font_data.insert(id.clone(), Arc::new(font));
            for list in defs.families.values_mut() {
                list.push(id.clone())
            }
        }
    }
    ctx.set_fonts(defs);
    ctx.all_styles_mut(|s| {
        s.spacing.interact_size.y = 32.;
        s.spacing.button_padding = egui::vec2(11., 6.);
        s.spacing.item_spacing = egui::vec2(8., 8.);
        s.visuals.selection.bg_fill = if s.visuals.dark_mode {
            Color32::from_rgb(13, 79, 74)
        } else {
            Color32::from_rgb(205, 240, 233)
        };
        s.visuals.selection.stroke.color = if s.visuals.dark_mode {
            Color32::WHITE
        } else {
            GREEN
        };
        s.visuals.widgets.active.bg_fill = GREEN;
        s.text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(16.));
        s.text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(15.));
    });
}
fn primary(ui: &mut Ui, label: &str, enable: bool) -> bool {
    ui.add_enabled(
        enable,
        egui::Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(GREEN)
            .corner_radius(8.),
    )
    .clicked()
}
struct Studio {
    _lock: fs::File,
    base: PathBuf,
    lang: Locale,
    worker: Worker,
    busy: bool,
    cancellable: bool,
    message: &'static str,
    progress: Option<(usize, usize)>,
    transfer: Option<download::Status>,
    bytes: Option<(Pack, u64, u64)>,
    mode: Mode,
    pending: [packs::Cache; 2],
    manage: bool,
    remove: Option<(Pack, bool)>,
    pack: Pack,
    draft: String,
    lines: Vec<Line>,
    sid: i32,
    speed: u32,
    gap: u32,
    subs: bool,
    confirm: bool,
    audio: Option<(rodio::OutputStream, rodio::Sink)>,
    play_first: bool,
    reference: Option<Reference>,
    authorized: bool,
    noncommercial: bool,
    name: String,
    profiles: Vec<(String, PathBuf)>,
    selected: Option<PathBuf>,
    delete: bool,
}
impl Studio {
    fn new(base: PathBuf, lang: Locale, lock: fs::File, ctx: &egui::Context) -> Self {
        let prefs: serde_json::Value = fs::read(base.join("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let pack =
            if Pack::Zip.ready(&base) && (prefs["clone"] == true || !Pack::Kokoro.ready(&base)) {
                Pack::Zip
            } else {
                Pack::Kokoro
            };
        let manage = !pack.ready(&base);
        let profiles = project::profiles(&base);
        let worker = Worker::new(base.clone(), ctx.clone());
        Self {
            _lock: lock,
            pending: [Pack::Kokoro, Pack::Zip].map(|p| p.cache_state(&base)),
            transfer: None,
            bytes: None,
            mode: Mode::parse(prefs["source"].as_str()),
            base,
            lang,
            worker,
            busy: false,
            cancellable: false,
            message: "",
            progress: None,
            manage,
            remove: None,
            pack,
            draft: String::new(),
            lines: vec![],
            sid: prefs["sid"].as_i64().unwrap_or(3).clamp(0, 102) as i32,
            speed: 100,
            gap: 180,
            subs: true,
            confirm: false,
            audio: None,
            play_first: false,
            reference: None,
            authorized: false,
            noncommercial: false,
            name: String::new(),
            profiles,
            selected: None,
            delete: false,
        }
    }
    fn invalidate(&mut self) {
        self.audio = None;
        self.message = "";
        for line in &mut self.lines {
            line.audio = None;
            line.previous = None
        }
    }
    fn start(&mut self, work: Work) {
        if self.busy {
            return;
        }
        if !self.noncommercial
            && matches!(
                &work,
                Work::Install(Pack::Zip, ..)
                    | Work::Generate {
                        pack: Pack::Zip,
                        ..
                    }
            )
        {
            self.message = "nc";
            return;
        }
        self.audio = None;
        self.progress = None;
        self.message = if matches!(work, Work::Generate { .. }) {
            "loading"
        } else {
            "busy"
        };
        self.cancellable = matches!(work, Work::Generate { .. } | Work::Install(..));
        self.busy = self.worker.tx.send(work).is_ok();
        if !self.busy {
            self.message = "failed"
        }
    }
    fn play(&mut self, pcm: Vec<i16>) {
        self.audio = None;
        if let Ok((stream, handle)) = rodio::OutputStream::try_default()
            && let Ok(sink) = rodio::Sink::try_new(&handle)
        {
            sink.append(rodio::buffer::SamplesBuffer::new(1, RATE, pcm));
            self.audio = Some((stream, sink));
        } else {
            self.message = "noAudio"
        }
    }
    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.worker.rx.try_recv() {
            match event {
                Event::Pack(_) if !self.cancellable => (),
                Event::Pack(p) => {
                    self.progress = Some((p.percent as usize, 100));
                    self.transfer = Some(p);
                    if p.bytes.is_some() || p.phase == "switching" {
                        self.bytes = p.bytes;
                    }
                    self.message = p.phase;
                }
                Event::Progress(n, m) => {
                    self.progress = Some((n, m));
                    self.message = "busy"
                }
                Event::Audio(i, pcm) => {
                    if let Some(l) = self.lines.get_mut(i) {
                        l.audio = Some(pcm.clone());
                    }
                    if !self.worker.stop.load(Ordering::Relaxed) {
                        if self.play_first {
                            self.play_first = false;
                            self.play(pcm.as_ref().clone());
                        } else if let Some((_, sink)) = &self.audio {
                            sink.append(rodio::buffer::SamplesBuffer::new(
                                1,
                                RATE,
                                vec![0i16; (self.gap * RATE / 1000) as usize],
                            ));
                            sink.append(rodio::buffer::SamplesBuffer::new(
                                1,
                                RATE,
                                pcm.as_ref().clone(),
                            ));
                        }
                    }
                }
                Event::End(status) => {
                    self.transfer = None;
                    self.bytes = None;
                    if self.manage {
                        self.pending = [Pack::Kokoro, Pack::Zip].map(|p| p.cache_state(&self.base));
                    }
                    self.busy = false;
                    self.progress = None;
                    self.cancellable = false;
                    self.worker.stop.store(false, Ordering::Relaxed);
                    if self.message != "noAudio" || status.is_err() {
                        self.message = status.unwrap_or_else(|e| e)
                    }
                }
            }
        }
        if let Some((_, sink)) = &self.audio {
            if sink.empty() && !self.busy {
                self.audio = None
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(150));
            }
        }
    }
    fn select(&mut self, p: Pack) {
        if p != self.pack {
            self.invalidate();
            self.pack = p;
            self.start(Work::Release);
        }
        self.manage = false;
    }
    fn manager(&mut self, ui: &mut Ui) {
        let t = |k| self.lang.text(k);
        let l = self.lang;
        ui.label(t("intro"));
        ui.horizontal_wrapped(|ui| {
            ui.label(l.text("downloadFrom"));
            egui::ComboBox::from_id_salt("pack-source")
                .selected_text(l.text(self.mode.key()))
                .show_ui(ui, |ui| {
                    for mode in Mode::ALL {
                        ui.selectable_value(&mut self.mode, mode, l.text(mode.key()));
                    }
                });
            ui.weak(l.text("systemProxy"));
        });
        for (idx, pack) in [Pack::Kokoro, Pack::Zip].into_iter().enumerate() {
            let cache = self.pending[idx];
            let (files, saved) = cache.plan(self.mode, pack);
            egui::Frame::group(ui.style())
                .inner_margin(14.)
                .corner_radius(12.)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let ready = pack.ready(&self.base);
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(pack.title());
                        ui.label(l.text(if pack == Pack::Zip { "clone" } else { "preset" }));
                        if ready {
                            ui.colored_label(GREEN, l.text("installed"));
                        }
                    });
                    ui.label(l.text(if pack == Pack::Zip { "zip" } else { "base" }));
                    let active = self.bytes.filter(|(p, _, _)| *p == pack);
                    let (saved, total) = active.map(|(_, n, t)| (n, t)).unwrap_or_else(|| {
                        (saved, if files { pack.size() } else { pack.download() })
                    });
                    let amount = if saved > 0 {
                        format!("{:.1} / {:.1}", saved as f64 / 1e6, total as f64 / 1e6)
                    } else {
                        format!("{:.1}", total as f64 / 1e6)
                    };
                    ui.label(format!(
                        "{} {amount} MB  ·  {} {:.1} MB",
                        l.text("install"),
                        l.text("disk"),
                        pack.size() as f64 / 1e6
                    ));
                    if pack == Pack::Zip {
                        ui.checkbox(&mut self.noncommercial, l.text("nc"));
                    }
                    let allowed = pack != Pack::Zip || self.noncommercial;
                    ui.horizontal_wrapped(|ui| {
                        if let Some((selected, cache_only)) = self.remove
                            && selected == pack
                        {
                            if ui.button(l.text("keep")).clicked() {
                                self.remove = None
                            }
                            if ui.button(l.text("confirm")).clicked() {
                                self.remove = None;
                                self.start(if cache_only {
                                    Work::ClearCache(pack)
                                } else {
                                    Work::Remove(pack)
                                })
                            }
                        } else {
                            if ready && primary(ui, l.text("choose"), allowed) {
                                self.select(pack)
                            }
                            let download = if active.is_some() {
                                primary(ui, l.text(self.message), false)
                            } else if saved > 0 {
                                primary(ui, l.text("resume"), allowed)
                            } else if ready {
                                ui.add_enabled(allowed, egui::Button::new(l.text("repair")))
                                    .clicked()
                            } else {
                                primary(ui, l.text("install"), allowed)
                            };
                            if download {
                                self.start(Work::Install(pack, None, self.mode))
                            }
                            if ui
                                .add_enabled(allowed, egui::Button::new(l.text("import")))
                                .clicked()
                                && let Some(dir) = rfd::FileDialog::new().pick_folder()
                            {
                                self.start(Work::Install(pack, Some(dir), self.mode))
                            }
                            if cache.pending() && ui.button(l.text("clearPart")).clicked() {
                                self.remove = Some((pack, true))
                            }
                            if ready && ui.button(l.text("remove")).clicked() {
                                self.remove = Some((pack, false))
                            }
                        }
                    });
                    egui::CollapsingHeader::new(l.text("details"))
                        .id_salt(pack)
                        .show(ui, |ui| {
                            ui.label(l.text("source"));
                            for a in pack.assets() {
                                ui.small(a.0);
                            }
                        });
                });
        }
    }
    fn voices(&mut self, ui: &mut Ui) {
        let l = self.lang;
        ui.horizontal_wrapped(|ui| {
            for (p, label) in [(Pack::Kokoro, "preset"), (Pack::Zip, "clone")] {
                if ui.selectable_label(self.pack == p, l.text(label)).clicked() {
                    if p.ready(&self.base) {
                        self.select(p)
                    } else {
                        self.manage = true;
                    }
                }
            }
            if self.pack == Pack::Kokoro {
                let name = |i: i32| match i {
                    0..=2 => format!("EN · {:02}", i + 1),
                    3..=57 => format!("{} · ♀ {:03}", l.text("zh"), i - 2),
                    _ => format!("{} · ♂ {:03}", l.text("zh"), i - 57),
                };
                let old = self.sid;
                egui::ComboBox::from_id_salt("voice")
                    .selected_text(name(old))
                    .show_ui(ui, |ui| {
                        let quick = [3, 4, 58, 59, 0];
                        for id in quick {
                            ui.selectable_value(&mut self.sid, id, name(id));
                        }
                        ui.collapsing(l.text("more"), |ui| {
                            for id in (0..103).filter(|i| !quick.contains(i)) {
                                ui.selectable_value(&mut self.sid, id, name(id));
                            }
                        });
                    });
                if old != self.sid {
                    self.invalidate()
                }
                if self.pack.ready(&self.base) && ui.button(l.text("sample")).clicked() {
                    self.play_first = true;
                    self.start(Work::Generate {
                        pack: self.pack,
                        sid: self.sid,
                        speed: self.speed as f32 / 100.,
                        reference: None,
                        // A sample is never a script line, even if playback ends later.
                        lines: vec![(
                            usize::MAX,
                            if self.sid < 3 {
                                "Hello world."
                            } else {
                                "今天，我们一起试试离线配音。"
                            }
                            .to_owned(),
                        )],
                    });
                }
            }
        });
        if self.pack == Pack::Zip {
            self.cloning(ui)
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(l.text("speed"));
            if ui
                .add(egui::Slider::new(&mut self.speed, 75..=135).suffix("%"))
                .changed()
            {
                self.invalidate()
            }
            ui.label(l.text("gap"));
            if ui
                .add(egui::Slider::new(&mut self.gap, 0..=1000).suffix(" ms"))
                .changed()
            {
                self.audio = None
            }
        });
    }
    fn cloning(&mut self, ui: &mut Ui) {
        let l = self.lang;
        ui.checkbox(&mut self.noncommercial, l.text("nc"));
        if !self.noncommercial {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let mut chosen = self.selected.clone();
            egui::ComboBox::from_id_salt("profiles")
                .selected_text(
                    self.profiles
                        .iter()
                        .find(|x| Some(&x.1) == chosen.as_ref())
                        .map(|x| x.0.as_str())
                        .unwrap_or(l.text("new")),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut chosen, None, l.text("new"));
                    for (name, path) in &self.profiles {
                        ui.selectable_value(&mut chosen, Some(path.clone()), name);
                    }
                });
            if chosen != self.selected {
                self.invalidate();
                self.authorized = false;
                self.delete = false;
                self.name.clear();
                self.reference = chosen.as_deref().and_then(project::load_profile);
                if chosen.is_some() && self.reference.is_none() {
                    self.message = "ref"
                }
                self.selected = chosen;
            }
            if ui
                .button(l.text("wav"))
                .on_hover_text(l.text("ref"))
                .clicked()
                && let Some(f) = rfd::FileDialog::new()
                    .add_filter("WAV", &["wav"])
                    .pick_file()
            {
                self.invalidate();
                self.selected = None;
                self.delete = false;
                self.authorized = false;
                self.reference = Reference::open(&f);
                if self.reference.is_none() {
                    self.message = "ref"
                }
            }
            if let Some(path) = &self.selected
                && ui
                    .button(l.text(if self.delete { "confirm" } else { "remove" }))
                    .clicked()
            {
                if self.delete {
                    if project::delete_profile(path).is_ok() {
                        self.profiles = project::profiles(&self.base);
                        self.selected = None;
                        self.reference = None;
                        self.invalidate();
                    } else {
                        self.message = "exists"
                    }
                }
                self.delete = !self.delete;
            }
        });
        if self.reference.is_none() {
            ui.weak(l.text("ref"));
            return;
        }
        let r = self.reference.as_mut().unwrap();
        let changed = ui
            .horizontal(|ui| {
                ui.weak(format!("{:.1} s", r.wav.len() as f32 / r.rate as f32));
                ui.add(
                    egui::TextEdit::singleline(&mut r.transcript)
                        .hint_text(l.text("transcript"))
                        .desired_width(f32::INFINITY)
                        .char_limit(200),
                )
                .changed()
            })
            .inner;
        if changed {
            self.invalidate()
        }
        if ui
            .checkbox(&mut self.authorized, l.text("consent"))
            .changed()
        {
            self.invalidate()
        }
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.name)
                    .desired_width(160.)
                    .hint_text(l.text("voiceName"))
                    .char_limit(32),
            );
            if primary(
                ui,
                l.text("saveVoice"),
                self.can_clone() && !self.name.trim().is_empty(),
            ) {
                if project::save_profile(
                    &self.base,
                    self.reference.as_ref().unwrap(),
                    self.name.trim(),
                )
                .is_ok()
                {
                    self.profiles = project::profiles(&self.base);
                    self.name.clear();
                    self.message = "saved"
                } else {
                    self.message = "exists"
                }
            }
        });
    }
    fn can_clone(&self) -> bool {
        self.noncommercial
            && self.authorized
            && self
                .reference
                .as_ref()
                .is_some_and(|r| !r.transcript.trim().is_empty())
    }

    fn generate(&mut self, only: Option<usize>) {
        if self.pack == Pack::Zip && !self.can_clone() {
            self.message = "ref";
            return;
        }
        if self.lines.is_empty() {
            match project::split(&self.draft) {
                Ok(lines) => self.lines = lines,
                Err(e) => {
                    self.message = e;
                    return;
                }
            }
        }
        if self
            .lines
            .iter()
            .map(|l| l.spoken().chars().count().max(l.caption.chars().count()))
            .sum::<usize>()
            > 3000
            || self.lines.iter().any(|l| l.caption.trim().is_empty())
        {
            self.message = "line";
            return;
        }
        let lines: Vec<_> = self
            .lines
            .iter()
            .enumerate()
            .filter(|(i, l)| l.audio.is_none() && only.is_none_or(|n| n == *i))
            .map(|(i, l)| (i, l.spoken().to_owned()))
            .collect();
        if lines.is_empty() {
            return;
        }
        self.play_first = true;
        let reference = if self.pack == Pack::Zip {
            self.reference.clone()
        } else {
            None
        };
        self.start(Work::Generate {
            pack: self.pack,
            sid: self.sid,
            speed: self.speed as f32 / 100.,
            reference,
            lines,
        });
    }
    fn editor(&mut self, ui: &mut Ui) {
        self.voices(ui);
        if self.manage {
            return;
        }
        let l = self.lang;
        let can = self.pack.ready(&self.base) && (self.pack == Pack::Kokoro || self.can_clone());
        let ready = !self.lines.is_empty() && self.lines.iter().all(|x| x.audio.is_some());
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if !self.pack.ready(&self.base) {
                if primary(ui, l.text("packs"), true) {
                    self.manage = true;
                }
            } else if !ready
                && primary(
                    ui,
                    l.text(if self.lines.iter().any(|x| x.audio.is_some()) {
                        "redo"
                    } else {
                        "generate"
                    }),
                    can,
                )
            {
                self.generate(None)
            }
            if ready {
                if primary(ui, l.text("preview"), true)
                    && let Some((pcm, _)) = project::mix(&self.lines, self.gap)
                {
                    self.play(pcm)
                }
                if ui.button(l.text("save")).clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("WAV", &["wav"])
                        .set_file_name("Snapling.wav")
                        .save_file()
                    && let Some((pcm, srt)) = project::mix(&self.lines, self.gap)
                {
                    self.start(Work::Save(path, pcm, self.subs.then_some(srt)))
                }
                ui.checkbox(&mut self.subs, l.text("subs"));
            }
            if self.lines.is_empty() {
                if ui.button(l.text("split")).clicked() {
                    match project::split(&self.draft) {
                        Ok(v) => self.lines = v,
                        Err(e) => self.message = e,
                    }
                }
            } else if ui.button(l.text("script")).clicked() {
                self.draft = self
                    .lines
                    .iter()
                    .map(|x| x.caption.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                self.lines.clear();
                self.audio = None
            }
        });
        if self.lines.is_empty() {
            ui.add(
                egui::TextEdit::multiline(&mut self.draft)
                    .hint_text(l.text("hint"))
                    .desired_width(f32::INFINITY)
                    .desired_rows(9),
            );
            ui.weak(format!("{} / 3000", self.draft.chars().count()));
            return;
        }
        let mut play = None;
        let mut generate = None;
        for (i, row) in self.lines.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                egui::Frame::group(ui.style())
                    .corner_radius(10.)
                    .inner_margin(9.)
                    .show(ui, |ui| {
                        let old = row.clone();
                        ui.horizontal(|ui| {
                            ui.weak(format!("{:02}", i + 1));
                            ui.add(
                                egui::TextEdit::singleline(&mut row.caption)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                        ui.horizontal_wrapped(|ui| {
                            if let Some(a) = &row.audio {
                                if ui
                                    .button(format!("▶ {:.1}s", a.len() as f32 / RATE as f32))
                                    .clicked()
                                {
                                    play = Some(a.clone())
                                }
                            } else if ui
                                .add_enabled(can, egui::Button::new(l.text("generate")))
                                .clicked()
                            {
                                generate = Some(i)
                            }
                            if let Some((_, _, a)) = &row.previous {
                                if ui.button(l.text("undo")).clicked() {
                                    play = Some(a.clone())
                                }
                                if ui.button(l.text("restore")).clicked() {
                                    row.restore();
                                    return;
                                }
                            }
                            ui.add(
                                egui::TextEdit::singleline(&mut row.pronunciation)
                                    .desired_width(180.)
                                    .hint_text(l.text("read"))
                                    .char_limit(300),
                            );
                        });
                        if row.caption != old.caption || row.pronunciation != old.pronunciation {
                            self.audio = None;
                            row.edit(old);
                        }
                    });
            });
        }
        if let Some(i) = generate {
            self.generate(Some(i))
        }
        if let Some(a) = play {
            self.play(a.as_ref().clone())
        }
    }
}
impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        if ctx.input(|i| i.viewport().close_requested())
            && !self.confirm
            && (!self.draft.is_empty() || self.busy || self.reference.is_some())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm = true;
        }
        let l = self.lang;
        if self.confirm {
            egui::Modal::new("exit".into()).show(ctx, |ui| {
                ui.label(l.text("discard"));
                ui.horizontal(|ui| {
                    if ui.button(l.text("cancel")).clicked() {
                        self.confirm = false
                    }
                    if ui.button(l.text("close")).clicked() {
                        self.worker.stop.store(true, Ordering::Relaxed);
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        }
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(7.);
            ui.horizontal_wrapped(|ui| {
                ui.heading(l.text("title"));
                ui.add_space(8.);
                ui.add_enabled_ui(!self.busy, |ui| {
                    ui.selectable_value(&mut self.manage, false, l.text("script"));
                    ui.selectable_value(&mut self.manage, true, l.text("packs"));
                });
                ui.weak(l.text("local"));
            });
            ui.add_space(6.);
        });
        egui::TopBottomPanel::bottom("foot").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if self.busy {
                    ui.spinner();
                }
                if self.cancellable
                    && ui
                        .button(l.text(if self.transfer.is_some_and(|p| p.site.is_some()) {
                            "pause"
                        } else {
                            "cancel"
                        }))
                        .clicked()
                {
                    self.cancellable = false;
                    self.message = "stopping";
                    self.worker.stop.store(true, Ordering::Relaxed);
                    self.audio = None;
                }
                ui.label(l.text(self.message));
                if let Some(status) = self.transfer
                    && let Some(site) = status.site
                {
                    ui.weak(site.name());
                    if status.rate > 0 {
                        let rate = status.rate as f64;
                        ui.weak(if rate >= 1e6 {
                            format!("{:.1} MB/s", rate / 1e6)
                        } else {
                            format!("{:.0} KB/s", rate / 1e3)
                        });
                    }
                }
                if let Some((a, b)) = self.progress {
                    if b == 100 {
                        ui.add(
                            egui::ProgressBar::new(a as f32 / 100.)
                                .desired_width(125.)
                                .show_percentage(),
                        );
                    } else {
                        ui.label(format!("{a} / {b}"));
                    }
                }
                if self.audio.is_some() && ui.button(l.text("stop")).clicked() {
                    self.audio = None;
                }
                if !self.busy
                    && ui.link(l.text("licenses")).clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_file_name("Snapling-Voiceover-NOTICES.txt")
                        .save_file()
                {
                    use std::io::Write;
                    let result = fs::File::create_new(path).and_then(|mut f| {
                        f.write_all(include_bytes!("../NOTICES.md"))?;
                        f.write_all(b"\n\n")?;
                        f.write_all(include_bytes!("../licenses/THIRD_PARTY.txt"))
                    });
                    self.message = if result.is_ok() { "saved" } else { "exists" };
                }
                if !self.busy && self.message.is_empty() {
                    if self.manage {
                        ui.weak(l.text("privacy"));
                    } else {
                        ui.weak(self.pack.title());
                    }
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::new().inner_margin(10.).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add_enabled_ui(!self.busy, |ui| {
                            if self.manage {
                                self.manager(ui)
                            } else {
                                self.editor(ui)
                            }
                        });
                    });
                });
        });
    }
}
impl Drop for Studio {
    fn drop(&mut self) {
        let _ = fs::write(
            self.base.join("settings.json"),
            serde_json::json!({"clone":self.pack==Pack::Zip,"sid":self.sid,"source":self.mode.key()}).to_string(),
        );
    }
}
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args_os().collect();
    let lang = Locale(match args.get(1).and_then(|s| s.to_str()) {
        Some("en-US") => 1,
        Some("ja-JP") => 2,
        Some("ko-KR") => 3,
        _ => 0,
    });
    let base = args.get(2).map(PathBuf::from).unwrap_or_else(|| {
        std::env::var_os(if cfg!(windows) {
            "LOCALAPPDATA"
        } else {
            "HOME"
        })
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Snapling-Voiceover-Dev")
    });
    let Some(lock) = fs::create_dir_all(&base)
        .ok()
        .and_then(|_| {
            fs::File::options()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(base.join("studio.lock"))
                .ok()
        })
        .filter(|f| f.try_lock().is_ok())
    else {
        rfd::MessageDialog::new()
            .set_title(lang.text("title"))
            .set_description(lang.text("locked"))
            .show();
        return Ok(());
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../icon.png"))
                    .expect("bundled icon"),
            )
            .with_inner_size([600., 624.])
            .with_min_inner_size([390., 360.]),
        ..Default::default()
    };
    eframe::run_native(
        lang.text("title"),
        options,
        Box::new(move |cc| {
            fonts(&cc.egui_ctx, lang);
            Ok(Box::new(Studio::new(base, lang, lock, &cc.egui_ctx)))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::{engine::*, packs::Pack};
    use std::sync::{Arc, atomic::AtomicBool};
    #[test]
    #[ignore = "requires original local model archives; never downloads"]
    fn offline_both() {
        let from = std::path::PathBuf::from(std::env::var_os("VOICE_TEST_PACKS").unwrap());
        exercise(Some(&from));
    }
    #[test]
    #[ignore = "explicitly downloads both official packs and runs CPU inference"]
    fn online_packs() {
        exercise(None);
    }
    #[test]
    fn all_locales() {
        let mut keys = std::collections::HashSet::new();
        for row in include_str!("copy.tsv").lines() {
            let fields = row.split('\t').collect::<Vec<_>>();
            assert_eq!(fields.len(), 5, "{row}");
            assert!(keys.insert(fields[0]));
            for i in 0..4 {
                let t = super::Locale(i).text(fields[0]);
                assert!(!t.trim().is_empty() && t != "—");
            }
        }
        for key in [
            "source",
            "probing",
            "downloadFrom",
            "systemProxy",
            "resume",
            "pause",
            "clearPart",
            "paused",
            "stopping",
            "cancelled",
            "proxy",
            "writeError",
            "retry",
            "connecting",
            "resuming",
            "downloading",
            "switching",
            "verifying",
            "unpacking",
            "network",
        ]
        .into_iter()
        .chain(super::Mode::ALL.map(super::Mode::key))
        {
            assert!(keys.contains(key), "missing {key}");
        }
    }
    fn exercise(from: Option<&std::path::Path>) {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path();
        let stop = Arc::new(AtomicBool::new(false));
        for pack in [Pack::Zip, Pack::Kokoro] {
            let mut last = 0;
            let mode = super::Mode::parse(std::env::var("VOICE_TEST_SOURCE").ok().as_deref());
            let mut site = None;
            pack.install(base, from, mode, &stop, |status| {
                if status.site != site
                    && let Some(next) = status.site
                {
                    assert!(mode.accepts(next));
                    println!("source {}", next.name());
                    site = status.site;
                }
                let n = status.percent;
                if matches!(status.phase, "switching" | "retry") {
                    last = 0;
                }
                assert!(n >= last);
                if n / 10 != last / 10 {
                    println!("{pack:?} {n}%");
                }
                last = n;
            })
            .unwrap();
            assert_eq!(last, 100);
            assert!(pack.ready(base));
        }
        let text = "今天，我们一起试试离线配音。";
        let kokoro = Engine::load(base, Pack::Kokoro).unwrap();
        assert!(
            kokoro
                .speak("打开Snapling。", 3, 1., None, stop.clone())
                .is_err()
        );
        let pcm = kokoro.speak(text, 3, 1., None, stop.clone()).unwrap();
        let sample = |name: &str, buf: &[i16]| {
            if let Some(path) = std::env::var_os("VOICE_TEST_SAMPLES") {
                let path = std::path::PathBuf::from(path);
                std::fs::create_dir_all(&path).unwrap();
                super::project::wav(&path.join(name), buf, RATE).unwrap();
            }
        };
        println!("Kokoro: {} frames", pcm.len());
        sample("preset.wav", &pcm);
        let en = kokoro
            .speak("Hello world.", 0, 1., None, stop.clone())
            .unwrap();
        assert!(en.len() > RATE as usize / 4);
        sample("english.wav", &en);
        drop(kokoro);
        let r = Reference {
            rate: RATE,
            transcript: text.into(),
            wav: Arc::new(pcm.iter().map(|&s| s as f32 / 32768.).collect()),
        };
        let zip = Engine::load(base, Pack::Zip).unwrap();
        let pcm = zip
            .speak("这是第二段测试，声音只在本机生成。", 0, 1., Some(&r), stop)
            .unwrap();
        println!("ZipVoice: {} frames", pcm.len());
        sample("clone.wav", &pcm);
        assert!(pcm.len() > RATE as usize);
        drop(zip);
        Pack::Zip.delete(base).unwrap();
        assert!(!Pack::Zip.ready(base) && Pack::Kokoro.ready(base));
    }
}
