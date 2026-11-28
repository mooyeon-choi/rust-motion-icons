use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "tea-cup",
        label: "찻잔",
        meaning: "찻잔 위로 두 줄기의 김이 피어오릅니다.",
        color: "#805337",
        duration_ms: 2050,
        origin: "10px 8px",
        frames: "0%,100%{transform:translate(0,.5px)}52%{transform:translate(.8px,-1.4px) rotate(6deg)}",
        geometry: r##"
<g class="part" stroke-width="1.35"><path d="M7.9 8.3c-1.9-1.8 1.7-2.7.2-4.8m4.2 4.7c-1.6-1.6 1.9-3 .5-5"/></g>
<path d="M16.6 11.2h2.2c3.6 0 2.9 4.9-2.9 5.1" stroke-width="1.8"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.9 9.9h14.8l-.7 4.4c-.4 2.5-1.7 4.1-4.1 4.7H7.7C5.1 18.2 4 16.6 3.6 14Zm2.2 1.6.3 1.6h9.7l.3-1.6Z"/>
<path d="M2.4 20c1.6 1.2 4.2 1.6 8 1.6s6.7-.5 8.6-1.7" stroke-width="1.45"/>"##,
    },
    Illustration {
        name: "desk-lamp",
        label: "책상 스탠드",
        meaning: "고정된 스탠드 팔 끝에서 갓이 기울어집니다.",
        color: "#456563",
        duration_ms: 1700,
        origin: "13px 6px",
        frames: "0%,100%{transform:rotate(-4deg)}45%,60%{transform:rotate(16deg)}",
        geometry: r##"
<path d="M7.2 19.6 3.8 12.4 13 6" stroke-width="2.1"/>
<path fill="currentColor" stroke="none" d="M2.2 21.9c.3-1.9 1.6-3 3.7-3h3.2c2.3 0 3.8 1.2 4 3Z"/>
<circle cx="3.8" cy="12.4" r="1.45"/>
<g class="part"><path fill="currentColor" stroke="none" fill-rule="evenodd" d="m11.8 6.8 2.8-3.2c.9-.9 2-.6 2.6.2l.6 1c2.4.4 3.4 2.6 3.2 5.1l-7.3 3.7c-1.7-1.9-2.1-4.1-.7-5.9Zm3.1 4.2.5.9 4.1-2-.4-1Z"/>
<path d="M16.4 12.8c.8 1.2 3.1 0 2.7-1.4" stroke-width="1.3"/></g>"##,
    },
    Illustration {
        name: "record-player",
        label: "턴테이블",
        meaning: "톤암 아래에서 홈이 새겨진 레코드판이 회전합니다.",
        color: "#5C5276",
        duration_ms: 2300,
        origin: "9.1px 12px",
        frames: "from{transform:rotate(0deg)}to{transform:rotate(360deg)}",
        geometry: r##"
<rect x="1.7" y="4.1" width="20.6" height="15.9" rx="2.2"/>
<g class="part" fill="currentColor" stroke="none"><path fill-rule="evenodd" d="M9.1 6.1a5.9 5.9 0 1 1 0 11.8 5.9 5.9 0 0 1 0-11.8Zm0 4.2a1.7 1.7 0 1 0 0 3.4 1.7 1.7 0 0 0 0-3.4Zm-4.5 1.3c.1-2 1.4-3.5 3.3-4l.3 1.2c-1.2.4-2.2 1.4-2.4 2.9Zm8.9.8c-.2 1.9-1.4 3.4-3 3.9l-.4-1.1c1.2-.5 2.1-1.6 2.2-2.9Z"/><circle cx="9.1" cy="12" r=".48"/></g>
<circle cx="18.8" cy="7.5" r="1.35" fill="currentColor" stroke="none"/>
<path d="m18.8 7.5-1.1 7.1-2.3 1.8" stroke-width="1.4"/>
<path d="m15.3 16.4-.9.7" stroke-width="2.7"/>"##,
    },
    Illustration {
        name: "wind-chime",
        label: "유리 풍경",
        meaning: "유리 종 아래에 매달린 종이 조각이 흔들립니다.",
        color: "#357084",
        duration_ms: 1900,
        origin: "12px 10.9px",
        frames: "0%,100%{transform:rotate(-9deg)}48%{transform:rotate(15deg)}",
        geometry: r##"
<path d="M12 1.7v2.7" stroke-width="1.25"/>
<g class="part"><path d="M12 10.9v6.1" stroke-width="1.2"/><circle cx="12" cy="14" r="1.05" fill="currentColor" stroke="none"/>
<path fill="currentColor" stroke="none" d="m9.8 16.2 4.2.7-.4 5.7-4.1-1.1Z"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M4.4 11.9c.1-4.8 3.1-8.1 7.6-8.1s7.5 3.6 7.6 8.1c-2.5 2.6-12.6 2.6-15.2 0Zm2.2-.4c2.6 1.3 8.2 1.3 10.8 0-2.5-1.4-8.2-1.4-10.8 0ZM7 9.1l1.4-.3A4.6 4.6 0 0 1 11.1 6l-.3-1.1C8.8 5.3 7.4 7.1 7 9.1Z"/>"##,
    },
    Illustration {
        name: "metronome",
        label: "메트로놈",
        meaning: "추가 달린 진자가 좌우로 박자를 셉니다.",
        color: "#795033",
        duration_ms: 1080,
        origin: "12px 16.7px",
        frames: "0%,100%{transform:rotate(-24deg)}50%{transform:rotate(24deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M9.1 2.6c.1-.5.5-.8 1.1-.8h3.5c.6 0 1 .3 1.2.8l4.8 16.8v2.5H4.4v-2.5Zm1.6 1.1L6.9 17.9h10.2L13.3 3.7Zm-2.8 16 .3.9h7.6l.3-.9Z"/>
<g class="part"><path d="M12 16.7V3.8" stroke-width="1.2"/>
<path fill="currentColor" stroke="none" d="m10.3 8.1 3.4-.1.5 3.2-4.4.1Z"/></g>
<circle cx="12" cy="16.7" r="1.4" fill="currentColor" stroke="none"/>"##,
    },
    Illustration {
        name: "toaster",
        label: "토스터",
        meaning: "식빵 한 장이 토스터에서 튀어 올랐다 내려옵니다.",
        color: "#935539",
        duration_ms: 1650,
        origin: "10px 10px",
        frames: "0%,35%,100%{transform:translateY(.8px)}50%{transform:translateY(-2.2px) rotate(-4deg)}66%{transform:translateY(-1.2px)}82%{transform:translateY(.8px)}",
        geometry: r##"
<g class="part"><path d="M5.9 12.2V7.8c-1.5-.3-1.5-2.4.2-3.1 1.2-.6 2.6-.5 3.5-.2 1.1-.6 3.5-.8 5 .1 1.5.9 1.5 2.6 0 3.2v4.4Z" stroke-width="1.55"/>
<path d="m8.2 8.8 2.6-2.6m.4 3.1 1.7-1.7" stroke-width="1.05"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M6.3 10.2h8.5c2.8 0 4.7 1.8 4.7 4.6v5.7H2v-5.7c0-2.8 1.5-4.6 4.3-4.6Zm-1 2.1-.6 1.2h11.5l-.6-1.2Zm9.5 2.9a1.65 1.65 0 1 0 0 3.3 1.65 1.65 0 0 0 0-3.3Z"/>
<path d="M4.6 20.3v1m12.2-1v1m2.7-5.5h2v-2.5h-1.2" stroke-width="1.4"/>"##,
    },
];
