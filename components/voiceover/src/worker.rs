use crate::{
    engine::{Engine, Reference, Samples},
    packs::Pack,
    project,
};
use eframe::egui;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    time::Duration,
};
pub enum Work {
    Install(Pack, Option<PathBuf>),
    Remove(Pack),
    Generate {
        pack: Pack,
        sid: i32,
        speed: f32,
        reference: Option<Reference>,
        lines: Vec<(usize, String)>,
    },
    Save(PathBuf, Vec<i16>, Option<String>),
    Release,
}
pub enum Event {
    Progress(usize, usize),
    Audio(usize, Samples),
    End(Result<&'static str, &'static str>),
}
pub struct Worker {
    pub tx: Sender<Work>,
    pub rx: Receiver<Event>,
    pub stop: Arc<AtomicBool>,
}
impl Worker {
    pub fn new(root: PathBuf, ctx: egui::Context) -> Self {
        let (tx, jobs) = mpsc::channel();
        let (out, rx) = mpsc::channel();
        let flag = Arc::new(AtomicBool::new(false));
        let stop = flag.clone();
        std::thread::spawn(move || {
            let mut engine: Option<(Pack, Engine)> = None;
            let send = |event| {
                let _ = out.send(event);
                ctx.request_repaint();
            };
            loop {
                let task = match jobs.recv_timeout(Duration::from_secs(60)) {
                    Ok(job) => job,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        engine = None;
                        continue;
                    }
                    Err(_) => break,
                };
                let run = || -> Result<&'static str, &'static str> {
                    match task {
                        Work::Release => {
                            engine = None;
                            Ok("")
                        }
                        Work::Install(pack, dir) => {
                            engine = None;
                            let mut last = 0;
                            pack.install(&root, dir.as_deref(), &stop, |p| {
                                if p != last {
                                    send(Event::Progress(p as usize, 100));
                                    last = p
                                }
                            })
                            .map_err(|e| match e.kind() {
                                std::io::ErrorKind::Interrupted => "stopped",
                                std::io::ErrorKind::StorageFull => "space",
                                std::io::ErrorKind::InvalidData | std::io::ErrorKind::NotFound => {
                                    "invalid"
                                }
                                _ => "network",
                            })?;
                            Ok("installed")
                        }
                        Work::Remove(pack) => {
                            engine = None;
                            pack.delete(&root).map_err(|_| "exists")?;
                            Ok("")
                        }
                        Work::Save(path, pcm, sub) => {
                            project::export(&path, &pcm, sub.as_deref()).map_err(|_| "exists")?;
                            Ok("saved")
                        }
                        Work::Generate {
                            pack,
                            sid,
                            speed,
                            reference,
                            lines,
                        } => {
                            if engine.as_ref().map(|p| p.0) != Some(pack) {
                                drop(engine.take());
                                engine = Some((pack, Engine::load(&root, pack).ok_or("invalid")?));
                            }
                            let count = lines.len();
                            for (i, (index, text)) in lines.into_iter().enumerate() {
                                if stop.load(Ordering::Relaxed) {
                                    return Err("stopped");
                                }
                                send(Event::Progress(i + 1, count));
                                let buf = engine.as_ref().unwrap().1.speak(
                                    &text,
                                    sid,
                                    speed,
                                    reference.as_ref(),
                                    stop.clone(),
                                )?;
                                if stop.load(Ordering::Relaxed) {
                                    return Err("stopped");
                                }
                                send(Event::Audio(index, buf));
                            }
                            Ok("")
                        }
                    }
                };
                let result = run();
                send(Event::End(if stop.load(Ordering::Relaxed) {
                    Err("stopped")
                } else {
                    result
                }));
            }
        });
        Self { tx, rx, stop: flag }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
