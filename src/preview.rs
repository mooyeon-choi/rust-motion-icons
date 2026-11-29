use std::collections::HashMap;

use serde::Serialize;

use crate::icons::{DETAIL_THRESHOLD, Preset};

#[derive(Serialize)]
struct IconText {
    label: &'static str,
    meaning: &'static str,
}

#[derive(Serialize)]
struct Entry {
    name: &'static str,
    label: &'static str,
    meaning: &'static str,
    en: IconText,
    ja: IconText,
    category: &'static str,
    playback: &'static str,
    duration_ms: u32,
    svg: String,
    wide: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    detailed_svg: Option<String>,
}

pub(crate) fn render() -> String {
    let mut translations = HashMap::new();
    for row in include_str!("preview_translations.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, en_label, en_meaning, ja_label, ja_meaning] = fields.as_slice() else {
            panic!("Expected five preview translation columns in {row:?}");
        };
        assert!(
            fields.iter().all(|field| !field.is_empty()),
            "Empty translation for {name}"
        );
        let en = IconText {
            label: en_label,
            meaning: en_meaning,
        };
        let ja = IconText {
            label: ja_label,
            meaning: ja_meaning,
        };
        assert!(
            translations.insert(*name, (en, ja)).is_none(),
            "Duplicate translation for {name}"
        );
    }
    let entries: Vec<_> = Preset::all()
        .iter()
        .map(|preset| {
            let name = preset.name();
            let (en, ja) = translations
                .remove(name)
                .unwrap_or_else(|| panic!("Missing preview translation for {name}"));
            Entry {
                name,
                label: preset.label(),
                meaning: preset.meaning(),
                en,
                ja,
                category: preset.category(),
                playback: preset.playback(),
                duration_ms: preset.duration_ms(),
                svg: preset.render(None, None, None),
                wide: preset.has_wide_artwork(),
                detailed_svg: preset.detailed().map(|p| p.render(None, None, None)),
            }
        })
        .collect();
    assert!(translations.is_empty(), "Translation for an unknown preset");
    // Raw-text script elements must not see a literal closing tag from an SVG or label.
    let data = serde_json::to_string(&entries)
        .unwrap()
        .replace('<', "\\u003c");
    include_str!("preview.html")
        .replace("/* detail threshold */96", &DETAIL_THRESHOLD.to_string())
        .replace("<!-- catalogue -->", &data)
}
