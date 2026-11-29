use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};

struct Client {
    server: Child,
    input: Option<ChildStdin>,
    output: Receiver<String>,
    next_id: u64,
}

impl Client {
    fn connect() -> Self {
        let mut server = Command::new(env!("CARGO_BIN_EXE_rust-motion-icons"))
            .arg("mcp")
            .env_remove("FIGMA_ACCESS_TOKEN")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = server.stdin.take();
        let stdout = server.stdout.take().unwrap();
        let (send, output) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if send.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        Self {
            server,
            input,
            output,
            next_id: 1,
        }
    }

    fn initialize(&mut self) {
        let init = self.request(
            "initialize",
            json!({
                "protocolVersion": "2025-11-25", "capabilities": {},
                "clientInfo": {"name": "integration-test", "version": "1.0"}
            }),
        );
        assert_eq!(init["result"]["protocolVersion"], "2025-11-25");
        assert_eq!(init["result"]["serverInfo"]["name"], env!("CARGO_PKG_NAME"));
        assert_eq!(
            init["result"]["serverInfo"]["version"],
            env!("CARGO_PKG_VERSION")
        );
        self.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
    }

    fn send(&mut self, message: Value) {
        writeln!(self.input.as_mut().unwrap(), "{message}").unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let line = self.output.recv_timeout(Duration::from_secs(10)).unwrap();
        let response: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(response["id"], id, "{response}");
        response
    }

    fn call(&mut self, name: &str, arguments: Value) -> Value {
        self.request(
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        )
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

#[test]
fn stdio_client_discovers_and_generates_animated_svg() {
    let mut client = Client::connect();
    client.initialize();

    let listed = client.request("tools/list", json!({}));
    let mut names: Vec<_> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "animate_figma_node",
            "animate_svg",
            "edit_icon_motion",
            "generate_icon",
            "get_icon_motion",
            "list_presets"
        ]
    );

