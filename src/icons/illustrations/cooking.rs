use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "simmering-pot",
        label: "끓는 냄비",
        meaning: "냄비가 끓으면서 뚜껑이 들썩이고 흔들립니다.",
        color: "#995C3F",
        duration_ms: 1420,
        origin: "11.8px 10.6px",
        frames: "0%,18%,80%,100%{transform:translateY(0) rotate(0)}38%{transform:translateY(-1.5px) rotate(-6deg)}61%{transform:translateY(-.8px) rotate(5deg)}",
        geometry: r##"
<path d="M4.1 12.4H2.2c-.2 1.8.7 3.4 2.8 3.7m14.9-3.7h1.9c.2 1.8-.7 3.4-2.8 3.7" stroke-width="1.45"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M4 11.5h16l-.6 6.2c-.2 2.2-1.8 3.4-4.2 3.4H8.8c-2.4 0-4-1.2-4.2-3.4Zm2.5 1.7.2 3.5h1.4l-.2-3.5Z"/>
<g class="part" fill="currentColor" stroke="none"><rect x="10.2" y="5.4" width="3.6" height="2.1" rx="1"/><path d="M4.3 10.9c.7-2.1 3.9-3.8 7.7-3.8s7 1.7 7.7 3.8Z"/><rect x="3.4" y="10.1" width="17.2" height="1.35" rx=".65"/></g>"##,
    },
    Illustration {
        name: "frying-pan",
        label: "프라이팬",
        meaning: "팬케이크가 공중에서 뒤집힌 뒤 프라이팬에 내려앉습니다.",
        color: "#836132",
        duration_ms: 1580,
        origin: "8.7px 12.3px",
        frames: "0%,18%,88%,100%{transform:translate(0,1px) rotate(0) scaleY(1)}45%{transform:translate(.8px,-4.5px) rotate(-22deg) scaleY(.34)}63%{transform:translate(1.2px,-4.8px) rotate(-9deg) scaleY(-1)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M1.8 14.4c1.2 1.3 3.8 1.9 7 1.9s5.7-.6 7-1.8l-.5 2.1c-.8 2.5-3 4-6.5 4s-5.9-1.5-6.6-4Zm13.2-.5 5.3-4.3c.8-.7 1.7-.3 1.9.4.2.5 0 1-.5 1.4L16 15.5Z"/>
<path d="M2.3 14.3c1.3-1 2.5-1.3 4.4-1.5m5.3.1c1.4.2 2.3.5 3.3 1.1" stroke-width="1.1"/>
<ellipse class="part" fill="currentColor" stroke="none" cx="8.7" cy="12.3" rx="4.8" ry="1.75"/>"##,
    },
    Illustration {
        name: "electric-mixer",
        label: "스탠드 믹서",
        meaning: "믹서의 헤드가 들리면서 회전 날이 볼 위로 올라옵니다.",
        color: "#58628A",
        duration_ms: 2100,
        origin: "6.3px 8.3px",
        frames: "0%,16%,90%,100%{transform:rotate(1deg)}48%,61%{transform:rotate(-18deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" d="M3.6 7.8h4.9l-1.7 10.4c-.2 1 .3 1.6 1.4 1.6h10.1c1.6 0 2.4 1 2.4 2.2H2.2c0-1.3.5-2.6.8-3.8Z"/>
<g class="part"><path d="M15.5 8v4.2m-2.1.1c0 3.1 3.9 3.1 4 0Z" stroke-width="1.25"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.4 8c0-2.4 1.7-4 4.1-4h7.2c3.1 0 5.2 1.6 5.5 4.1l.1 1.4h-6.5l-.4-1.1H8.2C8 10 6.7 11 5 10.7 3.5 10.4 2.4 9.6 2.4 8Zm2.2-.5a1.2 1.2 0 1 0 2.4 0 1.2 1.2 0 0 0-2.4 0Z"/></g>
<path fill="currentColor" stroke="none" d="M9.8 13.5h11c-.2 2.8-1.6 4.8-3.6 5.3h-3.8c-2.2-.7-3.4-2.6-3.6-5.3Z"/>"##,
    },
    Illustration {
        name: "rolling-pin",
        label: "반죽 밀대",
        meaning: "밀대가 반죽 위를 앞뒤로 밀며 얇게 폅니다.",
        color: "#8E633F",
        duration_ms: 1720,
        origin: "12px 11px",
        frames: "0%,100%{transform:translate(-.55px,-1.2px)}48%,60%{transform:translate(.9px,2.4px)}",
        geometry: r##"
<path d="M4.1 13.5c.2-1.7 1.4-2.7 3.5-3 1.8-.3 2.7-1.4 4.5-1.2 2.9.3 2.8 2.3 5.1 2.7 2.3.5 3.9 1 3.5 3-.3 1.7-1.9 2.4-2.8 4-1 1.9-2.3 2.5-4.6 1.9-2.2-.7-3.7-.5-5.8-1-2-.5-3.6-1.1-3-3.1" stroke-width="1.3"/>
<g class="part"><g transform="rotate(-29 12 10.6)"><path d="M2.3 10.6h3.9m11.6 0h3.9" stroke-width="1.7"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M7.4 7.4h9.2c.9 0 1.5.6 1.5 1.5v3.3c0 1-.6 1.6-1.5 1.6H7.4c-.9 0-1.5-.6-1.5-1.6V8.9c0-.9.6-1.5 1.5-1.5Zm.4 1.5v1.2h7V8.9Z"/></g></g>"##,
    },
    Illustration {
        name: "measuring-jug",
        label: "계량컵",
        meaning: "계량컵 안의 액체가 눈금을 따라 차올랐다 내려갑니다.",
        color: "#3F7480",
        duration_ms: 2100,
        origin: "10px 19px",
        frames: "0%,16%,100%{transform:scaleY(.35)}52%,66%{transform:scaleY(1)}",
        geometry: r##"
<path d="M16.3 7h2.1c3.9 0 4.4 5.3.9 6.6l-3.1 1.1" stroke-width="1.8"/>
<path d="M2.5 4.6h14.4l-1.3 14.7c-.1 1.2-.7 1.8-1.9 1.8H7.3c-1.2 0-1.9-.6-2-1.8L4.4 7.1Z" stroke-width="1.5"/>
<path class="part" fill="currentColor" stroke="none" d="M6.4 10.8c1.4.2 2.2.7 3.6.5 1.8-.2 3.1-.9 5-.7l-.7 7.8c0 .5-.2.8-.7.8H7.9c-.6 0-.8-.3-.9-.8Z"/>
<path d="M5 7.9h3.8m-3.5 3.2h2.3m-2 3.1h2.9" stroke-width="1.1"/>"##,
    },
    Illustration {
        name: "whisk-bowl",
        label: "거품기와 볼",
        meaning: "철사 거품기가 볼 안에서 좌우로 반죽을 젓습니다.",
        color: "#506B84",
        duration_ms: 1160,
        origin: "11.9px 15.6px",
        frames: "0%,100%{transform:rotate(-13deg)}46%,58%{transform:rotate(11deg)}",
        geometry: r##"
<g class="part"><path fill="currentColor" stroke="none" d="m13.6 9.2 3.9-5.8c.6-.9 1.6-1 2.3-.4.5.5.6 1.2.1 1.9l-4.6 5.3Z"/>
<path d="M13.9 9c-2.1-.4-5.5 1.3-6 4.5-.3 2.5 2.5 4.7 4.7 3.4 2.9-1.7 3.3-5.2 2.6-7.1m-1.3-.8c-.6 2.2-2.8 3.2-3.4 5.7-.2.8-.2 1.3 0 1.9" stroke-width="1.3"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2 14.4h20c-.6 3.7-3.3 5.9-7.1 6.6l.1.7H9l.1-.7c-3.9-.8-6.4-2.9-7.1-6.6Zm3 1.5c.6 1.2 1.4 2 2.8 2.5l.4-.85c-1.1-.65-1.85-1.2-2.2-1.65Z"/>"##,
    },
    Illustration {
        name: "citrus-press",
        label: "감귤 착즙기",
        meaning: "반으로 자른 오렌지가 착즙기의 돌기 위로 내려와 눌립니다.",
        color: "#946329",
        duration_ms: 1920,
        origin: "12px 9px",
        frames: "0%,16%,93%,100%{transform:translate(-.4px,-.6px) rotate(-6deg)}48%,63%{transform:translate(.2px,2.4px) rotate(5deg)}",
        geometry: r##"
<path d="M6.3 15.8c1.6-.8 1.7-3.5 3.1-5.4.9-1.3 1.7-2.1 2.6-2.1.9 0 1.8.8 2.7 2.1 1.2 1.9 1.6 4.4 3 5.4m-5.7-5.2v4.6" stroke-width="1.35"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m2 15.7 3.1.6h13.4l3.4-1.1-.8 3.1c-.7 1.9-2.4 3-4.8 3H8c-2.6 0-4.2-1.2-4.9-3.2Zm4.3 1.9.4 1.2h10.8l1.1-1.2Z"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M4.8 8.2C5.4 5.1 8 3 11.8 3c3.7 0 6.6 2.1 7.3 5.2-3.6 1.8-10.7 1.8-14.3 0ZM6.6 7.5c3 .9 7.5 1.1 10.3.1-2.9-.3-7-.6-10.3-.1Z"/>"##,
    },
    Illustration {
        name: "pepper-mill",
        label: "후추 그라인더",
        meaning: "곱게 갈린 후추 알갱이가 그라인더 아래로 떨어집니다.",
        color: "#735740",
        duration_ms: 1240,
        origin: "14px 19px",
        frames: "0%{transform:translate(-.5px,-.9px);opacity:.35}26%{opacity:1}80%{transform:translate(.5px,1.15px);opacity:.9}100%{transform:translate(.7px,1.4px);opacity:0}",
        geometry: r##"
<g transform="rotate(-17 12 11)"><path d="M10.1 3.6c-.2-1.9 3.2-1.9 3 0" stroke-width="1.3"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M7.2 7.8C6.4 5.2 8.9 3.5 11.7 3.5c2.8 0 5.3 1.7 4.5 4.3Zm.3 1h8.3V11c-2 1.6-1.3 4.6.3 6.2v1.6H7.2v-1.6c1.6-1.6 2.3-4.6.3-6.2Zm2.4 2.2c1.2 1.5 1.4 3.6.4 5.6h1.3c.7-1.9.6-4.1-.4-5.6Z"/></g>
<g class="part" fill="currentColor" stroke="none"><circle cx="12" cy="20.2" r=".85"/><circle cx="15.3" cy="19.4" r=".72"/><circle cx="17.5" cy="20.8" r=".86"/></g>"##,
    },
];
