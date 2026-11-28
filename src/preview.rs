use serde::Serialize;

use crate::icons::Preset;

#[derive(Serialize)]
struct Entry {
    name: &'static str,
    label: &'static str,
    meaning: &'static str,
    category: &'static str,
    playback: &'static str,
    duration_ms: u32,
    svg: String,
}

pub(crate) fn render() -> String {
    let entries: Vec<_> = Preset::all()
        .iter()
        .map(|preset| Entry {
            name: preset.name(),
            label: preset.label(),
            meaning: preset.meaning(),
            category: preset.category(),
            playback: preset.playback(),
            duration_ms: preset.duration_ms(),
            svg: preset.render(None, None),
        })
        .collect();
    // Raw-text script elements must not see a literal closing tag from an SVG or label.
    let data = serde_json::to_string(&entries)
        .unwrap()
        .replace('<', "\\u003c");
    include_str!("preview.html").replace("<!-- catalogue -->", &data)
}
