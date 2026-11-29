mod detailed;
mod illustrations;

use std::{borrow::Cow, sync::LazyLock};

use crate::{
    canvas_size::CanvasSize,
    motion_edit::{Easing, MotionEdit, Playback},
};
use clap::{ValueEnum, builder::PossibleValue};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, de};

pub(crate) const DETAIL_THRESHOLD: u32 = 96;

#[derive(Clone, Copy, Default, PartialEq, Eq, ValueEnum, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Detail {
    /// Choose detailed artwork when available and both canvas sides are at least 96 px.
    #[default]
    Auto,
    /// Use the original small-icon drawing at any size.
    Compact,
    /// Use the illustrated large-image drawing.
    Detailed,
}

#[derive(Clone, Copy)]
enum Motion {
    Spin,
    Appear,
    Emphasize,
    Rise,
    Fall,
}

struct NativeMotion {
    name: &'static str,
    frames: &'static str,
    origin: &'static str,
    easing: Easing,
    playback: Playback,
}

impl Motion {
    fn definition(self) -> NativeMotion {
        let (name, frames) = match self {
            Self::Spin => ("spin", "to{transform:rotate(360deg)}"),
            Self::Appear => (
                "appear",
                "from{opacity:0;transform:scale(.65)}to{opacity:1;transform:scale(1)}",
            ),
            Self::Emphasize => (
                "emphasize",
                "from{opacity:.55;transform:scale(.8)}45%{transform:scale(1.18)}to{opacity:1;transform:scale(1)}",
            ),
            Self::Rise => (
                "rise",
                "from{transform:translateY(3px)}to{transform:translateY(0)}",
            ),
            Self::Fall => (
                "fall",
                "from{transform:translateY(-3px)}to{transform:translateY(0)}",
            ),
        };
        let (easing, playback) = match self {
            Self::Spin => (Easing::Linear, Playback::Loop),
            _ => (Easing::EaseOut, Playback::Once),
        };
        NativeMotion {
            name,
            frames,
            origin: "12px 12px",
            easing,
            playback,
        }
    }
}

