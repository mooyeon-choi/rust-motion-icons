mod air_water;
mod land;

use super::{Artwork, Preset};

pub(super) struct Animal {
    name: &'static str,
    label: &'static str,
    meaning: &'static str,
    color: &'static str,
    duration_ms: u32,
    origin: &'static str,
    frames: &'static str,
    geometry: &'static str,
}

impl Animal {
    pub(super) fn render(&self, color: &str, ms: u32) -> String {
        let Self {
            origin,
            frames,
            geometry,
            ..
        } = self;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="{color}" color="{color}" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round">
<style>@media (prefers-reduced-motion:no-preference){{.part{{transform-box:view-box;transform-origin:{origin};animation:gesture {ms}ms ease-in-out infinite}}@keyframes gesture{{{frames}}}}}#still:target .part{{animation:none}}</style>
<g id="still">{geometry}</g>
</svg>
"#
        )
    }
}

pub(super) fn presets() -> impl Iterator<Item = Preset> {
    land::ICONS
        .iter()
        .chain(air_water::ICONS)
        .map(|animal| Preset {
            name: animal.name,
            label: animal.label,
            meaning: animal.meaning,
            category: "동물",
            color: animal.color,
            duration_ms: animal.duration_ms,
            artwork: Artwork::Animal(animal),
        })
}
