use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "basketball-hoop",
        label: "농구 골대",
        meaning: "농구공이 포물선을 그리며 림 안으로 떨어집니다.",
        color: "#985339",
        duration_ms: 1800,
        origin: "5.8px 8.2px",
        frames: "0%,100%{transform:translate(0,0)}32%{transform:translate(4.4px,-3.1px) rotate(35deg)}65%,79%{transform:translate(8.9px,7.5px) rotate(88deg)}",
        geometry: r##"
<path d="M21 5.7v9.4m-.3-2.6h-2.9" stroke-width="2.2"/>
<g class="part" fill="currentColor" stroke="none"><path fill-rule="evenodd" d="M5.8 4.8a3.4 3.4 0 1 1 0 6.8 3.4 3.4 0 1 1 0-6.8Zm-1.6.9c.9 1.4 2.1 2.3 4.4 2.7l.1-.8c-1.8-.4-3-1.2-3.8-2.4Zm-.9 3.2.4.7c1.7-.7 3-1.9 3.7-3.9l-.7-.2c-.7 1.8-1.7 2.8-3.4 3.4Z"/></g>
<path d="m9.7 12.9 2.4 7.6h4.8l2.4-7.6m-8.5 2.2 5.8 4.2m1.5-4.3-5.7 4.1" stroke-width="1.25"/>
<path d="M8.9 12.6h11" stroke-width="2.15"/>"##,
    },
    Illustration {
        name: "table-tennis",
        label: "탁구",
        meaning: "작은 탁구공이 라켓의 가장자리에서 튀어 오릅니다.",
        color: "#915064",
        duration_ms: 1440,
        origin: "18.3px 8.6px",
        frames: "0%,100%{transform:translate(0,0)}30%{transform:translate(1.3px,-4.1px)}72%{transform:translate(-2.2px,1.1px)}",
        geometry: r##"
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M4.8 8.4c2-3.1 6.5-4.2 9.2-2.2 2.5 1.8 2.7 5.5.8 8.4-.8 1.2-1.4 1.7-2.2 2.3l3.9 3.4c.5.5.5.9.1 1.4l-.4.4c-.5.4-.9.4-1.4-.1l-4-4.1c-1.5.4-3.2.2-4.7-.8C3.1 15.1 3 11.3 4.8 8.4Zm.4 5.1-.1 1.5 5 2.6 1.6-.7Z"/>
<circle class="part" cx="18.8" cy="8.6" r="1.85" fill="currentColor" stroke="none"/>"##,
    },
    Illustration {
        name: "badminton",
        label: "배드민턴",
        meaning: "깃털이 달린 셔틀콕이 코르크 끝을 앞세워 비스듬히 날아갑니다.",
        color: "#39746E",
        duration_ms: 1620,
        origin: "12px 12px",
        frames: "0%,100%{transform:translate(0,0) rotate(0deg)}49%,60%{transform:translate(-2px,2px) rotate(-9deg)}",
        geometry: r##"
<path d="m16.9 16.4 3.1-1.9m-5.3 4.2 2.2-1.2" stroke-width="1.25"/>
<g class="part"><path fill="currentColor" fill-rule="evenodd" stroke="none" d="M7.5 12.8 10.6 4c.3-.8.9-1.1 1.5-.8l2.3 1 2.6-.3 1.3 2.3 2 1.5c.5.4.5 1-.1 1.6l-8.4 7Zm1.9-.1 1 .8 2.9-7.9-.9-.4Zm2 1.5.8.7 5.9-6.1-.7-.7Z"/>
<path d="m7 14.2 3.6 3.1-1.4 1.5c-2.2 2.4-5.8-.8-3.7-3.1Z" fill="currentColor" stroke="none"/></g>"##,
    },
    Illustration {
        name: "bowling",
        label: "볼링",
        meaning: "손가락 구멍이 보이는 볼링공이 두 핀을 향해 굴러갑니다.",
        color: "#665478",
        duration_ms: 1900,
        origin: "6.8px 17px",
        frames: "0%,12%,100%{transform:translateX(0) rotate(0deg)}63%,75%{transform:translateX(4.3px) rotate(95deg)}",
        geometry: r##"
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M14.4 2.4c1.5 0 2.1 1.4 1.6 2.7-.3.9-.8 1.5-.6 2.7.4 2.1 1.8 3.2 1.8 5.6 0 1.9-.5 3.4-1.2 4.3h-3.3c-.6-.9-1.1-2.4-1.1-4.3 0-2.4 1.4-3.7 1.8-5.6.2-1.2-.3-1.9-.6-2.7-.5-1.3.1-2.7 1.6-2.7Zm-1.1 5.7-.3 1.1h2.6l-.4-1.1Z"/>
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M19.6 5.8c1.2 0 1.8 1.2 1.4 2.3-.4.9-.7 1.4-.5 2.3.3 1.7 1.6 2.9 1.6 5 0 1.6-.4 3-1 3.8h-2.8c-.4-.5-.7-1.3-.8-2.1.4-1.2.6-2.4.4-3.9.4-.8.9-1.8 1-2.8.2-.9-.2-1.6-.6-2.3-.5-1.2.1-2.3 1.3-2.3Zm-.9 4.8-.3.9h2.1l-.3-.9Z"/>
<path class="part" fill="currentColor" fill-rule="evenodd" stroke="none" d="M6.8 12.5a4.5 4.5 0 1 1 0 9 4.5 4.5 0 1 1 0-9Zm-1 1.7a.77.77 0 1 0 0 1.54.77.77 0 0 0 0-1.54Zm2.2.1a.7.7 0 1 0 0 1.4.7.7 0 0 0 0-1.4Zm-1.5 2a.7.7 0 1 0 0 1.4.7.7 0 0 0 0-1.4Z"/>"##,
    },
    Illustration {
        name: "jump-rope",
        label: "줄넘기",
        meaning: "두 손잡이 사이의 줄이 위아래로 크게 원을 그립니다.",
        color: "#467286",
        duration_ms: 1350,
        origin: "12px 12px",
        frames: "0%,100%{transform:scaleY(1)}48%{transform:scaleY(-.75)}",
        geometry: r##"
<path class="part" d="M5.7 12c.3 4.1 1.9 8.9 6.3 8.9s6-4.8 6.3-8.9" stroke-width="1.9"/>
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="m2.2 5.4 1.4-.6c.6-.2 1.1.1 1.3.7l2.4 6.1c.3.6 0 1.2-.6 1.4l-1.2.5c-.7.2-1.1 0-1.4-.7L1.7 6.8c-.2-.7 0-1.1.5-1.4Zm1.2 1.8.4 1.1 1.1-.4-.4-1.1ZM20.4 4.8l1.3.5c.7.3.9.7.6 1.4l-2.4 6.1c-.3.6-.8.9-1.4.7l-1.2-.5c-.7-.2-.9-.8-.6-1.4l2.4-6.1c.2-.7.7-.9 1.3-.7Zm-.9 2-.4 1.1 1.1.4.4-1.1Z"/>"##,
    },
    Illustration {
        name: "skateboard",
        label: "스케이트보드",
        meaning: "양 끝이 휘어진 보드가 앞바퀴를 들고 뛰었다가 착지합니다.",
        color: "#8D633D",
        duration_ms: 1550,
        origin: "7px 16.3px",
        frames: "0%,21%,100%{transform:translateY(0) rotate(0deg)}40%{transform:translateY(-.6px) rotate(-15deg)}60%{transform:translateY(-3.6px) rotate(-4deg)}79%{transform:translateY(0) rotate(2deg)}",
        geometry: r##"
<path d="M4.2 19.4h15.7" stroke-width="1.2"/>
<g class="part" fill="currentColor" stroke="none"><path d="M2.1 11.8c1.5-.4 2.6.1 3.9 1.2h11.9c1.3-1.1 2.6-1.6 4-1.2-.1 1.5-1.6 3.8-4.1 3.8H6.1c-2.2 0-3.7-1.8-4-3.8Z"/>
<circle cx="6.8" cy="16.7" r="1.55"/><circle cx="16.9" cy="16.7" r="1.55"/></g>"##,
    },
    Illustration {
        name: "swimming-goggles",
        label: "수경",
        meaning: "수경의 한쪽 렌즈 아래로 물방울 두 개가 흘러내립니다.",
        color: "#3D7080",
        duration_ms: 1860,
        origin: "15px 17px",
        frames: "0%,100%{transform:translateY(0);opacity:.42}38%{transform:translateY(.35px);opacity:1}76%{transform:translateY(2.1px);opacity:.65}",
        geometry: r##"
<path d="M2.4 11.3c.8-5.3 4.9-6.8 9.6-6.8s8.8 1.5 9.6 6.8" stroke-width="1.45"/>
<path fill="currentColor" fill-rule="evenodd" stroke="none" d="M1.6 10.5c1.1-1.3 3.2-2.2 5.5-2.2 2.1 0 3.1.7 3.8 1.5.8-.4 1.4-.4 2.2 0 .7-.8 1.7-1.5 3.8-1.5 2.2 0 4.4.9 5.5 2.2l-.5 2.3c-.5 2.2-2 3.3-4.5 3.1-2.2-.2-3.8-1.6-4.5-4.1-.6-.4-1.1-.4-1.8 0-.7 2.5-2.3 3.9-4.5 4.1-2.5.2-4-1-4.5-3.1Zm2 .8.3 1.1c.4 1.3 1.2 1.9 2.5 1.7 1.6-.1 2.6-1.1 3.1-3-.5-.6-1.2-1-2.6-.9-1.4 0-2.4.4-3.3 1.1Zm10.9-.2c.5 1.9 1.5 2.9 3.1 3 1.3.2 2.1-.4 2.5-1.7l.3-1.1c-.9-.7-1.9-1.1-3.3-1.1-1.4-.1-2.1.3-2.6.9Z"/>
<path class="part" fill="currentColor" stroke="none" d="M16 16.5c.7.9 1.2 1.5 1.1 2.1-.1.7-.5 1.1-1.2 1.1s-1.2-.5-1.2-1.1c0-.6.6-1.4 1.3-2.1Zm3.5-.1c.6.6.9 1 .9 1.5 0 .4-.3.8-.8.8s-.9-.4-.9-.8c0-.4.4-1 .8-1.5Z"/>"##,
    },
    Illustration {
        name: "soccer-goal",
        label: "축구 골대",
        meaning: "축구공이 골대 아래 모서리를 향해 대각선으로 날아갑니다.",
        color: "#477552",
        duration_ms: 1740,
        origin: "4.7px 18.1px",
        frames: "0%,15%,100%{transform:translate(0,0) rotate(0deg)}62%,76%{transform:translate(10.6px,-3.7px) rotate(96deg) scale(.76)}",
        geometry: r##"
<path d="M5.1 13.7V6.2h16v12.1M5.1 6.2l2.2-2h13.8v2m-12.6 12h12.6" stroke-width="1.65"/>
<path d="m7.2 8.4 8.7 8m-4-8.1 7.2 6.6m-2.7-6.6 2.7 2.4m-6.9-2.4-4.7 4.8m9.7-4.8-7.7 8m9.6-5-5.1 5.2" stroke-width=".85" opacity=".8"/>
<g class="part"><circle cx="4.7" cy="18.1" r="3" fill="none" stroke-width="1.35"/><path fill="currentColor" stroke="none" d="m4.6 16.9 1.2.7-.3 1.3-1.4.2-.8-1.2Z"/><path d="m4.6 17 0-1.5m1.1 2.1 1.6-.5m-1.8 2 .9 1.3m-2.4-1.4-.9 1.2m.3-2.3-1.4-.3" stroke-width=".6"/></g>"##,
    },
];
