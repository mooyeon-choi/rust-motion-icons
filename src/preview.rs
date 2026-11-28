use std::fmt::Write;

use base64::{Engine, engine::general_purpose::STANDARD};

use crate::icons::Preset;

const SIZES: [u8; 3] = [16, 24, 32];

pub(crate) fn render() -> String {
    let mut cards = String::new();
    for preset in Preset::all() {
        let name = preset.name();
        let meaning = preset.meaning();
        let playback = preset.playback();
        let duration = preset.duration_ms();
        let svg = STANDARD.encode(preset.render(None, None));
        let url = format!("data:image/svg+xml;base64,{svg}");
        writeln!(
            cards,
            r#"<article data-preset="{name}" aria-labelledby="{name}">
<h2 id="{name}" lang="en">{name}</h2>
<p class="details"><span>{meaning}</span><span>{playback} · {duration} ms</span></p>
<table aria-labelledby="{name}">
<thead><tr><th scope="col">상태</th>"#
        )
        .unwrap();
        for size in SIZES {
            write!(cards, r#"<th scope="col">{size} px</th>"#).unwrap();
        }
        cards.push_str("</tr></thead>\n<tbody>\n");
        for (mode, row_label) in [("animated", "재생"), ("still", "정지")] {
            write!(
                cards,
                r#"<tr data-mode="{mode}"><th scope="row">{row_label}</th>"#
            )
            .unwrap();
            for size in SIZES {
                if mode == "animated" {
                    write!(
                        cards,
                        r#"<td><picture><source media="(prefers-reduced-motion: reduce)" srcset="{url}#still"><img src="{url}" width="{size}" height="{size}" alt=""></picture></td>"#
                    )
                    .unwrap();
                } else {
                    write!(
                        cards,
                        r#"<td><img src="{url}#still" width="{size}" height="{size}" alt=""></td>"#
                    )
                    .unwrap();
                }
            }
            cards.push_str("</tr>\n");
        }
        cards.push_str("</tbody></table>\n</article>\n");
    }
    include_str!("preview.html").replace("<!-- presets -->", &cards)
}
