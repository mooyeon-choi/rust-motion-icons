use std::{collections::HashSet, fs, process::Command};

const PRESETS: [&str; 6] = ["loader", "check", "error", "sync", "upload", "download"];

const ILLUSTRATED_CATEGORIES: &[(&str, usize)] = &[
    ("동물", 12),
    ("식물", 12),
    ("날씨", 6),
    ("생활용품", 6),
    ("건물", 12),
    ("학용품", 12),
    ("교통수단", 8),
    ("요리", 8),
    ("스포츠", 8),
    ("악기", 8),
    ("캠핑", 8),
    ("우주·천문", 8),
    ("모션그래픽", 26),
];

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
fn square_and_rectangular_exports_keep_the_native_drawing_and_motion() {
    let dir = tempfile::tempdir().unwrap();
    let generate = |preset, size| {
        Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
            .current_dir(&dir)
            .args([
                "generate", preset, "--detail", "compact", "--size", size, "--out", "icon.svg",
            ])
            .output()
            .unwrap()
    };
    let file = dir.path().join("icon.svg");
    for (preset, size, width, height) in [
        ("loader", "512", "512", "512"),
        ("search", "160x48", "160", "48"),
        ("prism-split", "320x96", "320", "96"),
    ] {
        assert!(generate(preset, size).status.success());
        let native = fs::read_to_string(format!("references/{preset}.svg")).unwrap();
        let generated = fs::read_to_string(&file).unwrap();
        assert_eq!(
            generated,
            native.replacen(
                r#"width="24" height="24""#,
                &format!(r#"width="{width}" height="{height}""#),
                1,
            )
        );
    }
    let previous = fs::read(&file).unwrap();
    for bad_size in [
        "0",
        "0x16",
        "16x0",
        "32x",
        "1.5",
        "16px",
        "+5",
        "4294967296",
        "1x2x3",
    ] {
        let output = generate("check", bad_size);
        assert!(!output.status.success(), "{bad_size}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("--size"));
        assert_eq!(fs::read(&file).unwrap(), previous);
    }
}

#[test]
fn automatic_artwork_uses_the_shorter_canvas_side_and_can_be_overridden() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("icon.svg");
    let native = |name: &str, size: &str, detail: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
            .args(["generate", name, "--size", size])
            .args(detail)
            .arg("--out")
            .arg(&path)
            .output()
            .unwrap()
    };
    let svg = |name, size, detail: &[&str]| {
        let output = native(name, size, detail);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        fs::read_to_string(&path).unwrap()
    };
    for (size, mode) in [
        ("24", "compact"),
        ("512x95", "compact"),
        ("95x512", "compact"),
        ("320x96", "detailed"),
        ("96", "detailed"),
    ] {
        assert_eq!(
            svg("prism-split", size, &[]),
            svg("prism-split", size, &["--detail", mode])
        );
    }
    let detailed = svg("prism-split", "24", &["--detail", "detailed"]);
    let compact = svg("prism-split", "24", &["--detail", "compact"]);
    assert_ne!(detailed, compact);
    assert_eq!(
        compact,
        fs::read_to_string("references/prism-split.svg").unwrap()
    );
    let fallback = svg("check", "512", &[]);
    assert_eq!(fallback, svg("check", "512", &["--detail", "compact"]));
    let unavailable = native("check", "512", &["--detail", "detailed"]);
    assert!(!unavailable.status.success());
    assert!(String::from_utf8_lossy(&unavailable.stderr).contains("check has no detailed artwork"));
    assert_eq!(fs::read_to_string(path).unwrap(), fallback);
    let list = Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
        .args(["list", "--detail", "detailed", "--query", "prism"])
        .output()
        .unwrap();
    assert!(list.status.success());
    let text = String::from_utf8(list.stdout).unwrap();
    assert_eq!(
        text.lines()
            .skip(1)
            .map(|line| line.split('\t').next().unwrap())
            .collect::<Vec<_>>(),
        ["prism-split"]
    );
}

