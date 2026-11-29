mod instruments;
mod nature;
mod places;

pub(super) fn geometry(name: &str) -> Option<&'static str> {
    Some(match name {
        "prism-split" => instruments::PRISM,
        "hourglass-turn" => instruments::HOURGLASS,
        "acoustic-guitar" => instruments::GUITAR,
        "sunflower" => nature::SUNFLOWER,
        "cat" => nature::CAT,
        "whale" => nature::WHALE,
        "ringed-planet" => nature::PLANET,
        "rain-cloud" => nature::CLOUD,
        "lighthouse" => places::LIGHTHOUSE,
        "windmill" => places::WINDMILL,
        "hot-air-balloon" => places::BALLOON,
        "campfire" => places::CAMPFIRE,
        _ => return None,
    })
}
