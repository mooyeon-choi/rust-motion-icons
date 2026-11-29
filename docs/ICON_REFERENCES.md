# 기본 아이콘 334종

상태 아이콘 6종, 웹 UI용 아웃라인 194종, 직접 그린 일러스트 아이콘 134종을 제공합니다. 아래 분류에서 사용할 작업을 찾고, 예시의 영문 ID를 CLI의 `generate`나 MCP의 `generate_icon`에 넘길 수 있습니다.

## 선정 근거

2026년 11월 28일 Lucide의 인기순 목록에서 닫기, 검색, 추가, 사용자, 홈, 설정 등 웹 앱의 기본 동작을 먼저 골랐습니다. 여기에 문서 편집기의 실행 취소·다시 실행, 미디어 플레이어의 재생·일시 정지, 상점의 장바구니·결제처럼 한 화면에서 함께 필요한 작업을 보완했습니다. 인기순은 Lucide 안에서의 순서로 해석했고, 기본 UI 아이콘 200종은 용도별로 선정했습니다. [Lucide 아이콘 목록의 Popularity 정렬](https://lucide.dev/icons/)

Bootstrap Icons의 파일·소통·보안·상거래 등 분류와도 대조했습니다. 추가한 194종 중 102종은 프리셋 ID와 같은 이름의 SVG 파일이 Bootstrap에도 있습니다. 이름이 달라도 같은 용도에 쓰이는 사례로 이 프로젝트의 `home`과 Bootstrap의 `house`, `shopping-cart`와 `cart`가 있습니다. [비교한 Bootstrap 파일 목록](https://github.com/twbs/icons/tree/8ead55224786ab489ad7e5db78b3ab23b2045934/icons) · [홈](https://icons.getbootstrap.com/icons/house/) · [장바구니](https://icons.getbootstrap.com/icons/cart/)

Lucide의 교통·식음료·스포츠 분류와 기존 260종을 대조했습니다. 교통 지도에서 이동 수단을 고를 때, 레시피에서 조리 단계를 표시할 때, 운동 기록에서 종목을 고를 때 쓸 수 있도록 세 분류를 추가했습니다. 버스와 자전거처럼 이동 수단을 따로 표시하는 Bootstrap Icons 사례도 참고했습니다. 새 24종의 도형과 움직임은 직접 그렸습니다. [Lucide 분류](https://lucide.dev/icons/categories) · [케이블카](https://lucide.dev/icons/cable-car) · [냄비](https://lucide.dev/icons/cooking-pot) · [배구공](https://lucide.dev/icons/volleyball) · [Bootstrap 버스](https://icons.getbootstrap.com/icons/bus-front/) · [Bootstrap 자전거](https://icons.getbootstrap.com/icons/bicycle/)

음악 수업의 악기 선택, 캠핑 준비물 확인, 천문 관측과 탐사 활동 설명에 쓸 세 분류를 추가했습니다. 기존 284종의 음표·지도·달 아이콘과 용도를 대조하고 Lucide의 기타·텐트·궤도 항목을 참고했습니다. 24종의 도형과 애니메이션은 이 프로젝트에서 직접 그렸습니다. [기타](https://lucide.dev/icons/guitar) · [텐트](https://lucide.dev/icons/tent-tree) · [궤도](https://lucide.dev/icons/orbit)

기존 모션그래픽 20종은 작은 화면에서도 동작을 읽을 수 있도록 공, 판, 물방울 같은 도형으로 직접 그렸습니다. 도미노가 넘어지는 간격은 재생 주기에 비례합니다. 뉴턴의 요람과 모래시계는 회전 중심을 달리하고, 프리즘은 빛이 세 갈래로 뻗는 순간을 시차로 표현합니다.

와이드 모션그래픽 6종은 16:9 상세 도안과 24×24 소형 도안을 따로 그렸습니다. 오로라·파도·유성은 자연의 움직임을, 모자이크·천체 궤도·신호 직조는 도형의 순차적인 움직임을 표현합니다. [와이드 모션그래픽 카탈로그](https://mooyeon.com/rust-motion-icons/?lang=ko#format=wide) · [오로라 커튼 Full HD SVG 원본](widescreen/aurora-ribbons.svg)

## 분류

| 분류 | 개수 | 대표 프리셋 |
| --- | ---: | --- |
| 탐색 | 20 | `home`, `search`, `menu` |
| 편집 | 24 | `copy`, `undo`, `save` |
| 파일 | 16 | `file-text`, `folder`, `attachment` |
| 소통 | 20 | `mail`, `chat`, `bell` |
| 계정·보안 | 15 | `user`, `lock`, `fingerprint` |
| 미디어 | 19 | `play`, `pause`, `captions` |
| 일정·위치 | 13 | `calendar`, `map-pin`, `locate` |
| 쇼핑·결제 | 15 | `shopping-cart`, `credit-card`, `receipt` |
| 화면·설정 | 19 | `settings`, `filter`, `checkbox` |
| 장치·네트워크 | 13 | `smartphone`, `wifi`, `battery` |
| 데이터·개발 | 12 | `chart-bar`, `code`, `git-branch` |
| 상태 | 14 | `loader`, `check`, `warning` |
| 동물 | 12 | `cat`, `butterfly`, `octopus` |
| 식물 | 12 | `sprout`, `lotus`, `dandelion` |
| 날씨 | 6 | `rain-cloud`, `rainbow`, `windsock` |
| 생활용품 | 6 | `tea-cup`, `metronome`, `toaster` |
| 건물 | 12 | `skyscraper`, `lighthouse`, `observatory` |
| 학용품 | 12 | `drawing-compass`, `eraser`, `safety-scissors` |
| 교통수단 | 8 | `bicycle`, `cable-car`, `sailboat` |
| 요리 | 8 | `simmering-pot`, `rolling-pin`, `pepper-mill` |
| 스포츠 | 8 | `basketball-hoop`, `bowling`, `jump-rope` |
| 악기 | 8 | `acoustic-guitar`, `accordion`, `xylophone` |
| 캠핑 | 8 | `dome-tent`, `camping-lantern`, `hammock` |
| 우주·천문 | 8 | `ringed-planet`, `lunar-rover`, `solar-eclipse` |
| 모션그래픽 | 26 | `squash-bounce`, `domino-wave`, `iris-shutter` |
| **합계** | **334** | |

상태 14종에는 기존 아이콘 6종이 포함됩니다. Leptos 예제의 `pulse.svg`는 사용자가 가져온 SVG에 모션을 적용하는 별도 샘플입니다.

## 도형 출처와 모션

추가한 194종은 Tabler Icons **v3.53.0**의 24×24 아웃라인 도형을 사용합니다. 이 194종의 기본 모션은 한 번 재생합니다. 예를 들어 `search`는 나타나고, `bell`은 강조되며, `trending-up`과 `trending-down`은 추세 방향으로 이동합니다. [Tabler v3.53.0](https://github.com/tabler/tabler-icons/releases/tag/v3.53.0) · [원본 SVG](https://github.com/tabler/tabler-icons/tree/999041dfbde45ad28e6da8af9d96b492461ffb59/icons/outline) · [MIT 라이선스](../licenses/tabler-icons.txt)

Tabler 도형을 담은 레지스트리의 각 행은 탭으로 나눈 일곱 열로 구성됩니다. 순서는 영문 프리셋 ID, 한국어 이름, 용도, 분류, 모션, Tabler 원본 파일명(확장자 제외), SVG 도형입니다. 예를 들어 `save`는 원본의 `device-floppy.svg`를 사용합니다. 원본을 비교할 때는 여섯 번째 열로 파일을 찾습니다. [레지스트리](../src/reference_icons.tsv) · [저장 아이콘 원본](https://github.com/tabler/tabler-icons/blob/999041dfbde45ad28e6da8af9d96b492461ffb59/icons/outline/device-floppy.svg)

## 동물 아이콘

동물 12종은 24×24 격자에 직접 그렸습니다. 동물마다 몸의 일부가 움직이며, 색상과 반복 주기를 바꿀 수 있습니다. 웹에 넣을 때는 아래 예시처럼 `<picture>`로 동작 줄이기 설정을 읽어 기본 자세를 표시합니다.

| 아이콘과 SVG | 움직임 | 기본 주기 |
| --- | --- | ---: |
| ![](../references/cat.svg) [고양이 · `cat`](../references/cat.svg) | 꼬리 끝을 좌우로 흔듭니다. | 1600ms |
| ![](../references/dog.svg) [강아지 · `dog`](../references/dog.svg) | 늘어진 귀를 까딱입니다. | 1250ms |
| ![](../references/rabbit.svg) [토끼 · `rabbit`](../references/rabbit.svg) | 한쪽 귀를 쫑긋 세웁니다. | 1450ms |
| ![](../references/fox.svg) [여우 · `fox`](../references/fox.svg) | 두 눈을 깜박입니다. | 1850ms |
| ![](../references/panda.svg) [판다 · `panda`](../references/panda.svg) | 앞발을 들어 인사합니다. | 1500ms |
| ![](../references/hedgehog.svg) [고슴도치 · `hedgehog`](../references/hedgehog.svg) | 코를 내밀어 킁킁댑니다. | 1200ms |
| ![](../references/owl.svg) [올빼미 · `owl`](../references/owl.svg) | 눈동자가 좌우를 살핍니다. | 2100ms |
| ![](../references/hummingbird.svg) [벌새 · `hummingbird`](../references/hummingbird.svg) | 제자리에서 날갯짓합니다. | 820ms |
| ![](../references/butterfly.svg) [나비 · `butterfly`](../references/butterfly.svg) | 날개를 접었다 폅니다. | 1200ms |
| ![](../references/whale.svg) [고래 · `whale`](../references/whale.svg) | 두 갈래 물줄기를 뿜습니다. | 1750ms |
| ![](../references/turtle.svg) [바다거북 · `turtle`](../references/turtle.svg) | 앞지느러미로 물살을 젓습니다. | 1400ms |
| ![](../references/octopus.svg) [문어 · `octopus`](../references/octopus.svg) | 둥글게 만 팔을 흔듭니다. | 1250ms |

```sh
rust-motion-icons list --category 동물
rust-motion-icons generate cat --color '#69427E' --duration-ms 1000 --out cat.svg
```

```html
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="cat.svg?still#still">
  <img src="cat.svg" alt="고양이" width="24" height="24">
</picture>
```
