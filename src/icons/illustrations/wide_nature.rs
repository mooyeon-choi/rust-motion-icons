use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "aurora-ribbons",
        label: "오로라 커튼",
        meaning: "민트빛과 보랏빛 오로라가 설산 위에서 겹쳐 흐르고 호수에 빛이 비칩니다.",
        color: "#59E8B4",
        duration_ms: 4200,
        origin: "0px 0px",
        frames: "0%,100%{transform:translate(0px,0px) skewX(0deg) scaleY(1)}28%{transform:translate(-.65px,.35px) skewX(-7deg) scaleY(.9)}66%{transform:translate(.55px,-.25px) skewX(5deg) scaleY(1.12)}",
        geometry: r##"
<defs><clipPath id="aurora-medallion"><circle cx="12" cy="12" r="10"/></clipPath></defs>
<g clip-path="url(#aurora-medallion)" stroke="none">
  <circle cx="12" cy="12" r="10" fill="#192C4A"/>
  <path class="part" d="M0 7c6-3 7 3 12 2s8-6 13-5v3c-4-1-8 5-13 5S5 6 0 10Z" fill="#BEA2EF"/>
  <path class="part" style="--phase:.18" d="M-2 11C5 7 7 14 12 12S19 4 25 5v3c-6 0-8 7-13 7s-8-5-14-1Z" fill="currentColor"/>
  <path d="m2 18 4.6-4.2 3.2 2.4 4.7-4.9 7.8 8.1V23H2Z" fill="#375979"/>
  <path d="m11.6 14.3 2.9-3 3 3-.9-.27-1.12.32-.91-1.1-1.65 1.37Z" fill="#C8F9EB"/>
  <path d="m0 18 6-1.85 6 3.25 7-2.2 6 1.7V24H0Z" fill="#122B3D"/>
</g>"##,
    },
    Illustration {
        name: "tidal-contours",
        label: "조수의 등고선",
        meaning: "해 질 녘 바다에서 서로 다른 속도의 물결과 가느다란 포말선이 수평선을 가로지릅니다.",
        color: "#187F85",
        duration_ms: 3600,
        origin: "0px 0px",
        frames: "0%{transform:translateX(0px)}100%{transform:translateX(-12px)}",
        geometry: r##"
<defs>
  <clipPath id="tidal-medallion"><circle cx="12" cy="12" r="10"/></clipPath>
  <path id="tidal-swell" d="M-12 0c3 0 3-2.2 6-2.2S-3 0 0 0s3-2.2 6-2.2S9 0 12 0s3-2.2 6-2.2S21 0 24 0s3-2.2 6-2.2S33 0 36 0s3-2.2 6-2.2S45 0 48 0v14h-60Z"/>
</defs>
<g stroke="none" clip-path="url(#tidal-medallion)">
  <circle cx="12" cy="12" r="10" fill="#FFF0CA"/><circle cx="13" cy="8" r="3.2" fill="#E8794D"/>
  <g transform="translate(0 14)"><use class="part" href="#tidal-swell" fill="currentColor"/></g>
  <g transform="translate(3 17)"><use class="part" style="--phase:.21" href="#tidal-swell" fill="#8CD4C2"/></g>
  <g transform="translate(-1 19.3)"><use class="part" style="--phase:.41" href="#tidal-swell" fill="#104C66"/></g>
</g>"##,
    },
    Illustration {
        name: "meteor-shower",
        label: "협곡의 유성우",
        meaning: "노을이 남은 협곡 위로 꼬리 길이가 다른 유성들이 차례로 비스듬히 떨어집니다.",
        color: "#FFC77D",
        duration_ms: 2500,
        origin: "0px 0px",
        frames: "0%,100%{transform:translate(0px,0px);opacity:1}29%{transform:translate(-4.3px,2.15px);opacity:.65}40%{transform:translate(-5.4px,2.7px);opacity:0}41%,56%{transform:translate(2.7px,-1.35px);opacity:0}68%{transform:translate(2.4px,-1.2px);opacity:.5}",
        geometry: r##"
<defs><clipPath id="meteor-medallion"><circle cx="12" cy="12" r="10"/></clipPath></defs>
<g stroke="none" clip-path="url(#meteor-medallion)">
  <circle cx="12" cy="12" r="10" fill="#302541"/>
  <path d="m4.5 5.8.38.85.84.36-.84.36-.38.86-.36-.86-.84-.36.84-.36Z" fill="#F9EAD3"/>
  <g transform="translate(9 12)"><path class="part" fill="currentColor" d="M-.5.1Q-.58-.32.06-.62L8.7-4.4.6.43Q-.28.87-.5.1Z"/></g>
  <g transform="translate(16 12.9) scale(.65)"><path class="part" style="--phase:.34" fill="#E697A1" d="M-.6.1Q-.64-.42.03-.7L8.5-4.34.6.5Q-.37.97-.6.1Z"/></g>
  <path d="m0 16 5 .9 1.2-1.3h2.4l1.4 2.7 5.6.2 2-2.2 2.7-.2 1.3 2.9H24v4H0Z" fill="#A86468"/>
</g>"##,
    },
];
