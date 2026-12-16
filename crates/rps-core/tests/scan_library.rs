use rps_core::*;
use rps_fixtures::build_pkg;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rps-scan-{}-{}-{}",
        prefix,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_pkg(dir: &Path, name: &str, seed: u32) -> PathBuf {
    let p = dir.join(name);
    fs::write(&p, build_pkg(seed).buf).unwrap();
    p
}

fn make_library() -> PathBuf {
    let dir = temp_dir("lib");
    write_pkg(&dir, "UP0001-CUSA11111_00-ALPHA0000000.pkg", 1);
    write_pkg(&dir, "UP0001-CUSA22222_00-BRAVO0000000.pkg", 2);
    fs::write(dir.join("notes.txt"), "not a pkg").unwrap();
    let sub = dir.join("sub");
    fs::create_dir_all(&sub).unwrap();
    write_pkg(&sub, "CUSA33333.pkg", 3);
    dir
}

fn mtime_future(p: &Path) {
    let file = fs::OpenOptions::new().write(true).open(p).unwrap();
    file.set_modified(SystemTime::now() + Duration::from_secs(5))
        .unwrap();
}

#[tokio::test]
async fn scan_pkg_directory_returns_old_item_shape_and_parses_sfo() {
    let dir = make_library();
    let dir_str = dir.to_string_lossy().into_owned();
    let items = scan_pkg_directory(
        &dir_str,
        &ScanOptions {
            scan_subdir: false,
            read_sfo_header: true,
            should_prefix: false,
        },
    )
    .await;
    assert_eq!(items.len(), 2);
    let item = items
        .iter()
        .find(|i| i.name.contains("CUSA11111"))
        .expect("item");
    assert_eq!(item.item_type, "local");
    assert_eq!(item.status, "n/a");
    assert_eq!(item.ext, ".pkg");
    assert_eq!(item.path, dir.join(&item.name).to_string_lossy());
    assert_eq!(item.patched_filename, item.name);
    assert_eq!(item.cusa, "CUSA10001");
    assert_eq!(item.sfo["TITLE"].as_str(), Some("Synthetic Test Game 1"));
    assert_eq!(item.sfo["readSFOHeader"].as_bool(), Some(true));
    assert!(item.size_in_bytes > 0);
    assert!(item.logs.is_empty());
    assert!(item.url.is_none());
}

#[tokio::test]
async fn scan_subdir_controls_recursion() {
    let dir = make_library();
    let dir_str = dir.to_string_lossy().into_owned();
    let flat = scan_pkg_directory(&dir_str, &ScanOptions::default()).await;
    let deep = scan_pkg_directory(
        &dir_str,
        &ScanOptions {
            scan_subdir: true,
            ..Default::default()
        },
    )
    .await;
    assert_eq!(flat.len(), 2);
    assert_eq!(deep.len(), 3);
    assert!(deep.iter().any(|i| i.name == "CUSA33333.pkg"));
}

#[tokio::test]
async fn without_read_sfo_header_cusa_comes_from_filename() {
    let dir = make_library();
    let items = scan_pkg_directory(&dir.to_string_lossy(), &ScanOptions::default()).await;
    let item = items.iter().find(|i| i.name.contains("CUSA22222")).unwrap();
    assert_eq!(item.cusa, "CUSA22222");
    assert_eq!(item.sfo["readSFOHeader"].as_bool(), Some(false));
}

#[tokio::test]
async fn invalid_pkg_bytes_are_tolerated() {
    let dir = temp_dir("badpkg");
    fs::write(dir.join("CUSA99999.pkg"), "not a pkg file").unwrap();
    let dir_str = dir.to_string_lossy().into_owned();

    let plain = scan_pkg_directory(&dir_str, &ScanOptions::default()).await;
    assert_eq!(plain.len(), 1);
    assert_eq!(plain[0].cusa, "CUSA99999");
    assert_eq!(plain[0].sfo["readSFOHeader"].as_bool(), Some(false));

    let with_sfo = scan_pkg_directory(
        &dir_str,
        &ScanOptions {
            read_sfo_header: true,
            ..Default::default()
        },
    )
    .await;
    assert_eq!(with_sfo.len(), 1);
    assert_eq!(with_sfo[0].cusa, "CUSA99999");
    assert_eq!(with_sfo[0].sfo["readSFOHeader"].as_bool(), Some(true));
}

