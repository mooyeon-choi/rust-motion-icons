use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "prism-split",
        label: "프리즘 분광",
        meaning: "한 줄기 빛이 삼각 프리즘을 지나 세 빛줄기로 나뉘어 차례로 뻗어 나갑니다.",
        color: "#405484",
        duration_ms: 1760,
        origin: "0px 0px",
        frames: "0%,100%{transform:scaleX(.16);opacity:.4}17%{transform:scaleX(.23);opacity:.65}42%{transform:scaleX(1.04);opacity:1}51%,69%{transform:scaleX(1);opacity:1}87%{transform:scaleX(.48);opacity:.72}",
        geometry: r##"
<path fill="currentColor" fill-opacity=".14" d="M9.8 4 3.8 18.1h13.5Z"/>
<path fill="currentColor" stroke="none" opacity=".28" d="m9.8 4 1.3 12.4 6.2 1.7Z"/>
<path d="m2.05 9.3 4.6 1.9 7 1" stroke-width="1.7"/>
<g transform="translate(13.65 12.2)" stroke-width="1.8">
<g transform="rotate(-27)"><path class="part" d="M0 0h8.3" stroke="#CB5A3E"/></g>
<path class="part" style="--phase:.06" d="M0 0h7.7"/>
<g transform="rotate(28)"><path class="part" style="--phase:.12" d="M0 0h8.4" stroke="#217C75"/></g></g>"##,
    },
    Illustration {
        name: "focus-lock",
        label: "초점 고정",
        meaning: "네 모서리 표시가 중앙의 마름모를 향해 좁혀졌다가 짧게 튕기며 초점을 잡습니다.",
        color: "#236C68",
        duration_ms: 1710,
        origin: "12px 12px",
        frames: "0%,15%,100%{transform:scale(1)}28%{transform:scale(1.08)}47%{transform:scale(.56)}56%{transform:scale(.69)}64%,78%{transform:scale(.63)}93%{transform:scale(1)}",
        geometry: r##"
<path fill="#C86C43" stroke="none" d="m12 8.9 3.1 3.1-3.1 3.1L8.9 12Z"/>
<path class="part" d="M8.6 4.2H5.4q-1.2 0-1.2 1.2v3.2m11.2-4.4h3.2q1.2 0 1.2 1.2v3.2m0 6.8v3.2q0 1.2-1.2 1.2h-3.2m-6.8 0H5.4q-1.2 0-1.2-1.2v-3.2" stroke-width="2.65"/>"##,
    },
    Illustration {
        name: "tape-spool",
        label: "카세트 릴",
        meaning: "카세트 창 안에서 홈이 파인 두 릴이 나란히 돌아가며 테이프를 감습니다.",
        color: "#534E79",
        duration_ms: 1820,
        origin: "0px 0px",
        frames: "0%{transform:rotate(0deg)}23%{transform:rotate(78deg)}52%{transform:rotate(188deg)}78%{transform:rotate(275deg)}100%{transform:rotate(360deg)}",
        geometry: r##"
<rect x="2.1" y="5.2" width="19.8" height="13.9" rx="2.1" fill="currentColor" fill-opacity=".14" stroke-width="1.65"/>
<rect x="3.55" y="7.1" width="16.9" height="7.6" rx="3.6" fill="currentColor" stroke="none"/>
<path d="M6.6 18.9 8 16.6h8l1.4 2.3" stroke-width="1.4"/>
<g fill="#FFCA83" stroke="none">
<g transform="translate(7.7 10.9)"><g class="part"><path fill-rule="evenodd" d="M0-2.85a2.85 2.85 0 1 0 0 5.7 2.85 2.85 0 0 0 0-5.7ZM-1-2.1a2.3 2.3 0 0 1 2 0L.28-.7h-.56ZM1.95.25l.22 1.34-1.48.37-.02-1.05ZM-1.95.25l1.28.66-.02 1.05-1.48-.37Z"/></g></g>
<g transform="translate(16.3 10.9) rotate(115)"><g class="part"><path fill-rule="evenodd" d="M0-2.85a2.85 2.85 0 1 0 0 5.7 2.85 2.85 0 0 0 0-5.7ZM-1-2.1a2.3 2.3 0 0 1 2 0L.28-.7h-.56ZM1.95.25l.22 1.34-1.48.37-.02-1.05ZM-1.95.25l1.28.66-.02 1.05-1.48-.37Z"/></g></g></g>"##,
    },
    Illustration {
        name: "conveyor-step",
        label: "컨베이어 이송",
        meaning: "두 택배 상자가 컨베이어 벨트 위를 한 칸씩 이동하며 번갈아 빠져나갑니다.",
        color: "#31677A",
        duration_ms: 2380,
        origin: "12px 13px",
        frames: "0%,100%{transform:translateX(-6.9px);opacity:0}11%,24%{transform:translateX(-5.8px);opacity:1}39%,54%{transform:translateX(0);opacity:1}70%,83%{transform:translateX(5.8px);opacity:1}94%{transform:translateX(7.1px);opacity:0}95%{transform:translateX(-6.9px);opacity:0}",
        geometry: r##"
<path d="m5.9 18.7-.7 1.8m12.9-1.8.7 1.8" stroke-width="1.8"/>
<rect x="2.3" y="14.25" width="19.4" height="4.45" rx="2.2" fill="currentColor" stroke="none"/>
<path d="M4.8 16.45h.18m6.9 0h.18m6.9 0h.18" stroke="#B7E0CE" stroke-width="1.8"/>
<g class="part" transform="translate(-4.2 0)"><rect x="8.85" y="6.85" width="6.3" height="6.65" rx=".7" fill="currentColor" stroke="none"/><path d="M11.95 7v2" stroke="#B7E0CE" stroke-width="1.35"/></g>
<g class="part" style="--phase:.5" transform="translate(4.2 0)"><rect x="8.85" y="7.95" width="6.3" height="5.55" rx=".7" fill="#C77245" stroke="none"/><path d="M11.95 8v1.7" stroke="#F8DBA9" stroke-width="1.35"/></g>"##,
    },
];
