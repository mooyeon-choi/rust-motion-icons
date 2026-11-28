use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "ringed-planet",
        label: "고리 행성",
        meaning: "작은 위성이 고리 행성 위로 호를 그리며 지나갑니다.",
        color: "#8A6846",
        duration_ms: 2530,
        origin: "12px 13px",
        frames: "0%,100%{transform:rotate(-29deg)}50%{transform:rotate(30deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" d="M5.3 15.2A7 7 0 0 1 18 9.5c-3 2.3-8 4.7-12.7 5.7Zm13.6-2.4a7 7 0 0 1-12 5.2c4.5-1 8.9-3 12-5.2Z"/>
<path d="M5.4 12.9c-2.4 1.5-3.8 3-3.2 3.8.9 1.4 6.3.4 11.7-2.1s8.6-5.2 7.7-6.4c-.4-.7-2-.6-3.7-.3" stroke-width="1.3"/>
<circle class="part" cx="12" cy="3.5" r="1.35" fill="currentColor" stroke="none"/>"##,
    },
    Illustration {
        name: "lunar-rover",
        label: "달 탐사차",
        meaning: "달 탐사차가 차체 위의 카메라 마스트를 기울여 주변을 살핍니다.",
        color: "#70627C",
        duration_ms: 2150,
        origin: "12.1px 12px",
        frames: "0%,15%,100%{transform:rotate(-12deg)}51%,68%{transform:rotate(13deg)}",
        geometry: r##"
<g class="part"><path d="M12.1 12V6.1" stroke-width="1.6"/><path fill="currentColor" stroke="none" fill-rule="evenodd" d="M8.6 3.3h6.5c.8 0 1.4.5 1.4 1.3v1.6c0 .7-.6 1.1-1.4 1.1H8.6Zm5 .9v1.9h1.5V4.2Z"/></g>
<path fill="currentColor" stroke="none" d="m2.8 9.1 4.6.8.9 2.1h11.6l-1.3 3.9H6L4.5 12l-2.2-.6Z"/>
<path d="m5.1 18.6 4.4-2.5 2.5 2.5 5.1-2.6 2.1 2.5" stroke-width="1.45"/>
<g fill="currentColor" stroke="none"><circle cx="4.9" cy="18.9" r="2.35"/><circle cx="12" cy="18.9" r="2.35"/><circle cx="19.3" cy="18.9" r="2.35"/></g>"##,
    },
    Illustration {
        name: "artificial-satellite",
        label: "인공위성",
        meaning: "인공위성 양쪽의 태양 전지판이 몸체를 축으로 접혔다 펼쳐집니다.",
        color: "#486E88",
        duration_ms: 2440,
        origin: "12px 12px",
        frames: "0%,100%{transform:scaleX(1)}43%,57%{transform:scaleX(.64)}",
        geometry: r##"
<g transform="rotate(-24 12 12)"><g class="part"><path d="M4 12h16" stroke-width="1.4"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2 8.6h6v6.8H2Zm2.4 1.1v1.6H3.2v1h1.2v1.8h1.1v-1.8h1.3v-1H5.5V9.7ZM16 8.6h6v6.8h-6Zm2.4 1.1v1.6h-1.2v1h1.2v1.8h1.1v-1.8h1.3v-1h-1.3V9.7Z"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M9.5 8.1h5v7.8h-5Zm1.4 1.5v2.2h2.2V9.6Z"/>
<path d="M12 8V5.7m-2.6-2c.4 2.8 4.7 2.8 5.2 0M12 16v2.5m-1.6 1.2h3.2" stroke-width="1.35"/></g>"##,
    },
    Illustration {
        name: "radio-dish",
        label: "전파 망원경",
        meaning: "받침대 위에서 접시 안테나가 기울며 하늘을 훑습니다.",
        color: "#477775",
        duration_ms: 2580,
        origin: "11.5px 14.8px",
        frames: "0%,100%{transform:rotate(-10deg)}48%,60%{transform:rotate(14deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" d="M9.6 14.2h3.3l1.8 5.2h2.4v1.8H6v-1.8h2.4Z"/>
<g class="part"><path fill="currentColor" stroke="none" d="M4.1 6.1 19 13.3c-3.4 3.9-8.1 4.2-11.4 1.2-2.6-2.3-3.7-5.2-3.5-8.4Z"/>
<path d="m6 6.9 9.7-2.3 1.8 7.7" stroke-width="1.25"/><circle cx="15.7" cy="4.6" r="1.4" fill="currentColor" stroke="none"/></g>"##,
    },
    Illustration {
        name: "comet",
        label: "혜성",
        meaning: "혜성이 긴 꼬리를 끌며 별 사이를 비스듬히 가로지릅니다.",
        color: "#7E5D78",
        duration_ms: 1910,
        origin: "9px 15px",
        frames: "0%,100%{transform:translate(1.1px,-1.1px)}54%{transform:translate(-1.3px,1.2px)}",
        geometry: r##"
<path fill="currentColor" stroke="none" d="m4.5 2.4.7 1.6 1.6.7-1.6.7-.7 1.6-.7-1.6-1.6-.7 1.6-.7Zm14.6 13.8.7 1.6 1.6.7-1.6.7-.7 1.6-.7-1.6-1.6-.7 1.6-.7Z"/>
<g class="part" fill="currentColor" stroke="none"><path fill-rule="evenodd" d="M19.9 3.3c-1.6 3.8-3.3 6-5.2 8.2l3.4-1.4c-2.3 3.5-5.7 7.7-8.3 9-2.4 1.3-5 .4-5.9-1.8-1.1-2.5.1-5 2-6.2 2.3-1.4 4.4-2.5 7.3-5.6l-2.1 4.1c3.4-1.7 5.8-4.3 8.8-6.3ZM5.6 15.5c0 1.3 1.1 2.2 2.3 2.1 1.1-.1 1.9-1 1.8-2.2s-1.1-2.1-2.3-2c-1.1.1-1.8 1.1-1.8 2.1Z"/></g>"##,
    },
    Illustration {
        name: "space-capsule",
        label: "귀환 캡슐",
        meaning: "귀환 캡슐 위에 펼쳐진 낙하산이 좌우로 살랑입니다.",
        color: "#925C48",
        duration_ms: 2280,
        origin: "12px 15px",
        frames: "0%,100%{transform:rotate(-7deg)}50%{transform:rotate(7deg)}",
        geometry: r##"
<g class="part"><path fill="currentColor" stroke="none" fill-rule="evenodd" d="M3.8 8.9c.7-3.8 3.7-6.4 8.2-6.4s7.5 2.6 8.2 6.4c-1.3-.8-2.7-.8-4.1.1-1.4-.9-2.8-.9-4.1.1-1.5-1-2.8-1-4.1-.1-1.4-.9-2.8-.9-4.1-.1Zm7.3-4.8C9.7 4.6 9 5.9 8.8 7.3h.9c.2-1.1.7-2.3 1.4-3.2Z"/>
<path d="m4.4 9 7.6 6m7.6-6L12 15M8.1 9.4l3.9 5.4 3.9-5.4" stroke-width="1.1"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M10 14.5h4l3.8 5.6c-2.5 2.4-9.1 2.4-11.6 0Zm.5 1.5-.6 1.8h4.2l-.6-1.8Z"/>"##,
    },
    Illustration {
        name: "solar-eclipse",
        label: "일식",
        meaning: "가려진 태양의 테두리에서 다이아몬드 링처럼 밝은 점이 반짝입니다.",
        color: "#92633B",
        duration_ms: 2360,
        origin: "16.9px 7px",
        frames: "0%,100%{transform:scale(.55);opacity:.6}45%,57%{transform:scale(1.12);opacity:1}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M12 4.3a7.7 7.7 0 1 1 0 15.4 7.7 7.7 0 1 1 0-15.4Zm-.6 2.2a6.2 6.2 0 1 0 0 12.4 6.2 6.2 0 0 0 0-12.4Z"/>
<path d="m2.2 12 .9-.1m.8 6 .9-.5m7.1 4.3.1-1m7.3-3.2.9.6M7.5 3.8l-.5-.9" stroke-width="1.15"/>
<path class="part" fill="currentColor" stroke="none" d="m16.9 2.7 1.2 2.9L21.2 7l-3.1 1.3-1.2 3-1.2-3-3.1-1.3 3.1-1.4Z"/>"##,
    },
    Illustration {
        name: "refractor-telescope",
        label: "굴절 망원경",
        meaning: "삼각대에 올린 굴절 망원경이 고개를 들어 하늘을 향합니다.",
        color: "#526D89",
        duration_ms: 2410,
        origin: "12.3px 12.1px",
        frames: "0%,100%{transform:rotate(4deg)}52%,65%{transform:rotate(-13deg)}",
        geometry: r##"
<path d="M12.3 11.6v4.6m0-.5L7.7 21m4.6-5.3 4.6 5.3m-4.6-5.3V21" stroke-width="1.6"/>
<g class="part"><g transform="rotate(-22 12 10)">
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M6.8 9h4V8h7.5v5.1h-7.5v-.9h-4Z"/>
<path d="M4.1 10.5h2.6m-2.6-1.2v2.5m15.7-4.5v6.4" stroke-width="1.75"/></g></g>
<circle cx="12.3" cy="12.2" r="1.45" fill="currentColor" stroke="none"/>"##,
    },
];