#[tokio::test]
async fn symlinked_pkg_sfo_cache_is_keyed_by_target() {
    use std::os::unix::fs::symlink;
    let dir = make_library();
    let target = dir.join("UP0001-CUSA11111_00-ALPHA0000000.pkg");
    let link = dir.join("CUSA44444-link.pkg");
    if symlink(&target, &link).is_err() {
        return;
    }
    let link_str = link.to_string_lossy().into_owned();

    let first = create_item(
        &link_str,
        "",
        &ScanOptions {
            scan_subdir: false,
            read_sfo_header: true,
            should_prefix: false,
        },
    )
    .await
    .expect("first");
    assert_eq!(first.cusa, "CUSA10001");
    assert_eq!(first.size_in_bytes, fs::metadata(&target).unwrap().len());

    fs::write(&target, build_pkg(7).buf).unwrap();
    mtime_future(&target);

    let second = create_item(
        &link_str,
        "",
        &ScanOptions {
            scan_subdir: false,
            read_sfo_header: true,
            should_prefix: false,
        },
    )
    .await
    .expect("second");
    assert_ne!(second.sfo, first.sfo);
    assert_eq!(second.sfo["TITLE"].as_str(), Some("Synthetic Test Game 7"));
    assert_eq!(second.cusa, "CUSA10007");
}

#[tokio::test]
async fn should_prefix_uses_sanitized_full_path() {
    let dir = make_library();
    let items = scan_pkg_directory(
        &dir.to_string_lossy(),
        &ScanOptions {
            should_prefix: true,
            ..Default::default()
        },
    )
    .await;
    let item = &items[0];
    assert!(!item.patched_filename.starts_with('/'));
    assert!(item.patched_filename.ends_with(&item.name));
    assert!(item
        .patched_filename
        .contains(dir.file_name().unwrap().to_string_lossy().as_ref()));
}

#[tokio::test]
async fn sfo_cache_is_keyed_by_path_mtime_size_and_invalidates() {
    let dir = make_library();
    let file = dir.join("UP0001-CUSA11111_00-ALPHA0000000.pkg");
    let file_str = file.to_string_lossy().into_owned();
    clear_sfo_cache();

    let first = read_sfo_cached(&file_str, None).await.unwrap();
    let second = read_sfo_cached(&file_str, None).await.unwrap();
    assert_eq!(first, second);

    fs::write(&file, build_pkg(7).buf).unwrap();
    mtime_future(&file);
    let third = read_sfo_cached(&file_str, None).await.unwrap();
    assert_ne!(third, first);
    assert_eq!(third["TITLE"].as_str(), Some("Synthetic Test Game 7"));
}

