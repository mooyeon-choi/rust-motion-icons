use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "newton-cradle",
        label: "뉴턴의 요람",
        meaning: "세 구슬 중 왼쪽 구슬이 가운데로 돌아오면 오른쪽 구슬이 이어서 튀어 오릅니다.",
        color: "#2C6471",
        duration_ms: 1720,
        origin: "0px 0px",
        frames: "0%,50%,100%{transform:rotate(0deg)}23%,26%{transform:rotate(30deg)}",
        geometry: r##"
<path d="M4.6 19.6V6.3q0-1.5 1.5-1.5h11.8q1.5 0 1.5 1.5v13.3" stroke-width="1.35" opacity=".55"/>
<path d="M3.6 20.1h16.8M5.5 4.8h13" stroke-width="2"/>
<g stroke-width="1.15"><path d="M12 5.1v9.3"/><circle cx="12" cy="14.4" r="1.85" fill="#D09140" stroke="none"/>
<g transform="translate(8.3 5.1)"><g class="part"><path d="M0 0v9.3"/><circle cy="9.3" r="1.85" fill="currentColor" stroke="none"/></g></g>
<g transform="translate(15.7 5.1) scale(-1 1)"><g class="part" style="--phase:.5"><path d="M0 0v9.3"/><circle cy="9.3" r="1.85" fill="currentColor" stroke="none"/></g></g></g>"##,
    },
    Illustration {
        name: "yo-yo-return",
        label: "되감기는 요요",
        meaning: "줄 끝의 요요가 회전하며 내려갔다가 되감기면서 손가락 고리 가까이 올라옵니다.",
        color: "#A54052",
        duration_ms: 1720,
        origin: "12px 11.4px",
        frames: "0%,12%,100%{transform:translateY(0) rotate(0deg)}25%{transform:translateY(-.6px) rotate(-16deg)}50%{transform:translateY(5.25px) rotate(207deg)}59%{transform:translateY(5.1px) rotate(216deg)}80%{transform:translateY(-.55px) rotate(-22deg)}91%{transform:translateY(.32px) rotate(8deg)}",
        geometry: r##"
<path d="M12 14.5V5.9c-1.45.25-3-.55-3.15-1.7-.21-1.51 1.37-2.5 2.55-1.65C12.41 3.28 12 5 12 5.9" stroke-width="1.35"/>
<g class="part" stroke="none"><circle cx="12" cy="11.4" r="5.12" fill="currentColor"/>
<path fill="#FFC08B" d="M8.3 12.5a3.87 3.87 0 0 1 5.75-4.46c.84.52.92 1.38.32 1.98-.53.52-1.16.47-1.84.03-1.53-.99-3.34.02-4.23 2.45Z"/>
<circle cx="12" cy="11.4" r="1" fill="#FFE6BA"/></g>"##,
    },
    Illustration {
        name: "hourglass-turn",
        label: "뒤집히는 모래시계",
        meaning: "모래시계가 받침의 축을 중심으로 반 바퀴씩 돌아가고 모래는 아래쪽에 모입니다.",
        color: "#44637A",
        duration_ms: 2740,
        origin: "12px 11.4px",
        frames: "0%,10%{transform:rotate(0deg)}17%{transform:rotate(-7deg)}34%{transform:rotate(187deg)}43%,57%{transform:rotate(180deg)}65%{transform:rotate(174deg)}82%{transform:rotate(366deg)}92%,100%{transform:rotate(360deg)}",
        geometry: r##"
<defs><path id="hourglass-vessel" d="M7.9 4.9h8.2c0 3.3-1.6 4.9-3.45 6.5 1.85 1.6 3.45 3.2 3.45 6.5H7.9c0-3.3 1.6-4.9 3.45-6.5C9.5 9.8 7.9 8.2 7.9 4.9Z"/><clipPath id="hourglass-sand"><use class="part" href="#hourglass-vessel"/></clipPath></defs>
<path d="M4.2 11.4v9h15.6" opacity=".68" stroke-width="1.65"/><path d="M3.5 11.4h2M5.2 20.4h12" stroke-width="2.25"/>
<path clip-path="url(#hourglass-sand)" d="M2 13.6q5.6.6 10-1.25 5 1.9 10 1.25V21H2Z" fill="#D59339" stroke="none"/>
<g class="part"><use href="#hourglass-vessel" stroke-width="1.4"/><path d="M7.1 4.6h9.8M7.1 18.2h9.8" stroke-width="2.25"/></g>"##,
    },
    Illustration {
        name: "card-fan",
        label: "펼쳐지는 카드",
        meaning: "다이아몬드 카드 뒤로 양쪽 카드가 모였다가 부채처럼 벌어집니다.",
        color: "#3A567C",
        duration_ms: 1960,
        origin: "0px 0px",
        frames: "0%,12%,100%{transform:rotate(0deg)}33%,42%{transform:rotate(-17deg)}63%{transform:rotate(12deg)}76%{transform:rotate(5deg)}87%{transform:rotate(7deg)}",
        geometry: r##"
<g transform="translate(12 18.6)" stroke="none"><g transform="scale(-1 1) rotate(19)"><g class="part" fill="currentColor"><rect x="-3.65" y="-14" width="7.3" height="16" rx="1.4"/><path d="M-2.4-12h3.2v1.25h-3.2Z" fill="#A3C7D6"/></g></g>
<g transform="rotate(19)"><g class="part" style="--phase:.035"><rect x="-3.65" y="-14" width="7.3" height="16" rx="1.4" fill="#C8754D"/><path d="M-.8-12h3.2v1.25H-.8Z" fill="#FFE1AC"/></g></g>
<rect x="-3.7" y="-14.6" width="7.4" height="16.4" rx="1.5" fill="currentColor" stroke="#F5ECD9" stroke-width=".75"/><path d="m0-9.7 2.15 3.45L0-2.8l-2.15-3.45Z" fill="#FFE1AC"/></g>"##,
    },
];
