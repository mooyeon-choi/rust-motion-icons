use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "owl",
        label: "올빼미",
        meaning: "커다란 두 눈으로 좌우를 살피는 올빼미",
        color: "#69432D",
        duration_ms: 2100,
        origin: "12px 9.8px",
        frames: "0%,15%,100%{transform:translateX(0)}30%,47%{transform:translateX(-.85px)}64%,78%{transform:translateX(.85px)}89%{transform:scaleY(.22)}",
        geometry: r#"<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M3.7 4.35c2.1 1 3.85 1.15 5.4.5a7.7 7.7 0 0 1 5.8 0c1.55.65 3.3.5 5.4-.5.56 2.2.33 4.25-.24 6.05.58 5.55-2.85 9.78-8.06 11.48-5.21-1.7-8.64-5.93-8.06-11.48-.57-1.8-.8-3.85-.24-6.05ZM5.5 8.15c2.15-1.18 4.4-.44 5.92 1.17-.06 2.27-1.45 3.65-3.34 3.4-2.05-.27-2.95-2.12-2.58-4.57Zm13 0c-2.15-1.18-4.4-.44-5.92 1.17.06 2.27 1.45 3.65 3.34 3.4 2.05-.27 2.95-2.12 2.58-4.57Zm-7.7 5.48 1.2 2.02 1.2-2.02Zm-4.81.22c.47 2.38 1.85 4.1 4.12 5.2-1.56-1.58-2.21-3.5-2.44-4.78Zm12.02 0c-.47 2.38-1.85 4.1-4.12 5.2 1.56-1.58 2.21-3.5 2.44-4.78Z"/>
