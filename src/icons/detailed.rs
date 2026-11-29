mod instruments;
mod nature;
mod places;
mod wide_nature;
mod wide_studio;

use super::Drawing;

pub(super) fn drawing(name: &str) -> Option<Drawing> {
    use Drawing::{Square, Wide};

    Some(match name {
        "prism-split" => Square(instruments::PRISM),
        "hourglass-turn" => Square(instruments::HOURGLASS),
        "acoustic-guitar" => Square(instruments::GUITAR),
        "sunflower" => Square(nature::SUNFLOWER),
        "cat" => Square(nature::CAT),
        "whale" => Square(nature::WHALE),
        "ringed-planet" => Square(nature::PLANET),
        "rain-cloud" => Square(nature::CLOUD),
        "lighthouse" => Square(places::LIGHTHOUSE),
        "windmill" => Square(places::WINDMILL),
        "hot-air-balloon" => Square(places::BALLOON),
        "campfire" => Square(places::CAMPFIRE),
        "aurora-ribbons" => Wide(wide_nature::AURORA),
        "tidal-contours" => Wide(wide_nature::TIDES),
        "meteor-shower" => Wide(wide_nature::METEORS),
        "folding-mosaic" => Wide(wide_studio::MOSAIC),
        "orbital-transit" => Wide(wide_studio::ORBIT),
        "signal-weave" => Wide(wide_studio::SIGNAL),
        _ => return None,
    })
}