#[test]
fn list_describes_all_presets_from_an_empty_directory() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
        .current_dir(&dir)
        .arg("list")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<_> = text.lines().skip(1).collect();
    assert_eq!(rows.len(), 334);
    let unique: HashSet<_> = rows
        .iter()
        .map(|row| row.split('\t').next().unwrap())
        .collect();
    assert_eq!(unique.len(), rows.len());
    for (row, preset) in rows.iter().zip(PRESETS) {
        assert_eq!(row.split_whitespace().next(), Some(preset));
        let repeat = matches!(preset, "loader" | "sync");
        assert!(row.contains(if repeat { "반복" } else { "1회" }), "{row}");
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn reference_presets_export_distinct_standalone_vectors() {
    let dir = tempfile::tempdir().unwrap();
    let command = || Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"));
    let names = command().arg("list").output().unwrap();
    assert!(names.status.success());
    let rows = String::from_utf8(names.stdout).unwrap();
    let mut geometries = HashSet::new();
    let mut animals = HashSet::new();
    let mut illustration_count = 0;
    for row in rows.lines().skip(1 + PRESETS.len()) {
        let [name, label, meaning, category] = {
            let fields: Vec<_> = row.split('\t').collect();
            [fields[0], fields[1], fields[2], fields[5]]
        };
        assert!(
            [label, meaning, category].iter().all(|s| !s.is_empty()),
            "{name}"
        );
        let out = dir.path().join("reference.svg");
        let generated = command()
            .args([
                "generate",
                name,
                "--color",
                "#Ab1234",
                "--duration-ms",
                "726",
                "--out",
            ])
            .arg(&out)
            .output()
            .unwrap();
        assert!(generated.status.success(), "{name}");
        let svg = fs::read_to_string(out).unwrap();
        let doc = roxmltree::Document::parse(&svg).unwrap();
        assert_eq!(doc.root_element().attribute("stroke"), Some("#AB1234"));
        assert!(
            svg.contains("726ms") && svg.contains("prefers-reduced-motion"),
            "{name}"
        );
        let tabler_notice = include_str!("../licenses/tabler-icons.txt").trim();
        let illustrated = ILLUSTRATED_CATEGORIES
            .iter()
            .any(|&(name, _)| name == category);
        assert_eq!(svg.contains(tabler_notice), !illustrated, "{name}");
        let group = doc
            .descendants()
            .find(|node| node.attribute("id") == Some("still"))
            .unwrap();
        assert!(group.children().any(|child| child.is_element()), "{name}");
        assert!(geometries.insert(svg[group.range()].to_owned()), "{name}");
        if category == "동물" {
            animals.insert(name);
        }
        if illustrated {
            illustration_count += 1;
            assert!(row.contains("\t반복\t"), "{name}");
            assert_eq!(doc.root_element().attribute("color"), Some("#AB1234"));
            assert!(svg.contains("726ms ease-in-out infinite"), "{name}");
            assert!(
                svg.contains("#still:target .part{animation:none}"),
                "{name}"
            );
            let (mut moving, mut stationary) = (false, false);
            for shape in group
                .descendants()
                .filter(|node| node.is_element() && !node.has_tag_name("g"))
            {
                if shape
                    .ancestors()
                    .any(|n| n.attribute("class") == Some("part"))
                {
                    moving = true;
                } else {
                    stationary = true;
                }
            }
            assert!(
                moving && stationary,
                "{name} must have static and moving artwork"
            );
        }
    }
    assert_eq!(geometries.len() - illustration_count, 194);
    assert_eq!(
        animals,
        HashSet::from([
            "cat",
            "dog",
            "rabbit",
            "fox",
            "panda",
            "hedgehog",
            "owl",
            "hummingbird",
            "butterfly",
            "whale",
            "turtle",
            "octopus"
        ])
    );
}

#[test]
fn list_filters_by_name_and_category_together() {
    let list = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
            .arg("list")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    };
    assert!(
        list(&["--query", "SEARCH"])
            .lines()
            .any(|row| row.starts_with("search\t"))
    );
    let result = list(&["--category", "상태", "--query", "동기화"]);
    assert_eq!(result.lines().count(), 2);
    assert!(result.lines().nth(1).unwrap().starts_with("sync\t"));
    for &(category, count) in ILLUSTRATED_CATEGORIES {
        assert_eq!(
            list(&["--category", category]).lines().skip(1).count(),
            count
        );
    }
    assert_eq!(list(&["--category", "없는 분류"]).lines().count(), 1);
    let wide = list(&["--wide", "--category", "모션그래픽"]);
    let ids: HashSet<_> = wide
        .lines()
        .skip(1)
        .map(|line| line.split('\t').next().unwrap())
        .collect();
    assert_eq!(
        ids,
        HashSet::from([
            "aurora-ribbons",
            "tidal-contours",
            "meteor-shower",
            "folding-mosaic",
            "orbital-transit",
            "signal-weave"
        ])
    );
    assert_eq!(
        list(&["--wide", "--query", "prism-split"]).lines().count(),
        1
    );
}

#[test]
fn widescreen_export_uses_the_drawing_viewbox_at_hd_and_4k() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("scene.svg");
    for (size, width, height, detail, view_box) in [
        ("1920x1080", "1920", "1080", "auto", "0 0 24 13.5"),
        ("3840x2160", "3840", "2160", "detailed", "0 0 24 13.5"),
        ("512", "512", "512", "detailed", "0 0 24 13.5"),
        ("24", "24", "24", "auto", "0 0 24 24"),
        ("1920x1080", "1920", "1080", "compact", "0 0 24 24"),
    ] {
        assert!(
            Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
                .args([
                    "generate",
                    "aurora-ribbons",
                    "--size",
                    size,
                    "--detail",
                    detail,
                    "--out",
                ])
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        let svg = fs::read_to_string(&path).unwrap();
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let root = doc.root_element();
        assert_eq!(root.attribute("width"), Some(width));
        assert_eq!(root.attribute("height"), Some(height));
        assert_eq!(root.attribute("viewBox"), Some(view_box));
    }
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
