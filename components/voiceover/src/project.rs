use crate::engine::{RATE, Reference, Samples};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use unicode_segmentation::UnicodeSegmentation;
#[derive(Default, Clone)]
pub struct Line {
    pub caption: String,
    pub pronunciation: String,
    pub audio: Option<Samples>,
    pub previous: Option<(String, String, Samples)>,
}
impl Line {
    pub fn spoken(&self) -> &str {
        if self.pronunciation.trim().is_empty() {
            self.caption.trim()
        } else {
            self.pronunciation.trim()
        }
    }
    pub fn edit(&mut self, old: Line) {
        if self.spoken() != old.spoken()
            && let Some(a) = old.audio
        {
            self.previous = Some((old.caption, old.pronunciation, a));
            self.audio = None;
        }
    }
    pub fn restore(&mut self) {
        if let Some((c, p, w)) = self.previous.take() {
            self.previous = self
                .audio
                .take()
                .map(|a| (self.caption.clone(), self.pronunciation.clone(), a));
            self.caption = c;
            self.pronunciation = p;
            self.audio = Some(w);
        }
    }
}
pub fn split(text: &str) -> Result<Vec<Line>, &'static str> {
    if text.trim().is_empty() || text.contains('\0') || text.chars().count() > 3000 {
        return Err("line");
    }
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut buf = String::new();
        let mut end = false;
        for g in paragraph.graphemes(true) {
            if (end && !["”", "’", "」", "』", "…", "！", "？", "!", "?", "\""].contains(&g))
                || (g.trim().is_empty()
                    && buf.ends_with('.')
                    && !["Dr.", "Mr.", "Ms.", "Mrs.", "e.g.", "i.e."]
                        .contains(&buf.split_whitespace().last().unwrap_or("")))
            {
                push(&mut lines, &buf);
                buf.clear();
            }
            buf.push_str(g);
            end = matches!(g, "。" | "？" | "！" | "!" | "?") || end && buf.len() > g.len();
        }
        push(&mut lines, &buf);
    }
    if lines.is_empty()
        || lines.len() > 200
        || lines.iter().any(|l| l.caption.chars().count() > 300)
    {
        return Err("line");
    }
    Ok(lines)
}
fn push(lines: &mut Vec<Line>, s: &str) {
    if !s.trim().is_empty() {
        lines.push(Line {
            caption: s.trim().to_owned(),
            ..Default::default()
        })
    }
}
fn timestamp(frames: u64) -> String {
    let ms = (frames * 1000 + RATE as u64 / 2) / RATE as u64;
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3600000,
        ms / 60000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}
pub fn wav(path: &Path, samples: &[i16], rate: u32) -> io::Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    {
        let mut writer = hound::WavWriter::new(
            io::BufWriter::new(tmp.as_file_mut()),
            hound::WavSpec {
                channels: 1,
                sample_rate: rate,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )
        .map_err(io::Error::other)?;
        for &x in samples {
            writer.write_sample(x).map_err(io::Error::other)?
        }
        writer.finalize().map_err(io::Error::other)?;
    }
    tmp.persist_noclobber(path)?;
    Ok(())
}
pub fn mix(lines: &[Line], gap: u32) -> Option<(Vec<i16>, String)> {
    let mut out = Vec::new();
    let mut sub = String::new();
    if lines.is_empty() {
        return None;
    }
    for (i, line) in lines.iter().enumerate() {
        let audio = line.audio.as_ref()?;
        if i > 0 {
            out.resize(out.len() + (gap * RATE / 1000) as usize, 0);
        }
        let start = timestamp(out.len() as u64);
        out.extend_from_slice(audio);
        sub.push_str(&format!(
            "{}\r\n{} --> {}\r\n{}\r\n\r\n",
            i + 1,
            start,
            timestamp(out.len() as u64),
            line.caption.trim().replace(['\r', '\n'], " ")
        ));
    }
    Some((out, sub))
}
pub fn export(path: &Path, pcm: &[i16], srt: Option<&str>) -> io::Result<()> {
    let sub = path.with_extension("srt");
    let path = path.with_extension("wav");
    if srt.is_some() && sub.exists() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    wav(&path, pcm, RATE)?;
    if let Some(body) = srt {
        let mut f = tempfile::NamedTempFile::new_in(sub.parent().unwrap())?;
        f.write_all(body.as_bytes())?;
        f.persist_noclobber(sub)?;
    }
    Ok(())
}

