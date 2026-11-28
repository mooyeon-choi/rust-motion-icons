use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "bicycle",
        label: "자전거",
        meaning: "두 바퀴 사이에서 크랭크에 달린 페달이 한 바퀴 돕니다.",
        color: "#366D72",
        duration_ms: 1550,
        origin: "11px 15.3px",
        frames: "from{transform:rotate(0deg)}to{transform:rotate(360deg)}",
        geometry: r##"
<g stroke-width="1.65"><circle cx="5.6" cy="15.9" r="3.5"/><circle cx="18.4" cy="15.9" r="3.5"/></g>
<path d="m5.6 15.9 3.3-6.3 2.1 5.7-5.4.6Zm3.3-6.3 6.6-.9-4.5 6.6m7.4.6L15 5.8h2.9" stroke-width="1.35"/>
<path d="m8.9 9.6-.8-2.4m-2.1-.3 3.8.4" stroke-width="1.65"/>
<circle cx="11" cy="15.3" r="1.55" fill="currentColor" stroke="none"/>
<g class="part"><path d="m11 15.3 1.8 3.3" stroke-width="1.25"/><path d="M11.4 18.6h3" stroke-width="1.8"/></g>"##,
    },
    Illustration {
        name: "city-bus",
        label: "시내버스",
        meaning: "시내버스 앞바퀴 뒤의 승차문이 옆으로 접혔다 닫힙니다.",
        color: "#3B728B",
        duration_ms: 2250,
        origin: "12.25px 10px",
        frames: "0%,16%,100%{transform:scaleX(1)}43%,70%{transform:scaleX(.2)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2 8.1c0-1.7 1-2.8 2.8-2.8h12.9c2 0 3.3 1.1 3.7 3l.9 4v4.9H1.7V10Zm2-.8v3.4h3.1V7.3Zm4.3 0v3.4h2.8V7.3Zm3.8 0v8.9h3.8V7.3Zm5.1 0v4.4h3.1l-.8-3.3c-.2-.7-.8-1.1-1.4-1.1Zm1.3 6.9v1.2h2v-1.2Z"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M12.25 7.55h3.4v8.45h-3.4Zm.65 1.2v3.4h1.95v-3.4Z"/>
<g fill="currentColor" stroke="none"><circle cx="5.5" cy="17.4" r="2.1"/><circle cx="18.5" cy="17.4" r="2.1"/></g>"##,
    },
    Illustration {
        name: "tram",
        label: "노면전차",
        meaning: "레일 위 전차의 지붕에서 마름모꼴 집전기가 오르내립니다.",
        color: "#996243",
        duration_ms: 1860,
        origin: "12px 8.2px",
        frames: "0%,100%{transform:scaleY(.57)}45%,60%{transform:scaleY(1.04)}",
        geometry: r##"
<g class="part" stroke-width="1.25"><path d="M12 8.2 8.1 5.8 12 3.3l3.9 2.5Z"/><path d="M9.3 2.8h5.4"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M4.7 10.5c0-1.7 1.6-2.8 3.4-2.8h7.8c1.8 0 3.4 1.1 3.4 2.8v6.7c0 1.4-1 2.3-2.5 2.3H7.2c-1.6 0-2.5-.9-2.5-2.3Zm2.1-.5v4h4.6v-4Zm5.8 0v4h4.6v-4Zm-5.3 6.5a1 1 0 1 0 2 0 1 1 0 1 0-2 0Zm7.4 0a1 1 0 1 0 2 0 1 1 0 1 0-2 0Z"/>
<path d="m7.4 19.4-2.3 2.4m11.5-2.4 2.3 2.4M7 20.5h10" stroke-width="1.35"/>"##,
    },
    Illustration {
        name: "cable-car",
        label: "케이블카",
        meaning: "기울어진 케이블 아래에 매달린 객실이 좌우로 흔들립니다.",
        color: "#765C89",
        duration_ms: 2240,
        origin: "12px 5.1px",
        frames: "0%,100%{transform:rotate(-8deg)}48%,56%{transform:rotate(8deg)}",
        geometry: r##"
<path d="m2.2 7.3 19.6-4.6" stroke-width="1.5"/>
<g class="part"><path d="M12 5.1v3.3l-2.2 2.3" stroke-width="1.55"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M7.6 9.7h8.8c1.8 0 2.8 1 3.2 2.7l.8 4.3v1.5c0 1.9-1.6 3-3.3 3H6.9c-1.7 0-3.3-1.1-3.3-3v-1.5l.8-4.3c.4-1.7 1.4-2.7 3.2-2.7Zm-.2 2c-.6 0-.9.4-1 .9l-.7 3.7h3v-4.6Zm2.7 0v4.6h3.8v-4.6Zm5.2 0v4.6h3l-.7-3.7c-.1-.5-.4-.9-1-.9Z"/></g>
<circle cx="12" cy="5.1" r="1.25" fill="currentColor" stroke="none"/>"##,
    },
    Illustration {
        name: "sailboat",
        label: "돛단배",
        meaning: "돛대 한쪽의 큰 돛이 바람을 받아 부풀었다 느슨해집니다.",
        color: "#3D7385",
        duration_ms: 1990,
        origin: "11.4px 11px",
        frames: "0%,100%{transform:scaleX(.7)}47%,60%{transform:scaleX(1.05)}",
        geometry: r##"
<path d="M11.4 2.4v14.7" stroke-width="1.45"/>
<path fill="currentColor" stroke="none" d="m9.8 5.8-.5 9.4H3.5Z"/>
<path class="part" fill="currentColor" stroke="none" d="M12.6 2.5c4.2 3.1 7 7.8 7.9 12.5-2.9-.6-5.6-.6-7.9.1Z"/>
<path fill="currentColor" stroke="none" d="M1.9 16.7h20.2l-3.7 3.8H5l-2.2-2.1Z"/>
<path d="M4 21.7c1.8.4 3.7.3 5.2-.2 1.7.6 3.9.6 5.6 0 1.8.5 3.3.5 5.2.1" stroke-width="1.15"/>"##,
    },
    Illustration {
        name: "hot-air-balloon",
        label: "열기구",
        meaning: "바구니가 달린 열기구가 구름 옆에서 떠올랐다 내려옵니다.",
        color: "#945468",
        duration_ms: 2530,
        origin: "11px 12px",
        frames: "0%,100%{transform:translateY(.7px)}48%,57%{transform:translate(.6px,-1px)}",
        geometry: r##"
<path d="M17.5 17.1c-.9 0-1.3-1-.7-1.7.3-.4.7-.5 1-.4.3-1.4 2.3-1.5 2.8-.1 1.6-.2 2 2.2.4 2.2Z" stroke-width="1.1"/>
<g class="part"><path fill="currentColor" stroke="none" fill-rule="evenodd" d="M10.8 2.5c4.1 0 7.4 2.8 7.4 6.8 0 3.3-2.4 6-5.1 8h-4.6c-2.7-2-5.1-4.7-5.1-8 0-4 3.3-6.8 7.4-6.8ZM9.9 4.8C7.8 6.2 7.2 8 7.4 9.9c.2 2.4 1.2 4.3 2.5 5.7-1-3.3-1.7-7 0-10.8Zm1.9 0c1.7 3.6 1.1 7.4 0 10.8 1.3-1.4 2.4-3.3 2.6-5.7.1-2-.6-3.9-2.6-5.1Z"/>
<path d="m8.8 16.8.8 2.4m3.3-2.4-.8 2.4" stroke-width="1.15"/>
<path fill="currentColor" stroke="none" d="M8.3 18.9h5l-.5 2.6H8.9Z"/></g>"##,
    },
    Illustration {
        name: "propeller-plane",
        label: "프로펠러 비행기",
        meaning: "비행기 기수의 프로펠러가 빠르게 돌아갑니다.",
        color: "#526C8A",
        duration_ms: 640,
        origin: "19.9px 11.5px",
        frames: "0%,100%{transform:scaleY(1)}25%,75%{transform:scaleY(.18)}50%{transform:scaleY(-1)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m2.1 8.3 2.6.2 2 2.4 3.7-.3 2.4-3.3h2.7l1.7 2.7 1.3.4c.9.3 1.1.9 1.1 1.5s-.6 1.1-1.5 1.3l-6.3.8-4 4.2-2.1.4 2.4-4.4-3.8-.2-2.2-1.5 1.8-.7Zm11.6.2L12.3 10l3.3-.2-.9-1.3Z"/>
<path d="M17.3 11.6h3.5" stroke-width="1.4"/>
<path class="part" fill="currentColor" stroke="none" d="M19.9 11.6c-1.2-1.3-1.7-4.7-1.2-6.7 1.3.5 2.2 3.1 1.9 5.5l-.2 1c1.3 1 2 4.2 1.6 6.4-1.5-.4-2.5-3.9-2.1-6.2Z"/>"##,
    },
    Illustration {
        name: "kick-scooter",
        label: "킥보드",
        meaning: "킥보드의 앞바퀴가 살짝 들렸다가 노면에 내려앉습니다.",
        color: "#477669",
        duration_ms: 1620,
        origin: "5.1px 17.4px",
        frames: "0%,23%,86%,100%{transform:rotate(0deg)}47%,56%{transform:rotate(-12deg)}",
        geometry: r##"
<path d="M2.2 21.5h7.2m2.1 0h3.3" stroke-width="1.2"/>
<g class="part"><g stroke-width="1.65"><circle cx="5.1" cy="17.4" r="2.35"/><circle cx="19.1" cy="17.4" r="2.35"/></g>
<path fill="currentColor" stroke="none" d="m3.8 13.5 2.6-.1 1.9 3.3h4.6l3.3-5.2 1.5.9-3.6 6H7.3l-2.1-3.5H3.8Z"/>
<path d="M18.9 17.2 15.6 5.1l-3.1-.6" stroke-width="1.7"/><path d="m11.7 4.4 2.9.5" stroke-width="2.1"/></g>"##,
    },
];