#[tokio::test]
async fn scan_returns_empty_for_empty_and_missing_folders() {
    assert!(scan_pkg_directory("", &ScanOptions::default())
        .await
        .is_empty());
    let missing = std::env::temp_dir().join(format!(
        "rps-does-not-exist-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    assert!(
        scan_pkg_directory(&missing.to_string_lossy(), &ScanOptions::default())
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn create_item_from_dragged_file_and_url_shapes() {
    let dir = temp_dir("drag");
    let file = dir.join("Game_CUSA12345_v1.pkg");
    fs::write(&file, build_pkg(4).buf).unwrap();
    let item = create_item_from_dragged_file(&file.to_string_lossy(), true)
        .await
        .unwrap();
    assert_eq!(item.status, "Dragged");
    assert_eq!(item.item_type, "dragged");
    assert_eq!(item.cusa, "CUSA10004");
    assert_eq!(item.ext, ".pkg");
    assert_eq!(item.url, None);
    assert_eq!(item.size, format_bytes(item.size_in_bytes));

    let url_item = create_item_from_url("Some Game!.pkg", "http://example.com/a.pkg", "CUSA55555");
    assert_eq!(url_item.status, "url");
    assert_eq!(url_item.item_type, "remote");
    assert_eq!(url_item.patched_filename, "SomeGame.pkg");
    assert_eq!(url_item.url.as_deref(), Some("http://example.com/a.pkg"));
    assert_eq!(url_item.cusa, "CUSA55555");
}

#[test]
fn format_bytes_matches_js_behavior() {
    assert_eq!(format_bytes(0), "n/a");
    assert_eq!(format_bytes(1000), "1 KB");
    assert_eq!(format_bytes(1500), "1.5 KB");
    assert_eq!(format_bytes(1_500_000), "1.5 MB");
    assert_eq!(format_bytes(123), "123 Bytes");
}

#[test]
fn extract_cusa_matches_case_insensitively() {
    assert_eq!(extract_cusa("UP0001-cusa12345_00-TEST.pkg"), "CUSA12345");
    assert_eq!(extract_cusa("no id here"), "");
    assert_eq!(extract_cusa("CUSA1234"), "");
    assert_eq!(extract_cusa("mycusa-old_CUSA12345.pkg"), "CUSA12345");
}

#[tokio::test]
async fn map_with_concurrency_respects_limit_and_keeps_order() {
    let in_flight = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let items: Vec<usize> = (0..25).collect();
    let inflight2 = in_flight.clone();
    let peak2 = peak.clone();
    let results: Vec<usize> = map_with_concurrency(items.clone(), 4, move |item| {
        let inflight = inflight2.clone();
        let peak = peak2.clone();
        async move {
            let now = inflight.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(2 + (item % 3) as u64)).await;
            inflight.fetch_sub(1, Ordering::SeqCst);
            Ok::<usize, String>(item * 2)
        }
    })
    .await
    .unwrap();
    assert_eq!(peak.load(Ordering::SeqCst), 4);
    assert_eq!(results, items.iter().map(|i| i * 2).collect::<Vec<_>>());

    let empty: Vec<usize> =
        map_with_concurrency(vec![], 8, |x: usize| async move { Ok::<usize, String>(x) })
            .await
            .unwrap();
    assert!(empty.is_empty());
    let two: Vec<usize> =
        map_with_concurrency(
            vec![1usize, 2],
            8,
            |x| async move { Ok::<usize, String>(x + 1) },
        )
        .await
        .unwrap();
    assert_eq!(two, vec![2, 3]);
}

#[tokio::test]
async fn map_with_concurrency_stops_after_reject() {
    let started = Arc::new(Mutex::new(Vec::<usize>::new()));
    let s2 = started.clone();
    let result = map_with_concurrency(vec![0usize, 1, 2, 3, 4, 5], 2, move |i| {
        let started = s2.clone();
        async move {
            started.lock().unwrap().push(i);
            if i == 0 {
                return Err::<usize, String>("boom".into());
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
            Ok(i)
        }
    })
    .await;
    assert!(result.is_err());
    let mut s = started.lock().unwrap().clone();
    s.sort();
    // At most the initial concurrency window (indices 0 and 1) may have started;
    // no new item is taken after the rejection.
    assert!(s.contains(&0));
    assert!(s.iter().all(|&i| i < 2), "started after rejection: {:?}", s);
}

#[test]
fn push_capped_keeps_newest_and_caps_length() {
    let mut logs: Vec<i32> = Vec::new();
    for i in 0..10 {
        push_capped(&mut logs, i, 3);
    }
    assert_eq!(logs, vec![9, 8, 7]);

    let mut defaults: Vec<usize> = Vec::new();
    for i in 0..(DEFAULT_LOG_LIMIT + 50) {
        push_capped(&mut defaults, i, DEFAULT_LOG_LIMIT);
    }
    assert_eq!(defaults.len(), DEFAULT_LOG_LIMIT);
    assert_eq!(defaults[0], DEFAULT_LOG_LIMIT + 49);
}

#[test]
fn byte_lru_cache_evicts_by_entries_and_bytes_and_refreshes_recency() {
    let mut cache = ByteLruCache::new(2, 100);
    let a = vec![0u8; 10];
    let b = vec![1u8; 10];
    let c = vec![2u8; 10];
    cache.set("a", a.clone());
    cache.set("b", b.clone());
    assert_eq!(cache.get("a"), Some(a.clone()));
    cache.set("c", c.clone());
    assert_eq!(cache.get("b"), None);
    assert_eq!(cache.get("a"), Some(a));
    assert_eq!(cache.get("c"), Some(c));

    let mut big = ByteLruCache::new(10, 25);
    big.set("x", vec![0u8; 20]);
    big.set("y", vec![1u8; 20]);
    assert_eq!(big.get("x"), None);
    assert_eq!(big.get("y").unwrap().len(), 20);
    big.set("huge", vec![0u8; 100]);
    assert_eq!(big.get("huge"), None);
}

#[tokio::test]
async fn dropped_paths_expand_folders_and_filter_non_pkg_files() {
    let dir = temp_dir("drop");
    let sub = dir.join("sub");
    fs::create_dir_all(&sub).unwrap();
    write_pkg(&dir, "A_CUSA11111.pkg", 1);
    write_pkg(&sub, "B_CUSA22222.pkg", 2);
    fs::write(dir.join("notes.txt"), "nope").unwrap();

    let paths = vec![
        dir.to_string_lossy().into_owned(),
        dir.join("notes.txt").to_string_lossy().into_owned(),
        dir.join("CUSA33333-noext").to_string_lossy().into_owned(),
    ];
    let items = create_items_from_dropped_paths(&paths, false).await;
    let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names.len(), 2, "names={:?}", names);
    assert!(names.contains(&"A_CUSA11111.pkg"));
    assert!(names.contains(&"B_CUSA22222.pkg"));

    let single = create_items_from_dropped_paths(
        &[dir.join("notes.txt").to_string_lossy().into_owned()],
        false,
    )
    .await;
    assert!(single.is_empty());
}