// Private user data lives outside all removable packs. Names never become paths.
pub fn profiles(base: &Path) -> Vec<(String, PathBuf)> {
    let mut v = Vec::new();
    if let Ok(files) = fs::read_dir(base.join("voices")) {
        for entry in files.flatten() {
            if !entry.file_type().is_ok_and(|m| m.is_dir())
                || !entry.file_name().to_string_lossy().starts_with("voice-")
            {
                continue;
            }
            let folder = entry.path();
            if let Some((name, _)) = metadata(&folder) {
                v.push((name, folder))
            }
        }
    }
    v.sort();
    v
}
fn metadata(folder: &Path) -> Option<(String, String)> {
    let file = folder.join("info.json");
    if file.metadata().ok()?.len() > 8192 {
        return None;
    }
    let m: serde_json::Value = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    Some((
        m["name"].as_str()?.to_owned(),
        m["transcript"].as_str()?.into(),
    ))
}
pub fn load_profile(folder: &Path) -> Option<Reference> {
    let mut r = Reference::open(&folder.join("reference.wav"))?;
    r.transcript = metadata(folder)?.1;
    Some(r)
}
pub fn save_profile(base: &Path, r: &Reference, name: &str) -> io::Result<()> {
    let dir = base.join("voices");
    fs::create_dir_all(&dir)?;
    let tmp = tempfile::Builder::new()
        .prefix(".saving-")
        .tempdir_in(&dir)?;
    let pcm: Vec<_> = r.wav.iter().map(|v| (v * 32767.) as i16).collect();
    wav(&tmp.path().join("reference.wav"), &pcm, r.rate)?;
    fs::write(
        tmp.path().join("info.json"),
        serde_json::json!({"name":name,"transcript":r.transcript}).to_string(),
    )?;
    let id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    fs::rename(tmp.path(), dir.join(format!("voice-{id}")))
}
pub fn delete_profile(folder: &Path) -> io::Result<()> {
    if !folder.symlink_metadata()?.is_dir()
        || !folder
            .parent()
            .is_some_and(|p| p.symlink_metadata().is_ok_and(|m| m.is_dir()))
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    for f in ["reference.wav", "info.json"] {
        fs::remove_file(folder.join(f))?
    }
    fs::remove_dir(folder)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    #[test]
    fn edit_and_export() {
        let mut l = split("你好！“测试 3.14。”\nDr. Lin went home. OK").unwrap();
        assert_eq!(l.len(), 4);
        for row in &mut l {
            row.audio = Some(Arc::new(vec![30; 24000]))
        }
        let a = l[1].clone();
        l[1].pronunciation = "测试三点一四".into();
        l[1].edit(a);
        assert!(mix(&l, 180).is_none());
        l[1].restore();
        let (pcm, sub) = mix(&l, 180).unwrap();
        assert_eq!(pcm.len(), 108960);
        assert!(sub.contains("00:00:04,540"));
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("out.wav");
        export(&p, &pcm, Some(&sub)).unwrap();
        assert!(export(&p, &pcm, None).is_err());
        assert_eq!(hound::WavReader::open(p).unwrap().duration(), 108960);
    }
    #[test]
    fn round_trip_reference() {
        let d = tempfile::tempdir().unwrap();
        let r = Reference {
            rate: 24000,
            transcript: "测试".into(),
            wav: Arc::new(vec![0.2; 48000]),
        };
        save_profile(d.path(), &r, "./声音").unwrap();
        let v = profiles(d.path());
        assert_eq!(load_profile(&v[0].1).unwrap().transcript, r.transcript);
        delete_profile(&v[0].1).unwrap();
        assert!(profiles(d.path()).is_empty());
    }
}
