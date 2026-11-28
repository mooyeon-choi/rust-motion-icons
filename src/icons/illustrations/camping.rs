use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "dome-tent",
        label: "돔 텐트",
        meaning: "텐트 입구의 천이 옆으로 걷혔다가 다시 덮입니다.",
        color: "#497367",
        duration_ms: 2240,
        origin: "8.6px 17px",
        frames: "0%,18%,100%{transform:scaleX(1)}50%,68%{transform:scaleX(.22)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.1 19.6C3.5 12.6 6.4 5.4 12 4.4c5.4.5 9 8.6 10 15.2Zm5.9-1.7h8.1c-.7-3.4-2.1-5.9-4.2-8.2-1.9 2.4-3.2 4.9-3.9 8.2ZM5.1 15.1c1.1-3.8 2.5-6.6 5.3-8.7-1.9 2.5-3 5.5-3.8 8.7Zm11.6-5c1.2 2.5 1.8 4.8 2.2 7.4h1.3c-.6-3-1.8-5.7-3.5-7.4Z"/>
<path class="part" fill="currentColor" stroke="none" d="M8.6 17.5c.7-2.5 1.8-4.9 3.3-6.7 1.5 1.9 2.6 4.2 3.3 6.7Z"/>
<path d="M2.5 20.9h19" stroke-width="1.45"/>"##,
    },
    Illustration {
        name: "campfire",
        label: "모닥불",
        meaning: "엇갈린 장작 위로 불꽃이 길어지고 옆으로 일렁입니다.",
        color: "#A45034",
        duration_ms: 1430,
        origin: "12px 16.7px",
        frames: "0%,100%{transform:scale(.95,.89) skewX(-4deg)}34%{transform:scale(.91,1.02) skewX(4deg)}71%{transform:scale(1.06,.94) skewX(-7deg)}",
        geometry: r##"
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M12.2 2.5c1 4.3 5.1 5.1 4.5 9.3 1-.7 1.4-1.8 1.4-3.1 2.6 4.3.3 8.7-5.7 9-4.5.2-7.3-2.1-7.1-5.6.1-2.3 1.8-4.3 2.4-5.5.1 1.8.6 2.5 1.3 3.1 2.1-2.1 2.8-4.7 3.2-7.2Zm.4 8c-.2 1.7-2.7 2.8-2.5 4.2.1.8.9 1.3 2 1.2 1.9 0 2.7-1.2 2.4-2.2-.4-1.2-1.2-1.6-1.9-3.2Z"/>
<path d="m4 17.5 15 4m-13.9-.1 5.3-1.5m4.9-1.3 4.7-1.4" stroke-width="2.05"/>"##,
    },
    Illustration {
        name: "camping-lantern",
        label: "캠핑 랜턴",
        meaning: "고리에 걸린 랜턴이 손잡이를 축으로 가볍게 흔들립니다.",
        color: "#8A6935",
        duration_ms: 2200,
        origin: "12px 4px",
        frames: "0%,100%{transform:rotate(-8deg)}47%,55%{transform:rotate(8deg)}",
        geometry: r##"
<path d="M12 2.1v2.2" stroke-width="1.45"/>
<g class="part"><path d="M8.3 9.3V7.5a3.7 3.7 0 0 1 7.4 0v1.8" stroke-width="1.4"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m8.2 8.8-1.6 1.7v1.1h1l-.9 5.3.5 1.4-1.3 1.8v1.2h12.2v-1.2l-1.3-1.8.5-1.4-.9-5.3h1v-1.1l-1.6-1.7Zm.9 2.8h5.8l.7 5-.6 1.2H9l-.6-1.2Z"/>
<path fill="currentColor" stroke="none" d="M12.2 12.5c.1 1.5 1.7 1.9 1.6 3.2 0 .8-.7 1.3-1.8 1.3-.9 0-1.7-.5-1.7-1.3s.9-1.9 1.9-3.2Z"/></g>"##,
    },
    Illustration {
        name: "sleeping-bag",
        label: "침낭",
        meaning: "누비 침낭의 옆선을 따라 지퍼 손잡이가 오르내립니다.",
        color: "#596E89",
        duration_ms: 2130,
        origin: "17px 11px",
        frames: "0%,15%,100%{transform:translateY(0)}51%,65%{transform:translateY(6.2px)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M5.1 8.4c0-4 2.9-6.4 6.4-6.4 3.8 0 6.3 2.3 6.3 6.3v8.2c0 3.6-1.9 5.7-5.3 5.7h-2.4c-2.9 0-5-2.1-5-5.5Zm2.2-.3c.3 1.5 2.1 2 4.3 2s3.7-.6 4.1-2c-.1-2.2-1.8-4.1-4.1-4.1S7.4 5.9 7.3 8.1Zm.1 3.8v1.3c2.3.9 5 .9 7.4-.1v-1.3c-2.5 1-5 1-7.4.1Zm0 4v1.3c2 .9 4.8 1 7.4 0v-1.3c-2.4.9-5.2 1-7.4 0Z"/>
<path class="part" d="m17.2 8.5 2 1.2-.5 2.3" stroke-width="1.65"/>"##,
    },
    Illustration {
        name: "hammock",
        label: "해먹",
        meaning: "두 기둥에 매단 해먹이 아래로 처졌다가 살며시 올라옵니다.",
        color: "#477C77",
        duration_ms: 2420,
        origin: "12px 8.4px",
        frames: "0%,100%{transform:scaleY(.82)}48%,62%{transform:scaleY(1.1)}",
        geometry: r##"
<path d="m2.8 20.9 1.3-16m17 16L19.8 4.9" stroke-width="2"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M3.7 7.9c5.3 6 10.6 6.8 16.3-.3-1.3 7.1-4.4 10.3-8.3 10.3-3.3 0-6.2-3.3-8-10Zm3.5 4.3c1.6 2.7 3.3 4 5.2 4 1.8 0 3.6-1.2 4.8-3.7-3.3 3.1-6.9 3.1-10-.3Z"/>
<path d="m2.8 8.1 2.1.3m14.1-.2 2.1-.3" stroke-width="1.25"/>"##,
    },
    Illustration {
        name: "hiking-boot",
        label: "등산화",
        meaning: "등산화가 뒤꿈치를 딛고 앞코를 들었다가 바위 위에 내려놓습니다.",
        color: "#8A6044",
        duration_ms: 1780,
        origin: "5px 16.9px",
        frames: "0%,18%,100%{transform:rotate(0deg)}48%,62%{transform:rotate(-12deg)}",
        geometry: r##"
<path d="m2.5 21.1 4.4-2.3 3.7.8 3.3-1.3 3.7 1.5 3.8-.1" stroke-width="1.4"/>
<g class="part" fill="currentColor" stroke="none"><path fill-rule="evenodd" d="M4.6 4.9h3.6l.8 2.4h2.2l1.5 3.9 2.7 1.8 3.2-.1c1.4.1 2.4 1.2 2.4 2.8-2.1.9-4.6 1.1-6.5.7l-5.2-1-5.6.4ZM6.3 7.1v2h1.6l-.5-2Zm4 2.8-.9 1 2.2 1.5.9-1Zm2.5 2.7-.8 1 2.3 1.2.6-1Z"/>
<path d="m3.5 16.4 5.6-.4 5.2 1c2.2.4 4.9.1 7-.8l.3 1.6-2 .8-.8-.1-.4.4-2.6.2-.6-.5-.8.3-3.6-.9-2.7-.5-3.1.4-.3-.4-1.3.2Z"/></g>"##,
    },
    Illustration {
        name: "binoculars",
        label: "쌍안경",
        meaning: "두 대물렌즈의 표면을 따라 반사광이 비스듬히 움직입니다.",
        color: "#58627C",
        duration_ms: 1830,
        origin: "12px 15px",
        frames: "0%,100%{transform:translate(-.65px,.75px);opacity:.65}48%,62%{transform:translate(.8px,-.65px);opacity:1}",
        geometry: r##"
<g fill="currentColor" stroke="none" fill-rule="evenodd"><path d="M2.2 14.5 5.8 5.7l.4-1.5h3.3l.2 2 1.2 8.5c.4 3.1-1.2 5.7-4.3 5.7-3.5 0-5.6-2.6-4.4-5.9Zm1.3 1.6a3 3 0 1 0 6 0 3 3 0 1 0-6 0Z"/><path d="m13.1 14.7 1.2-8.5.2-2h3.3l.4 1.5 3.6 8.8c1.2 3.3-.9 5.9-4.4 5.9-3.1 0-4.7-2.6-4.3-5.7Zm1.3 1.4a3 3 0 1 0 6 0 3 3 0 1 0-6 0Z"/><path d="M9.5 9.8h5v2.3h-5Z"/></g>
<g class="part" stroke-width="1.05"><path d="m5.6 16.7 1.6-1.5m9.3 1.5 1.6-1.5"/></g>"##,
    },
    Illustration {
        name: "enamel-kettle",
        label: "법랑 주전자",
        meaning: "손잡이가 둥근 법랑 주전자가 컵을 향해 기울어집니다.",
        color: "#516E81",
        duration_ms: 2370,
        origin: "14px 12px",
        frames: "0%,18%,100%{transform:rotate(3deg)}50%,66%{transform:rotate(-17deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2 16.6h5.3v.7H8c1.7 0 1.6 2.9-.4 2.9h-.8l-.3 1.4H3Zm5.2 1.6-.2 1h.5c.6 0 .8-1 .1-1Z"/>
<g class="part"><path d="M9.7 11.5V8.8c0-3.3 1.6-4.8 4.6-4.8 2.8 0 4.7 1.5 4.7 4.8v2.5" stroke-width="1.35"/><path d="M12.7 4.1c.9-.3 2.1-.3 3.2 0" stroke-width="2.1"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M10.5 10.9h8.4c1.5 1.8 2.4 4.1 2.6 6.2.2 1.7-1.3 2.8-3.4 2.8h-5.5c-2.4 0-4-1.1-4.1-3.5l-1.7-1.8-1.7-1.2-.7-2.1 3.1.2 1.7 1.5Zm.2 4.4c.3 1.6 1.1 2.6 2.2 3.1l.5-.9c-.8-.5-1.3-1.3-1.4-2.5Z"/><path d="M10.6 9.6h8.1m-4.8-1.2h1.6" stroke-width="1.25"/></g>"##,
    },
];
