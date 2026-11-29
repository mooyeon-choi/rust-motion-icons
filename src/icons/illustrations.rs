mod air_water;
mod buildings;
mod camping;
mod cooking;
mod everyday;
mod instruments;
mod kinetic_geometry;
mod kinetic_objects;
mod kinetic_optics;
mod kinetic_play;
mod land;
mod plants;
mod school_supplies;
mod space;
mod sports;
mod transport;
mod weather;
mod wide_nature;
mod wide_studio;

use super::{Artwork, Drawing, Preset};

pub(super) struct Illustration {
    name: &'static str,
    label: &'static str,
    meaning: &'static str,
    color: &'static str,
    duration_ms: u32,
    pub(super) origin: &'static str,
    pub(super) frames: &'static str,
    pub(super) geometry: &'static str,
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
        ("모션그래픽", kinetic_play::ICONS),
        ("모션그래픽", kinetic_geometry::ICONS),
        ("모션그래픽", kinetic_objects::ICONS),
        ("모션그래픽", kinetic_optics::ICONS),
        ("모션그래픽", wide_nature::ICONS),
        ("모션그래픽", wide_studio::ICONS),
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
            artwork: Artwork::Illustration {
                definition: icon,
                drawing: Drawing::Square(icon.geometry),
            },
        })
    })
}
