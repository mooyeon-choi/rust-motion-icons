use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "folding-mosaic",
        label: "접히는 모자이크",
        meaning: "인쇄 무늬를 새긴 색면들이 모서리를 축으로 차례로 접혔다가 다시 펼쳐집니다.",
        color: "#315C77",
        duration_ms: 3100,
        origin: "0px 0px",
        frames: "0%,12%,100%{transform:skewY(0deg) scaleX(1)}30%{transform:skewY(-6deg) scaleX(.54)}44%,50%{transform:skewY(-12deg) scaleX(.1)}72%{transform:skewY(1deg) scaleX(1.025)}84%{transform:skewY(0deg) scaleX(1)}",
        geometry: r##"
<g stroke="none">
<path d="M3 3h18v18H3Z" fill="#E9DFC9"/>
<g transform="translate(3.5 3.5)"><g class="part"><path d="M0 0h8v8H0Z" fill="currentColor"/><path d="M0 0a8 8 0 0 1 8 8H0Z" fill="#F1AA45"/></g></g>
<g transform="translate(12.5 3.5)"><g class="part" style="--phase:.12"><path d="M0 0h8v8H0Z" fill="#CB5546"/><circle cx="4" cy="4" r="2.65" fill="#FFE4B1"/></g></g>
<g transform="translate(3.5 12.5)"><g class="part" style="--phase:.12"><path d="M0 0h8v8H0Z" fill="#22786F"/><path d="m0 8 8-8v8Z" fill="#91C3A0"/></g></g>
<g transform="translate(12.5 12.5)"><g class="part" style="--phase:.24"><path d="M0 0h8v8H0Z" fill="currentColor"/><path d="M8 0a8 8 0 0 1-8 8V0Z" fill="#EDB555"/></g></g>
</g>"##,
    },
    Illustration {
        name: "orbital-transit",
        label: "궤도 통과",
        meaning: "빛나는 별 둘레의 궤도를 따라 크기와 색이 다른 위성들이 반대 방향으로 지나갑니다.",
        color: "#69CCCF",
        duration_ms: 9600,
        origin: "0px 0px",
        frames: "0%{transform:rotate(0deg)}100%{transform:rotate(360deg)}",
        geometry: r##"
<g transform="translate(12 12)">
<g stroke-width="1.1" stroke="currentColor"><circle r="6"/><circle r="9.3" stroke-opacity=".7"/></g>
<circle r="3.3" fill="#E5A34F" stroke="none"/>
<g transform="rotate(-32)"><g class="part"><circle cx="6" r="1.85" fill="#2F697E" stroke="none"/></g></g>
<g transform="scale(-1 1) rotate(64)"><g class="part" style="--phase:.16"><circle cx="9.3" r="1.5" fill="#BA614B" stroke="none"/></g></g>
</g>"##,
    },
    Illustration {
        name: "signal-weave",
        label: "신호 직조",
        meaning: "서로 교차하는 두 파형이 한 칸씩 흘러가며 직조 무늬를 이어 갑니다.",
        color: "#46C9AC",
        duration_ms: 2200,
        origin: "0px 0px",
        frames: "0%{transform:translateX(0px)}100%{transform:translateX(-8px)}",
        geometry: r##"
<defs><clipPath id="sw-mark"><rect x="2" y="5" width="20" height="14" rx="2.5"/></clipPath>
<g id="sw-pair" fill="none" stroke-width="1.65"><path d="M0 8c1.7 0 2.3 8 4 8s2.3-8 4-8" stroke="#FB997E"/><path d="M0 16c1.7 0 2.3-8 4-8s2.3 8 4 8" stroke="currentColor"/></g></defs>
<g clip-path="url(#sw-mark)"><rect x="2" y="5" width="20" height="14" fill="#29304A" stroke="none"/>
<g class="part"><use href="#sw-pair"/><use href="#sw-pair" x="8"/><use href="#sw-pair" x="16"/><use href="#sw-pair" x="24"/></g></g>"##,
    },
];
