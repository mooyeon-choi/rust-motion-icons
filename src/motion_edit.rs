use std::fmt::Write;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Easing {
    Linear,
    Ease,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl Easing {
    pub(crate) fn css(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Ease => "ease",
            Self::EaseIn => "ease-in",
            Self::EaseOut => "ease-out",
            Self::EaseInOut => "ease-in-out",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Playback {
    Once,
    Loop,
}

impl Playback {
    pub(crate) fn css(self) -> &'static str {
        match self {
            Self::Once => "1",
            Self::Loop => "infinite",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Direction {
    Normal,
    Reverse,
    Alternate,
    AlternateReverse,
}

impl Direction {
    fn css(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Reverse => "reverse",
            Self::Alternate => "alternate",
            Self::AlternateReverse => "alternate-reverse",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Keyframe {
    /// Position in the cycle as a percentage. Frames must be in increasing order.
    #[schemars(range(min = 0, max = 100))]
    pub(crate) at: f64,
    /// Ordered translate, rotate, scale or skew transforms, or "none".
    /// Up to eight functions. Translation accepts ±96px or ±400%, angles ±3600deg,
    /// scale factors ±16. A zero may omit its unit.
    #[schemars(length(max = 256))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) transform: Option<String>,
    #[schemars(range(min = 0, max = 1))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) opacity: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MotionEdit {
    /// Duration of one cycle in milliseconds.
    #[schemars(range(min = 100, max = 10000))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) duration_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) easing: Option<Easing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) playback: Option<Playback>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) direction: Option<Direction>,
    /// Pivot [x,y] in normalized 0..24 canvas coordinates. [12,12] is the center.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) origin: Option<[f64; 2]>,
    /// Replacement keyframes. Omit this field to keep the original motion.
    #[schemars(length(min = 1, max = 32))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) keyframes: Option<Vec<Keyframe>>,
}

pub(crate) fn validate_duration(ms: Option<u32>) -> Result<(), String> {
    if ms.is_some_and(|ms| !(100..=10_000).contains(&ms)) {
        Err("duration_ms must be between 100 and 10000".into())
    } else {
        Ok(())
    }
}

impl MotionEdit {
    pub(crate) fn from_native(
        duration_ms: u32,
        easing: Easing,
        playback: Playback,
        origin: &str,
        frames: &str,
    ) -> Self {
        let coordinate = |value: &str| {
            value
                .trim_end_matches("px")
                .parse()
                .expect("numeric native origin")
        };
        let (x, y) = origin
            .split_once(' ')
            .expect("two native origin coordinates");
        let mut keyframes = Vec::new();
        // The preset registry groups identical declarations, e.g. "0%,100%{...}".
        for rule in frames.split_terminator('}') {
            let (selectors, declarations) = rule.split_once('{').expect("native keyframe");
            let mut transform = None;
            let mut opacity = None;
            for declaration in declarations.split_terminator(';') {
                match declaration.split_once(':') {
                    Some(("transform", value)) => transform = Some(value.to_owned()),
                    Some(("opacity", value)) => {
                        opacity = Some(value.parse().expect("native opacity"))
                    }
                    _ => panic!("Unknown native keyframe declaration {declaration}"),
                }
            }
            for selector in selectors.split(',') {
                let at = match selector {
                    "from" => 0.0,
                    "to" => 100.0,
                    percent => percent
                        .strip_suffix('%')
                        .expect("native percentage")
                        .parse()
                        .expect("numeric native keyframe"),
                };
                keyframes.push(Keyframe {
                    at,
                    transform: transform.clone(),
                    opacity,
                });
            }
        }
        keyframes.sort_by(|a, b| a.at.total_cmp(&b.at));
        Self {
            duration_ms: Some(duration_ms),
            easing: Some(easing),
            playback: Some(playback),
            direction: Some(Direction::Normal),
            origin: Some([coordinate(x), coordinate(y)]),
            keyframes: Some(keyframes),
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        validate_duration(self.duration_ms)?;
        if self
            .origin
            .is_some_and(|xy| xy.iter().any(|n| !(0.0..=24.0).contains(n)))
        {
            return Err("origin must contain two coordinates between 0 and 24".into());
        }
        let Some(frames) = &self.keyframes else {
            return Ok(());
        };
        if !(1..=32).contains(&frames.len()) {
            return Err("keyframes must contain 1 to 32 frames".into());
        }
        for (i, frame) in frames.iter().enumerate() {
            if !(0.0..=100.0).contains(&frame.at) || (i > 0 && frame.at <= frames[i - 1].at) {
                return Err(format!(
                    "keyframes[{i}].at must be between 0 and 100 and strictly increase"
                ));
            }
            if frame.opacity.is_none() && frame.transform.is_none() {
                return Err(format!("keyframes[{i}] requires a transform or opacity"));
            }
            if frame.opacity.is_some_and(|n| !(0.0..=1.0).contains(&n)) {
                return Err(format!("keyframes[{i}].opacity must be between 0 and 1"));
            }
            if frame
                .transform
                .as_ref()
                .is_some_and(|s| !valid_transform(s))
            {
                return Err(format!(
                    "keyframes[{i}].transform must be 'none' or up to 8 translate, scale, rotate, skewX or skewY functions with numeric arguments (px, %, deg, or unitless scale)"
                ));
            }
        }
        Ok(())
    }

    /// Apply all edits only after they pass validation.
    pub(crate) fn override_with(&mut self, changes: Self) -> Result<(), String> {
        changes.validate()?;
        self.duration_ms = changes.duration_ms.or(self.duration_ms);
        self.easing = changes.easing.or(self.easing);
        self.playback = changes.playback.or(self.playback);
        self.direction = changes.direction.or(self.direction);
        self.origin = changes.origin.or(self.origin);
        if let Some(keyframes) = changes.keyframes {
            self.keyframes = Some(keyframes);
        }
        Ok(())
    }

    /// Render a complete recipe from the registry and its validated overrides.
    pub(crate) fn css(&self, selector: &str, still_selector: &str) -> String {
        let [x, y] = self
            .origin
            .expect("resolved origin")
            .map(|n| n / 24.0 * 100.0);
        let ms = self.duration_ms.expect("resolved duration");
        let timing = self.easing.expect("resolved easing").css();
        let count = self.playback.expect("resolved playback").css();
        let direction = self.direction.expect("resolved direction").css();
        let mut css = format!(
            "@media (prefers-reduced-motion:no-preference){{{selector}{{transform-box:view-box;transform-origin:{x}% {y}%;animation:motion {ms}ms {timing} {count} {direction} forwards}}@keyframes motion{{"
        );
        for frame in self.keyframes.as_ref().expect("resolved keyframes") {
            write!(css, "{}%{{", frame.at).unwrap();
            if let Some(value) = &frame.transform {
                write!(css, "transform:{value};").unwrap();
            }
            if let Some(value) = frame.opacity {
                write!(css, "opacity:{value};").unwrap();
            }
            css.push('}');
        }
        write!(css, "}}}}{still_selector}{{animation:none}}").unwrap();
        css
    }
}

fn valid_transform(input: &str) -> bool {
    if input.len() > 256
        || !input
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b" -+.%(),\t\n\r".contains(&c))
    {
        return false;
    }
    let mut rest = input.trim();
    if rest == "none" {
        return true;
    }
    let mut count = 0;
    while !rest.is_empty() {
        count += 1;
        let Some((name, remaining)) = rest.split_once('(') else {
            return false;
        };
        let Some((arguments, next)) = remaining.split_once(')') else {
            return false;
        };
        let (first, second) = arguments
            .split_once(',')
            .map_or((arguments, None), |(a, b)| (a, Some(b)));
        let (unit, maximum, has_second) = match name {
            "translate" | "translateX" | "translateY" => ("px", 96.0, name == "translate"),
            "scale" | "scaleX" | "scaleY" => ("", 16.0, name == "scale"),
            "rotate" | "skewX" | "skewY" => ("deg", 3600.0, false),
            _ => return false,
        };
        let valid = |arg: &str| valid_argument(arg.trim(), unit, maximum);
        if count > 8 || !valid(first) || second.is_some_and(|v| !has_second || !valid(v)) {
            return false;
        }
        rest = next.trim_start();
    }
    count > 0
}

fn valid_argument(arg: &str, unit: &str, maximum: f64) -> bool {
    let (number, maximum) = if unit == "px" && arg.ends_with('%') {
        (&arg[..arg.len() - 1], 400.0)
    } else if let Some(number) = arg.strip_suffix(unit) {
        (number, maximum)
    } else {
        // CSS lengths and angles accept unitless zero.
        (arg, 0.0)
    };
    let digits = number.strip_prefix(['+', '-']).unwrap_or(number);
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && fraction.is_empty()
        || digits.ends_with('.')
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return false;
    }
    number.parse::<f64>().is_ok_and(|x| x.abs() <= maximum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn expands_native_stops_and_preserves_partial_frames() {
        let mut motion = MotionEdit::from_native(
            1900,
            Easing::EaseInOut,
            Playback::Loop,
            "11px 5px",
            "0%,100%{transform:scale(.8) skewY(0deg)}45%{opacity:.2}",
        );
        let native = motion.clone();
        let frames = motion.keyframes.as_ref().unwrap();
        assert_eq!(
            frames.iter().map(|f| f.at).collect::<Vec<_>>(),
            [0.0, 45.0, 100.0]
        );
        assert_eq!(
            (frames[1].opacity, frames[1].transform.as_ref()),
            (Some(0.2), None)
        );
        motion.validate().unwrap();
        let invalid = serde_json::from_value(json!({"duration_ms":700,"keyframes":[]})).unwrap();
        assert!(motion.override_with(invalid).is_err());
        assert_eq!(motion, native);
        motion
            .override_with(serde_json::from_value(json!({"duration_ms":700})).unwrap())
            .unwrap();
        assert_eq!(motion.keyframes, native.keyframes);
        assert!(
            motion
                .css(".part", "#still:target .part")
                .contains("700ms ease-in-out infinite normal")
        );
    }

    #[test]
    fn validates_transform_syntax_units_and_limits() {
        for value in [
            "none",
            "rotate(0)",
            "rotate(-23.5deg) translate(1.25px, -.5%)",
            "scale(-1,.5) skewX(9deg) skewY(0)",
            "translateY(6%) scaleX(.86) scaleY(1)",
        ] {
            assert!(valid_transform(value), "{value}");
        }
        for value in [
            "",
            "rotate()",
            "rotate(1)",
            "rotate(2px)",
            "scale(1.)",
            "scale(1.2.3)",
            "rotate(++1deg)",
            "scale(NaN)",
            "translate(0px, )",
            "rotate(0deg,0deg)",
            "rotate(3601deg)",
            "translateX(401%)",
            "translate(97px)",
            "scale(17)",
            "rotate (2deg)",
            "rotate(calc(1deg))",
            "url(#shape)",
            "scale(1);color:red",
            "none{}",
            "</style>",
            "scale(1)\u{000b}scale(2)",
            &"scale(1)".repeat(9),
        ] {
            assert!(!valid_transform(value), "{value}");
        }
    }
}