    let presets = client.call("list_presets", json!({}));
    assert_eq!(
        presets["result"]["structuredContent"]["presets"]
            .as_array()
            .unwrap()
            .len(),
        334
    );
    let no_arguments = client.request("tools/call", json!({"name": "list_presets"}));
    assert_eq!(
        no_arguments["result"]["structuredContent"],
        presets["result"]["structuredContent"]
    );
    let filtered = client.call("list_presets", json!({"query":"동기화","category":"상태"}));
    let matches = filtered["result"]["structuredContent"]["presets"]
        .as_array()
        .unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0]["name"], "sync");
    assert_eq!(matches[0]["category"], "상태");
    let animal = client.call("list_presets", json!({"category":"동물","query":"고양이"}));
    let animals = animal["result"]["structuredContent"]["presets"]
        .as_array()
        .unwrap();
    assert_eq!(animals.len(), 1);
    assert_eq!(animals[0]["name"], "cat");
    assert_eq!(animals[0]["playback"], "반복");
    let cat = client.call(
        "generate_icon",
        json!({"preset":"cat","duration_ms":1240,"color":"#cc8811"}),
    );
    let svg = cat["result"]["content"][0]["text"].as_str().unwrap();
    assert!(svg.contains("#CC8811") && svg.contains("1240ms ease-in-out infinite"));
    for (category, name) in [
        ("식물", "sprout"),
        ("날씨", "rain-cloud"),
        ("생활용품", "toaster"),
        ("건물", "lighthouse"),
        ("학용품", "drawing-compass"),
        ("교통수단", "cable-car"),
        ("요리", "simmering-pot"),
        ("스포츠", "bowling"),
        ("악기", "accordion"),
        ("캠핑", "hammock"),
        ("우주·천문", "lunar-rover"),
        ("모션그래픽", "squash-bounce"),
    ] {
        let result = client.call("list_presets", json!({"category":category,"query":name}));
        let matches = result["result"]["structuredContent"]["presets"]
            .as_array()
            .unwrap();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0]["name"], name);
        let result = client.call("generate_icon", json!({"preset":name}));
        let svg = result["result"]["content"][0]["text"].as_str().unwrap();
        assert_eq!(
            svg,
            std::fs::read_to_string(format!("references/{name}.svg")).unwrap()
        );
    }
    let extra = client.call(
        "generate_icon",
        json!({"preset":"search","duration_ms":725,"color":"#abcdef"}),
    );
    let svg = extra["result"]["content"][0]["text"].as_str().unwrap();
    assert!(svg.contains("#ABCDEF") && svg.contains("725ms"), "{extra}");
    assert!(svg.contains(include_str!("../licenses/tabler-icons.txt").trim()));
    let icon = client.call("generate_icon", json!({"preset":"check"}));
    assert_eq!(
        icon["result"]["content"][0]["text"],
        include_str!("../examples/leptos-save/public/icons/check.svg")
    );
    let prism = client.call(
        "edit_icon_motion",
        json!({"preset":"prism-split", "duration_ms":800}),
    );
    assert_eq!(
        prism["result"]["content"][0]["text"],
        include_str!("../examples/leptos-save/public/icons/prism-split-800ms.svg")
    );
    let styled = client.call(
        "generate_icon",
        json!({"preset":"loader", "color":"#abcd12", "duration_ms":1200}),
    );
    let svg = styled["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        svg.contains("#ABCD12") && svg.contains("1200ms"),
        "{styled}"
    );
    let artwork = include_str!("fixtures/figma-icon.svg").trim();
    let custom = client.call(
        "animate_svg",
        json!({"svg":artwork, "motion":"spin", "duration_ms":725}),
    );
    let svg = custom["result"]["content"][0]["text"].as_str().unwrap();
    let doc = roxmltree::Document::parse(svg).unwrap();
    let image = doc
        .descendants()
        .find(|node| node.has_tag_name("image"))
        .unwrap();
    let expected = format!("data:image/svg+xml;base64,{}", STANDARD.encode(artwork));
    assert_eq!(image.attribute("href"), Some(expected.as_str()));
    assert!(
        svg.contains("prefers-reduced-motion") && svg.contains("725ms"),
        "{custom}"
    );

    let imported_edit = client.call(
        "animate_svg",
        json!({
            "svg": artwork, "motion": "pulse", "duration_ms": 630, "direction": "reverse",
            "playback": "once", "easing": "linear",
            "keyframes": [{"at": 0, "transform": "translateX(-2px)"}, {"at": 100, "opacity": 0.4}],
        }),
    );
    let edited_svg = imported_edit["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    let edited = roxmltree::Document::parse(edited_svg).unwrap();
    let css = edited
        .descendants()
        .find(|node| node.has_tag_name("style"))
        .unwrap()
        .text()
        .unwrap();
    for property in [
        "630ms",
        "reverse",
        "linear",
        "translateX(-2px)",
        "opacity:0.4",
    ] {
        assert!(css.contains(property), "{css}");
    }
    let image = edited
        .descendants()
        .find(|node| node.has_tag_name("image"))
        .unwrap();
    assert_eq!(image.attribute("href"), Some(expected.as_str()));

    let url = "https://www.figma.com/design/AbCdEfGhIjKlMnOpQrStUv/Icons?node-id=1-2";
    let range_error = client.call(
        "animate_figma_node",
        json!({"url":url,"motion":"spin","duration_ms":1}),
    );
    assert_eq!(range_error["result"]["isError"], true, "{range_error}");
    assert!(!range_error.to_string().contains("FIGMA_ACCESS_TOKEN"));
    let motion_error = client.call("animate_figma_node", json!({"url":url,"motion":"unknown"}));
    assert_eq!(motion_error["result"]["isError"], true, "{motion_error}");
    assert!(
        motion_error["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("spin")
    );
    let invalid_edit = client.call(
        "animate_figma_node",
        json!({
            "url":url, "motion":"spin", "keyframes":[{"at":101,"opacity":1}]
        }),
    );
    assert_eq!(invalid_edit["result"]["isError"], true, "{invalid_edit}");
    let message = invalid_edit["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    assert!(
        !message.is_empty() && !message.contains("FIGMA_ACCESS_TOKEN"),
        "{message}"
    );
    let bad_size = client.call(
        "animate_figma_node",
        json!({"url":url, "motion":"spin", "size":"0x96"}),
    );
    let message = bad_size["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        message.contains("size") && !message.contains("FIGMA_ACCESS_TOKEN"),
        "{bad_size}"
    );
    let no_token = client.call(
        "animate_figma_node",
        json!({"url":url,"motion":"spin","size":"320x96"}),
    );
    assert_eq!(no_token["result"]["isError"], true, "{no_token}");
    assert!(
        no_token["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("FIGMA_ACCESS_TOKEN")
    );

    drop(client.input.take());
    assert!(matches!(
        client.output.recv_timeout(Duration::from_secs(10)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
    assert!(client.server.wait().unwrap().success());
}

#[test]
fn export_canvas_changes_only_the_intrinsic_size_over_stdio() {
    let mut client = Client::connect();
    client.initialize();
    for (name, arguments, size, expected_width, expected_height) in [
        (
            "generate_icon",
            json!({"preset":"loader"}),
            "1024",
            "1024",
            "1024",
        ),
        (
            "edit_icon_motion",
            json!({"preset":"prism-split", "duration_ms":800, "detail":"compact"}),
            "320x96",
            "320",
            "96",
        ),
        (
            "animate_svg",
            json!({"svg":include_str!("fixtures/figma-icon.svg"), "motion":"pulse", "duration_ms":800}),
            "512",
            "512",
            "512",
        ),
    ] {
        let native = client.call(name, arguments.clone());
        let mut sized_arguments = arguments;
        sized_arguments["size"] = json!(size);
        let resized = client.call(name, sized_arguments);
        let svg = resized["result"]["content"][0]["text"].as_str().unwrap();
        let document = roxmltree::Document::parse(svg).unwrap();
        let root = document.root_element();
        assert_eq!(root.attribute("width"), Some(expected_width));
        assert_eq!(root.attribute("height"), Some(expected_height));
        let original = native["result"]["content"][0]["text"].as_str().unwrap();
        let native_doc = roxmltree::Document::parse(original).unwrap();
        assert_eq!(
            root.attribute("viewBox"),
            native_doc.root_element().attribute("viewBox")
        );
        assert_eq!(
            svg.split_once('>').unwrap().1,
            original.split_once('>').unwrap().1
        );
    }
}

fn artwork(svg: &str) -> Vec<&str> {
    let document = roxmltree::Document::parse(svg).unwrap();
    document
        .root_element()
        .children()
        .filter(|node| node.is_element() && !node.has_tag_name("style"))
        .map(|node| &svg[node.range()])
        .collect()
}

#[test]
fn detailed_artwork_is_discoverable_editable_and_round_trips_over_stdio() {
    let mut client = Client::connect();
    client.initialize();
    let detailed = client.call("list_presets", json!({"detail":"detailed"}));
    let presets = detailed["result"]["structuredContent"]["presets"]
        .as_array()
        .unwrap();
    assert_eq!(presets.len(), 18);
    let wide = client.call("list_presets", json!({"wide":true,"category":"모션그래픽"}));
    let wide_presets = wide["result"]["structuredContent"]["presets"]
        .as_array()
        .unwrap();
    assert_eq!(wide_presets.len(), 6);
    assert!(wide_presets.iter().all(|preset| preset["wide"] == true));
    for preset in presets {
        assert_eq!(preset["available_details"], json!(["compact", "detailed"]));
        let name = preset["name"].as_str().unwrap();
        let is_wide = wide_presets.contains(preset);
        assert_eq!(preset["wide"], is_wide);
        let (size, width, height, view_box) = if is_wide {
            ("3840x2160", "3840", "2160", "0 0 24 13.5")
        } else {
            ("512", "512", "512", "0 0 24 24")
        };
        let native = client.call("generate_icon", json!({"preset":name, "size":size}));
        let large = native["result"]["content"][0]["text"].as_str().unwrap();
        let native_doc = roxmltree::Document::parse(large).unwrap();
        assert_eq!(
            native_doc.root_element().attribute("viewBox"),
            Some(view_box)
        );
        let compact = std::fs::read_to_string(format!("references/{name}.svg")).unwrap();
        assert_ne!(artwork(large), artwork(&compact), "{name}");
        let inspected = client.call(
            "get_icon_motion",
            json!({"preset":name, "detail":"detailed", "size":size}),
        );
        let mut recipe = inspected["result"]["structuredContent"].clone();
        assert_eq!(recipe["detail"], "detailed");
        assert_eq!(recipe["size"], size);
        recipe["duration_ms"] = json!(800);
        let result = client.call("edit_icon_motion", recipe.clone());
        let svg = result["result"]["content"][0]["text"].as_str().unwrap();
        assert_eq!(artwork(svg), artwork(large), "{name}");
        assert!(svg.contains("800ms"));
        let doc = roxmltree::Document::parse(svg).unwrap();
        assert_eq!(doc.root_element().attribute("width"), Some(width));
        assert_eq!(doc.root_element().attribute("height"), Some(height));
        assert_eq!(doc.root_element().attribute("viewBox"), Some(view_box));
        assert!(
            doc.descendants()
                .any(|node| node.attribute("class") == Some("part")),
            "{name}"
        );
        if name == "prism-split" {
            let example = std::fs::read_to_string(
                "examples/leptos-save/public/icons/prism-split-detailed-800ms.svg",
            )
            .unwrap();
            assert_eq!(svg, example);
            recipe["playback"] = json!("once");
            recipe["direction"] = json!("reverse");
            recipe["keyframes"] = json!([{"at":0,"opacity":0.25},{"at":100,"opacity":1}]);
            let tuned = client.call("edit_icon_motion", recipe);
            let tuned_svg = tuned["result"]["content"][0]["text"].as_str().unwrap();
            assert_eq!(artwork(tuned_svg), artwork(large));
            assert!(
                tuned_svg.contains("1 reverse forwards") && tuned_svg.contains("0%{opacity:0.25;")
            );
        }
    }
    for tool in ["generate_icon", "get_icon_motion", "edit_icon_motion"] {
        let error = client.call(tool, json!({"preset":"check", "detail":"detailed"}));
        assert_eq!(error["result"]["isError"], true, "{tool}");
        assert!(
            error["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("check has no detailed artwork")
        );
    }
}

#[test]
fn every_motion_recipe_can_be_edited_and_reused_over_stdio() {
    let mut client = Client::connect();
    client.initialize();
    let listed = client.call("list_presets", json!({}));
    let presets = listed["result"]["structuredContent"]["presets"]
        .as_array()
        .unwrap();
    assert_eq!(presets.len(), 334);
    for preset in presets {
        let name = preset["name"].as_str().unwrap();
        let inspected = client.call("get_icon_motion", json!({"preset": name}));
        let recipe = &inspected["result"]["structuredContent"];
        assert_eq!(recipe["preset"], name, "{inspected}");
        assert_eq!(recipe["duration_ms"], preset["duration_ms"], "{name}");
        assert_eq!(recipe["direction"], "normal", "{name}");
        let frames = recipe["keyframes"].as_array().unwrap();
        assert!(!frames.is_empty(), "{name}");
        assert!(
            frames
                .windows(2)
                .all(|pair| pair[0]["at"].as_f64().unwrap() < pair[1]["at"].as_f64().unwrap()),
            "{name}"
        );
        let edited = client.call("edit_icon_motion", recipe.clone());
        assert_ne!(edited["result"]["isError"], true, "{name}: {edited}");
        let svg = edited["result"]["content"][0]["text"].as_str().unwrap();
        let original = std::fs::read_to_string(format!("references/{name}.svg")).unwrap();
        assert_eq!(
            artwork(svg),
            artwork(&original),
            "{name} drawing or license changed"
        );
    }

    let preset = json!({"preset":"cat"});
    let inspection = client.call("get_icon_motion", preset.clone());
    let original = &inspection["result"]["structuredContent"];
    let mut changed = original.clone();
    changed["direction"] = json!("reverse");
    let from_recipe = client.call("edit_icon_motion", changed);
    let partial = client.call(
        "edit_icon_motion",
        json!({"preset":"cat","direction":"reverse"}),
    );
    assert_ne!(partial["result"]["isError"], true, "{partial}");
    assert_eq!(
        from_recipe["result"]["content"],
        partial["result"]["content"]
    );
    let later = client.call("get_icon_motion", preset);
    assert_eq!(&later["result"]["structuredContent"], original);
}

#[test]
fn invalid_edits_return_an_explanation_and_leave_the_preset_usable() {
    let mut client = Client::connect();
    client.initialize();
    for invalid in [
        json!({"duration_ms": 9}),
        json!({"easing": "instant"}),
        json!({"direction": "sideways"}),
        json!({"colour": "#abcdef"}),
        json!({"origin": [12]}),
        json!({"keyframes": []}),
        json!({"keyframes": [{"at":60,"opacity":0.3},{"at":10,"opacity":1}]}),
        json!({"keyframes": [{"at":25,"opacity":1.2}]}),
        json!({"keyframes": [{"at":50,"transform":"blur(2px)"}]}),
    ] {
        let mut args = invalid;
        args["preset"] = json!("cat");
        let reply = client.call("edit_icon_motion", args.clone());
        let message = if reply["result"]["isError"] == true {
            &reply["result"]["content"][0]["text"]
        } else {
            &reply["error"]["message"]
        };
        assert!(
            message.as_str().is_some_and(|msg| !msg.is_empty()),
            "{args}: {reply}"
        );
    }
    let valid = client.call(
        "edit_icon_motion",
        json!({"preset":"cat", "color":"#12ab34", "duration_ms":525}),
    );
    let svg = valid["result"]["content"][0]["text"].as_str().unwrap();
    assert!(svg.contains("#12AB34") && svg.contains("525ms"), "{valid}");
}
