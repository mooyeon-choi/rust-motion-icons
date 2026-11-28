use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "domino-wave",
        label: "도미노 웨이브",
        meaning: "점이 새겨진 네 타일이 앞 타일을 따라 차례로 기울고 살짝 튕겨 일어납니다.",
        color: "#354E89",
        duration_ms: 1840,
        origin: "0px 0px",
        frames: "0%,14%,100%{transform:rotate(0deg)}24%{transform:rotate(-5deg)}41%{transform:rotate(49deg)}48%{transform:rotate(43deg)}56%,66%{transform:rotate(47deg)}85%{transform:rotate(-3deg)}94%{transform:rotate(0deg)}",
        geometry: r##"
<path d="m2.3 18.5 18.3-3.4" stroke-width="1.25" opacity=".45"/>
<g fill="currentColor" stroke="none" fill-rule="evenodd">
<g transform="translate(15.8 14.3)"><g class="part" style="--phase:.24"><path d="M-1.6-7.7l2.6-.5.6.6V.1l-2.6.5-.6-.6Zm1.1 2.1v1.4L.8-4.5v-1.4Z"/></g></g>
<g transform="translate(11.9 15.1)"><g class="part" style="--phase:.16"><path fill="#E77D56" d="M-1.6-7.7l2.6-.5.6.6V.1l-2.6.5-.6-.6Zm1.1 2.1v1.4L.8-4.5v-1.4Zm0 3.1v1.3l1.3-.2v-1.4Z"/></g></g>
<g transform="translate(7.8 15.9)"><g class="part" style="--phase:.08"><path d="M-1.6-7.7l2.6-.5.6.6V.1l-2.6.5-.6-.6Zm1.1 2.1v1.4L.8-4.5v-1.4Z"/></g></g>
<g transform="translate(3.6 16.7)"><g class="part"><path d="M-1.6-7.7l2.6-.5.6.6V.1l-2.6.5-.6-.6Zm1.1 2.1v1.4L.8-4.5v-1.4Zm0 3.1v1.3l1.3-.2v-1.4Z"/></g></g></g>"##,
    },
    Illustration {
        name: "ribbon-fold",
        label: "리본 접기",
        meaning: "리본의 사선 주름을 축으로 세 면이 접혔다가 한쪽 끝부터 펼쳐집니다.",
        color: "#B83D53",
        duration_ms: 2220,
        origin: "0px 0px",
        frames: "0%,15%,100%{transform:scaleY(1)}35%,46%{transform:scaleY(.22)}66%{transform:scaleY(1.09)}77%{transform:scaleY(.96)}87%{transform:scaleY(1)}",
        geometry: r##"
<g fill="currentColor" stroke="none">
<path fill="#853B52" d="m17.2 2.1-.2 3.8-13.3 9.5.1-4.2Zm2.2 5.7-.2 3.8-14.5 9.9.1-4.3Z"/>
<g transform="translate(3.1 9.3) rotate(-14)"><g class="part"><path d="M0-3.8h15.7L14.5 0H0l2-1.9Z"/></g></g>
<g transform="translate(3.7 15.4) rotate(-14)"><g class="part" style="--phase:.1"><path fill="#DE7354" d="M1.2-4.4h16.1L16 0H0Z"/></g></g>
<g transform="translate(4.7 21.5) rotate(-14)"><g class="part" style="--phase:.2"><path d="M1.1-4.4h16.5l-2.3 2L17 .1H0Z"/></g></g></g>"##,
    },
    Illustration {
        name: "kinetic-equalizer",
        label: "리듬 이퀄라이저",
        meaning: "다섯 막대가 바닥에서 서로 다른 박자로 솟고 꼭대기의 표시가 함께 오르내립니다.",
        color: "#15766A",
        duration_ms: 1260,
        origin: "0px 0px",
        frames: "0%,100%{transform:scaleY(.62)}19%{transform:scaleY(1.13)}31%{transform:scaleY(.9)}47%{transform:scaleY(.98)}73%,80%{transform:scaleY(.38)}",
        geometry: r##"
<path d="M2.4 20.6h19.2" stroke-width="1.45" opacity=".65"/>
<g fill="currentColor" stroke="none">
<g transform="translate(4 18.4)"><g class="part"><path d="M-1.4-7h2.8v7h-2.8Zm0-3.3h2.8v1.7h-2.8Z"/></g></g>
<g transform="translate(8 18.4)"><g class="part" style="--phase:.32"><path d="M-1.4-10.1h2.8V0h-2.8Zm0-3.3h2.8v1.7h-2.8Z"/></g></g>
<g transform="translate(12 18.4)"><g class="part" style="--phase:.12"><path fill="#C56A27" d="M-1.4-11.6h2.8V0h-2.8Zm0-3.3h2.8v1.7h-2.8Z"/></g></g>
<g transform="translate(16 18.4)"><g class="part" style="--phase:.51"><path d="M-1.4-8.9h2.8V0h-2.8Zm0-3.3h2.8v1.7h-2.8Z"/></g></g>
<g transform="translate(20 18.4)"><g class="part" style="--phase:.74"><path d="M-1.4-5.7h2.8V0h-2.8Zm0-3.3h2.8v1.7h-2.8Z"/></g></g></g>"##,
    },
    Illustration {
        name: "orbit-trails",
        label: "궤도 잔상",
        meaning: "잔상을 단 두 점이 기울어진 궤도를 달리며 번갈아 앞서 나갑니다.",
        color: "#52559C",
        duration_ms: 2440,
        origin: "0px 0px",
        frames: "0%{transform:rotate(0deg)}18%{transform:rotate(24deg)}44%{transform:rotate(173deg)}68%{transform:rotate(222deg)}89%{transform:rotate(337deg)}100%{transform:rotate(360deg)}",
        geometry: r##"
<g transform="translate(12 12) rotate(-28) scale(1 .73)">
<ellipse rx="9.2" ry="9.2" stroke-width="1.15" opacity=".32"/>
<circle r="3.35" fill="currentColor" stroke="none"/><path d="M-1.4-.8a1.6 1.6 0 0 1 1.5-1" stroke="white" stroke-width="1" opacity=".68"/>
<g class="part"><path d="M-7.95-4.63A9.2 9.2 0 0 1-1.75-9.03" stroke-width="1.9"/><circle cy="-9.2" r="1.85" fill="currentColor" stroke="none"/></g>
<g transform="rotate(104)"><g class="part" style="--phase:.3"><path d="M-5.8-2.75a6.45 6.45 0 0 1 4.4-3.53" stroke="#CC653E" stroke-width="1.5"/><circle cy="-6.45" r="1.5" fill="#CC653E" stroke="none"/></g></g></g>"##,
    },
    Illustration {
        name: "tile-flip",
        label: "타일 뒤집기",
        meaning: "가운데 원을 나눠 가진 네 타일이 모서리부터 한 장씩 뒤집힙니다.",
        color: "#236D88",
        duration_ms: 1960,
        origin: "0px 0px",
        frames: "0%,14%,100%{transform:scaleX(1)}24%{transform:scaleX(.94)}41%{transform:scaleX(-.96)}49%,61%{transform:scaleX(-1)}80%{transform:scaleX(1.04)}91%{transform:scaleX(1)}",
        geometry: r##"
<g fill="currentColor" stroke="none">
<path opacity=".21" d="M3.1 3.7h8.2v8.2H3.1Zm9.6 0h8.2v8.2h-8.2Zm-9.6 9.6h8.2v8.2H3.1Zm9.6 0h8.2v8.2h-8.2Z"/>
<g transform="translate(7.2 7.1)"><g class="part"><path d="M-4.1-4.1h8.2v4A4.3 4.3 0 0 0-.1 4.1h-4Z"/></g></g>
<g transform="translate(16.8 7.1)"><g class="part" style="--phase:.1"><path fill="#D27842" d="M-4.1-4.1h8.2v8.2h-4A4.3 4.3 0 0 0-4.1-.1Z"/></g></g>
<g transform="translate(16.8 16.7)"><g class="part" style="--phase:.2"><path d="M-.1-4.1h4.2v8.2h-8.2v-4A4.3 4.3 0 0 0-.1-4.1Z"/></g></g>
<g transform="translate(7.2 16.7)"><g class="part" style="--phase:.3"><path d="M-4.1-4.1h4A4.3 4.3 0 0 0 4.1.1v4h-8.2Z"/></g></g></g>"##,
    },
    Illustration {
        name: "iris-shutter",
        label: "조리개 셔터",
        meaning: "육각형 구멍을 둘러싼 여섯 날이 안쪽으로 모였다가 다시 열립니다.",
        color: "#675096",
        duration_ms: 1920,
        origin: "0px 0px",
        frames: "0%,17%,100%{transform:rotate(-4deg)}35%{transform:rotate(14deg)}44%,56%{transform:rotate(11deg)}76%{transform:rotate(-7deg)}88%{transform:rotate(-4deg)}",
        geometry: r##"
<circle cx="12" cy="12" r="9.65" stroke-width="1.55"/>
<g fill="currentColor" stroke="none" transform="translate(12 12)">
<g transform="translate(0 -8.3)"><g class="part"><path d="M-.2 0Q3.7 0 6.9 3.9L2.1 10.65 3.6 7.75Z"/></g></g>
<g transform="rotate(60) translate(0 -8.3)"><g class="part"><path fill="#B66F94" d="M-.2 0Q3.7 0 6.9 3.9L2.1 10.65 3.6 7.75Z"/></g></g>
<g transform="rotate(120) translate(0 -8.3)"><g class="part"><path d="M-.2 0Q3.7 0 6.9 3.9L2.1 10.65 3.6 7.75Z"/></g></g>
<g transform="rotate(180) translate(0 -8.3)"><g class="part"><path opacity=".72" d="M-.2 0Q3.7 0 6.9 3.9L2.1 10.65 3.6 7.75Z"/></g></g>
<g transform="rotate(240) translate(0 -8.3)"><g class="part"><path d="M-.2 0Q3.7 0 6.9 3.9L2.1 10.65 3.6 7.75Z"/></g></g>
<g transform="rotate(300) translate(0 -8.3)"><g class="part"><path opacity=".72" d="M-.2 0Q3.7 0 6.9 3.9L2.1 10.65 3.6 7.75Z"/></g></g></g>"##,
    },
];
