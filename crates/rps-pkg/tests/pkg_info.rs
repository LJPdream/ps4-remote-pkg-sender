use rps_fixtures::{build_pkg, build_sfo, i, s};
use rps_pkg::{parse_sfo, read_pkg_info, PkgError, ReadPkgOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_file(name: &str, buf: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rps-pkg-test-{}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst),
        name
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, buf).unwrap();
    file
}

#[test]
fn parse_sfo_reads_string_and_integer_sections() {
    let buf = build_sfo(&[
        ("TITLE", s("Hello")),
        ("APP_TYPE", i(1)),
        ("SYSTEM_VER", i(0x0505_0000)),
    ]);
    let sfo = parse_sfo(&buf).unwrap();
    assert_eq!(sfo.get("TITLE").and_then(|v| v.as_str()), Some("Hello"));
    assert_eq!(sfo.get("APP_TYPE").and_then(|v| v.as_u64()), Some(1));
    assert_eq!(
        sfo.get("SYSTEM_VER").and_then(|v| v.as_u64()),
        Some(0x0505_0000)
    );
}

#[tokio::test]
async fn read_pkg_info_returns_sfo_and_icon_matching_fixture() {
    let seed = 123;
    let built = build_pkg(seed);
    let file = temp_file("sample.pkg", &built.buf);

    let ours = read_pkg_info(
        &file,
        ReadPkgOptions {
            generate_param_sfo: true,
            generate_icon0: true,
        },
    )
    .await
    .unwrap();

    let sfo = ours.param_sfo.expect("paramSfo");
    assert_eq!(
        sfo.get("TITLE").and_then(|v| v.as_str()),
        Some("Synthetic Test Game 123")
    );
    let title_id = sfo.get("TITLE_ID").and_then(|v| v.as_str()).unwrap();
    assert!(title_id.starts_with("CUSA") && title_id.len() == 9);
    assert_eq!(
        sfo.get("SYSTEM_VER").and_then(|v| v.as_u64()),
        Some(0x0505_0000)
    );
    assert_eq!(ours.icon0_raw.as_deref(), Some(built.icon.as_slice()));
}

#[tokio::test]
async fn read_pkg_info_reads_exact_icon_size_when_data_follows_the_icon() {
    let built = build_pkg(123);
    let mut buf = built.buf.clone();
    buf.extend_from_slice(&[0xaa; 16]);
    let file = temp_file("trailing.pkg", &buf);

    let ours = read_pkg_info(
        &file,
        ReadPkgOptions {
            generate_param_sfo: false,
            generate_icon0: true,
        },
    )
    .await
    .unwrap();

    let icon = ours.icon0_raw.expect("icon");
    assert_eq!(icon, built.icon);
    assert_eq!(icon.len(), built.icon.len());
}

#[tokio::test]
async fn read_pkg_info_can_read_only_sfo_or_only_icon() {
    let built = build_pkg(5);
    let file = temp_file("sample.pkg", &built.buf);

    let sfo_only = read_pkg_info(
        &file,
        ReadPkgOptions {
            generate_param_sfo: true,
            generate_icon0: false,
        },
    )
    .await
    .unwrap();
    assert!(sfo_only.param_sfo.is_some());
    assert!(sfo_only.icon0_raw.is_none());

    let icon_only = read_pkg_info(
        &file,
        ReadPkgOptions {
            generate_param_sfo: false,
            generate_icon0: true,
        },
    )
    .await
    .unwrap();
    assert!(icon_only.param_sfo.is_none());
    assert!(icon_only.icon0_raw.is_some());
}

#[tokio::test]
async fn read_pkg_info_rejects_non_pkg_data() {
    let file = temp_file("bad.pkg", b"not a pkg file at all");
    let err = read_pkg_info(&file, ReadPkgOptions::default())
        .await
        .unwrap_err();
    assert!(matches!(err, PkgError::InvalidFormat));
    assert!(err.to_string().contains("Invalid file format"));
}

#[tokio::test]
async fn read_pkg_info_rejects_truncated_files() {
    let built = build_pkg(9);
    let file = temp_file("truncated.pkg", &built.buf[..40]);
    assert!(read_pkg_info(&file, ReadPkgOptions::default())
        .await
        .is_err());
}

#[test]
fn parse_sfo_rejects_short_header() {
    assert!(matches!(parse_sfo(&[0u8; 4]), Err(PkgError::InvalidSfo)));
}

#[tokio::test]
async fn read_pkg_info_does_not_leak_open_descriptors() {
    let file = temp_file("leak.pkg", &build_pkg(1).buf);
    let Some(before) = std::fs::read_dir("/dev/fd").ok() else {
        return;
    };
    let before_count = before.count();
    for _ in 0..50 {
        let _ = read_pkg_info(&file, ReadPkgOptions::default())
            .await
            .unwrap();
    }
    let after_count = std::fs::read_dir("/dev/fd").unwrap().count();
    assert!(
        after_count <= before_count + 4,
        "leaked descriptors: {}",
        after_count as i64 - before_count as i64
    );
}