<g class="part" fill="currentColor" stroke="none"><circle cx="8.6" cy="9.95" r="1.25"/><circle cx="15.4" cy="9.95" r="1.25"/></g>"#,
    },
    Illustration {
        name: "hummingbird",
        label: "벌새",
        meaning: "긴 부리를 내밀고 제자리에서 날갯짓하는 벌새",
        color: "#126653",
        duration_ms: 820,
        origin: "11px 12px",
        frames: "0%,100%{transform:rotate(0)}26%{transform:rotate(-24deg) scaleY(.68)}53%{transform:rotate(6deg)}78%{transform:rotate(-18deg) scaleY(.8)}",
        geometry: r#"<path class="part" fill="currentColor" fill-rule="evenodd" stroke="none" d="M12.2 12.3C9.1 12.15 4.95 7.9 3.35 2.1c4.15 1.3 8.85 5.7 8.85 10.2ZM5.1 4.55c1.15 2.19 2.57 3.75 4.93 5.15-1.28-1.8-2.59-3.4-4.93-5.15Z"/>
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="m1.25 20.1 5.8-6.6c1.38-1.65 3.16-2.48 5.13-2.64.42-2.3 1.9-3.95 3.9-3.88 1.18.04 2.02.73 2.31 1.73l4.46-.88.29.79-4.98 1.85c-.27 1.58-1.55 2.8-3.32 3.34-1.43 2.26-3.62 3.4-6.12 3.62l-3.12 3.5.98-3.65Zm14.62-12a.74.74 0 1 0 0 1.48.74.74 0 1 0 0-1.48Zm-2.59 3.27c-.69 1.48-1.81 2.87-3.2 3.87 2-.5 3.54-1.79 4.33-3.23Z"/>"#,
    },
    Illustration {
        name: "butterfly",
        label: "나비",
        meaning: "무늬 있는 두 쌍의 날개를 접었다 펴는 나비",
        color: "#6C408A",
        duration_ms: 1200,
        origin: "12px 11px",
        frames: "0%,100%{transform:scaleX(1)}38%{transform:scaleX(.54)}68%{transform:scaleX(.96)}84%{transform:scaleX(.86)}",
        geometry: r##"<defs><path id="wing" d="M11.8 11.2C9.15 8.1 5.22 3.31 2.66 3.7.96 3.96 1.26 10.53 4.48 12.83c-2.06 1.68-2.42 4.3-1.18 6.28 1.12 1.78 3.19 2.15 4.73.65 1.47-1.43 2.71-3.68 3.77-5.49ZM3.15 6.14c2.17 1.45 3.72 3.4 4.87 5.3-2.29-.8-4.13-2.69-4.87-5.3Zm2.17 10.98a1.17 1.17 0 1 0 2.34 0 1.17 1.17 0 1 0-2.34 0Z"/></defs>
<g class="part" fill="currentColor" fill-rule="evenodd" stroke="none"><use href="#wing"/><use href="#wing" transform="translate(24 0) scale(-1 1)"/></g>
<path stroke-width="1.15" d="M11.7 8.6q-.45-2.46-2.55-3.7m3.15 3.7q.45-2.46 2.55-3.7"/>
<path fill="currentColor" stroke="none" d="M12 7.45c1.11 0 1.42 1.71 1.21 4.58-.18 2.54-.5 4.89-1.21 6.46-.71-1.57-1.03-3.92-1.21-6.46-.21-2.87.1-4.58 1.21-4.58Z"/>"##,
    },
    Illustration {
        name: "whale",
        label: "고래",
        meaning: "둥근 이마 위로 두 갈래 물줄기를 뿜는 고래",
        color: "#235D86",
        duration_ms: 1750,
        origin: "8px 9.7px",
        frames: "0%,100%{transform:scale(.64,.28)}40%,53%{transform:scale(1,1)}76%{transform:scale(.81,.55)}",
        geometry: r#"<g class="part" stroke-width="1.4"><path d="M8.03 9.72c.02-2.38-1.11-4.17-2.99-3.53m3.05 3.4c.31-3.25 1.53-5.69 3.45-5.22"/><circle fill="currentColor" stroke="none" cx="4.05" cy="4.47" r=".72"/></g>
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M1.85 13.48c.15-2.69 2.33-4.47 5.33-4.43 3.2-.23 5.02.99 6.82 2.48 1.66 1.38 3.44 1.96 4.93.71-1.8-.74-2.62-2.32-2.43-4.03 2.01.06 3.42 1.14 4.03 2.43.64-1.37 1.45-2.17 2.62-2.6.31 2.3-.42 4.25-2.18 5.29-.49 3.26-2.66 5.43-5.83 6.41-5.7 1.77-13.75-.3-13.29-6.26Zm4.57-1.49a.88.88 0 1 0 0 1.76.88.88 0 1 0 0-1.76Zm-3.23 3.86c1.25 1.43 3.13 1.65 4.51-.13-1.81.79-3.04.68-4.51.13Zm7.31-.95c.72 1.66 2.02 2.68 4.24 2.67-1.4-.89-2.11-1.76-2.55-2.87Z"/>"#,
    },
    Illustration {
        name: "turtle",
        label: "바다거북",
        meaning: "등딱지 양옆의 앞지느러미로 물살을 젓는 바다거북",
        color: "#39674A",
        duration_ms: 1400,
        origin: "12px 9px",
        frames: "0%,100%{transform:scaleY(1)}44%{transform:translateY(-.7px) scaleY(.42)}75%{transform:scaleY(.9)}",
        geometry: r#"<g class="part" fill="currentColor" stroke="none"><path d="M8.1 8.9C6.53 7.07 3.79 5.55 1.64 6.45c-.87 2.42 1.78 6.25 5.06 7.92Zm7.8 0c1.57-1.83 4.31-3.35 6.46-2.45.87 2.42-1.78 6.25-5.06 7.92Z"/></g>
<path fill="currentColor" stroke="none" d="M10.12 6.11c-.73-1.62-.09-4.32 1.88-4.67 1.97.35 2.61 3.05 1.88 4.67Zm-2.1 9.83c-1.53.03-2.78 1.9-2.99 4.08 1.89-.3 3.29-1.24 4.24-2.76Zm7.96 0c1.53.03 2.78 1.9 2.99 4.08-1.89-.3-3.29-1.24-4.24-2.76ZM10.9 19.5h2.2L12 22.7Z"/>
<path d="M12 5.65c3.53 0 5.65 2.89 5.52 6.61-.15 3.8-2.19 6.84-5.52 8.47-3.33-1.63-5.37-4.67-5.52-8.47C6.35 8.54 8.47 5.65 12 5.65Z"/>
<path fill="currentColor" stroke="none" d="m12 8.64 2.7 1.77v3.55L12 16.1l-2.7-2.14v-3.55Z"/>
<path stroke-width="1.12" d="m9.57 10.66-2.31-1.4m7.17 1.4 2.31-1.4m-7.23 4.59-2.04 1.5m7.02-1.5 2.04 1.5"/>"#,
    },
    Illustration {
        name: "octopus",
        label: "문어",
        meaning: "둥글게 만 팔 하나를 흔들어 인사하는 문어",
        color: "#934762",
        duration_ms: 1250,
        origin: "15.5px 13.8px",
        frames: "0%,100%{transform:rotate(0)}30%{transform:rotate(-24deg)}59%{transform:rotate(12deg)}79%{transform:rotate(-9deg)}",
        geometry: r#"<path stroke-width="1.4" d="M7.95 12c-1.86.59-4.17.9-4.82-1.07-.24-.72-.03-1.42.5-1.74m7.1 5.38c.35 2.87.45 5.94-.93 7.17m3.71-7.08c-.16 2.99 1.84 6.82 4.9 6.57"/>
<path class="part" stroke-width="1.95" d="M15.42 13.75c.98 2.79 4.68 3.05 5.52.22.52-1.74-.13-3.12-1.34-3.12"/>
<path stroke-width="1.9" d="M8.32 13.6c-1.46.53-2.03 2.86-3.88 3.08-1.54.19-2.48-1.03-1.85-2.4m7.55.31c-.13 2.8-.94 5.61-3.03 5.68-1.06.04-1.61-.7-1.38-1.4m6.43-4.22c-.4 2.64-.22 4.76 1.39 5.73.72.44 1.56.28 1.95-.28m-1.55-5.36c.38 2.21 1.71 4 3.64 3.91 1.23-.05 1.95-.75 1.93-1.53"/>
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M6.41 13.11C4.53 10.39 4.73 6.7 6.99 4.55c2.17-2.07 6.15-2.27 8.57-.46 2.81 2.11 3.27 5.62 1.35 8.69-.63 1.01-.56 1.87-.08 2.78-1.58.28-2.55-.03-3.15-.82-1.4 1.19-3.12 1.26-4.62.37-1 .98-2.14 1.28-3.56.9.96-1.06 1.4-1.96.91-2.9Zm2.24-3.02a.98.98 0 1 0 1.96 0 .98.98 0 1 0-1.96 0Zm4.13 0a.98.98 0 1 0 1.96 0 .98.98 0 1 0-1.96 0Z"/>"#,
    },
];
