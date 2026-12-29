//! Only pinned data files can reach the native inference runtime.
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Pack {
    Kokoro,
    Zip,
}
type Asset = (&'static str, u64, &'static str);
const VOCOS: Asset = (
    "vocos_24khz.onnx",
    54157409,
    "bcb3b970e384161c4d634f0bb9e999ff1c471b34c9bc0b1049a5014065ed3cc0",
);
const KOKO: Asset = (
    "kokoro-multi-lang-v1_1.tar.bz2",
    364828737,
    "6875844c082121da6e448dcb1e7f22f579042589e48611907a7d4913e88bed62",
);
const ZIP: Asset = (
    "sherpa-onnx-zipvoice-distill-int8-zh-en-emilia.tar.bz2",
    109162785,
    "77219c8b40f4ee8d73a7f902305ff6c1128ef9b54461c41b4ca6ed890b6c2803",
);
const KFILES: &[Asset] = &[
    (
        "model.onnx",
        325561476,
        "99db0bc8fd0c5033d249fe922db16768b71b4a6b26cfd93d206fbf66c76efb5f",
    ),
    (
        "voices.bin",
        53790720,
        "e64a5a581d8c2a350d848f51c3121657cd83aa07ed6109172177345874a7244c",
    ),
    (
        "lexicon-us-en.txt",
        5956885,
        "7daaab53a181be9885b853a8582bf1838186317e5dadacbcef9c426d6fa0da14",
    ),
    (
        "lexicon-zh.txt",
        2122145,
        "b8a5355d282c26b2e6b739c79dcf9a899f92abd7af3361f4039684b384da9486",
    ),
    (
        "tokens.txt",
        1111,
        "931ab2df2400cd65d580a22402024c2347ced8ae9ea300e545144b1aacc48e14",
    ),
    (
        "number-zh.fst",
        64482,
        "743f402181fcfebf76cc2f0546b71fa26476e626fbe4e460fb7b4c3a7a8bd5bd",
    ),
    (
        "date-zh.fst",
        59154,
        "eb8aa079ae3cb81d8f4404992f39d61a0cb990947512b5b8d1e54d1f6980e718",
    ),
    (
        "phone-zh.fst",
        88630,
        "1ac2b6fa56b1442320c4de7db08353bab8963a2b57f365eebcdd3a2d3562f8d7",
    ),
];
const ZFILES: &[Asset] = &[
    (
        "encoder.int8.onnx",
        5570211,
        "f2de9a761a85e5ddd125dee6e05bad1c7ee92c11b83b4d775dab216a6aa41379",
    ),
    (
        "decoder.int8.onnx",
        124657100,
        "3cc2e08a96610d7ea1b227398e97cdbbe0414499741d3aec0b8113db2a2ab251",
    ),
    (
        "lexicon.txt",
        1727147,
        "c94b049d970e971acdc2a7e5e7b23ca594222a9d640e417c711f2ad1e7bb7d46",
    ),
    (
        "tokens.txt",
        2570,
        "ce98c1afc5f7a20c2484dffdd68a1fff0a4a2cc707328833750c4476c37cdbda",
    ),
    VOCOS,
];

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
fn check(stop: &AtomicBool) -> io::Result<()> {
    if stop.load(Ordering::Relaxed) {
        Err(io::ErrorKind::Interrupted.into())
    } else {
        Ok(())
    }
}
fn verify(path: &Path, (_, len, sha): Asset) -> io::Result<File> {
    use io::Seek;
    let m = path.symlink_metadata()?;
    if !m.is_file() || m.len() != len {
        return Err(invalid());
    }
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash)?;
    if format!("{:x}", hash.finalize()) != sha {
        return Err(invalid());
    }
    file.rewind()?;
    Ok(file)
}
impl Pack {
    pub fn title(self) -> &'static str {
        match self {
            Self::Kokoro => "Kokoro 1.1",
            Self::Zip => "ZipVoice INT8",
        }
    }
    pub fn folder(self, base: &Path) -> PathBuf {
        base.join(match self {
            Self::Kokoro => "kokoro-1.1",
            Self::Zip => "zipvoice-int8-1",
        })
    }
    pub fn assets(self) -> &'static [Asset] {
        match self {
            Self::Kokoro => &[KOKO],
            Self::Zip => &[ZIP, VOCOS],
        }
    }
    fn files(self) -> &'static [Asset] {
        match self {
            Self::Kokoro => KFILES,
            Self::Zip => ZFILES,
        }
    }
    pub fn size(self) -> u64 {
        self.files().iter().map(|a| a.1).sum()
    }
    pub fn download(self) -> u64 {
        self.assets().iter().map(|a| a.1).sum()
    }
    pub fn ready(self, base: &Path) -> bool {
        let dir = self.folder(base);
        self.files().iter().all(|a| {
            dir.join(a.0)
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == a.1)
        })
    }
    pub fn verify(self, dir: &Path) -> io::Result<()> {
        for a in self.files() {
            verify(&dir.join(a.0), *a)?;
        }
        Ok(())
    }
    pub fn delete(self, base: &Path) -> io::Result<()> {
        let dir = self.folder(base);
        if dir.exists() && !dir.symlink_metadata()?.is_dir() {
            return Err(invalid());
        }
        // Only delete known pack files. Never remove the import source or the voice library.
        for a in self.files() {
            let p = dir.join(a.0);
            if p.exists() {
                fs::remove_file(p)?;
            }
        }
        for a in self.assets() {
            let p = partial(base, a.0);
            if p.exists() {
                fs::remove_file(p)?;
            }
        }
        if dir.exists() {
            fs::remove_dir(dir)?
        }
        Ok(())
    }
    pub fn install(
        self,
        base: &Path,
        source: Option<&Path>,
        stop: &AtomicBool,
        mut progress: impl FnMut(u8),
    ) -> io::Result<()> {
        fs::create_dir_all(base)?;
        let need = self.size() + if source.is_none() { self.download() } else { 0 };
        if fs2::available_space(base)? < need {
            return Err(io::ErrorKind::StorageFull.into());
        }
        let tmp = tempfile::tempdir_in(base)?;
        let mut downloaded = 0;
        let mut copied = 0;
        let download_weight = if source.is_none() { 80 } else { 0 };
        for &asset in self.assets() {
            check(stop)?;
            let path = if let Some(dir) = source {
                dir.join(asset.0)
            } else {
                let path = partial(base, asset.0);
                receive(asset, &path, stop, |n| {
                    progress(
                        (((downloaded + n) * download_weight / self.download())
                            + (copied * (95 - download_weight) / self.size()))
                            as u8,
                    )
                })?;
                path
            };
            let mut file = verify(&path, asset).inspect_err(|_| {
                if source.is_none() {
                    let _ = fs::remove_file(&path);
                }
            })?;
            downloaded += asset.1;
            if asset.0.ends_with(".onnx") {
                copied += io::copy(&mut file, &mut File::create_new(tmp.path().join(asset.0))?)?;
            } else {
                let prefix = asset.0.trim_end_matches(".tar.bz2");
                let mut ar = tar::Archive::new(bzip2::read::BzDecoder::new(file));
                for entry in ar.entries()? {
                    let mut entry = entry?;
                    check(stop)?;
                    let p = entry.path()?;
                    if !entry.header().entry_type().is_file()
                        || p.parent() != Some(Path::new(prefix))
                    {
                        continue;
                    }
                    let Some(a) = self
                        .files()
                        .iter()
                        .find(|a| p.file_name() == Some(a.0.as_ref()))
                    else {
                        continue;
                    };
                    if entry.size() != a.1 {
                        return Err(invalid());
                    }
                    let mut out = File::create_new(tmp.path().join(a.0))?;
                    let mut buf = [0; 65536];
                    loop {
                        check(stop)?;
                        let n = entry.read(&mut buf)?;
                        if n == 0 {
                            break;
                        }
                        out.write_all(&buf[..n])?;
                        copied += n as u64;
                        progress(
                            (downloaded * download_weight / self.download()
                                + copied * (95 - download_weight) / self.size())
                                as u8,
                        );
                    }
                }
            }
        }
        progress(98);
        self.verify(tmp.path())?;
        check(stop)?;
        let dest = self.folder(base);
        let backup = tempfile::tempdir_in(base)?;
        let old = backup.path().join("previous");
        if dest.exists() {
            if !dest.symlink_metadata()?.is_dir() {
                return Err(invalid());
            }
            fs::rename(&dest, &old)?;
        }
        if let Err(e) = fs::rename(tmp.path(), &dest) {
            if old.exists() && fs::rename(&old, &dest).is_err() {
                let _ = backup.keep();
            }
            return Err(e);
        }
        if source.is_none() {
            for a in self.assets() {
                let _ = fs::remove_file(partial(base, a.0));
            }
        }
        progress(100);
        Ok(())
    }
}
fn partial(base: &Path, name: &str) -> PathBuf {
    base.join(format!("{name}.part"))
}
fn receive(
    (name, size, _): Asset,
    path: &Path,
    stop: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> io::Result<()> {
    let group = if name == VOCOS.0 {
        "vocoder-models"
    } else {
        "tts-models"
    };
    let url = format!("https://github.com/k2-fsa/sherpa-onnx/releases/download/{group}/{name}");
    let mut n = match path.symlink_metadata() {
        Ok(m) if !m.is_file() => return Err(invalid()),
        Ok(m) => m.len(),
        Err(_) => 0,
    };
    if n == size {
        return Ok(());
    }
    if n > size {
        fs::remove_file(path)?;
        n = 0
    }
    let agent = ureq::AgentBuilder::new()
        .https_only(true)
        .timeout_connect(Duration::from_secs(12))
        .timeout_read(Duration::from_secs(25))
        .build();
    let mut req = agent.get(&url);
    if n > 0 {
        req = req.set("Range", &format!("bytes={n}-"))
    }
    let res = req.call().map_err(|_| io::ErrorKind::NotConnected)?;
    match res.status() {
        200 => n = 0,
        206 if res.header("Content-Range")
            == Some(format!("bytes {n}-{}/{size}", size - 1).as_str()) => {}
        _ => return Err(invalid()),
    }
    let mut file = File::options()
        .create(true)
        .write(true)
        .append(n > 0)
        .truncate(n == 0)
        .open(path)?;
    let mut reader = res.into_reader();
    let mut buf = [0; 65536];
    loop {
        check(stop)?;
        let count = reader.read(&mut buf)?;
        if count == 0 {
            break;
        }
        n += count as u64;
        if n > size {
            return Err(invalid());
        }
        file.write_all(&buf[..count])?;
        progress(n);
    }
    if n != size {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn damaged_input_and_cancellation_preserve_originals() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path();
        let pack = Pack::Zip;
        let stop = AtomicBool::new(true);
        let data = base.join(ZIP.0);
        fs::write(&data, b"abc").unwrap();
        assert!(verify(&data, ("test", 3, ZIP.2)).is_err());
        let old = pack.folder(base);
        fs::create_dir_all(&old).unwrap();
        let file = old.join(ZFILES[0].0);
        fs::write(&file, b"current").unwrap();
        for err in [io::ErrorKind::Interrupted, io::ErrorKind::InvalidData] {
            assert_eq!(
                pack.install(base, Some(base), &stop, |_| {})
                    .unwrap_err()
                    .kind(),
                err
            );
            stop.store(false, Ordering::Relaxed);
            assert_eq!(fs::read(&file).unwrap(), b"current");
            assert_eq!(fs::read(&data).unwrap(), b"abc");
        }
    }
}
