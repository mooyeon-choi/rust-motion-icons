mod air_water;
mod buildings;
mod camping;
mod cooking;
mod everyday;
mod instruments;
mod land;
mod plants;
mod school_supplies;
mod space;
mod sports;
mod transport;
mod weather;

use super::{Artwork, Preset};

pub(super) struct Illustration {
    name: &'static str,
    label: &'static str,
    meaning: &'static str,
    color: &'static str,
    duration_ms: u32,
    origin: &'static str,
    frames: &'static str,
    geometry: &'static str,
}

impl Illustration {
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
    [
        ("동물", land::ICONS),
        ("동물", air_water::ICONS),
        ("식물", plants::ICONS),
        ("날씨", weather::ICONS),
        ("생활용품", everyday::ICONS),
        ("건물", buildings::ICONS),
        ("학용품", school_supplies::ICONS),
        ("교통수단", transport::ICONS),
        ("요리", cooking::ICONS),
        ("스포츠", sports::ICONS),
        ("악기", instruments::ICONS),
        ("캠핑", camping::ICONS),
        ("우주·천문", space::ICONS),
    ]
    .into_iter()
    .flat_map(|(category, icons)| {
        icons.iter().map(move |icon| Preset {
            name: icon.name,
            label: icon.label,
            meaning: icon.meaning,
            category,
            color: icon.color,
            duration_ms: icon.duration_ms,
            artwork: Artwork::Illustration(icon),
        })
    })
}
