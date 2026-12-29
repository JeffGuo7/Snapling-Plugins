use super::*;

const ABC: Asset = (
    "test",
    3,
    "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
);
const ORIGINS: [Origin; 2] = [
    (Site::ModelScope, String::new()),
    (Site::GitHub, String::new()),
];
fn response(status: u16, headers: &str, body: &str) -> ureq::Response {
    format!("HTTP/1.1 {status} Test\r\n{headers}\r\n{body}")
        .parse()
        .unwrap()
}
fn nowait(_: &AtomicBool, _: usize) -> io::Result<()> {
    Ok(())
}

#[test]
fn interrupted_body_resumes_at_the_exact_offset_on_another_origin() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.part");
    let mut calls = vec![];
    transfer(
        ABC,
        &path,
        (&ORIGINS, false),
        &AtomicBool::new(false),
        |_, _, _, _| {},
        |(site, _), offset| {
            calls.push((*site, offset));
            Ok(if calls.len() == 1 {
                response(200, "Content-Length: 3\r\n", "ab")
            } else {
                response(
                    206,
                    "Content-Range: bytes 2-2/3\r\nContent-Length: 1\r\n",
                    "c",
                )
            })
        },
        nowait,
    )
    .unwrap();
    assert_eq!(calls, [(Site::ModelScope, 0), (Site::GitHub, 2)]);
    assert_eq!(fs::read(path).unwrap(), b"abc");
}

#[test]
fn invalid_ranges_and_content_encoding_never_poison_a_partial() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.part");
    let stop = AtomicBool::new(false);
    fs::write(&path, b"ab").unwrap();
    for (status, headers) in [
        (206, "Content-Range: bytes 1-2/3\r\n"),
        (206, "Content-Range: bytes 2-2/7\r\n"),
        (206, "Content-Range: bytes 2-2/3\r\nContent-Length: 9\r\n"),
        (200, "Content-Length: 1\r\n"),
        (200, "Content-Encoding: gzip\r\n"),
        (200, "Content-Range: bytes 1-1/3\r\n"),
        (206, ""),
    ] {
        assert!(
            stream(
                response(status, headers, "c"),
                &path,
                (2, 3),
                &stop,
                false,
                |_, _| {}
            )
            .is_err()
        );
        assert_eq!(fs::read(&path).unwrap(), b"ab");
    }
    // Non-LFS ModelScope files use a 200 status with a precise partial span.
    stream(
        response(200, "Content-Range: bytes 2-2/3\r\n", "c"),
        &path,
        (2, 3),
        &stop,
        false,
        |_, _| {},
    )
    .unwrap();
    verify(&path, ABC).unwrap();
}

#[test]
fn full_response_preserves_prefix_on_a_second_disconnect() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.part");
    let stop = AtomicBool::new(false);
    fs::write(&path, b"ab").unwrap();
    let mut calls = 0;
    transfer(
        ABC,
        &path,
        (&ORIGINS, false),
        &stop,
        |_, _, _, _| {},
        |_, offset| {
            calls += 1;
            assert_eq!(offset, 2);
            Ok(response(
                200,
                "Content-Length: 3\r\n",
                if calls == 1 { "a" } else { "abc" },
            ))
        },
        nowait,
    )
    .unwrap();
    assert_eq!(calls, 2);
    assert_eq!(fs::read(path).unwrap(), b"abc");
}

#[test]
fn partial_corruption_is_repaired_and_completed_data_is_reused_offline() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.part");
    let stop = AtomicBool::new(false);
    for bytes in ["xx", "xxx", "xxxx"] {
        fs::write(&path, bytes).unwrap();
        let mut offsets = vec![];
        transfer(
            ABC,
            &path,
            (&ORIGINS[..1], false),
            &stop,
            |_, _, _, _| {},
            |_, offset| {
                offsets.push(offset);
                Ok(response(200, "", "abc"))
            },
            nowait,
        )
        .unwrap();
        assert_eq!(
            offsets,
            if bytes.len() == 2 {
                vec![2, 0]
            } else {
                vec![0]
            }
        );
        transfer(
            ABC,
            &path,
            (&ORIGINS, false),
            &stop,
            |_, _, _, _| {},
            |_, _| panic!("already verified"),
            nowait,
        )
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"abc");
    }
}

#[test]
fn retries_are_bounded_and_cancellation_during_backoff_keeps_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.part");
    let stop = AtomicBool::new(false);
    fs::write(&path, b"a").unwrap();
    for (skip, count) in [(false, 4), (true, 2)] {
        let mut calls = 0;
        let err = transfer(
            ABC,
            &path,
            (&ORIGINS, false),
            &stop,
            |_, _, _, _| {},
            |_, _| {
                calls += 1;
                Err(if skip {
                    Failure::Skip
                } else {
                    Failure::Transient
                })
            },
            nowait,
        )
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotConnected);
        assert_eq!(calls, count);
    }
    let err = transfer(
        ABC,
        &path,
        (&ORIGINS, false),
        &stop,
        |phase, _, _, _| {
            if phase == "retry" {
                stop.store(true, std::sync::atomic::Ordering::Relaxed)
            }
        },
        |_, _| Err(Failure::Transient),
        backoff,
    )
    .unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::Interrupted);
    assert_eq!(fs::read(path).unwrap(), b"a");
}

