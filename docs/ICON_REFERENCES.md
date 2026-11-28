# 기본 아이콘 200종

기존 로딩·성공·오류·동기화·업로드·다운로드 6종에 웹 UI용 아이콘 194종을 더했습니다. 아래 분류에서 사용할 작업을 찾고, 예시의 영문 ID를 CLI의 `generate`나 MCP의 `generate_icon`에 넘길 수 있습니다.

## 선정 근거

2026년 11월 28일 Lucide의 인기순 목록에서 닫기, 검색, 추가, 사용자, 홈, 설정 등 웹 앱의 기본 동작을 먼저 골랐습니다. 여기에 문서 편집기의 실행 취소·다시 실행, 미디어 플레이어의 재생·일시 정지, 상점의 장바구니·결제처럼 한 화면에서 함께 필요한 작업을 보완했습니다. 인기순은 Lucide 안에서의 순서로 해석했고, 최종 200종은 용도별로 선정했습니다. [Lucide 아이콘 목록의 Popularity 정렬](https://lucide.dev/icons/)

Bootstrap Icons의 파일·소통·보안·상거래 등 분류와도 대조했습니다. 추가한 194종 중 102종은 프리셋 ID와 같은 이름의 SVG 파일이 Bootstrap에도 있습니다. 이름이 달라도 같은 용도에 쓰이는 사례로 이 프로젝트의 `home`과 Bootstrap의 `house`, `shopping-cart`와 `cart`가 있습니다. [비교한 Bootstrap 파일 목록](https://github.com/twbs/icons/tree/8ead55224786ab489ad7e5db78b3ab23b2045934/icons) · [홈](https://icons.getbootstrap.com/icons/house/) · [장바구니](https://icons.getbootstrap.com/icons/cart/)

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
| **합계** | **200** | |

상태 14종에는 기존 아이콘 6종이 포함됩니다. Leptos 예제의 `pulse.svg`는 사용자가 가져온 SVG에 모션을 적용하는 별도 샘플입니다.

## 도형 출처와 모션

추가한 194종은 Tabler Icons **v3.53.0**의 24×24 아웃라인 도형을 사용합니다. 새 항목의 기본 모션은 한 번 재생합니다. 예를 들어 `search`는 나타나고, `bell`은 강조되며, `trending-up`과 `trending-down`은 추세 방향으로 이동합니다. [Tabler v3.53.0](https://github.com/tabler/tabler-icons/releases/tag/v3.53.0) · [원본 SVG](https://github.com/tabler/tabler-icons/tree/999041dfbde45ad28e6da8af9d96b492461ffb59/icons/outline) · [MIT 라이선스](../licenses/tabler-icons.txt)

레지스트리의 각 행은 탭으로 나눈 일곱 열로 구성됩니다. 순서는 영문 프리셋 ID, 한국어 이름, 용도, 분류, 모션, Tabler 원본 파일명(확장자 제외), SVG 도형입니다. 예를 들어 `save`는 원본의 `device-floppy.svg`를 사용합니다. 원본을 비교할 때는 여섯 번째 열로 파일을 찾습니다. [레지스트리](../src/reference_icons.tsv) · [저장 아이콘 원본](https://github.com/tabler/tabler-icons/blob/999041dfbde45ad28e6da8af9d96b492461ffb59/icons/outline/device-floppy.svg)
