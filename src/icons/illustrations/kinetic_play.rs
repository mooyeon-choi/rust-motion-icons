use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "squash-bounce",
        label: "말랑한 바운스",
        meaning: "줄무늬 공이 떨어져 바닥에 납작하게 눌렸다가 작은 반동을 남기며 튀어 오릅니다.",
        color: "#A84434",
        duration_ms: 1540,
        origin: "12px 15px",
        frames: "0%,100%{transform:translateY(-1.5px) scale(1)}15%{transform:translateY(-2.9px) scale(1.02,.97)}35%{transform:translateY(3.3px) scale(.83,1.16)}42%{transform:translateY(5.2px) scale(1.34,.64)}51%{transform:translateY(3.3px) scale(.88,1.12)}66%{transform:translateY(-1.9px) scale(1.03,.98)}80%{transform:translateY(.25px) scale(.98,1.03)}",
        geometry: r##"
<ellipse cx="12" cy="20.7" rx="6.5" ry="1.1" fill="currentColor" stroke="none" opacity=".28"/>
<g class="part" stroke="none"><circle cx="12" cy="10.3" r="4.75" fill="currentColor"/><path fill="#FFD09A" d="M8.1 7.6a4.8 4.8 0 0 1 2.4-1.8c-.3 2.6 1.5 5.1 5.9 6.3a4.8 4.8 0 0 1-1.1 1.8c-4.6-1.5-6.8-3.8-7.2-6.3Z"/></g>"##,
    },
    Illustration {
        name: "liquid-merge",
        label: "방울의 합체",
        meaning: "마주 보는 두 방울이 가운데에서 한 덩어리로 모였다가 다시 갈라집니다.",
        color: "#147B80",
        duration_ms: 1970,
        origin: "0px 0px",
        frames: "0%,100%{transform:translateX(0) scale(1)}16%{transform:translateX(-.55px) scale(.91,1.07)}38%{transform:translateX(3px) scale(1.09,.91)}49%{transform:translateX(4.65px) scale(.94,1.15)}62%{transform:translateX(4.05px) scale(1,1.08)}78%{transform:translateX(2px) scale(1.14,.86)}89%{transform:translateX(-.25px) scale(.96,1.04)}",
        geometry: r##"
<g fill="currentColor" stroke="none"><circle cx="15.1" cy="5.6" r=".85" opacity=".55"/><circle cx="8.5" cy="18.4" r="1.05" opacity=".65"/>
<g transform="translate(6.65 11.7)"><g class="part"><path d="M-4.4.7c0-2.9 1.9-4.9 4.4-4.8 2.3 0 2.7 2.2 4.1 3.2C2.9.5 2.8 2.9.5 3.8c-2.4.8-4.9-.5-4.9-3.1Z"/><path d="M-2.6-.6Q-2.1-2.5-.4-2.6" fill="none" stroke="#A6E6CD" stroke-width="1.2" stroke-linecap="round"/></g></g>
<g transform="translate(17.25 12.15) scale(-1 1)"><g class="part" style="--phase:.035"><path d="M-4.2-.3c0-2.5 1.8-4.1 4.1-3.7 2.2.4 2.65 2.8 4.1 3.9C2.8 1 2.3 3.5 0 3.7c-2.5.3-4.3-1.3-4.2-4Z"/></g></g></g>"##,
    },
    Illustration {
        name: "spring-pop",
        label: "팝업 스프링",
        meaning: "스프링이 몸을 낮췄다가 둥근 손잡이를 밀어 올리고 두 번 흔들리며 멈춥니다.",
        color: "#5B538F",
        duration_ms: 1630,
        origin: "12px 19.5px",
        frames: "0%,13%,92%,100%{transform:scale(1)}37%{transform:scale(1.12,.53)}52%{transform:scale(.94,1.27)}64%{transform:scale(1.035,.85)}75%{transform:scale(.98,1.07)}83%{transform:scale(1.01,.97)}",
        geometry: r##"
<path d="M6.5 20.8h11" stroke-width="2.3" stroke-linecap="round"/>
<g class="part"><path d="M12 19.4 8.6 18l6.8-2.2-6.8-2.1 6.8-2.3L12 10" stroke-width="1.85" stroke-linejoin="round"/>
<rect x="5.4" y="6" width="13.2" height="4.95" rx="2.45" fill="currentColor" stroke="none"/><path d="M8.2 7.6h3.1" stroke="#E9C5FF" stroke-width="1.1" stroke-linecap="round"/></g>"##,
    },
    Illustration {
        name: "ripple-echo",
        label: "메아리 물결",
        meaning: "물방울 아래로 세 겹의 얇은 물결이 시차를 두고 번져 사라집니다.",
        color: "#236A83",
        duration_ms: 1900,
        origin: "0px 0px",
        frames: "0%{transform:scale(.28,.32);opacity:.08}14%{transform:scale(.42,.48);opacity:.94}47%{transform:scale(.78,.79);opacity:.84}78%{transform:scale(1.06,1.04);opacity:.5}100%{transform:scale(1.16,1.13);opacity:0}",
        geometry: r##"
<g transform="translate(12 15.3)" fill="none" stroke="currentColor" stroke-width="1.45"><ellipse class="part" rx="8.65" ry="4.65"/><g transform="scale(.76)"><ellipse class="part" style="--phase:.34" rx="8.65" ry="4.65"/></g><g transform="scale(.5)"><ellipse class="part" style="--phase:.66" rx="8.65" ry="4.65"/></g></g>
<path fill="currentColor" stroke="none" d="M12.1 2.7c-.45 2.3-3 4.15-3 6.4a3 3 0 1 0 6 0c0-2.2-2.45-4.15-3-6.4Z"/><path d="M10.65 9.25q.05 1.05.9 1.25" stroke="#A9E5E3" stroke-width="1.05" stroke-linecap="round"/>"##,
    },
    Illustration {
        name: "spark-burst",
        label: "별빛 팡",
        meaning: "별빛 둘레의 길쭉한 조각들이 잠시 모였다가 여섯 방향으로 퍼집니다.",
        color: "#884778",
        duration_ms: 1590,
        origin: "0px 0px",
        frames: "0%,100%{transform:translateY(.25px) scale(.88);opacity:.68}22%{transform:translateY(.9px) scale(.72);opacity:.47}44%{transform:translateY(-1.5px) scale(1.1);opacity:1}64%{transform:translateY(-2.3px) scale(.91);opacity:.82}83%{transform:translateY(-1.1px) scale(.77);opacity:.52}",
        geometry: r##"
<path fill="currentColor" stroke="none" d="M11.7 6.8q.9 3.5 4.8 4.8-3.9 1.1-4.8 5-.9-3.9-4.9-5 4-1.1 4.9-4.8Z"/>
<g transform="translate(11.7 11.8)" fill="currentColor" stroke="none"><g transform="rotate(-9)"><path class="part" d="M-.85-5.6-.6-8 .65-8.1.9-5.7Z"/></g>
<g transform="rotate(54)"><path class="part" style="--phase:.04" d="m-.95-5.2.45-3 1.2-.3.2 3.2Z"/></g>
<g transform="rotate(112)"><circle class="part" style="--phase:.09" cy="-7.1" r="1.1"/></g>
<g transform="rotate(164)"><path class="part" d="M-.9-5.6-.6-8.6l1.3.1.2 3Z"/></g>
<g transform="rotate(224)"><path class="part" style="--phase:.06" d="m-1.35-6.9 1.3-1.9 1.3 1.9-1.3 1.8Z"/></g>
<g transform="rotate(290)"><circle class="part" style="--phase:.11" cy="-7.25" r="1.1"/></g></g>"##,
    },
    Illustration {
        name: "paper-plane-launch",
        label: "종이비행기 발사",
        meaning: "종이비행기가 잠깐 뒤로 물러났다가 곡선 비행운을 남기며 대각선 위로 쏘아집니다.",
        color: "#325E9A",
        duration_ms: 1860,
        origin: "13px 12px",
        frames: "0%,100%{transform:translate(0,0) rotate(0deg)}21%{transform:translate(-2.1px,1.5px) rotate(8deg)}32%{transform:translate(-2.4px,1.6px) rotate(6deg)}51%{transform:translate(2.1px,-2px) rotate(-6deg)}66%{transform:translate(1.75px,-1.7px) rotate(-2deg)}87%{transform:translate(-.3px,.15px) rotate(1deg)}",
        geometry: r##"
<path d="M2.2 18.4c.8 2 3.9 3.2 5.2 1.85.85-.91.06-2.4-1.13-2.17-1.6.31-1.41 2.26.21 2.6 1.7.34 3.48-1.27 4.55-2.71" fill="none" stroke-width="1.25" stroke-linecap="round" opacity=".72"/>
<path d="m4.5 14.5 2.2-1" stroke-width="1.15" stroke-linecap="round" opacity=".48"/>
<g class="part" stroke="none"><path fill="currentColor" d="m6.7 10.1 13.45-5.4c.4-.16.69.14.55.55L16.4 17a.54.54 0 0 1-.89.21l-3.3-3.18-2.06 2.25c-.23.25-.61.1-.61-.23l.01-3.92-2.88-1.33c-.32-.14-.32-.56.03-.7Z"/><path fill="#B9DFFD" d="m9.55 12.13 8.4-5.27-6.83 6.42-1.58 2.73Z"/></g>"##,
    },
];
