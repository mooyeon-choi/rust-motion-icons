use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "skyscraper",
        label: "초고층 빌딩",
        meaning: "초고층 빌딩 외벽을 따라 엘리베이터가 오르내립니다.",
        color: "#526985",
        duration_ms: 2300,
        origin: "15px 15px",
        frames: "0%,16%,100%{transform:translateY(0)}48%,65%{transform:translateY(-7.5px)}",
        geometry: r##"
<path d="M13.3 2v2.8" stroke-width="1.4"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.2 21.7V11.4l5.1-2.1v12.4Zm2-8.8v1.8l1.3-.3v-1.8Zm0 3.6v1.8l1.3-.3v-1.8ZM8.6 21.7V6.4h2.1V4.2h5.4v2.2h2.1v15.3Zm1.6-13.2v1.6h2.1V8.5Zm0 3.5v1.6h2.1V12Zm0 3.4v1.6h2.1v-1.6Zm3.6-7.1v11.5h2.9V8.3ZM19.5 21.7v-9.8l2.3 1.3v8.5Z"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M13.6 16.8h3.3v3h-3.3Zm.8.6v1h1.7v-1Z"/>"##,
    },
    Illustration {
        name: "apartment-block",
        label: "아파트",
        meaning: "아파트 창문의 차양이 내려왔다 올라갑니다.",
        color: "#88634B",
        duration_ms: 2200,
        origin: "14.1px 6.9px",
        frames: "0%,14%,100%{transform:scaleY(.34)}48%,70%{transform:scaleY(1)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.4 21.7v-17h1.8V3h15.6v1.7h1.8v17Zm2.4-15v4.8h6V6.7Zm2.3.1h1.3v4.7H7.1Zm5.8-.1v4.8h6.3V6.7Zm-8.1 7.1v4.6h6v-4.6Zm2.3 0h1.3v4.6H7.1Zm5.8 0v4.6h6.3v-4.6Zm2.5 0h1.3v4.6h-1.3Z"/>
<path class="part" fill="currentColor" stroke="none" d="M13.2 6.8h5.7v3.8c-1-.1-1.3-.7-1.4-1-.2.7-.6 1-1.4 1s-1.3-.4-1.5-1c-.1.6-.7 1-1.4 1Z"/>
<path d="M2 12.5h20m-20 7h20" stroke-width="1.35"/>"##,
    },
    Illustration {
        name: "schoolhouse",
        label: "학교",
        meaning: "학교 지붕의 깃대에서 깃발이 펄럭입니다.",
        color: "#935D45",
        duration_ms: 1560,
        origin: "12px 3.3px",
        frames: "0%,100%{transform:scaleX(1) skewY(0deg)}50%{transform:scaleX(.76) skewY(-13deg)}",
        geometry: r##"
<path d="M12 2.1v5.5" stroke-width="1.3"/>
<path class="part" fill="currentColor" stroke="none" d="M12 2.5c1.8-1.2 3.5 1.2 5.6.2l-.9 1.7 1.1 1.4c-2.2 1-4-1.3-5.8.1Z"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M1.6 21.8V13l2-2.8h3.1l5.3-4.4 5.3 4.4h3l2.1 2.8v8.8Zm8.7 0v-4.7a1.7 1.7 0 0 1 3.4 0v4.7Zm-.5-10.4a2.2 2.2 0 1 0 4.4 0 2.2 2.2 0 1 0-4.4 0ZM3.6 14v3.4h2.3V14Zm14.5 0v3.4h2.3V14Z"/>
<path d="M12 10.2v1.3l1 .5" stroke-width=".9"/>"##,
    },
    Illustration {
        name: "hospital-building",
        label: "병원",
        meaning: "병원 중앙 입구의 자동문이 열렸다 닫힙니다.",
        color: "#387070",
        duration_ms: 2200,
        origin: "8.8px 16px",
        frames: "0%,18%,100%{transform:scaleX(1)}46%,72%{transform:scaleX(.12)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2 21.7V9.5h4V4.1h2.6V2.5h6.8v1.6H18v5.4h4v12.2Zm1.5-9.4v2.2h1.4v-2.2Zm0 4.2v2.2h1.4v-2.2Zm15.6-4.2v2.2h1.4v-2.2Zm0 4.2v2.2h1.4v-2.2ZM9.2 5.7v6.2h1.6V9.5h2.4v2.4h1.6V5.7h-1.6v2.3h-2.4V5.7Zm-.6 16h6.8v-6.2H8.6Z"/>
<path d="M8.1 14h7.8" stroke-width="1.4"/>
<path class="part" fill="currentColor" stroke="none" d="M8.8 15.9h3v5.8h-3Zm3.6 0h2.6v5.8h-2.6Z"/>"##,
    },
    Illustration {
        name: "clock-tower",
        label: "시계탑",
        meaning: "시계탑 꼭대기의 분침이 한 바퀴 돕니다.",
        color: "#6C5D75",
        duration_ms: 2700,
        origin: "12px 10px",
        frames: "from{transform:rotate(0deg)}to{transform:rotate(360deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m12 1.4 5.9 4.2h-1.1v7.9h-.9l.8 6.4 1.6 1v1.2H5.7v-1.2l1.6-1 .8-6.4h-.9V5.6H6.1ZM8.5 10a3.5 3.5 0 1 0 7 0 3.5 3.5 0 1 0-7 0Zm1.5 5.4-.4 3.8h1.5v-3.8Zm2.9 0v3.8h1.5l-.4-3.8Z"/>
<path d="m12 10 1.5.9" stroke-width="1.2"/><path class="part" d="M12 10V7.7" stroke-width="1.25"/><circle cx="12" cy="10" r=".65" fill="currentColor" stroke="none"/>"##,
    },
    Illustration {
        name: "lighthouse",
        label: "등대",
        meaning: "등대 꼭대기에서 빛줄기가 좌우로 바다를 비춥니다.",
        color: "#3D6F83",
        duration_ms: 2460,
        origin: "12px 7.8px",
        frames: "0%,100%{transform:scaleX(1);opacity:.8}50%{transform:scaleX(-1);opacity:.8}25%,75%{opacity:.35}",
        geometry: r##"
<path class="part" fill="currentColor" stroke="none" d="m12 7.8 9.8-3.4v6.1Z"/>
<path d="M9.5 6.4v3m5-3v3m-6.4.7h7.8" stroke-width="1.25"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M7.8 5.8 12 2l4.2 3.8Zm1.5 5.4h5.4l2.3 9h2l1.4 1.7H3.6L5 20.2h2Zm.1 5.9 5.9-2-.3-1.4-5.2 1.7Z"/>"##,
    },
    Illustration {
        name: "windmill",
        label: "풍차",
        meaning: "풍차 꼭대기의 날개 네 장이 축을 중심으로 회전합니다.",
        color: "#816A41",
        duration_ms: 2500,
        origin: "12px 10.7px",
        frames: "from{transform:rotate(0deg)}to{transform:rotate(360deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M9.8 11.3h4.4l3.4 9.2h1.2v1.4H5.2v-1.4h1.2Zm.7 10.6h3v-3a1.5 1.5 0 1 0-3 0Z"/>
<defs><path id="mill-sail" d="m11.6 10.6-1.3-8.3 2.7.2.4 5.1-1.2.1.2 2.9Z"/></defs>
<g class="part" fill="currentColor" stroke="none"><use href="#mill-sail"/><use href="#mill-sail" transform="rotate(90 12 10.7)"/><use href="#mill-sail" transform="rotate(180 12 10.7)"/><use href="#mill-sail" transform="rotate(270 12 10.7)"/><circle cx="12" cy="10.7" r="1.6"/></g>"##,
    },
    Illustration {
        name: "greenhouse",
        label: "온실",
        meaning: "온실의 유리 지붕 아래에서 어린 식물이 바람에 흔들립니다.",
        color: "#407454",
        duration_ms: 2000,
        origin: "12px 19.6px",
        frames: "0%,100%{transform:rotate(-10deg)}55%{transform:rotate(11deg)}",
        geometry: r##"
<path d="M2.2 11.8 12 3l9.8 8.8v9.5H2.2Zm4.1 9.5v-9.8L12 3l5.7 8.5v9.8M2.3 11.6h19.4" stroke-width="1.45"/>
<path class="part" fill="currentColor" stroke="none" d="M11.6 19.4v-2.1c-2.3 0-3.9-1.2-4.2-3.5 2.2-.1 3.8 1 4.5 2.7.8-2.5 2.3-3.7 4.6-3.8-.1 2.8-1.4 4.3-3.8 4.8v1.9Z"/>
<path d="M9.6 19.5h4.8l-.7 1.8h-3.4Z" fill="currentColor" stroke-width=".8"/>"##,
    },
    Illustration {
        name: "factory",
        label: "공장",
        meaning: "톱니 지붕 옆 굴뚝에서 연기가 피어오릅니다.",
        color: "#70675C",
        duration_ms: 1950,
        origin: "17.8px 6.8px",
        frames: "0%{transform:translate(0,.6px) scale(.8);opacity:.45}50%{opacity:1}100%{transform:translate(1.3px,-1.4px) scale(1.06);opacity:0}",
        geometry: r##"
<path class="part" fill="currentColor" stroke="none" d="M16.7 6.3c-.3-1.4.6-2.5 1.9-2.6.3-.8 1.5-1.1 2.2-.7.9.6.8 1.6.2 2.2-.4.4-.9.5-1.4.5-.7 0-1.4.4-1.6 1.1Z"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M1.8 21.8v-8.5L8 9.5v3.7l6.3-4.1v3.5h1.2l.7-5.2h3.2l1.3 6.8h1.5v7.6Zm2.6-6.1v2.4h2.8v-2.4Zm5 0v2.4h2.9v-2.4Zm5 0v2.4h2.9v-2.4Z"/>"##,
    },
    Illustration {
        name: "train-station",
        label: "기차역",
        meaning: "기차역의 지붕 아래에서 열차가 승강장을 따라 이동합니다.",
        color: "#506983",
        duration_ms: 2200,
        origin: "11px 15px",
        frames: "0%,100%{transform:translateX(-1.5px)}55%,70%{transform:translateX(1.7px)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M1.4 9.2 9 4.3h6l7.6 4.9v1.5H1.4Zm9.3-2.4a1.3 1.3 0 1 0 2.6 0 1.3 1.3 0 1 0-2.6 0Z"/>
<path d="M3.3 10.6v8.2m17.4-8.2v8.2M2.1 19.3h19.8M3.8 21.5h16.4" stroke-width="1.45"/>
<g class="part" fill="currentColor" stroke="none"><path fill-rule="evenodd" d="M5.4 12.6h9.1c1.4 0 2.1.7 2.7 2l1.1 2.6H5.4Zm1.5 1.2v1.6h2v-1.6Zm3.3 0v1.6h2v-1.6Zm3.4 0v1.6h2.7l-.8-1.6Z"/><circle cx="8.1" cy="17.4" r=".8"/><circle cx="15.6" cy="17.4" r=".8"/></g>"##,
    },
    Illustration {
        name: "observatory",
        label: "천문대",
        meaning: "천문대 돔 사이로 나온 망원경이 위아래로 기울어집니다.",
        color: "#645783",
        duration_ms: 2300,
        origin: "12.1px 11.6px",
        frames: "0%,100%{transform:rotate(-13deg)}50%,64%{transform:rotate(12deg)}",
        geometry: r##"
<g class="part" fill="currentColor" stroke="none"><path d="m10.9 10.5 7.6-6.3 2.2 2.7-7.5 6.2Z"/><path d="m16.4 5.1 2.3-1.8 3.2 3.9-2.3 1.8Z"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.6 13.4a9.3 9.3 0 0 1 12.3-8.8L9.8 12l2.1 1.1 6.1-6.3a9.4 9.4 0 0 1 3.2 6.6Zm4.4-4.1 1 .6c.7-1.4 1.7-2.5 3-3.3l-.6-.9A9 9 0 0 0 7 9.3ZM3 15.2h18v6.5H3Zm3.3 2v2.4h2.2v-2.4Zm4.5 0v2.4H13v-2.4Zm4.5 0v2.4h2.2v-2.4Z"/>"##,
    },
    Illustration {
        name: "theater",
        label: "극장",
        meaning: "극장 무대의 양쪽 커튼이 열렸다 닫힙니다.",
        color: "#8B556B",
        duration_ms: 2500,
        origin: "4.1px 12px",
        frames: "0%,18%,100%{transform:scaleX(1)}48%,72%{transform:scaleX(.4)}",
        geometry: r##"
<path fill="currentColor" stroke="none" d="M1.7 6.1 12 2.4l10.3 3.7v2H1.7ZM2 9h1.6v11.2H2Zm18.4 0H22v11.2h-1.6ZM1.8 20.3h20.4v1.6H1.8Z"/>
<defs><path id="stage-drape" d="M4.1 8.8h7.3c-.4 3.8-2.6 5.9-5.1 6.8 1 1.3 1.5 2.7 1.4 4H4.1Z"/></defs>
<g fill="currentColor" stroke="none"><use class="part" href="#stage-drape"/><g transform="translate(24 0) scale(-1 1)"><use class="part" href="#stage-drape"/></g></g>"##,
    },
];
