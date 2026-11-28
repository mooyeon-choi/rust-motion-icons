use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "sprout",
        label: "새싹",
        meaning: "윗잎을 활짝 펴는 새싹",
        color: "#367248",
        duration_ms: 1700,
        origin: "11.2px 13.1px",
        frames: "0%,100%{transform:rotate(0) scaleX(1)}36%{transform:rotate(-18deg) scaleX(.7)}75%{transform:rotate(4deg) scaleX(1.04)}",
        geometry: r#"<path d="M11 19.5q1.6-5.6-1.3-8.1"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M10.9 13.6C5.1 14.8 2.7 11.6 1.8 6.4c5.8-.2 10.1 1.8 9.1 7.2ZM4.7 8.4c1.6 1.9 2.9 3 4.9 3.8-1.3-2.1-2.9-3.2-4.9-3.8Z"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M10.9 13.6c.3-6.5 3.9-9.6 10.6-10.3-.4 7.7-4.5 10.8-10.6 10.3Zm2.6-2c2.5-1.1 4-3.3 5.6-5.8-2.4 1.3-4.1 3.5-5.6 5.8Z"/>
<path fill="currentColor" stroke="none" d="M2.8 21c2.1-2.4 5.3-2.3 7.1-3.2 1.2-.6 2.1-.3 3.4.3 2.6 1.3 5.4.6 7.6 2.9Z"/>"#,
    },
    Illustration {
        name: "sunflower",
        label: "해바라기",
        meaning: "빛을 따라 꽃송이를 돌리는 해바라기",
        color: "#9A600E",
        duration_ms: 2400,
        origin: "12px 12.8px",
        frames: "0%,100%{transform:rotate(-6deg)}46%,56%{transform:rotate(10deg)}",
        geometry: r##"<path d="M12 12.6q-1.2 5.1.7 8.9"/>
<path fill="currentColor" stroke="none" d="M11.8 18.6c-4.9.8-7.3-1.2-8.5-5 4.1-.6 7.2 1.1 8.5 5Zm.3 1c1-3.6 4.1-5.1 7.6-4.7-1.2 3.5-3.6 5.2-7.6 4.7Z"/>
<g class="part" fill="currentColor" stroke="none"><path id="ray" d="M11.3 5.4c-1.7-1.1-1.5-2.8.7-4.5 2.2 1.7 2.5 3.4.7 4.5Z"/><use href="#ray" transform="rotate(45 12 8.4)"/><use href="#ray" transform="rotate(90 12 8.4)"/><use href="#ray" transform="rotate(135 12 8.4)"/><use href="#ray" transform="rotate(180 12 8.4)"/><use href="#ray" transform="rotate(225 12 8.4)"/><use href="#ray" transform="rotate(270 12 8.4)"/><use href="#ray" transform="rotate(315 12 8.4)"/><circle cx="12" cy="8.4" r="2.38"/></g>"##,
    },
    Illustration {
        name: "tulip",
        label: "튤립",
        meaning: "긴 줄기 끝에서 꽃봉오리가 고개를 끄덕이는 튤립",
        color: "#A34565",
        duration_ms: 1850,
        origin: "12px 13.2px",
        frames: "0%,100%{transform:rotate(0)}35%{transform:rotate(12deg)}76%{transform:rotate(-5deg)}",
        geometry: r#"<path d="M12 12.3v8.5"/>
<path fill="currentColor" stroke="none" d="M12 21.9c-5.4-.8-7.9-5.1-8.4-11.5 3.6 2.3 7.5 6.7 8.4 11.5Zm.1-.1c4.7 0 7.6-3.6 8.9-9.5-4.6 1.8-7.2 4.7-8.9 9.5Z"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M5.3 3.3c2.3.5 3.6 1.6 4.8 2.9.5-1.6 1.2-3.2 2.8-4.7 1.5 1.8 2.1 3.2 2.5 4.8 1.1-1.2 2.2-2 4-2.8.6 6.7-2 10.5-7 10.5-4.9.1-7.5-3.6-7.1-10.7Zm2.4 3.2c.2 2.4 1.3 4.5 3.8 5.4-.9-2.4-2.1-4-3.8-5.4Z"/>"#,
    },
    Illustration {
        name: "cactus",
        label: "선인장",
        meaning: "굽은 팔 끝에서 작은 꽃이 피는 선인장",
        color: "#33775D",
        duration_ms: 2150,
        origin: "18.35px 8.3px",
        frames: "0%,100%{transform:scale(1)}40%{transform:scale(.53,.72)}70%{transform:scale(1.09,.98)}",
        geometry: r#"<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M9.4 21.9v-5.3H8c-3.2 0-4.9-1.9-4.9-4.7V9.4c0-2.6 3.3-2.9 3.3-.1v2c0 1.5.6 2.1 2 2.1h1V6.6c0-2.6.9-4.3 2.9-4.3 2.3 0 3.1 1.7 3.1 4.3v4h1.1c.8 0 1.3-.5 1.3-1.4V8h3.1v1.6c0 2.6-1.6 4.3-4.2 4.3h-1.3v8Zm2.1-15.5v12.5c0 .9 1.4.9 1.4 0V6.4c0-.9-1.4-.9-1.4 0Z"/>
<path class="part" fill="currentColor" stroke="none" d="M18.8 8.6c-2.1-.4-3.1-1.6-3.2-3.1 1-.2 1.8 0 2.4.5-.3-1.3 0-2.4 1-3.4 1 .9 1.2 2.1 1.1 3.2.8-.6 1.7-.8 2.6-.6-.3 1.7-1.6 2.8-3.9 3.4Z"/>"#,
    },
    Illustration {
        name: "monstera",
        label: "몬스테라",
        meaning: "깊게 갈라진 넓은 잎을 흔드는 몬스테라",
        color: "#276755",
        duration_ms: 2450,
        origin: "7.3px 17px",
        frames: "0%,100%{transform:rotate(0)}38%{transform:rotate(-6deg)}72%{transform:rotate(4deg)}",
        geometry: r#"<path d="M3.4 21q3.2-1.2 5.1-5.6"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M7.4 17.4C3.6 16.5 2.1 13.3 2.8 10c1 1.6 2.6 2.4 4.5 2.6-2.2-1.5-3.4-3.3-3.3-4.7 1.5-2.4 3.4-3.3 5.3-3.9-.7 1.5-.8 3.5-.2 5.4.3-2.6 1-4.8 2.7-6.1 3.1-1.1 6.4-.9 9.7-.5-.4 3.6-.4 5.7-2.3 8-1.3 1.1-3.5 1.9-6.4 2.2 2.2.8 4.3.6 6.1-.1-1.2 2.6-2.7 4.6-5.4 5.7-1.6.1-3.3-.9-4.7-2.6.4 2.1 1.4 3.1 2.4 3.9-1.9.2-3.4-.7-3.8-2.5Zm.2-.9c3.4-4.2 7.3-8.2 11.2-11.4-3.5 4.3-6.9 7.7-11.2 11.4Zm5.1-8c-.1-1.1.3-2.4 1.1-2.8s1.1.3.7 1.1-1.2 1.5-1.8 1.7Z"/>"#,
    },
    Illustration {
        name: "fern",
        label: "고사리",
        meaning: "어린 잎의 말린 끝을 천천히 펴는 고사리",
        color: "#476D39",
        duration_ms: 2350,
        origin: "14.6px 11.8px",
        frames: "0%,100%{transform:rotate(0)}40%,55%{transform:rotate(11deg) scale(1.02)}80%{transform:rotate(-3deg)}",
        geometry: r#"<path d="M3.7 21.5c4.9-1.4 8.2-4.6 10.9-10"/>
<path fill="currentColor" stroke="none" d="M7.1 20.1c-3.6-1.9-4.3-4.6-4.1-7.3 2.5 1.2 4.1 3.5 4.1 7.3Zm3.5-2.9c-3.6-1.7-4.6-4.9-4.1-8 2.5 1.5 4.3 4 4.1 8Zm2.8-3.4c-3.3-1.9-4-5.1-3.2-8.3 2.2 1.9 3.7 4.7 3.2 8.3ZM7.3 20c3.5 2.2 7.2 1.5 9.2-.1-3.2-1.5-6.2-1.6-9.2.1Zm3.9-3c3.9 1.6 6.9.4 8.7-1.6-3.4-1-6.1-.7-8.7 1.6Z"/>
<path class="part" stroke-width="1.85" d="M14.5 12.2c1.2-2.3.8-5.3 1.2-7.3.6-2.6 3.2-3.3 4.5-1.5 1.2 1.9-.3 3.9-1.8 3.3-.7-.3-.9-.9-.5-1.4"/>"#,
    },
    Illustration {
        name: "bamboo",
        label: "대나무",
        meaning: "마디진 줄기 곁에서 가는 잎이 나부끼는 대나무",
        color: "#4E7138",
        duration_ms: 1750,
        origin: "12px 12.8px",
        frames: "0%,100%{transform:rotate(0)}28%{transform:rotate(-9deg)}54%{transform:rotate(5deg)}73%{transform:rotate(-3deg)}",
        geometry: r#"<path fill="currentColor" stroke="none" d="M4.2 21.9q1-4.1 1.1-7.2l3.1.4q-.9 3.1-1.1 7.2Zm.4-8.3 4.6.6-.5 1-4.3-.5Zm.9-.7q1.1-3.4 1-6.2l3 .4q-.9 3.1-.9 6.2Zm.4-7.3 4.3.5-.4.9-4.3-.5Zm.9-.7.6-3.3 2.8.4-.5 3.2Zm3.1 17.2q.9-3.8.9-5.8l2.6.3q-.7 2.7-.8 5.8Zm.2-7 4.1.5-.5.9-3.9-.4Zm.9-.7q.8-3 .9-5.3l2.5.4q-.6 2.6-.7 5.3Zm.3-6.4 4 .5-.5.9-3.9-.4Zm1-.7.6-3.2 2.5.3-.5 3.2Z"/>
<g class="part"><path d="M12.1 13.2q3.9-3.1 6-7.5" stroke-width="1.05"/><path fill="currentColor" stroke="none" d="M14.4 11.4c2.8-.7 5.9-.1 7.7 2.6-3 .6-5.9.3-7.7-2.6Zm2.6-2.6c.3-3 1.7-5 4.2-6.1.2 3.1-1.6 5.2-4.2 6.1Zm-1.3 3.1c3 .8 4.6 3 4.8 5.9-2.7-1.1-4.3-3.1-4.8-5.9Z"/></g>"#,
    },
    Illustration {
        name: "cherry-blossom",
        label: "벚꽃",
        meaning: "움푹 팬 꽃잎 한 장이 바람에 흩날리는 벚꽃",
        color: "#A34F74",
        duration_ms: 2400,
        origin: "17px 13.3px",
        frames: "0%,100%{transform:translate(0,0) rotate(0);opacity:1}65%{transform:translate(2px,4px) rotate(34deg);opacity:.75}78%{transform:translate(2.2px,4.8px) rotate(38deg);opacity:0}80%{transform:translate(-.4px,-1px) rotate(-8deg);opacity:0}",
        geometry: r##"<g fill="currentColor" stroke="none"><path id="blossom-petal" d="M10 8.7c-1.9-.9-3.3-2.8-3.1-4.6.1-1.2.9-2.1 2-2.4L10 3.6l1.1-1.9c1.3.4 2.1 1.5 2 2.7-.1 1.8-1.5 3.5-3.1 4.3Z"/><use href="#blossom-petal" transform="rotate(72 10 10.3)"/><use href="#blossom-petal" transform="rotate(144 10 10.3)"/><use href="#blossom-petal" transform="rotate(216 10 10.3)"/><use href="#blossom-petal" transform="rotate(288 10 10.3)"/><circle cx="10" cy="10.3" r=".94"/></g>
<path class="part" fill="currentColor" stroke="none" d="M16.1 14.2c.6-2 2.1-3.1 3.9-2.8l-.1 1.3 1.3.2c-.2 2-2.2 3-5.1 1.3Z"/>"##,
    },
    Illustration {
        name: "pine-tree",
        label: "소나무",
        meaning: "바람에 뾰족한 꼭대기가 흔들리는 소나무",
        color: "#356458",
        duration_ms: 2150,
        origin: "12px 11.1px",
        frames: "0%,100%{transform:rotate(0)}35%{transform:rotate(9deg)}70%{transform:rotate(-5deg)}",
        geometry: r#"<path fill="currentColor" stroke="none" d="M10.4 22v-3.2c-3.3.3-5.6.6-8.3-.1 2.5-1.8 4.5-3.8 5.4-5.5-1.1.2-2 .2-3.1-.1 2.3-1.8 4.1-3.6 5.2-5.6l2.1.9 2.2-1c1.2 2.1 3.2 4.2 5.9 5.7-1.1.4-2.4.4-3.6.2 1.3 2.1 3.5 3.9 6.1 5.2-2.8 1-5.5.6-8.4.2v3.3Zm-3.8-5.4c2.1-.4 3.4-1.2 4.5-2.5-1.8.8-2.8.9-3.6 1Z"/>
<path class="part" fill="currentColor" stroke="none" d="M12.1 1.3c-.9 3.1-3 5.9-5.8 8.2 2.1.4 3.8.2 5.5-.5 1.9.8 3.9 1.1 5.9.6-2.6-2.4-4.7-5.2-5.6-8.3Z"/>"#,
    },
    Illustration {
        name: "lotus",
        label: "연꽃",
        meaning: "물 위에서 가운데 꽃잎을 여는 연꽃",
        color: "#9D4974",
        duration_ms: 2300,
        origin: "12px 15.7px",
        frames: "0%,100%{transform:scale(1)}40%{transform:scale(.65,.83)}74%{transform:scale(1.06,1.02)}",
        geometry: r#"<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M12 2.2c4 3.6 4.5 8.2 0 13.5-4.1-4.3-4.3-8.9 0-13.5Zm-.1 3c-.9 2.3-.9 4.5.1 6.2.5-2 .6-4.1-.1-6.2Z"/>
<path fill="currentColor" stroke="none" d="M3.8 6.2c3.4 1.1 5.7 3.5 6.8 8.1-3.8-.9-6.3-3.5-6.8-8.1Zm16.4 0c-.5 4.6-2.8 7.2-6.8 8.1 1.1-4.1 3.3-6.8 6.8-8.1ZM1.4 12.1c3.3-.5 7.5 1.2 10.6 4.6 3.1-3.4 7.3-5.1 10.6-4.6-1.9 4.7-6 6.5-10.6 6.6-4.7-.1-8.8-1.9-10.6-6.6Z"/>
<path d="M3.5 20.9q3.6 1.1 7.6-.1m3.1.2q3.3.6 6.2-.4" stroke-width="1.15"/>"#,
    },
    Illustration {
        name: "dandelion",
        label: "민들레",
        meaning: "갓털 달린 씨앗 하나를 날려 보내는 민들레",
        color: "#686450",
        duration_ms: 2550,
        origin: "15.6px 8px",
        frames: "0%,100%{transform:translate(0,0) rotate(0);opacity:1}65%{transform:translate(2.6px,-2.6px) rotate(14deg);opacity:.85}79%{transform:translate(3.3px,-3.3px) rotate(7deg);opacity:0}80%{transform:translate(-.5px,.3px);opacity:0}",
        geometry: r##"<path d="M7.4 22q3.1-5.3 2.5-10.5"/>
<g stroke-width=".82"><path id="seed-spoke" d="m9.6 10.5-.3-6.2M7.8 3.1q1.4 2.2 3.2.1m-1.7 1-.1-1.6"/><use href="#seed-spoke" transform="rotate(-36 9.6 10.5)"/><use href="#seed-spoke" transform="rotate(-72 9.6 10.5)"/><use href="#seed-spoke" transform="rotate(-108 9.6 10.5)"/><use href="#seed-spoke" transform="rotate(-144 9.6 10.5)"/><use href="#seed-spoke" transform="rotate(162 9.6 10.5)"/><use href="#seed-spoke" transform="rotate(126 9.6 10.5)"/><use href="#seed-spoke" transform="rotate(90 9.6 10.5)"/></g>
<circle cx="9.6" cy="10.5" r="1.65" fill="currentColor" stroke="none"/><path fill="currentColor" stroke="none" d="M8.7 19.5c-2.4.6-4.3.1-6-1.9l1.7.2-1-2c2.7 1 4.1 2.1 5.3 3.7Z"/>
<g class="part" stroke-width="1.05"><path d="m13.4 9 3-3m-.8.8-.7-2.5m1.2 2.1.3-2.6m-.1 2.2 2.1-1.6m-2 1.7 2.9-.2"/><path d="m12.8 9.8.8-.9" stroke-width="1.65"/></g>"##,
    },
    Illustration {
        name: "wheat",
        label: "밀",
        meaning: "잘 익은 이삭이 산들바람에 기우는 밀",
        color: "#896120",
        duration_ms: 2100,
        origin: "10px 17px",
        frames: "0%,100%{transform:rotate(0)}40%{transform:rotate(8deg)}74%{transform:rotate(-5deg)}",
        geometry: r#"<path d="M7 22q1.9-1.8 3.8-6.3"/>
<path fill="currentColor" stroke="none" d="M8.8 20c-4.1-.8-6.1-3.4-6.6-6.1 3 1 5.4 3 6.6 6.1Z"/>
<g class="part"><path d="M10 17.2q3.3-7.4 5.8-13.4" stroke-width="1.1"/>
<path fill="currentColor" stroke="none" d="M10.5 17.1c-2.8-.5-4.4-3.3-4.4-6.2 2.8 1 4.4 2.8 4.4 6.2Zm.2-.1c.6-3.1 3.4-4.3 6.3-4.4-1 2.8-3.1 4.7-6.3 4.4Zm1.5-4.5c-2.9-.8-3.8-3.3-3.5-5.8 2.3 1 3.7 3 3.5 5.8Zm.2-.2c.6-2.4 3.1-4 5.9-3.9-1 2.4-2.7 4-5.9 3.9Zm1.6-4c-2.5-1-3.1-3.1-2.7-5.1 2.1 1 3.3 2.8 2.7 5.1Zm.4-.4c1-2.4 2.8-3.5 5.1-3.3-.7 2.1-2.6 3.5-5.1 3.3Zm.9-2.4c-.4-1.9.3-3.7 1.8-4.6.8 1.8.3 3.4-1.8 4.6Z"/></g>"#,
    },
];
