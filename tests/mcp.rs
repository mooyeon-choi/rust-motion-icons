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
    let init = client.request(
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
    client.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));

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
            "generate_icon",
            "list_presets"
        ]
    );

    let presets = client.call("list_presets", json!({}));
    assert_eq!(
        presets["result"]["structuredContent"]["presets"]
            .as_array()
            .unwrap()
            .len(),
        308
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
    let no_token = client.call("animate_figma_node", json!({"url":url,"motion":"spin"}));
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
