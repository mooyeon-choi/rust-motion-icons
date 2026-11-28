use std::{fs, process::Command};

#[test]
fn default_outputs_match_the_example_assets() {
    let dir = tempfile::tempdir().unwrap();
    for preset in ["loader", "check"] {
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