#[derive(Clone, Copy)]
enum Drawing {
    Square(&'static str),
    Wide(&'static str),
}

#[derive(Clone, Copy)]
enum Artwork {
    State {
        motion: Motion,
        stationary: &'static str,
        path: &'static str,
    },
    Tabler {
        motion: Motion,
        geometry: &'static str,
    },
    Illustration {
        definition: &'static illustrations::Illustration,
        drawing: Drawing,
    },
}

impl Artwork {
    fn native_motion(self) -> NativeMotion {
        match self {
            Self::State { motion, .. } => motion.definition(),
            Self::Tabler { motion, .. } => {
                let mut animation = motion.definition();
                animation.frames = match motion {
                    Motion::Emphasize => {
                        "from{opacity:.55;transform:scale(.82)}65%{transform:scale(1)}82%{transform:scale(.94)}to{opacity:1;transform:scale(1)}"
                    }
                    Motion::Rise => {
                        "from{opacity:.6;transform:translateY(1.5px) scale(.85)}to{opacity:1;transform:none}"
                    }
                    Motion::Fall => {
                        "from{opacity:.6;transform:translateY(-1.5px) scale(.85)}to{opacity:1;transform:none}"
                    }
                    _ => animation.frames,
                };
                animation
            }
            Self::Illustration { definition, .. } => NativeMotion {
                name: "gesture",
                frames: definition.frames,
                origin: definition.origin,
                easing: Easing::EaseInOut,
                playback: Playback::Loop,
            },
        }
    }

    fn selectors(self) -> (&'static str, &'static str) {
        match self {
            Self::State { .. } => ("path", "path:target"),
            Self::Tabler { .. } => ("#still", "#still:target"),
            Self::Illustration { .. } => (".part", "#still:target .part"),
        }
    }

    fn render(self, color: &str, css: &str, duration_ms: u32, size: Option<CanvasSize>) -> String {
        let (width, height) = size.map_or((24, 24), |s| (s.width.get(), s.height.get()));
        match self {
            Self::State {
                stationary, path, ..
            } => format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">
<style>{css}</style>
{stationary}<path id="still" d="{path}"/>
</svg>
"#
            ),
            Self::Tabler { geometry, .. } => {
                let license = include_str!("../licenses/tabler-icons.txt").trim();
                format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
<metadata><![CDATA[{license}]]></metadata>
<style>{css}</style>
<g id="still">{geometry}</g>
</svg>
"#
                )
            }
            Self::Illustration { drawing, .. } => {
                let (view_box, geometry) = match drawing {
                    Drawing::Square(geometry) => ("0 0 24 24", geometry),
                    Drawing::Wide(geometry) => ("0 0 24 13.5", geometry),
                };
                let stagger = if geometry.contains("--phase:") {
                    format!(
                        "@media (prefers-reduced-motion:no-preference){{.part{{animation-delay:calc({duration_ms}ms * var(--phase,0));animation-fill-mode:both}}}}"
                    )
                } else {
                    String::new()
                };
                format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="{view_box}" fill="none" stroke="{color}" color="{color}" stroke-width="1.55" stroke-linecap="round" stroke-linejoin="round">
<style>{css}{stagger}</style>
<g id="still">{geometry}</g>
</svg>
"#
                )
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Preset {
    name: &'static str,
    label: &'static str,
    meaning: &'static str,
    category: &'static str,
    color: &'static str,
    duration_ms: u32,
    artwork: Artwork,
}

const TRAY: &str = r#"<polyline points="4,17 4,20 20,20 20,17"/>"#;

const STATES: [Preset; 6] = [
    Preset {
        name: "loader",
        label: "로딩",
        meaning: "요청 대기",
        color: "#315EBD",
        duration_ms: 900,
        category: "상태",
        artwork: Artwork::State {
            motion: Motion::Spin,
            stationary: "",
            path: "M12 3a9 9 0 1 1-9 9",
        },
    },
    Preset {
        name: "check",
        label: "성공",
        meaning: "완료 확인",
        color: "#167D52",
        duration_ms: 480,
        category: "상태",
        artwork: Artwork::State {
            motion: Motion::Appear,
            stationary: "",
            path: "m4 12 5 5L20 6",
        },
    },
    Preset {
        name: "error",
        label: "오류",
        meaning: "입력 또는 요청 실패",
        color: "#B23C40",
        duration_ms: 480,
        category: "상태",
        artwork: Artwork::State {
            motion: Motion::Emphasize,
            stationary: r#"<circle cx="12" cy="12" r="9"/>"#,
            path: "M12 7.5v5 M12 16.4h.01",
        },
    },
    Preset {
        name: "sync",
        label: "동기화",
        meaning: "동기화 진행",
        color: "#0E766F",
        duration_ms: 1200,
        category: "상태",
        artwork: Artwork::State {
            motion: Motion::Spin,
            stationary: "",
            path: "M4 10a8.4 8.4 0 0 1 14-3.2l1.4 1.4 M19.4 4.8v3.4H16 M20 14a8.4 8.4 0 0 1-14 3.2l-1.4-1.4 M4.6 19.2v-3.4H8",
        },
    },
    Preset {
        name: "upload",
        label: "업로드",
        meaning: "업로드 시작",
        color: "#7353A6",
        duration_ms: 540,
        category: "상태",
        artwork: Artwork::State {
            motion: Motion::Rise,
            stationary: TRAY,
            path: "M12 15V4 M7.5 8.5 12 4l4.5 4.5",
        },
    },
    Preset {
        name: "download",
        label: "다운로드",
        meaning: "다운로드 시작",
        color: "#196796",
        duration_ms: 540,
        category: "상태",
        artwork: Artwork::State {
            motion: Motion::Fall,
            stationary: TRAY,
            path: "M12 4v11 M7.5 10.5 12 15l4.5-4.5",
        },
    },
];

static PRESETS: LazyLock<Vec<Preset>> = LazyLock::new(|| {
    let references = include_str!("reference_icons.tsv").lines().map(|row| {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, label, meaning, category, motion, _source, geometry] = fields[..] else {
            panic!("Expected seven fields in icon definition: {row}");
        };
        let (motion, duration_ms) = match motion {
            "appear" => (Motion::Appear, 480),
            "emphasize" => (Motion::Emphasize, 480),
            "rise" => (Motion::Rise, 540),
            "fall" => (Motion::Fall, 540),
            other => panic!("Unknown motion {other} for {name}"),
        };
        Preset {
            name,
            label,
            meaning,
            category,
            color: "#334155",
            duration_ms,
            artwork: Artwork::Tabler { motion, geometry },
        }
    });
    STATES
        .into_iter()
        .chain(references)
        .chain(illustrations::presets())
        .collect()
});

impl ValueEnum for Preset {
    fn value_variants<'a>() -> &'a [Self] {
        Self::all()
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        Some(PossibleValue::new(self.name))
    }
}

impl<'de> Deserialize<'de> for Preset {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Self::from_str(&name, false).map_err(de::Error::custom)
    }
}

impl JsonSchema for Preset {
    fn schema_name() -> Cow<'static, str> {
        "Preset".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        let names: Vec<_> = Self::all().iter().map(Self::name).collect();
        json_schema!({ "type": "string", "enum": names })
    }
}

