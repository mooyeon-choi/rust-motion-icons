use std::{fs, process::Command};

const PRESETS: [&str; 6] = ["loader", "check", "error", "sync", "upload", "download"];

#[test]
fn default_outputs_match_the_example_assets() {
    let dir = tempfile::tempdir().unwrap();
    for preset in PRESETS {
        let relative = format!("icons/{preset}.svg");
        let status = Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
            .current_dir(&dir)
            .args(["generate", preset, "--out", &relative])
            .status()
            .unwrap();
        assert!(status.success());
        let generated = fs::read(dir.path().join(&relative)).unwrap();
        let example = fs::read(format!("examples/leptos-save/public/{relative}")).unwrap();
        assert_eq!(generated, example);
    }
}

#[test]
fn list_describes_all_six_presets_from_an_empty_directory() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
        .current_dir(&dir)
        .arg("list")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<_> = text.lines().skip(1).collect();
    assert_eq!(rows.len(), PRESETS.len());
    for (row, preset) in rows.iter().zip(PRESETS) {
        assert_eq!(row.split_whitespace().next(), Some(preset));
        let repeat = matches!(preset, "loader" | "sync");
        assert!(row.contains(if repeat { "반복" } else { "1회" }), "{row}");
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn preview_recreates_a_single_portable_file() {
    let dir = tempfile::tempdir().unwrap();
    let out = "미리 보기/icons.html";
    let generate = || {
        let status = Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
            .current_dir(&dir)
            .args(["preview", "--out", out])
            .status()
            .unwrap();
        assert!(status.success());
        fs::read(dir.path().join(out)).unwrap()
    };
    let first = generate();
    assert_eq!(first, generate());
    assert_eq!(first, fs::read("docs/preview.html").unwrap());
    assert_eq!(
        fs::read_dir(dir.path().join("미리 보기")).unwrap().count(),
        1
    );
}

#[test]
fn custom_options_and_invalid_input_use_the_normal_cli() {
    let dir = tempfile::tempdir().unwrap();
    let generate = |preset, color, duration| {
        Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
            .current_dir(&dir)
            .args([
                "generate",
                preset,
                "--out",
                "icon.svg",
                "--color",
                color,
                "--duration-ms",
                duration,
            ])
            .output()
            .unwrap()
    };
    assert!(generate("check", "#ab1234", "750").status.success());
    let path = dir.path().join("icon.svg");
    let custom = fs::read_to_string(&path).unwrap();
    assert!(custom.contains("#AB1234") && custom.contains("750ms"));
    for invalid in [
        ("other", "#CCCCCC", "750"),
        ("check", "#12345g", "750"),
        ("loader", "#123456", "0"),
    ] {
        assert!(!generate(invalid.0, invalid.1, invalid.2).status.success());
        assert_eq!(fs::read_to_string(&path).unwrap(), custom);
    }
}