#[test]
fn untrusted_redirects_are_rejected_before_contacting_the_proxy() {
    for u in [
        "http://github.com/",
        "https://github.com.evil.test/",
        "https://127.0.0.1/",
        "https://github.com:444/",
        "https://user:pw@github.com/",
        "https://modelscope.cn",
    ] {
        assert!(!Site::GitHub.allows(&Url::parse(u).unwrap()));
    }
    for (site, url) in [
        (
            Site::GitHub,
            "https://release-assets.githubusercontent.com/a",
        ),
        (Site::ModelScope, "https://cdn-lfs-cn-1.modelscope.cn/a"),
        (Site::HuggingFace, "https://us.aws.cdn.hf.co/a"),
    ] {
        assert!(site.allows(&Url::parse(url).unwrap()));
        assert!(
            !site.allows(&Url::parse(&format!("{url}.bad").replace("/a.bad", ".bad/a")).unwrap())
        );
    }
}

#[test]
#[ignore = "uses public servers for a small byte range from each configured host"]
fn online_ranges() {
    use crate::{packs::Pack, sources::origins};
    let stop = AtomicBool::new(false);
    for pack in [Pack::Kokoro, Pack::Zip] {
        for (files, asset) in [
            (false, pack.assets()[0]),
            (
                true,
                pack.files().iter().copied().max_by_key(|a| a.1).unwrap(),
            ),
        ] {
            let mut first = None;
            for (site, url) in origins(pack, asset, files) {
                let response = request(site, &url, Some("bytes=1024-2047"), &stop).unwrap();
                assert_eq!(response.status(), 206, "{site:?} {}", asset.0);
                assert_eq!(
                    response.header("Content-Range"),
                    Some(format!("bytes 1024-2047/{}", asset.1).as_str())
                );
                let mut data = vec![];
                response
                    .into_reader()
                    .take(1025)
                    .read_to_end(&mut data)
                    .unwrap();
                assert_eq!(data.len(), 1024);
                assert_eq!(first.get_or_insert_with(|| data.clone()), &data);
                println!("{} / {}: 206, 1024 bytes", site.name(), asset.0);
            }
        }
    }
}

#[test]
#[ignore = "resumes the 5.6 MB encoder across two public providers"]
fn online_resume() {
    use crate::{packs::Pack, sources::origins};
    let pack = Pack::Zip;
    let asset = pack
        .files()
        .iter()
        .copied()
        .find(|f| f.0 == "encoder.int8.onnx")
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("encoder.part");
    let urls = origins(pack, asset, true);
    let stop = AtomicBool::new(false);
    let first = request(urls[1].0, &urls[1].1, Some("bytes=0-131071"), &stop).unwrap();
    assert_eq!(first.status(), 206);
    let mut buffer = Vec::new();
    first
        .into_reader()
        .take(131073)
        .read_to_end(&mut buffer)
        .unwrap();
    assert_eq!(buffer.len(), 131072);
    fs::write(&path, &buffer).unwrap();
    let mut calls = 0;
    transfer(
        asset,
        &path,
        (&urls[..1], false),
        &stop,
        |_, _, _, _| {},
        |(site, url), offset| {
            calls += 1;
            assert_eq!(offset, 131072);
            let res = request(*site, url, Some(&format!("bytes={offset}-")), &stop)?;
            assert_eq!(res.status(), 206);
            println!("{} -> {} at {offset} bytes", urls[1].0.name(), site.name());
            Ok(res)
        },
        nowait,
    )
    .unwrap();
    assert_eq!(calls, 1);
    verify(&path, asset).unwrap();
}

#[test]
fn configured_routes_are_complete_and_manual_sources_stay_pinned() {
    use crate::{
        packs::Pack,
        sources::{Mode, origins},
    };
    for mode in Mode::ALL {
        assert_eq!(Mode::parse(Some(mode.key())), mode);
        for pack in [Pack::Kokoro, Pack::Zip] {
            let files = mode.files(pack);
            for &asset in if files { pack.files() } else { pack.assets() } {
                let item = if asset == crate::lexicon::TARGET && mode.accepts(Site::ModelScope) {
                    crate::lexicon::BASE
                } else {
                    asset
                };
                let available = origins(pack, item, files);
                assert!(
                    available.iter().any(|(site, _)| mode.accepts(*site)),
                    "{mode:?} {pack:?} {}",
                    asset.0
                );
                for (site, url) in available {
                    assert!(site.allows(&Url::parse(&url).unwrap()));
                }
            }
        }
    }
}
