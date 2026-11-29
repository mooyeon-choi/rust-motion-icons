use std::{num::NonZeroU32, str::FromStr};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Output canvas in pixels. Use "512" for a square or "320x96" for a rectangle.
/// Artwork is centered and scaled proportionally inside the canvas.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
pub(crate) struct CanvasSize {
    pub(crate) width: NonZeroU32,
    pub(crate) height: NonZeroU32,
}

impl FromStr for CanvasSize {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (width, height) = value.split_once('x').unwrap_or((value, value));
        let pixels = |side: &str| {
            side.parse::<NonZeroU32>()
                .ok()
                .filter(|_| side.bytes().all(|c| c.is_ascii_digit()))
                .ok_or("size must use positive whole pixels, e.g. 512 or 320x96 (maximum 4294967295 per side)")
        };
        Ok(Self {
            width: pixels(width)?,
            height: pixels(height)?,
        })
    }
}

impl TryFrom<String> for CanvasSize {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<CanvasSize> for String {
    fn from(size: CanvasSize) -> Self {
        if size.width == size.height {
            size.width.to_string()
        } else {
            format!("{}x{}", size.width, size.height)
        }
    }
}
