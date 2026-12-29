//! Only pinned data files can reach the native inference runtime.
use crate::{
    download::{self, Status},
    sources::{Mode, origins},
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Pack {
    Kokoro,
    Zip,
}
pub(crate) type Asset = (&'static str, u64, &'static str);
pub(crate) const VOCOS: Asset = (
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
    crate::lexicon::TARGET,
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

#[derive(Clone, Copy)]
pub struct Cache {
    archive: u64,
    files: u64,
    legacy: u64,
}
impl Cache {
    pub fn pending(self) -> bool {
        self.archive > 0 || self.files > 0 || self.legacy > 0
    }
    pub fn plan(self, mode: Mode, pack: Pack) -> (bool, u64) {
        let files = if mode == Mode::Auto && self.archive != self.files {
            self.files > self.archive
        } else {
            mode.files(pack)
        };
        let saved = if files {
            if mode.accepts(download::Site::ModelScope) {
                self.files.max(self.legacy)
            } else {
                self.files
            }
        } else {
            self.archive
        };
        (files, saved)
    }
}

struct Route {
    mode: Mode,
    files: bool,
    preferred: Option<download::Site>,
    allow_other_layout: bool,
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
pub(crate) fn check(stop: &AtomicBool) -> io::Result<()> {
    if stop.load(Ordering::Relaxed) {
        Err(io::ErrorKind::Interrupted.into())
    } else {
        Ok(())
    }
}
pub(crate) fn verify(path: &Path, (_, len, sha): Asset) -> io::Result<File> {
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
    pub(crate) fn files(self) -> &'static [Asset] {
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
        self.clear_cache(base)?;
        if dir.exists() {
            fs::remove_dir(dir)?
        }
        Ok(())
    }
    fn cache(self, base: &Path, asset: Asset) -> PathBuf {
        if self.assets().contains(&asset) {
            // Keep the original download paths so older interrupted downloads resume.
            base.join(format!("{}.part", asset.0))
        } else {
            base.join(format!("{}-{}.part", &asset.2[..16], asset.0))
        }
    }
    pub fn clear_cache(self, base: &Path) -> io::Result<()> {
        let delta = (self == Self::Kokoro).then_some(crate::lexicon::BASE);
        for &asset in self.assets().iter().chain(self.files()).chain(delta.iter()) {
            match fs::remove_file(self.cache(base, asset)) {
                Ok(()) => (),
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
    fn cached(self, base: &Path, files: bool) -> u64 {
        let plan = if files { self.files() } else { self.assets() };
        plan.iter()
            .map(|&a| download::saved(&self.cache(base, a)).unwrap_or(0).min(a.1))
            .sum()
    }
    pub fn cache_state(self, base: &Path) -> Cache {
        Cache {
            archive: self.cached(base, false),
            files: self.cached(base, true),
            legacy: if self == Self::Kokoro {
                download::saved(&self.cache(base, crate::lexicon::BASE))
                    .unwrap_or(0)
                    .min(crate::lexicon::BASE.1)
            } else {
                0
            },
        }
    }
    fn fetch(
        self,
        base: &Path,
        asset: Asset,
        route: &mut Route,
        stop: &AtomicBool,
        mut notify: impl FnMut(&'static str, download::Site, u64, u64),
    ) -> io::Result<File> {
        let mode = route.mode;
        let upstream_first = route.preferred == Some(download::Site::HuggingFace);
        let mut receive = |item: Asset| {
            let mut urls = origins(self, item, route.files);
            urls.retain(|u| mode.accepts(u.0));
            // Prefer the most recent working provider for the rest of this pack.
            urls.sort_by_key(|u| Some(u.0) != route.preferred);
            download::receive(
                item,
                &self.cache(base, item),
                &urls,
                route.allow_other_layout,
                stop,
                |phase, site, n, rate| {
                    if phase == "verifying" {
                        route.preferred = Some(site);
                    }
                    notify(phase, site, n, rate)
                },
            )
        };
        if asset != crate::lexicon::TARGET || !mode.accepts(download::Site::ModelScope) {
            return receive(asset);
        }
        // A legacy lexicon is a distinct asset. Never append its bytes to an upstream download.
        let path = self.cache(base, asset);
        if download::saved(&path)? == asset.1
            && let Ok(file) = verify(&path, asset)
        {
            return Ok(file);
        }
        if upstream_first {
            match receive(asset) {
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::NotConnected | io::ErrorKind::InvalidData
                    ) => {}
                result => return result,
            }
        }
        let old = crate::lexicon::BASE;
        match receive(old) {
            Ok(file) => {
                let mut bytes = Vec::with_capacity(old.1 as usize);
                file.take(old.1).read_to_end(&mut bytes)?;
                let updated = crate::lexicon::upgrade(&bytes)?;
                let mut out = tempfile::NamedTempFile::new_in(base)?;
                out.write_all(&updated)?;
                out.persist(&path).map_err(|e| e.error)?;
                verify(&path, asset)
            }
            Err(e)
                if mode == Mode::Auto
                    && !upstream_first
                    && matches!(
                        e.kind(),
                        io::ErrorKind::NotConnected | io::ErrorKind::InvalidData
                    ) =>
            {
                receive(asset)
            }
            Err(e) => Err(e),
        }
    }
    pub fn install(
        self,
        base: &Path,
        source: Option<&Path>,
        mode: Mode,
        stop: &AtomicBool,
        mut progress: impl FnMut(Status),
    ) -> io::Result<()> {
        check(stop)?;
        fs::create_dir_all(base)?;
        let (layout, saved) = self.cache_state(base).plan(mode, self);
        let mut files = source.is_none() && layout;
        let mut preferred = None;
        if source.is_none()
            && mode == Mode::Auto
            && saved < (if files { self.size() } else { self.download() })
        {
            progress(Status::local("probing", 0));
            if let Some((site, plan)) =
                crate::selection::select(self, (saved > 0).then_some(files), stop)
            {
                files = plan;
                preferred = Some(site);
            }
            check(stop)?;
        }
        let mut switched = false;
        let tmp = loop {
            let plan = if files { self.files() } else { self.assets() };
            let total = if files { self.size() } else { self.download() };
            let needed = self.size()
                + if source.is_some() {
                    0
                } else {
                    let extra = if files
                        && self == Self::Kokoro
                        && mode.accepts(download::Site::ModelScope)
                    {
                        crate::lexicon::BASE.1.saturating_sub(download::saved(
                            &self.cache(base, crate::lexicon::BASE),
                        )?)
                    } else {
                        0
                    };
                    total - self.cached(base, files) + extra
                };
            if fs2::available_space(base)? < needed {
                return Err(io::ErrorKind::StorageFull.into());
            }
            let tmp = tempfile::tempdir_in(base)?;
            let mut route = Route {
                mode,
                files,
                preferred: preferred.take(),
                allow_other_layout: mode == Mode::Auto && !switched,
            };
            let mut downloaded = 0;
            let mut copied = 0;
            let weight = if source.is_none() { 80 } else { 0 };
            let mut fallback = false;
            for &asset in plan {
                check(stop)?;
                let mut file = if let Some(dir) = source {
                    verify(&dir.join(asset.0), asset)?
                } else {
                    let result =
                        self.fetch(base, asset, &mut route, stop, |phase, site, n, rate| {
                            progress(Status {
                                phase,
                                site: Some(site),
                                bytes: Some((self, downloaded + n, total)),
                                rate,
                                percent: (((downloaded + n) * weight / total)
                                    + copied * (95 - weight) / self.size())
                                    as u8,
                            });
                        });
                    match result {
                        Ok(file) => file,
                        Err(e)
                            if mode == Mode::Auto
                                && !switched
                                && matches!(
                                    e.kind(),
                                    io::ErrorKind::NotConnected | io::ErrorKind::InvalidData
                                ) =>
                        {
                            fallback = true;
                            break;
                        }
                        Err(e) => return Err(e),
                    }
                };
                downloaded += asset.1;
                let mut on_copy = |n: u64| {
                    copied += n;
                    progress(Status::local(
                        "unpacking",
                        (downloaded * weight / total + copied * (95 - weight) / self.size()) as u8,
                    ));
                };
                if files || asset == VOCOS {
                    copy_data(&mut file, &tmp.path().join(asset.0), stop, &mut on_copy)?;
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
                        copy_data(&mut entry, &tmp.path().join(a.0), stop, &mut on_copy)?;
                    }
                }
            }
            if !fallback {
                break tmp;
            }
            // Only one switch. Keep both types of partials until an installation commits.
            switched = true;
            files = !files;
            progress(Status::local("switching", 0));
        };
        progress(Status::local("verifying", 98));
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
        let _ = self.clear_cache(base);
        progress(Status::local("installed", 100));
        Ok(())
    }
}
fn copy_data(
    reader: &mut impl Read,
    path: &Path,
    stop: &AtomicBool,
    progress: &mut impl FnMut(u64),
) -> io::Result<()> {
    let mut out = File::create_new(path)?;
    let mut buf = [0; 65536];
    loop {
        check(stop)?;
        let n = reader.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        out.write_all(&buf[..n])?;
        progress(n as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auto_resumes_an_older_archive_but_changing_format_keeps_its_own_progress() {
        let cache = Cache {
            archive: 120_000_000,
            files: 100_000,
            legacy: 0,
        };
        assert_eq!(cache.plan(Mode::Auto, Pack::Kokoro), (false, 120_000_000));
        assert_eq!(cache.plan(Mode::ModelScope, Pack::Kokoro), (true, 100_000));
        let empty = Cache {
            archive: 0,
            files: 0,
            legacy: 0,
        };
        assert_eq!(empty.plan(Mode::Auto, Pack::Kokoro), (true, 0));
        assert_eq!(empty.plan(Mode::Auto, Pack::Zip), (false, 0));
    }

    #[test]
    fn cache_removal_preserves_installed_data_and_other_packs() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let pack = Pack::Kokoro;
        fs::create_dir(pack.folder(root)).unwrap();
        let active = pack.folder(root).join("model.onnx");
        fs::write(&active, b"installed").unwrap();
        for asset in [KOKO, crate::lexicon::BASE, crate::lexicon::TARGET, ZIP] {
            let owner = if asset == ZIP { Pack::Zip } else { pack };
            fs::write(owner.cache(root, asset), b"cache").unwrap();
        }
        assert!(pack.cache_state(root).pending());
        pack.clear_cache(root).unwrap();
        assert!(!pack.cache_state(root).pending());
        assert!(Pack::Zip.cache_state(root).pending());
        assert_eq!(fs::read(active).unwrap(), b"installed");
    }

    #[test]
    #[ignore = "requires the original local packs and downloads the last MiB of each from GitHub"]
    fn online_legacy_resume() {
        let from = PathBuf::from(std::env::var_os("VOICE_TEST_PACKS").unwrap());
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        for pack in [Pack::Zip, Pack::Kokoro] {
            for &asset in pack.assets() {
                let offset = asset.1 - 1024 * 1024;
                let mut staged = File::create_new(root.join(format!("{}.part", asset.0))).unwrap();
                let copied = io::copy(
                    &mut File::open(from.join(asset.0)).unwrap().take(offset),
                    &mut staged,
                )
                .unwrap();
                assert_eq!(copied, offset);
            }
            let mut resumed = 0;
            assert!(pack.cache_state(root).pending());
            pack.install(root, None, Mode::GitHub, &AtomicBool::new(false), |s| {
                if s.phase == "resuming" {
                    resumed += 1;
                }
                if let Some(site) = s.site {
                    assert_eq!(site, download::Site::GitHub);
                }
            })
            .unwrap();
            assert_eq!(resumed, pack.assets().len());
            assert!(pack.ready(root));
            assert!(!pack.cache_state(root).pending());
        }
    }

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
                pack.install(base, Some(base), Mode::Auto, &stop, |_| {})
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
