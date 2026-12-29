use crate::packs::Pack;
use sherpa_onnx::{
    GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsKokoroModelConfig,
    OfflineTtsModelConfig, OfflineTtsZipvoiceModelConfig,
};
use std::{
    collections::HashSet,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub const RATE: u32 = 24000;
pub type Samples = Arc<Vec<i16>>;
#[derive(Clone)]
pub struct Reference {
    pub wav: Arc<Vec<f32>>,
    pub rate: u32,
    pub transcript: String,
}
impl Reference {
    pub fn open(path: &Path) -> Option<Self> {
        if path.metadata().ok()?.len() > 16 * 1024 * 1024 {
            return None;
        }
        let mut r = hound::WavReader::open(path).ok()?;
        let f = r.spec();
        if !(8000..=96000).contains(&f.sample_rate)
            || !(1..=2).contains(&f.channels)
            || r.duration() < f.sample_rate
            || r.duration() > 12 * f.sample_rate
        {
            return None;
        }
        let samples: Vec<f32> = match f.sample_format {
            hound::SampleFormat::Float => r.samples::<f32>().collect::<Result<_, _>>().ok()?,
            hound::SampleFormat::Int if (8..=32).contains(&f.bits_per_sample) => r
                .samples::<i32>()
                .map(|v| v.map(|x| x as f32 / 2f32.powi(f.bits_per_sample as i32 - 1)))
                .collect::<Result<_, _>>()
                .ok()?,
            _ => return None,
        };
        let mono: Vec<_> = samples
            .chunks_exact(f.channels as usize)
            .map(|c| c.iter().sum::<f32>() / f.channels as f32)
            .collect();
        if mono.iter().any(|v| !v.is_finite() || v.abs() > 1.1)
            || !mono.iter().any(|v| v.abs() > 0.01)
        {
            return None;
        }
        Some(Self {
            wav: Arc::new(mono),
            rate: f.sample_rate,
            transcript: String::new(),
        })
    }
}
pub struct Engine {
    tts: OfflineTts,
    pack: Pack,
    words: HashSet<String>,
}
impl Engine {
    pub fn load(root: &Path, pack: Pack) -> Option<Self> {
        let d = pack.folder(root);
        pack.verify(&d).ok()?;
        if d.to_str()?.contains(',') {
            return None;
        }
        let file = |s: &str| Some(d.join(s).to_string_lossy().into_owned());
        let list = |names: &[&str]| {
            Some(
                names
                    .iter()
                    .map(|s| file(s).unwrap())
                    .collect::<Vec<_>>()
                    .join(","),
            )
        };
        let mut cfg = OfflineTtsConfig {
            model: OfflineTtsModelConfig {
                num_threads: 2,
                provider: Some("cpu".into()),
                ..Default::default()
            },
            max_num_sentences: 1,
            silence_scale: 0.2,
            ..Default::default()
        };
        let mut words = HashSet::new();
        match pack {
            Pack::Kokoro => {
                cfg.model.kokoro = OfflineTtsKokoroModelConfig {
                    model: file("model.onnx"),
                    tokens: file("tokens.txt"),
                    voices: file("voices.bin"),
                    lexicon: list(&["lexicon-us-en.txt", "lexicon-zh.txt"]),
                    ..Default::default()
                };
                cfg.rule_fsts = list(&["phone-zh.fst", "date-zh.fst", "number-zh.fst"]);
                let en = std::fs::read_to_string(d.join("lexicon-us-en.txt")).ok()?;
                words.extend(
                    en.lines()
                        .filter_map(|l| l.split_whitespace().next())
                        .map(str::to_ascii_lowercase),
                );
            }
            Pack::Zip => {
                cfg.model.zipvoice = OfflineTtsZipvoiceModelConfig {
                    tokens: file("tokens.txt"),
                    encoder: file("encoder.int8.onnx"),
                    decoder: file("decoder.int8.onnx"),
                    vocoder: file("vocos_24khz.onnx"),
                    lexicon: file("lexicon.txt"),
                    feat_scale: 0.1,
                    t_shift: 0.5,
                    target_rms: 0.1,
                    guidance_scale: 1.0,
                    ..Default::default()
                };
            }
        }
        let tts = OfflineTts::create(&cfg)?;
        Some(Self { tts, pack, words })
    }
    pub fn speak(
        &self,
        text: &str,
        sid: i32,
        speed: f32,
        reference: Option<&Reference>,
        stop: Arc<AtomicBool>,
    ) -> Result<Samples, &'static str> {
        if text.contains('\0')
            || !text.chars().any(char::is_alphanumeric)
            || text.chars().count() > 300
        {
            return Err("line");
        }
        if text
            .chars()
            .any(|c| matches!(c,'\u{3040}'..='\u{30ff}'|'\u{ac00}'..='\u{d7af}'))
        {
            return Err("language");
        }
        if text
            .split(|c: char| !c.is_ascii_alphabetic())
            .any(|s| !s.is_empty() && !self.words.contains(&s.to_ascii_lowercase()))
        {
            return Err("pronounce");
        }
        let mut gen_cfg = GenerationConfig {
            sid,
            speed,
            ..Default::default()
        };
        if self.pack == Pack::Zip {
            let r = reference.ok_or("ref")?;
            if r.transcript.trim().is_empty()
                || r.transcript.contains('\0')
                || r.transcript.chars().count() > 200
                || r.transcript.chars().any(|c| c.is_ascii_alphanumeric())
                || text.chars().any(|c| c.is_ascii_digit())
            {
                return Err("cloneText");
            }
            gen_cfg.reference_text = Some(r.transcript.trim().into());
            gen_cfg.reference_sample_rate = r.rate as i32;
            gen_cfg.reference_audio = Some((*r.wav).clone());
            gen_cfg.sid = 0;
            gen_cfg.num_steps = 4;
        }
        let audio = self
            .tts
            .generate_with_config(
                text,
                &gen_cfg,
                Some(move |_: &[f32], _: f32| !stop.load(Ordering::Relaxed)),
            )
            .ok_or("failed")?;
        if audio.sample_rate() != RATE as i32
            || audio.samples().is_empty()
            || audio.samples().len() > RATE as usize * 180
            || audio.samples().iter().any(|v| !v.is_finite())
            || !audio.samples().iter().any(|s| s.abs() > 0.001)
        {
            return Err("failed");
        }
        Ok(Arc::new(
            audio
                .samples()
                .iter()
                .map(|s| (s.clamp(-1., 1.) * 32767.) as i16)
                .collect(),
        ))
    }
}
