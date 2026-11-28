use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "acoustic-guitar",
        label: "어쿠스틱 기타",
        meaning: "기타 피크가 울림구 앞의 현을 비스듬히 쓸어 내립니다.",
        color: "#935D3A",
        duration_ms: 1250,
        origin: "12px 13px",
        frames: "0%,24%,100%{transform:translate(.5px,-1px) rotate(-8deg)}55%,68%{transform:translate(-3.1px,2.4px) rotate(12deg)}",
        geometry: r##"
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M12.5 8.3c1.9.7 2.5 2.5 2.1 4-.4 1.4-1.5 2.3-2 3.2-.7 1.2-.3 2.8-1.4 4.2-1.9 2.6-5.1 2.8-7.4.8-2.4-2.1-2.5-5.5-.4-7.5 1.1-1 2.6-1.3 3.4-2 .9-.8 1-2.4 2.4-2.9 1.1-.5 2.3-.3 3.3.2Zm-4.6 4.9a1.95 1.95 0 1 0 3.9 0 1.95 1.95 0 1 0-3.9 0Zm-3.6 3.2 2.8 2.5.85-.95-2.8-2.5Z"/>
<path d="m11.4 10.3 6.7-6.5" stroke-width="2.05"/><path fill="currentColor" stroke="none" d="m16.2 4.5 3.7-2.8 1.8 1.9-3 3.5Z"/>
<path d="M17.9 4.9 6.2 17.8" stroke-width=".5"/>
<path class="part" fill="currentColor" stroke="none" d="M14.1 11c1.2-.7 2.4-.9 3.2-.3.8.7.4 2-.6 2.9l-2.2 1.7c-.8-1.4-1.2-3.3-.4-4.3Z"/>"##,
    },
    Illustration {
        name: "upright-piano",
        label: "업라이트 피아노",
        meaning: "업라이트 피아노의 검은 건반 두 개가 함께 내려갔다 올라옵니다.",
        color: "#5E5875",
        duration_ms: 1200,
        origin: "12px 15px",
        frames: "0%,22%,100%{transform:translateY(0)}45%,66%{transform:translateY(1.7px)}",
        geometry: r##"
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M2.3 3.4h19.4v7.2l.5 1.3v5.4h-1.4v4h-2v-3.9H5.2v3.9h-2v-4H1.8v-5.4l.5-1.3Zm2.1 9.2v3.3h15.2v-3.3ZM6 5.2v1.05h12V5.2Z"/>
<path d="M6.3 12.1v2.1m5.65-2.1v2.1m5.6-2.1v2.1" stroke-width="1.4"/>
<path class="part" d="M8.8 12.1v2.1m5.7-2.1v2.1" stroke-width="1.65"/>
<path d="M10.7 20h2.5" stroke-width="1.35"/>"##,
    },
    Illustration {
        name: "snare-drum",
        label: "스네어 드럼",
        meaning: "한쪽 드럼 스틱이 내려와 스네어 드럼의 윗면을 두드립니다.",
        color: "#8B525C",
        duration_ms: 950,
        origin: "19.8px 3.7px",
        frames: "0%,16%,100%{transform:rotate(7deg)}50%{transform:rotate(-24deg)}68%{transform:rotate(-6deg)}",
        geometry: r##"
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M2.2 11.6c0-1.9 4.3-3.4 9.8-3.4s9.8 1.5 9.8 3.4v6.3c0 2.1-4.4 3.8-9.8 3.8s-9.8-1.7-9.8-3.8Zm1.8 0c.1.8 3.5 1.9 8 1.9s7.9-1.1 8-1.9c-.1-.7-3.5-1.9-8-1.9s-7.9 1.2-8 1.9Zm.4 3.5v2.4l2 1.1Zm3 .6 2.5 3.6 1.3-3.2Zm6 .5 1.6 3 2.4-3.6Zm6.1-1.3-2.1 3.6 2.1-1.2Z"/>
<path d="m3.3 3.8 7.6 6.7" stroke-width="1.55"/>
<g class="part"><path d="M19.8 3.7 11 6.6" stroke-width="1.55"/><ellipse cx="10.7" cy="6.7" rx="1.25" ry=".95" fill="currentColor" stroke="none"/></g>"##,
    },
    Illustration {
        name: "violin",
        label: "바이올린",
        meaning: "긴 활이 바이올린의 현을 가로질러 왕복합니다.",
        color: "#8F5C41",
        duration_ms: 1690,
        origin: "12px 13px",
        frames: "0%,100%{transform:translate(-.7px,.5px)}52%{transform:translate(1.6px,-1.4px)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M8.3 8.7c.8-.2 2.4-.2 3.2.2 1.4.6 2.3 1.8 2.1 3.1-1.3.1-1.9 1.7-1.3 2.6.9.3 1.6 1.2 2 2.3.5 2.7-1.8 5-4.9 5s-5.4-1.8-5.3-4.5c.1-1.3.8-2.1 1.7-2.8.6-1-.2-2.3-1.4-2.4.1-1.6 1.3-3.1 3-3.5Zm.3 7.6.4 4h1l.5-4Z"/>
<path d="M9.2 3.5v10.6" stroke-width="1.65"/><path d="M7.6 5.2h3.3M7.8 3.5h3" stroke-width="1.3"/><circle cx="9.2" cy="2.8" r="1.1" fill="currentColor" stroke="none"/>
<g class="part"><path d="m5.9 16.7 13.7-10-1.3 2.7-11.4 8.2" stroke-width=".88"/><path d="m5.6 17 2.2-1.6" stroke-width="1.75"/></g>"##,
    },
    Illustration {
        name: "trumpet",
        label: "트럼펫",
        meaning: "트럼펫의 세 밸브 버튼이 함께 눌렸다 올라옵니다.",
        color: "#8A672B",
        duration_ms: 1370,
        origin: "11px 8px",
        frames: "0%,20%,100%{transform:translateY(0)}48%,64%{transform:translateY(1.8px)}",
        geometry: r##"
<path d="M3 11.6h12.5m-9.9.5c-2.9.1-3.5 4.1-1.1 5.4 1.4.8 5.6.8 8.1.7 1.5-.1 2.7-1 2.7-2.6" stroke-width="1.8"/>
<path fill="currentColor" stroke="none" d="M14.2 10.6c2.5-.3 5.2-1.7 7-4.05v10.2c-1.8-2.4-4.4-3.8-7-4.1ZM1.8 10.3h2v2.65h-2Z"/>
<path d="M8.1 10.7v4.7m3.05-4.7v4.7m3.05-4.7v4.7" stroke-width="1.9"/>
<g class="part"><path d="M8.1 6.9v3.6m3.05-3.6v3.6m3.05-3.6v3.6" stroke-width="1.05"/><path d="M7.2 6.9h1.8m1.25 0h1.8m1.25 0h1.8" stroke-width="1.35"/></g>"##,
    },
    Illustration {
        name: "handbell",
        label: "핸드벨",
        meaning: "핸드벨 안쪽의 추가 종 가장자리 사이를 흔들립니다.",
        color: "#936336",
        duration_ms: 1320,
        origin: "12px 11px",
        frames: "0%,100%{transform:rotate(-26deg)}50%{transform:rotate(26deg)}",
        geometry: r##"
<g class="part"><path d="M12 11v7.8" stroke-width="1.45"/><circle cx="12" cy="19" r="2.05" fill="currentColor" stroke="none"/></g>
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M10.9 7.8V6.1a2.3 2.3 0 1 1 2.2 0v1.7c2.6.4 4.3 2.6 4.8 5.1.3 1.5 1.1 2.9 2.4 4.1l-.9 1.3c-4.6-1.9-10.1-1.9-14.8 0L3.7 17c1.4-1.2 2-2.6 2.4-4.1.5-2.5 2.2-4.7 4.8-5.1Zm.2 2c-1.5.5-2.3 2.1-2.6 3.8l1.1.1c.4-1.5 1-2.4 1.9-3Z"/>"##,
    },
    Illustration {
        name: "accordion",
        label: "아코디언",
        meaning: "건반은 제자리에 있고 아코디언의 주름통이 옆으로 늘었다 줄어듭니다.",
        color: "#80566F",
        duration_ms: 1960,
        origin: "7.4px 12px",
        frames: "0%,100%{transform:scaleX(.77)}49%,60%{transform:scaleX(1)}",
        geometry: r##"
<g class="part" fill="currentColor" stroke="none"><path d="m6.9 6.3 2.4 1.1 1.45-1.1v11.5l-1.45-1-2.4 1Zm4.65.15 1.6 1 1.35-1v11.2l-1.35-1-1.6 1Zm3.8 0 1.6 1 1.35-.95v11.1l-1.35-.9-1.6.95Z"/>
<path fill-rule="evenodd" d="M18.6 5.3H21c.75 0 1.25.6 1.25 1.3v10.9c0 .7-.5 1.25-1.25 1.25h-2.4Zm1.1 4a.7.7 0 1 0 1.4 0 .7.7 0 1 0-1.4 0Zm0 3a.7.7 0 1 0 1.4 0 .7.7 0 1 0-1.4 0Z"/></g>
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M3 4.95h3.7c.75 0 1.2.55 1.2 1.25v11.6c0 .75-.45 1.25-1.2 1.25H3c-.75 0-1.25-.5-1.25-1.25V6.2c0-.7.5-1.25 1.25-1.25Zm.2 2.5v1.2h3.2v-1.2Zm0 2.95v1.2h3.2v-1.2Zm0 2.95v1.2h3.2v-1.2Zm0 2.9v1.2h3.2v-1.2Z"/>"##,
    },
    Illustration {
        name: "xylophone",
        label: "실로폰",
        meaning: "둥근 머리의 채가 내려와 나무 음판을 두드립니다.",
        color: "#49746B",
        duration_ms: 1100,
        origin: "20.2px 3px",
        frames: "0%,15%,100%{transform:rotate(1deg)}50%{transform:rotate(-22deg)}68%{transform:rotate(-9deg)}",
        geometry: r##"
<path d="m3.1 14.7 17.5.35m-17.4 2.5 17.4 1" stroke-width="1.6"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m3.8 8.8 2.7.25-1.2 12-2.7-.2Zm4.2 1.35 2.7.25-1.1 10-2.7-.2Zm4.1 1.05 2.7.25-.9 8.5-2.7-.2Zm4.15 1.05 2.7.25-.8 7-2.7-.2Zm4.05.9 2.15.2-.6 5.75-2.15-.2ZM4.5 10.8a.5.5 0 1 0 1 0 .5.5 0 1 0-1 0Zm4.1 1.35a.5.5 0 1 0 1 0 .5.5 0 1 0-1 0Zm4.2.9a.5.5 0 1 0 1 0 .5.5 0 1 0-1 0Z"/>
<g class="part"><path d="m20.2 3-8.6 3.4" stroke-width="1.55"/><circle cx="10.9" cy="6.75" r="1.8" fill="currentColor" stroke="none"/></g>"##,
    },
];
