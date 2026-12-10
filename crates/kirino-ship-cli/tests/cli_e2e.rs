use std::fs::{self, File};
use std::process::Command;
use tempfile::TempDir;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_kirino-ship")
}

fn write_png(path: &std::path::Path, w: u32, h: u32) {
    let mut hdr = Vec::new();
    hdr.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    hdr.extend_from_slice(&13u32.to_be_bytes());
    hdr.extend_from_slice(b"IHDR");
    hdr.extend_from_slice(&w.to_be_bytes());
    hdr.extend_from_slice(&h.to_be_bytes());
    hdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    fs::write(path, hdr).unwrap();
}

#[test]
fn end_to_end_init_pack_check_payload_and_cigen() {
    let dir = TempDir::new().unwrap();

    // 1. init webgl preset
    let status = Command::new(bin())
        .args([
            "init",
            dir.path().to_str().unwrap(),
            "--user",
            "kirinogo",
            "--project",
            "nullsector",
            "--title",
            "NULLSECTOR",
            "--preset",
            "webgl",
        ])
        .status()
        .unwrap();
    assert!(status.success());

    // Prepare cover, banner, 3 screenshots & a nested WebGL zip with junk
    fs::create_dir_all(dir.path().join("store")).unwrap();
    write_png(&dir.path().join("store/cover-630x500.png"), 630, 500);
    write_png(&dir.path().join("store/banner-960x280.png"), 960, 280);
    write_png(&dir.path().join("store/screenshot-01.png"), 1280, 720);
    write_png(&dir.path().join("store/screenshot-02.png"), 1280, 720);
    write_png(&dir.path().join("store/screenshot-03.png"), 1280, 720);

    fs::create_dir_all(dir.path().join("builds/web/nested")).unwrap();
    fs::write(dir.path().join("builds/web/nested/index.html"), b"<html>ok</html>").unwrap();
    fs::write(dir.path().join("builds/web/nested/.DS_Store"), b"junk").unwrap();

    let ship_toml = dir.path().join("ship.toml");

    // 2. pack -> produces clean web zip with root index.html
    let pack_out = Command::new(bin())
        .args(["pack", ship_toml.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(pack_out.status.success(), "pack stderr: {}", String::from_utf8_lossy(&pack_out.stderr));
    let pack_json: serde_json::Value = serde_json::from_slice(&pack_out.stdout).unwrap();
    let out_zip = pack_json["channels"][0]["output_path"].as_str().unwrap();
    assert!(std::path::Path::new(out_zip).is_file());

    // Verify clean zip has root index.html and zero .DS_Store
    let f = File::open(out_zip).unwrap();
    let mut z = zip::ZipArchive::new(f).unwrap();
    assert!(z.by_name("index.html").is_ok());
    assert_eq!(z.len(), 1);

    // 3. export-payload
    let payload_path = dir.path().join("kirino-ship-payload.json");
    let exp_status = Command::new(bin())
        .args([
            "export-payload",
            ship_toml.to_str().unwrap(),
            "--out",
            payload_path.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(exp_status.success());
    let payload: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&payload_path).unwrap()).unwrap();
    assert_eq!(payload["store"]["title"], "NULLSECTOR");

    // 4. ci-gen
    let ci_path = dir.path().join("ship-itch.yml");
    let ci_status = Command::new(bin())
        .args([
            "ci-gen",
            ship_toml.to_str().unwrap(),
            "--out",
            ci_path.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(ci_status.success());
    let yaml = fs::read_to_string(&ci_path).unwrap();
    assert!(yaml.contains("kirinogo/nullsector:html5"));
}

#[test]
fn check_returns_nonzero_when_tagline_exceeds_limit() {
    let dir = TempDir::new().unwrap();
    let status = Command::new(bin())
        .args(["init", dir.path().to_str().unwrap()])
        .status()
        .unwrap();
    assert!(status.success());
    let ship_toml = dir.path().join("ship.toml");
    let mut txt = fs::read_to_string(&ship_toml).unwrap();
    txt = txt.replace(
        "Fast, cozy indie game built with love — playable on Windows, macOS, Linux & Web.",
        &"X".repeat(120),
    );
    fs::write(&ship_toml, txt).unwrap();

    let out = Command::new(bin())
        .args(["check", ship_toml.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["summary"]["shippable"], false);
}
