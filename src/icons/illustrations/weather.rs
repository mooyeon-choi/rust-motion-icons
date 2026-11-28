use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "rain-cloud",
        label: "빗구름",
        meaning: "구름 아래에서 빗방울 세 개가 비스듬히 떨어집니다.",
        color: "#396D89",
        duration_ms: 1300,
        origin: "12px 16px",
        frames: "0%{transform:translate(.6px,-1px);opacity:.2}25%{opacity:1}72%{transform:translate(-.7px,1.7px);opacity:1}100%{transform:translate(-1.1px,2.4px);opacity:0}",
        geometry: r##"
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M6.1 14.3a4.45 4.45 0 0 1-.2-8.9 6.1 6.1 0 0 1 11.4.4 4.25 4.25 0 1 1 .3 8.5Zm1.9-6.5c.8-2 2.4-3.3 4.3-3.4.6 0 .9.5.7 1-.1.4-.5.5-1 .6-1.3.2-2.1 1-2.8 2.1-.4.7-1.5.5-1.2-.3Z"/>
<g class="part" fill="currentColor" stroke="none"><path d="M6.7 15.3c.2 1.5.5 3-.3 3.8-.6.6-1.6.5-2.1-.1-.8-1.1.5-2.1 2.4-3.7Zm5.9.7c.2 1.4.5 3-.3 3.7-.6.7-1.6.5-2.1-.1-.8-1.1.6-2.2 2.4-3.6Zm5.7-.6c.2 1.4.4 2.8-.3 3.6-.6.6-1.6.5-2-.1-.7-1 .5-2 2.3-3.5Z"/></g>"##,
    },
    Illustration {
        name: "snowflake",
        label: "눈송이",
        meaning: "눈 결정의 중심을 축으로 여섯 갈래 가지가 회전합니다.",
        color: "#397990",
        duration_ms: 2600,
        origin: "12px 12px",
        frames: "0%,10%{transform:rotate(0deg)}84%,100%{transform:rotate(60deg)}",
        geometry: r##"
<defs><path id="ice-arm" d="M12 9.8V2.1m-2.3 2.6L12 6.9l2.3-2.2"/></defs>
<g class="part" stroke-width="1.6"><use href="#ice-arm"/><use href="#ice-arm" transform="rotate(60 12 12)"/><use href="#ice-arm" transform="rotate(120 12 12)"/><use href="#ice-arm" transform="rotate(180 12 12)"/><use href="#ice-arm" transform="rotate(240 12 12)"/><use href="#ice-arm" transform="rotate(300 12 12)"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m12 8.4 3.1 1.8v3.6L12 15.6l-3.1-1.8v-3.6Zm0 2-1.4.8v1.6l1.4.8 1.4-.8v-1.6Z"/>"##,
    },
    Illustration {
        name: "rainbow",
        label: "무지개",
        meaning: "작은 두 구름 사이로 무지개의 세 줄기 아치가 솟았다 내려옵니다.",
        color: "#90547B",
        duration_ms: 2150,
        origin: "12px 17.1px",
        frames: "0%,100%{transform:scaleY(.84)}48%,62%{transform:scaleY(1.1)}",
        geometry: r##"
<path class="part" stroke-width="1.5" d="M2.5 16.8V15a9.5 9.5 0 0 1 19 0v1.8m-3 0V15a6.5 6.5 0 0 0-13 0v1.8m3 0V15a3.5 3.5 0 0 1 7 0v1.8"/>
<path fill="currentColor" stroke="none" d="M2.6 19.9a2.1 2.1 0 0 1-.2-4.2 2.7 2.7 0 0 1 5-.2 2.2 2.2 0 1 1 .6 4.4Zm13.3 0a2.1 2.1 0 0 1-.2-4.2 2.7 2.7 0 0 1 5-.2 2.2 2.2 0 1 1 .6 4.4Z"/>"##,
    },
    Illustration {
        name: "thundercloud",
        label: "먹구름과 번개",
        meaning: "먹구름 아래 번개가 밝아지며 길게 뻗습니다.",
        color: "#63547F",
        duration_ms: 1850,
        origin: "12.2px 12.9px",
        frames: "0%,100%{transform:scale(.89,.72);opacity:.45}38%,54%{transform:scale(1,1.08);opacity:1}75%{transform:scale(.96,.88);opacity:.7}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.2 10.4c0-2.3 1.6-4 4-4.2.7-2.4 2.7-4 5.3-4 2.7 0 4.8 1.6 5.5 4 2.9-.3 5 1.6 5 4.1 0 2.3-1.7 3.9-4.2 3.9h-3.4l1.6-3.1H9.9l-1.7 3.1H6.6c-2.7 0-4.4-1.5-4.4-3.8Zm6.1-3.8c.8-1.5 1.8-2.2 3.2-2.2.6 0 .9.4.7.9-.1.4-.4.5-.8.6-.9.1-1.4.6-2 1.2-.6.6-1.4.2-1.1-.5Z"/>
<path class="part" fill="currentColor" stroke="none" d="M10.8 12.4h3.6l-2 3.7h3.3l-6.3 6.2 1.2-4.8H7.9Z"/>"##,
    },
    Illustration {
        name: "wind-gust",
        label: "돌풍",
        meaning: "말려 올라가는 바람결을 따라 작은 나뭇잎이 날아갑니다.",
        color: "#447965",
        duration_ms: 1640,
        origin: "15.7px 17.5px",
        frames: "0%,100%{transform:translate(-1.8px,.4px) rotate(-12deg)}55%{transform:translate(2px,-1.4px) rotate(13deg)}",
        geometry: r##"
<path d="M3 10h9.2a3.3 3.3 0 1 0-3.1-4.4M2.1 13.4h15.2a3.7 3.7 0 0 0 3.8-3.7 2.1 2.1 0 0 0-3.7-1.4M4.5 16.9H9" stroke-width="1.75"/>
<path class="part" fill="currentColor" fill-rule="evenodd" stroke="none" d="M11.3 19c1.1-3.7 4.5-4.9 8.8-4.3-.1 4.4-3.8 7-7.8 5l-1.4.9-.5-.7Zm2.3-.4c1.6-.2 3.2-1.1 4.6-2.6-1.8.5-3.4 1.3-4.6 2.6Z"/>"##,
    },
    Illustration {
        name: "windsock",
        label: "바람자루",
        meaning: "줄무늬 바람자루가 깃대에 매달려 위아래로 흔들립니다.",
        color: "#9B583D",
        duration_ms: 1560,
        origin: "4px 5.6px",
        frames: "0%,100%{transform:rotate(0deg)}32%{transform:rotate(-10deg)}70%{transform:rotate(12deg)}",
        geometry: r##"
<path d="M4 4.2v17m-2.2 0h4.4" stroke-width="1.7"/><circle cx="4" cy="3.4" r="1.2" fill="currentColor" stroke="none"/>
<g class="part"><path d="m4 5.6 4.1-1.4m-4.1 1.4 2.5 5.1" stroke-width="1.15"/>
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M8 3.2c4.9 1.3 8.3 4.8 14.2 5.6l-.8 3.4c-6.2-.1-9.9-2.1-15-.6Zm4.1 2.9-1.3 3.8 2.4.1 1-2.8Zm5.2 2.5-.7 2.1 2.1.3.6-1.6Z"/></g>"##,
    },
];