impl Preset {
    pub(crate) fn all() -> &'static [Self] {
        &PRESETS
    }

    pub(crate) fn matching<'a>(
        query: Option<&str>,
        category: Option<&'a str>,
        detail: Detail,
        wide: bool,
    ) -> impl Iterator<Item = &'static Self> + 'a {
        let query = query.unwrap_or_default().trim().to_ascii_lowercase();
        let category = category.map(str::trim).filter(|name| !name.is_empty());
        Self::all().iter().filter(move |p| {
            category.is_none_or(|name| p.category == name)
                && (detail != Detail::Detailed || p.detailed().is_some())
                && (!wide || p.has_wide_artwork())
                && query.split_whitespace().all(|word| {
                    [p.name, p.label, p.meaning, p.category]
                        .iter()
                        .any(|field| field.to_ascii_lowercase().contains(word))
                })
        })
    }

    pub(crate) fn has_wide_artwork(&self) -> bool {
        matches!(detailed::drawing(self.name), Some(Drawing::Wide(_)))
    }

    pub(crate) fn detailed(self) -> Option<Self> {
        let Artwork::Illustration { definition, .. } = self.artwork else {
            return None;
        };
        Some(Self {
            artwork: Artwork::Illustration {
                definition,
                drawing: detailed::drawing(self.name)?,
            },
            ..self
        })
    }

    pub(crate) fn select_detail(
        self,
        detail: Detail,
        size: Option<CanvasSize>,
    ) -> Result<Self, String> {
        match detail {
            Detail::Detailed => self.detailed().ok_or_else(|| format!(
                "{} has no detailed artwork. Use compact or auto, or list presets with detail=detailed.",
                self.name
            )),
            Detail::Auto if size.is_some_and(|s| s.width.min(s.height).get() >= DETAIL_THRESHOLD) => {
                Ok(self.detailed().unwrap_or(self))
            }
            _ => Ok(self),
        }
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }
    pub(crate) fn label(&self) -> &'static str {
        self.label
    }
    pub(crate) fn meaning(&self) -> &'static str {
        self.meaning
    }
    pub(crate) fn category(&self) -> &'static str {
        self.category
    }
    pub(crate) fn duration_ms(&self) -> u32 {
        self.duration_ms
    }

    pub(crate) fn playback(&self) -> &'static str {
        match self.artwork.native_motion().playback {
            Playback::Loop => "반복",
            Playback::Once => "1회",
        }
    }

    pub(crate) fn motion_recipe(&self) -> MotionEdit {
        let motion = self.artwork.native_motion();
        MotionEdit::from_native(
            self.duration_ms,
            motion.easing,
            motion.playback,
            motion.origin,
            motion.frames,
        )
    }

    pub(crate) fn render_edited(
        &self,
        color: Option<&str>,
        motion: &MotionEdit,
        size: Option<CanvasSize>,
    ) -> String {
        let (selector, still_selector) = self.artwork.selectors();
        self.artwork.render(
            color.unwrap_or(self.color),
            &motion.css(selector, still_selector),
            motion.duration_ms.expect("resolved duration"),
            size,
        )
    }

    pub(crate) fn render(
        &self,
        color: Option<&str>,
        duration_ms: Option<u32>,
        size: Option<CanvasSize>,
    ) -> String {
        let NativeMotion {
            name,
            frames,
            origin,
            easing,
            playback,
        } = self.artwork.native_motion();
        let (selector, still_selector) = self.artwork.selectors();
        let transform_box = match self.artwork {
            Artwork::Illustration { .. } => "transform-box:view-box;",
            _ => "",
        };
        let ms = duration_ms.unwrap_or(self.duration_ms);
        let easing = easing.css();
        let playback = playback.css();
        let css = format!(
            "@media (prefers-reduced-motion:no-preference){{{selector}{{{transform_box}transform-origin:{origin};animation:{name} {ms}ms {easing} {playback}}}@keyframes {name}{{{frames}}}}}{still_selector}{{animation:none}}"
        );
        self.artwork
            .render(color.unwrap_or(self.color), &css, ms, size)
    }
}
