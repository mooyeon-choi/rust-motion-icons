use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "writing-pencil",
        label: "연필",
        meaning: "뾰족한 연필심이 종이 위에 흑연선을 긋습니다.",
        color: "#885A27",
        duration_ms: 1600,
        origin: "7px 19.5px",
        frames: "0%,100%{transform:translate(0,0)}54%{transform:translateX(2.6px)}72%{transform:translate(2.2px,-.45px) rotate(-2deg)}",
        geometry: r##"
<path d="M2.3 20h4.9" stroke-width="1.3"/>
<g class="part"><path d="M3.2 19.9h4" stroke-width="1.25"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m6.8 20.2 1.1-6.5 6.8-10.6c.7-1 1.5-1.2 2.5-.6l1.5 1c1 .6 1.1 1.5.5 2.5l-6.9 10.5Zm3-6.4-.7 3.2 2.5-2.1Zm1.1-1.7.9.5 4-6.2-.9-.6Zm4.2-7.6 2.4 1.6.6-.9-2.4-1.6Z"/></g>"##,
    },
    Illustration {
        name: "eraser",
        label: "지우개",
        meaning: "지우개가 지우개 가루 위에서 앞뒤로 움직입니다.",
        color: "#9D5C70",
        duration_ms: 1200,
        origin: "9px 15.6px",
        frames: "0%,100%{transform:translate(-1px,.2px) rotate(-3deg)}42%,54%{transform:translate(1px,-.7px) rotate(5deg)}",
        geometry: r##"
<path d="m3.3 20.6 1.6-.3m2.3 1 .8-.2m3.4-.7 2 .1" stroke-width="1.3"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="m3.7 12.8 9.7-9.2c.7-.7 1.8-.7 2.5.1l4.6 4.9c.7.7.6 1.8-.1 2.5L11.8 19H7.9l-4.3-4.5c-.5-.5-.5-1.2.1-1.7Zm1.5 1 3.4 3.6h2.4l2.2-2.2-4.8-4.6Zm4.7-4.4 4.6 4.6 1.1-1.1-4.6-4.6Z"/>"##,
    },
    Illustration {
        name: "spiral-notebook",
        label: "스프링 노트",
        meaning: "스프링 노트의 줄이 그어진 낱장이 제본 고리 쪽으로 넘어갑니다.",
        color: "#426C88",
        duration_ms: 2060,
        origin: "7.1px 11px",
        frames: "0%,16%,100%{transform:scaleX(1)}55%,62%{transform:scaleX(.22) skewY(-4deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M5.9 2.4h12.9c1.1 0 1.9.8 1.9 1.8v15.9c0 1-.8 1.8-1.9 1.8H5.9c-.9 0-1.6-.6-1.6-1.6V4c0-.9.7-1.6 1.6-1.6Zm1.1 2v15.3h11.8V4.4Z"/>
<g class="part"><path d="M7.2 4.1h10.5v14.4H7.2Z" stroke-width="1.1"/><path d="M9.4 8.5h5.8m-5.8 3.2h5.2m-5.2 3.2h3.3" stroke-width="1.35"/></g>
<path d="M3.2 5.6H6m-2.8 4.2H6m-2.8 4.1H6m-2.8 4.2H6" stroke-width="1.85"/>"##,
    },
    Illustration {
        name: "school-backpack",
        label: "책가방",
        meaning: "책가방 앞주머니에 달린 지퍼 손잡이가 좌우로 흔들립니다.",
        color: "#426D68",
        duration_ms: 1530,
        origin: "14.8px 13px",
        frames: "0%,100%{transform:rotate(-24deg)}48%{transform:rotate(26deg)}",
        geometry: r##"
<path d="M9.6 5.4V4.7a2.4 2.4 0 0 1 4.8 0v1.2" stroke-width="1.6"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M4.4 11.1c.2-4.3 3.1-7 7.6-7s7.4 2.7 7.6 7l.5 8.3c.1 1.5-.9 2.5-2.5 2.5H6.4c-1.6 0-2.6-1-2.5-2.5Zm2.1-.6C7.2 8 9.1 6.6 12 6.6s4.8 1.4 5.5 3.9c-1.3-1.7-3.1-2.5-5.5-2.5s-4.2.8-5.5 2.5Zm.3 3.3v4.4c0 .9.6 1.5 1.5 1.5h7.4c.9 0 1.5-.6 1.5-1.5v-4.4c0-.9-.6-1.4-1.5-1.4H8.3c-.9 0-1.5.5-1.5 1.4Z"/>
<path d="M7.9 14h5.3" stroke-width="1.25"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M14.8 12.9c.3 0 .6.3.7.6l.8 3a1.4 1.4 0 1 1-2.7 0l.6-3c.1-.3.3-.6.6-.6Zm.1 3.1-.3 1.2h.7Z"/>"##,
    },
    Illustration {
        name: "drawing-compass",
        label: "제도용 컴퍼스",
        meaning: "컴퍼스의 바늘 다리는 고정되고 연필 다리가 바깥으로 벌어집니다.",
        color: "#505E7D",
        duration_ms: 1740,
        origin: "11.8px 7.1px",
        frames: "0%,100%{transform:rotate(8deg)}48%,62%{transform:rotate(-12deg)}",
        geometry: r##"
<path d="M11.8 2.2v2.9" stroke-width="2"/>
<path fill="currentColor" stroke="none" d="m10.8 7.7 2 1-6.6 11-2.4 2.2.8-3.3Z"/>
<g class="part"><path fill="currentColor" stroke="none" d="m11.3 8.2 2-1.2 4.8 9.5-2.7 1.3Zm4.7 10.6 2.5-1.2.2 4Z"/><path d="m15.5 15.9 2.8-1.2" stroke-width="1.5"/></g>
<circle cx="11.8" cy="7.1" r="2.45" stroke-width="1.7"/><circle cx="11.8" cy="7.1" r=".65" stroke="none" fill="currentColor"/>"##,
    },
    Illustration {
        name: "set-square",
        label: "삼각자",
        meaning: "눈금이 새겨진 삼각자가 기준선을 따라 옆으로 미끄러집니다.",
        color: "#336E81",
        duration_ms: 1800,
        origin: "10px 18px",
        frames: "0%,100%{transform:translateX(-1.3px)}50%,65%{transform:translateX(2.2px)}",
        geometry: r##"
<path d="M2.1 21.4h19.8" stroke-width="1.2"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M3.7 3.1c0-.8.8-1 1.3-.5l14.7 15.2c.5.6.3 1.3-.6 1.3H4.4c-.5 0-.7-.2-.7-.7Zm3.2 6v6.5h6.2Zm-.7 8.1v1.9h.9v-1.9Zm3 .4v1.5h.9v-1.5Zm3.2-.4v1.9h.9v-1.9Zm3.1.4v1.5h.9v-1.5Z"/>"##,
    },
    Illustration {
        name: "pencil-sharpener",
        label: "연필깎이",
        meaning: "연필깎이의 칼날에서 얇은 나무 부스러기가 말려 올라옵니다.",
        color: "#69623D",
        duration_ms: 1920,
        origin: "12.1px 9px",
        frames: "0%,100%{transform:scale(.72,.55) rotate(-12deg)}51%,65%{transform:scale(1.06,1) rotate(9deg)}",
        geometry: r##"
<path class="part" d="M12.2 10c-3.4-2-4-4.6-1.5-5.5 2.5-1 3.7 1.5 2.4 2.1-1.2.7-2.2-.4-1.7-1.9.5-1.6 2.6-2.4 4.8-1.6" stroke-width="1.55"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m2.1 12.7 11.4-5.4 8.1 3.2.3 6.7-12.1 5-7.4-3.5Zm2.2.1 5.9 2.4 9.3-4.1-5.8-2.2Zm6.9 3.7v3.2l8.9-3.7-.1-3.3Zm-7.1-1.2c-.5.4-.3 1.5.5 2.3s1.8 1 2.2.5c.5-.5.2-1.5-.6-2.3s-1.6-1-2.1-.5Z"/>
<path d="m9.2 12.5 5-2.2" stroke-width="1.25"/><circle cx="14.9" cy="11.9" r=".65" fill="currentColor" stroke="none"/>"##,
    },
    Illustration {
        name: "glue-stick",
        label: "딱풀",
        meaning: "뚜껑이 열린 딱풀의 둥근 심이 통 밖으로 올라왔다 내려갑니다.",
        color: "#577342",
        duration_ms: 1760,
        origin: "9px 11px",
        frames: "0%,100%{transform:translateY(1.7px)}46%,62%{transform:translateY(-2px)}",
        geometry: r##"
<g class="part"><path d="M5.9 11V7c0-1.1 1.4-1.7 3.3-1.7s3.3.6 3.3 1.7v4" stroke-width="1.65"/><path d="M6.4 7.3c1.5.8 4 .8 5.6 0" stroke-width="1.15"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M4.5 9.5h9.4v10.9c0 1-.7 1.5-1.7 1.5h-6c-1 0-1.7-.5-1.7-1.5Zm1.6 2v1.2h6.2v-1.2Zm.1 7.3v1.3h1v-1.3Zm2.5 0v1.3h1v-1.3Zm2.5 0v1.3h1v-1.3Z"/>
<path d="M16.1 20.5v-5.9c0-2 5.4-2 5.4 0v5.9c0 1.4-5.4 1.4-5.4 0Z" stroke-width="1.45"/>"##,
    },
    Illustration {
        name: "safety-scissors",
        label: "안전가위",
        meaning: "안전가위의 둥근 날이 벌어졌다 맞물립니다.",
        color: "#925747",
        duration_ms: 1270,
        origin: "12px 12.1px",
        frames: "0%,100%{transform:rotate(-6deg)}52%,66%{transform:rotate(20deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" d="M7.4 17.6 16.6 4.1c.5-.7 1.2-.8 1.7-.3.6.7.2 1.9-.3 2.9L9.5 18.2Z"/>
<ellipse cx="7.2" cy="18.3" rx="2.9" ry="3.2" transform="rotate(32 7.2 18.3)" stroke-width="1.95"/>
<g class="part"><path fill="currentColor" stroke="none" d="M16.3 18.3 5.1 5.6c-.5-.7-.6-1.5 0-2 .8-.6 1.8.1 2.4.8L18 16.8Z"/>
<ellipse cx="16.4" cy="17.5" rx="2.75" ry="2.9" transform="rotate(-32 16.4 17.5)" stroke-width="1.95"/></g>
<circle cx="12" cy="12.1" r="1.5" fill="currentColor" stroke="none"/>"##,
    },
    Illustration {
        name: "stapler",
        label: "스테이플러",
        meaning: "스테이플러의 윗부분이 받침대에 놓인 종이를 누릅니다.",
        color: "#556387",
        duration_ms: 1450,
        origin: "18px 16.4px",
        frames: "0%,18%,100%{transform:rotate(0deg)}47%,59%{transform:rotate(-17deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.4 18.2h13l1-3.5c.6-1.6 2.3-2.1 3.8-1.4 1 .5 1.6 1.4 1.6 2.7v4.4H3.5c-.7 0-1.1-.4-1.1-1.1ZM18 15.4a1 1 0 1 0 0 2 1 1 0 0 0 0-2Z"/>
<path d="m2.3 15.4 9.7 1.1m-9.7.8h8.3" stroke-width="1.15"/>
<g class="part"><path fill="currentColor" stroke="none" fill-rule="evenodd" d="m4.7 5.4 13 4.1c1.6.5 2.8 1.9 3 3.6l.3 2.2-17-4.8.1-3.9c0-.8.1-1.2.6-1.2Zm1.2 3.2 10.3 3.1-.3.9-10.1-2.9Z"/>
<path d="m5.6 10.8-.2 1.3 10.4 2.7" stroke-width="1.5"/></g>"##,
    },
    Illustration {
        name: "highlighter",
        label: "형광펜",
        meaning: "형광펜의 넓적한 펜촉이 글 아래로 굵은 밑줄을 긋습니다.",
        color: "#837025",
        duration_ms: 1730,
        origin: "9.4px 19.2px",
        frames: "0%,100%{transform:translate(0,0)}58%{transform:translateX(3.4px)}76%{transform:translate(3px,-1px) rotate(6deg)}",
        geometry: r##"
<path d="M2.9 11.7h5.5m-5.5 3.2h3.9" stroke-width="1.35"/>
<g fill="currentColor" stroke="none" opacity=".5"><path d="M2.2 19h6.1v2.1H2.2Z"/><path class="part" d="M3.5 19h5.6v2.1H3.5Z"/></g>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="m7.1 18.2.6-3.9-.4-1.3 3.5-9.9c.3-.7.8-1 1.5-.8l4.9 1.6c.9.3 1.1.8.8 1.6l-3.7 10.2-1.8.9-1.2 2.6-4.9 1.1Zm2.5-4.1 3.2 1.1.4-1.1-3.2-1.1Zm1.8-3.1 1 .3 2.4-6.6-1-.3Z"/>"##,
    },
    Illustration {
        name: "pencil-case",
        label: "필통",
        meaning: "열린 필통에서 연필 두 자루가 올라왔다 내려갑니다.",
        color: "#6C567B",
        duration_ms: 1860,
        origin: "12.8px 13px",
        frames: "0%,100%{transform:translateY(1.5px)}48%,62%{transform:translateY(-1.7px) rotate(4deg)}",
        geometry: r##"
<g class="part" fill="currentColor" stroke="none"><path fill-rule="evenodd" d="m7.2 15.1-.4-8.9L8 3.8l1.8 2.3.5 9Zm.8-8.5 1 .1L8.3 5.6Z"/><path fill-rule="evenodd" d="m12.2 14.8 2.4-7.3 2.6-2.3.4 3.5-2.5 7Zm3.3-6.9 1 .4-.1-1.3Z"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.5 11.9c.4-.7 1.1-1 2.1-1l14.8-.3c1.3 0 2.1.6 2.4 1.5l.1 1.8-1.5 5.6c-.2.9-.8 1.5-2 1.5H5.5c-1.3 0-2-.7-2.2-1.7l-1.4-5.5c-.1-.7.1-1.4.6-1.9Zm1.1.6.1 1.8 15.9-.6.3-1.7Zm10.7 4.6-.3 1.3h3.6l.3-1.3Z"/>
<path d="m4.2 14.4 1 2.1" stroke-width="1.45"/>"##,
    },
];
