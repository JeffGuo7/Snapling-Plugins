//! Probe only after an explicit download. Do not send locale, IP lookups, or user content.
use crate::{
    download::{self, Site},
    packs::{Asset, Pack},
    sources::{Mode, origins},
};
use sha2::{Digest, Sha256};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

// SHA-256 of bytes 0..65536 of the largest item in each layout.
// A portal, blocked redirect, or a stale object must not win on latency alone.
fn sample_hash(item: Asset) -> &'static str {
    match item.0 {
        "model.onnx" => "1b480c350b7b80172ecea6695ad807f2f962fbd7089eb15573c9be3900299cf2",
        "decoder.int8.onnx" => "45da4588074363184b8e1160e71a9cec9744269843cf405347a0491847aa0075",
        "kokoro-multi-lang-v1_1.tar.bz2" => {
            "eb93e5c6af9ce2d1dac3652b0f289ba79a1f7c0004fb6993ad93c17aac7e450f"
        }
        "sherpa-onnx-zipvoice-distill-int8-zh-en-emilia.tar.bz2" => {
            "6f6432d2f3759428e6d9726e77f14dc6a8ac7abdcb79e093ed42dcfda203b63f"
        }
        _ => "",
    }
}

struct Probe {
    site: Site,
    files: bool,
    item: Asset,
    url: String,
}

fn candidates(pack: Pack, layout: Option<bool>) -> Vec<Probe> {
    let mut probes = Vec::new();
    for mode in [Mode::GitHub, Mode::HuggingFace, Mode::ModelScope] {
        let files = layout.unwrap_or_else(|| mode.files(pack));
        let plan = if files { pack.files() } else { pack.assets() };
        let Some(&item) = plan.iter().max_by_key(|a| a.1) else {
            continue;
        };
        if let Some((site, url)) = origins(pack, item, files)
            .into_iter()
            .find(|o| mode.accepts(o.0))
        {
            probes.push(Probe {
                site,
                files,
                item,
                url,
            });
        }
    }
    probes
}

fn valid(probe: &Probe, stop: &AtomicBool) -> bool {
    download::sample(probe.site, &probe.url, probe.item.1, stop)
        .is_some_and(|data| format!("{:x}", Sha256::digest(data)) == sample_hash(probe.item))
}

// Stop waiting as soon as one real payload passes validation. Workers never write files.
pub fn select(pack: Pack, layout: Option<bool>, stop: &AtomicBool) -> Option<(Site, bool)> {
    let mut probes = candidates(pack, layout);
    if probes.len() < 2 {
        return probes.pop().map(|p| (p.site, p.files));
    }
    let (tx, rx) = mpsc::channel();
    let done = Arc::new(AtomicBool::new(false));
    let start = Instant::now();
    for probe in probes {
        let tx = tx.clone();
        let done = done.clone();
        let _ = std::thread::Builder::new().spawn(move || {
            if valid(&probe, &done) {
                let _ = tx.send((probe.site, probe.files));
            }
        });
    }
    drop(tx);
    let mut winner = None;
    while start.elapsed() < Duration::from_secs(4) && !stop.load(Ordering::Relaxed) {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(result) => {
                winner = Some(result);
                break;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    }
    done.store(true, Ordering::Relaxed);
    winner
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_downloads_consider_all_sites_but_resumes_keep_the_layout() {
        for pack in [Pack::Kokoro, Pack::Zip] {
            let probes = candidates(pack, None);
            assert_eq!(probes.len(), 3);
            for site in [Site::ModelScope, Site::HuggingFace, Site::GitHub] {
                assert_eq!(probes.iter().filter(|p| p.site == site).count(), 1);
            }
            for files in [false, true] {
                let group = candidates(pack, Some(files));
                assert!(!group.is_empty());
                assert!(
                    group
                        .iter()
                        .all(|p| p.files == files && sample_hash(p.item).len() == 64)
                );
            }
        }
    }
    #[test]
    #[ignore = "reads a 64 KiB sample from each public provider"]
    fn online_selection() {
        let stop = AtomicBool::new(false);
        for pack in [Pack::Kokoro, Pack::Zip] {
            for p in candidates(pack, None) {
                assert!((0..3).any(|_| valid(&p, &stop)), "{pack:?} {:?}", p.site);
                println!("{pack:?} {:?} sample verified", p.site);
            }
        }
    }
}
