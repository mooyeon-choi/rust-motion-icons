use clap::ValueEnum;

#[derive(Clone, Copy, ValueEnum, serde::Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Preset {
    Loader,
    Check,
    Error,
    Sync,
    Upload,
    Download,
}

#[derive(Clone, Copy)]
enum Motion {
    Spin,
    Appear,
    Emphasize,
    Rise,
    Fall,
}

impl Motion {
    fn repeats(self) -> bool {
        matches!(self, Self::Spin)
    }

    fn css(self) -> (&'static str, &'static str) {
        match self {
            Self::Spin => ("spin", "@keyframes spin{to{transform:rotate(360deg)}}"),
            Self::Appear => (
                "appear",
                "@keyframes appear{from{opacity:0;transform:scale(.65)}to{opacity:1;transform:scale(1)}}",
            ),
            Self::Emphasize => (
                "emphasize",
                "@keyframes emphasize{from{opacity:.55;transform:scale(.8)}45%{transform:scale(1.18)}to{opacity:1;transform:scale(1)}}",
            ),
            Self::Rise => (
                "rise",
                "@keyframes rise{from{transform:translateY(3px)}to{transform:translateY(0)}}",
            ),
            Self::Fall => (
                "fall",
                "@keyframes fall{from{transform:translateY(-3px)}to{transform:translateY(0)}}",
            ),
        }
    }
}

struct Icon {
    name: &'static str,
    label: &'static str,
    meaning: &'static str,
    color: &'static str,
    duration_ms: u32,
    motion: Motion,
    stationary: &'static str,
    moving_path: &'static str,
}

const TRAY: &str = r#"<polyline points="4,17 4,20 20,20 20,17"/>"#;

impl Preset {
    pub(crate) fn all() -> &'static [Self] {
        Self::value_variants()
    }

    fn icon(self) -> &'static Icon {
        match self {
            Self::Loader => &Icon {
                name: "loader",
                label: "로딩",
                meaning: "요청 대기",
                color: "#315EBD",
                duration_ms: 900,
                motion: Motion::Spin,
                stationary: "",
                moving_path: "M12 3a9 9 0 1 1-9 9",
            },
            Self::Check => &Icon {
                name: "check",
                label: "성공",
                meaning: "완료 확인",
                color: "#167D52",
                duration_ms: 480,
                motion: Motion::Appear,
                stationary: "",
                moving_path: "m4 12 5 5L20 6",
            },
            Self::Error => &Icon {
                name: "error",
                label: "오류",
                meaning: "입력 또는 요청 실패",
                color: "#B23C40",
                duration_ms: 480,
                motion: Motion::Emphasize,
                stationary: r#"<circle cx="12" cy="12" r="9"/>"#,
                moving_path: "M12 7.5v5 M12 16.4h.01",
            },
            Self::Sync => &Icon {
                name: "sync",
                label: "동기화",
                meaning: "동기화 진행",
                color: "#0E766F",
                duration_ms: 1200,
                motion: Motion::Spin,
                stationary: "",
                moving_path: "M4 10a8.4 8.4 0 0 1 14-3.2l1.4 1.4 M19.4 4.8v3.4H16 M20 14a8.4 8.4 0 0 1-14 3.2l-1.4-1.4 M4.6 19.2v-3.4H8",
            },
            Self::Upload => &Icon {
                name: "upload",
                label: "업로드",
                meaning: "업로드 시작",
                color: "#7353A6",
                duration_ms: 540,
                motion: Motion::Rise,
                stationary: TRAY,
                moving_path: "M12 15V4 M7.5 8.5 12 4l4.5 4.5",
            },
            Self::Download => &Icon {
                name: "download",
                label: "다운로드",
                meaning: "다운로드 시작",
                color: "#196796",
                duration_ms: 540,
                motion: Motion::Fall,
                stationary: TRAY,
                moving_path: "M12 4v11 M7.5 10.5 12 15l4.5-4.5",
            },
        }
    }

    pub(crate) fn name(self) -> &'static str {
        self.icon().name
    }

    pub(crate) fn label(self) -> &'static str {
        self.icon().label
    }

    pub(crate) fn meaning(self) -> &'static str {
        self.icon().meaning
    }

    pub(crate) fn playback(self) -> &'static str {
        if self.icon().motion.repeats() {
            "반복"
        } else {
            "1회"
        }
    }

    pub(crate) fn duration_ms(self) -> u32 {
        self.icon().duration_ms
    }

    pub(crate) fn render(self, color: Option<&str>, duration_ms: Option<u32>) -> String {
        let icon = self.icon();
        let color = color.unwrap_or(icon.color);
        let ms = duration_ms.unwrap_or(icon.duration_ms);
        let (animation, keyframes) = icon.motion.css();
        let timing = if icon.motion.repeats() {
            "linear infinite"
        } else {
            "ease-out 1"
        };
        let stationary = icon.stationary;
        let path = icon.moving_path;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="{color}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">
<style>@media (prefers-reduced-motion:no-preference){{path{{transform-origin:12px 12px;animation:{animation} {ms}ms {timing}}}{keyframes}}}path:target{{animation:none}}</style>
{stationary}<path id="still" d="{path}"/>
</svg>
"#
        )
    }
}
