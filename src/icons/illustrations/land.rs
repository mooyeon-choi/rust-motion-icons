use super::Illustration;

pub(super) const ICONS: &[Illustration] = &[
    Illustration {
        name: "cat",
        label: "고양이",
        meaning: "앉아서 꼬리 끝을 살랑이는 고양이",
        color: "#545079",
        duration_ms: 1600,
        origin: "14px 19px",
        frames: "0%,100%{transform:rotate(0deg)}32%{transform:rotate(-16deg)}72%{transform:rotate(9deg)}",
        geometry: r##"
<path class="part" fill="currentColor" stroke="none" d="M13.2 17.8c3.5 1.6 5.7-.3 5.3-3.3-.3-1.9-1.4-3.7-.7-5.4.4-1 1.5-1.7 2.5-1.2.6.4.6 1 .2 1.5-.7 1 .1 2.2.6 3.8 1.6 5.2-1.9 8.6-7.2 7.4Z"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m3.4 2.4 4 3.1q1.5-.5 3.1 0l3.3-2.9.4 5.6q1.2 2.2-.6 4.4c1.6 1.9 3.7 4.4 2.5 7.1-.5 1-1.6 1.7-3 1.7H5.3c-1.2-.1-1.3-1.4-.2-1.9l.8-.4-.3-5.7q-3.4-1.3-2.4-5.5Zm1.8 6.2q1-.5 2.2.4-.4 1.2-1.5.9-.7-.2-.7-1.3Zm4.3.4q1.2-.8 2.3-.7.2 1.2-.9 1.5-1 .4-1.4-.8ZM8 12.7q2.3 2.4 1.1 6.6l-1.1.4q1.2-3.9 0-7Z"/>
<path d="m4.5 10.6-2.6-.4m2.8 1.3-2.2.8" stroke-width="1.1"/>"##,
    },
    Illustration {
        name: "dog",
        label: "강아지",
        meaning: "옆을 보며 긴 귀를 까딱이는 강아지",
        color: "#815134",
        duration_ms: 1250,
        origin: "8.2px 6.5px",
        frames: "0%,100%{transform:rotate(0deg)}28%{transform:rotate(17deg)}55%{transform:rotate(-9deg)}76%{transform:rotate(4deg)}",
        geometry: r##"
<path d="M5.6 13.2 4.2 19l6.5 2 2.4-4.5 2.7.3c2.7.1 4.8-1.5 5.6-4.7l-5.7-1.7-1.3-3.1C13 4.8 9.5 4 6.5 5.5"/>
<path fill="currentColor" stroke="none" d="M19.1 11.1q1.8-.5 3.1.5.2 1.9-1.7 2.5-1.3-1-1.4-3Z"/>
<circle cx="13.1" cy="9.4" r=".87" fill="currentColor" stroke="none"/>
<path d="m5.2 16.5 6.2 1.9" stroke-width="1.4"/>
<path class="part" fill="currentColor" stroke="none" d="M8.8 5.1c-2.6-1-5 1.2-5.8 3.8-.8 2.6-.3 5.8 1.7 6.5 2.4.9 4.1-1.8 4.4-4.1.2-2.2 1.7-5.4-.3-6.2Z"/>"##,
    },
    Illustration {
        name: "rabbit",
        label: "토끼",
        meaning: "몸을 웅크리고 한쪽 귀를 쫑긋하는 토끼",
        color: "#7C5768",
        duration_ms: 1450,
        origin: "8px 11px",
        frames: "0%,100%{transform:rotate(0deg)}30%{transform:rotate(-15deg)}64%{transform:rotate(9deg)}",
        geometry: r##"
<path d="M8.4 11.7c.4-3.8 4.2-8.9 6.4-9 .9 1.9-1.9 6.8-4.4 9.3"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M6.8 12C4.9 9.3 4.2 3.1 5.6 1.9 7.9.7 10.2 8.4 8.5 12Zm.2-7.7c-.3 1.8.1 3.8.9 5.2.1-1.8-.1-3.6-.9-5.2Z"/>
<circle cx="20.9" cy="14.9" r="1.7" fill="currentColor" stroke="none"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2.3 14.1c.7-2.9 3.1-4.3 5.5-4.3q2.3 0 3.7 1.7c3.6-2.2 8.5-1 9.3 2.9.6 2.8-.3 6.7-4.9 6.7H6.1c-1.3 0-1.5-1.4-.4-2l1.2-.6-.4-1.2c-2.9.4-5-1.2-4.2-3.2Zm3.1-1a.85.85 0 1 0 1.7 0 .85.85 0 1 0-1.7 0Zm10.7.7c-2.7 0-4.5 2.1-3.9 4.7l1.5.2q-1.4-2.9 2.4-4.9Z"/>"##,
    },
    Illustration {
        name: "fox",
        label: "여우",
        meaning: "뾰족한 귀 아래 두 눈을 깜박이는 여우",
        color: "#A14A27",
        duration_ms: 1850,
        origin: "12px 13px",
        frames: "0%,28%,55%,100%{transform:scaleY(1)}40%,44%{transform:scaleY(.12)}",
        geometry: r##"
<path d="m2.8 3 5.8 3.7q3.4-1.4 6.8 0L21.2 3l-1.1 7 1.5 2.8-4.9 3.5-3.8 4.3q-.9.9-1.8 0l-3.8-4.3-4.9-3.5L3.9 10Z"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m2.8 3 5.8 3.7q3.4-1.4 6.8 0L21.2 3l-1.1 7-4.6 1.3-3.5 6.1-3.5-6.1L3.9 10Zm1.9 2.7.6 2.7 1.6-.7Zm14.6 0-2.2 2 1.6.7Z"/>
<g class="part" fill="currentColor" stroke="none"><path d="M4.8 12q2.6-.4 4.6 1.9-2.8.6-4.6-1.9Zm14.4 0q-2.6-.4-4.6 1.9 2.8.6 4.6-1.9Z"/></g>
<path fill="currentColor" stroke="none" d="M10.2 18.2q1.8-.8 3.6 0L12 20.1Z"/>"##,
    },
    Illustration {
        name: "panda",
        label: "판다",
        meaning: "둥근 앞발을 들어 인사하는 판다",
        color: "#354B46",
        duration_ms: 1500,
        origin: "16.5px 19.6px",
        frames: "0%,100%{transform:rotate(0deg)}28%{transform:rotate(-15deg)}54%{transform:rotate(11deg)}76%{transform:rotate(-7deg)}",
        geometry: r##"
<path fill="currentColor" stroke="none" d="M2.5 9.9C.5 8 1.5 4.3 4.1 3.8q2.8-.6 3.5 2.4Zm9.5-4.2c.7-3.1 4.6-3.7 6-.8q1.1 2.6-1.4 4.1Z"/>
<path d="M2.2 14.1c-.2-5.1 3-8.6 7.7-8.7 4.6-.1 8.6 3.1 8.6 8.5 0 3.9-3.2 6.7-8.2 6.7-4.6 0-8-2.5-8.1-6.5Z"/>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M4.3 12.3c.7-2.1 2.7-3.4 4-2.2 1.4 1.1.7 3.7-1 5-2 1.5-3.9-.2-3-2.8Zm2.3-.4a.7.7 0 1 0 1.4 0 .7.7 0 1 0-1.4 0Zm5.1-1.9c1.6-1.4 3.9.3 4.6 2.4 1 2.7-1.3 3.9-3.1 2.6-1.8-1.2-2.7-3.8-1.5-5Zm.6 1.9a.7.7 0 1 0 1.4 0 .7.7 0 1 0-1.4 0Z"/>
<path fill="currentColor" stroke="none" d="M8.5 16.1q1.6-.9 3.4 0 0 1.3-1.7 1.8-1.4-.4-1.7-1.8Z"/>
<path class="part" fill="currentColor" stroke="none" fill-rule="evenodd" d="M15.3 17.9c.4-1.7 1.7-4.1 3-4.8 1.9-.8 3.4.7 3.3 2.6-.1 1.9-1.3 4.3-2.8 5.5-2.1 1.6-4.3-.6-3.5-3.3Zm1.6.4c-.6 1.2.4 2.3 1.5 1.6.7-.5 1.4-1.6.6-2.3-.7-.6-1.6 0-2.1.7Zm.9-2.7a.5.5 0 1 0 1 0 .5.5 0 1 0-1 0Zm1.8.3a.5.5 0 1 0 1 0 .5.5 0 1 0-1 0Z"/>"##,
    },
    Illustration {
        name: "hedgehog",
        label: "고슴도치",
        meaning: "가시 사이로 뾰족한 코를 내밀어 킁킁대는 고슴도치",
        color: "#765034",
        duration_ms: 1200,
        origin: "14px 14px",
        frames: "0%,100%{transform:translate(0,0)}30%{transform:translate(1.1px,-.6px) rotate(-5deg)}62%{transform:translate(-.4px,.2px)}",
        geometry: r##"
<g class="part"><path d="M13.1 9.8c3-.4 4.5 1.6 5.2 3.2l3.4 1.4c-1.5 3.6-5.1 4.5-8.3 3.7"/><circle cx="17.1" cy="13.9" r=".75" fill="currentColor" stroke="none"/><circle cx="21.2" cy="14.4" r=".9" fill="currentColor" stroke="none"/></g>
<path fill="currentColor" stroke="none" fill-rule="evenodd" d="m1.5 16.2 1.7-3.3-1.6-.1 2.9-4.3-1.7.2 4.1-4.1.5 2 3.7-3.5.2 2.7 4-1.8-.7 2.8 3-.4-1.3 3.3c-1.1 2.8-.6 5.8 1 7.8-1.6 1.7-2.5 1.8-3.4 1.9l-.3 1.6h-2.2l-.1-1.5-4.4-.1-.5 1.6H4.3l.2-2.1q-2.5-.9-3-2.7Zm3-2.1 3.4-4.4-1.1 3.7Zm3.5 1.5 3.1-4.7-.8 3.8Z"/>"##,
    },
];
