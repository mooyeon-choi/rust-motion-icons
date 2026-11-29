# Rust Motion Icons

[English](README.md) · **한국어** · [日本語](README.ja.md)

[한국어 아이콘 카탈로그 열기](https://mooyeon.com/rust-motion-icons/?lang=ko) · [Leptos 예제 바로 열기](https://mooyeon.com/rust-motion-icons/leptos/)

Rust CLI와 MCP에서 웹 UI용 애니메이션 아이콘 **334종**을 제공합니다. `references/`에서 SVG를 바로 복사하거나, 카탈로그에서 이름·용도로 검색하고 움직임을 확인한 뒤 다운로드할 수 있습니다. [SVG 파일 334개](references/) · [오프라인 카탈로그](docs/preview.html) · [선정 기준과 출처](docs/ICON_REFERENCES.md)

공은 바닥에 닿으면 납작해졌다 튀어 오르고, 도미노는 차례로 넘어지고, 프리즘을 통과한 빛은 세 갈래로 갈라집니다. [2D 모션그래픽 26종 보기](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EB%AA%A8%EC%85%98%EA%B7%B8%EB%9E%98%ED%94%BD)

와이드 모션그래픽 6종은 16:9 화면에 맞춰 그린 애니메이션입니다. 장면을 선택해 재생 시간을 바꾸고 Full HD(1920×1080) 또는 4K UHD(3840×2160)로 내려받을 수 있습니다. 같은 장면의 소형 도안도 제공합니다. [와이드 모션그래픽 재생하기](https://mooyeon.com/rust-motion-icons/?lang=ko#format=wide) · [Full HD 오로라 SVG 열기](https://mooyeon.com/rust-motion-icons/widescreen/aurora-ribbons.svg)

동물 12종은 각 동물의 자세와 움직임을 직접 그린 프리셋입니다. 카탈로그에서 **동물** 분류를 선택하거나 CLI에서 `rust-motion-icons list --category 동물`로 찾을 수 있습니다. [동물 미리보기와 파일](docs/ICON_REFERENCES.md#동물-아이콘)

식물 12종, 날씨 6종, 생활용품 6종은 아래 카탈로그에서 움직임을 보고 SVG를 내려받을 수 있습니다. [식물](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EC%8B%9D%EB%AC%BC) · [날씨](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EB%82%A0%EC%94%A8) · [생활용품](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EC%83%9D%ED%99%9C%EC%9A%A9%ED%92%88)

건물 12종과 학용품 12종에는 각각 다른 움직임이 있습니다. 풍차는 네 날개가 돌고, 안전가위는 둥근 날이 벌어졌다 닫힙니다. [건물](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EA%B1%B4%EB%AC%BC) · [학용품](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%ED%95%99%EC%9A%A9%ED%92%88)

교통 지도, 레시피의 조리 단계, 운동 기록에 쓸 수 있는 아이콘도 각 8종씩 제공합니다. [교통수단](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EA%B5%90%ED%86%B5%EC%88%98%EB%8B%A8) · [요리](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EC%9A%94%EB%A6%AC) · [스포츠](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EC%8A%A4%ED%8F%AC%EC%B8%A0)

음악 수업에 쓸 악기, 캠핑 장비와 풍경, 천문 관측과 우주 탐사를 다룬 아이콘을 각 8종씩 볼 수 있습니다. [악기](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EC%95%85%EA%B8%B0) · [캠핑](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EC%BA%A0%ED%95%91) · [우주·천문](https://mooyeon.com/rust-motion-icons/?lang=ko#category=%EC%9A%B0%EC%A3%BC%C2%B7%EC%B2%9C%EB%AC%B8)

아래는 상태를 표시하는 기존 프리셋입니다.

| 프리셋 | 기본 동작 | 색상 | 동작 줄이기 |
| --- | --- | --- | --- |
| ![로딩 원호](examples/leptos-save/public/icons/loader.svg) `loader` | 900ms마다 한 바퀴 회전 | `#315EBD` | 정지한 원호 |
| ![저장 완료 체크](examples/leptos-save/public/icons/check.svg) `check` | 480ms 동안 한 번 나타난 뒤 유지 | `#167D52` | 완성된 체크 |
| ![오류](examples/leptos-save/public/icons/error.svg) `error` | 느낌표를 한 번 강조 | `#B23C40` | 원 안의 느낌표 |
| ![동기화](examples/leptos-save/public/icons/sync.svg) `sync` | 두 화살표가 함께 회전 | `#0E766F` | 원을 따라 놓인 두 화살표 |
| ![업로드](examples/leptos-save/public/icons/upload.svg) `upload` | 화살표가 받침선에서 위로 이동 | `#7353A6` | 위쪽 화살표와 받침선 |
| ![다운로드](examples/leptos-save/public/icons/download.svg) `download` | 화살표가 받침선을 향해 아래로 이동 | `#196796` | 아래쪽 화살표와 받침선 |

## MCP로 내 아이콘 만들기

`main` 버전의 CLI를 MCP 클라이언트에 연결하면 “동기화 아이콘을 파란색으로 만들고 한 바퀴에 1초가 걸리게 해줘”처럼 요청할 수 있습니다. 직접 만든 SVG나 Figma에서 복사한 레이어 링크에는 회전, 맥동, 위로 이동, 아래로 이동을 적용할 수 있습니다. Figma 링크를 가져올 때만 Figma 토큰이 필요합니다. [설치와 사용 예시](docs/MCP.ko.md)

`get_icon_motion`으로 원하는 아이콘의 원래 키프레임을 읽고 `edit_icon_motion`으로 편집할 수 있습니다. 예를 들어 “고양이 몸은 고정하고 꼬리만 800ms 동안 두 번 까딱하게 해줘”라고 요청하세요. [동작 편집 예시](docs/MCP.ko.md#프리셋의-동작-편집하기)

## CLI 사용

안정 버전 Rust를 설치한 뒤 다음 명령으로 334종이 포함된 `main` 버전을 설치합니다. 기존 6종을 배포한 버전도 받을 수 있습니다. [v0.1.0 릴리스](https://github.com/mooyeon-choi/rust-motion-icons/releases/tag/v0.1.0)

```sh
git clone --branch main https://github.com/mooyeon-choi/rust-motion-icons.git
cd rust-motion-icons
cargo install --locked --path .
```

설치 후에는 빈 폴더에서도 아이콘을 검색하고 생성할 수 있습니다. 검색에는 영문 ID와 한국어 이름·용도를 사용할 수 있습니다. 분류 필터에는 목록에 표시된 한국어 분류 이름을 그대로 입력합니다.

```sh
rust-motion-icons list
rust-motion-icons list --query search
rust-motion-icons list --category 동물
rust-motion-icons generate cat --color '#6C408A' --duration-ms 1000 --out public/icons/cat.svg
rust-motion-icons preview --out preview.html
```

위 명령은 보라색 고양이가 1초 주기로 꼬리를 흔드는 SVG를 만듭니다. `preview.html`을 브라우저에서 열면 오프라인에서도 카탈로그를 사용할 수 있습니다. 처음 열면 영어로 표시되며, 언어 선택에서 **한국어**나 **日本語**로 바꿀 수 있습니다. 영문 ID 또는 세 언어의 아이콘 이름으로 검색하세요. 아이콘을 선택하면 16·24·32px의 재생·정지 모습을 비교하고 SVG를 내려받을 수 있습니다.

`--color`는 6자리 RGB, `--duration-ms`는 100~10,000ms입니다. 두 옵션을 생략하면 프리셋 기본값을 사용합니다. `--out`의 부모 폴더는 자동으로 생성합니다. 설치 전에는 저장소 루트에서 `cargo run --locked -- list`처럼 실행할 수 있습니다.

### 로고와 큰 이미지로 사용하기

카탈로그에서 아이콘을 열고 크기를 고르면 그 크기로 미리 보고 SVG를 내려받을 수 있습니다. 정사각형은 한 변이 24·64·192·512·1024px이고, 헤더용 가로 로고는 160×48px와 320×96px입니다. 그림을 원래 비율로 가운데에 배치하므로 정사각 심벌을 가로 로고로 내보내면 좌우에 투명한 여백이 생깁니다.

```sh
rust-motion-icons generate prism-split --size 512 --duration-ms 800 --out public/icons/prism.svg
rust-motion-icons generate prism-split --size 320x96 --duration-ms 800 --out public/icons/prism-logo.svg
```

CLI에서는 정사각형에 양의 정수 하나를, 직사각형에 `2048x1152`처럼 `가로x세로`를 지정합니다. 생략하면 프리셋의 기본 크기는 24×24px입니다. [Leptos 예제에서 800ms 프리즘의 크기 바꿔 보기](https://mooyeon.com/rust-motion-icons/leptos/)

### 소형 도안과 대형 상세 도안 고르기

334종 모두 소형 도안이 있습니다. 프리즘·풍차·해바라기·고래 등 18종은 큰 화면용으로 세부를 따로 그렸습니다. 카탈로그에서 같은 크기로 두 도안을 비교하고, 원하는 재생 시간을 지정해 SVG로 내려받을 수 있습니다. [상세 도안 18종 보기](https://mooyeon.com/rust-motion-icons/?lang=ko#detail=detailed) · [512px SVG 파일](references/detailed/)

```sh
rust-motion-icons list --detail detailed
rust-motion-icons list --wide
rust-motion-icons generate aurora-ribbons --size 3840x2160 --duration-ms 3200 --out aurora-4k.svg
rust-motion-icons generate prism-split --detail compact --size 48 --duration-ms 800 --out prism-small.svg
rust-motion-icons generate prism-split --detail detailed --size 512 --duration-ms 1200 --out prism-large.svg
```

기본값인 `--detail auto`는 출력의 짧은 변이 96px 이상일 때 해당 아이콘의 상세 도안을 고릅니다. 예를 들어 프리즘은 160×48px 로고에서 소형, 320×96px 로고에서 상세로 생성됩니다. 도안은 SVG를 내보낼 때 정해집니다. 웹 레이아웃에서 표시 크기에 따라 그림을 바꾸려면 두 파일을 각각 사용하세요.

## Leptos 예제 실행

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk --version 0.22.2
cd examples/leptos-save
trunk serve --locked --open
```

예제 상단의 **아이콘 카탈로그**에서 334종을 둘러볼 수 있습니다. 메모 입력란 위에는 800ms 주기로 재생되는 맥동 아이콘과 프리즘 분광이 있습니다. 프리즘의 세 빛줄기가 차례로 뻗는 모습을 볼 수 있습니다. 기기의 동작 줄이기 설정을 켜면 원본 도형이 정지 상태로 표시됩니다.

메모를 입력하고 **저장**을 누르면 1.2초 동안 ‘저장 중’ 원호가 보입니다. 예제는 대기를 마친 뒤 브라우저의 `localStorage`에 기록하고, 쓰기가 성공하면 ‘저장 완료’ 체크를 표시합니다. 새로고침하면 메모를 다시 읽습니다. 브라우저가 저장을 거부하면 오류 아이콘과 실패 문구가 표시되며 다시 시도할 수 있습니다.

## 웹 페이지에 아이콘 넣기

앞에서 만든 `public/icons/cat.svg`를 웹 앱의 `/icons/cat.svg`로 제공하세요. 아래 `<picture>`는 사용자의 동작 줄이기 설정에 따라 같은 파일의 정지 도형을 선택합니다. `?still`은 브라우저가 재생 화면과 정지 화면을 구분해 캐시하도록 합니다.

```html
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="/icons/cat.svg?still#still">
  <img src="/icons/cat.svg" width="24" height="24" alt="고양이">
</picture>
```

아이콘만 의미를 전달하면 `alt`에 용도를 적습니다. Leptos 예제처럼 아이콘 옆에 같은 뜻의 상태 문구가 있으면 `alt=""`로 두고, 문구를 읽는 `role="status"` 영역을 첫 렌더링부터 유지합니다. [Leptos 예제 소스](examples/leptos-save/src/main.rs)

## 검증 재현

저장소 루트에서 시작합니다. 브라우저 검증에는 Node.js 20 이상과 Python 3가 필요합니다.

```sh
cargo test --locked
cargo build --locked
python3 scripts/reference_assets.py target/debug/rust-motion-icons --check
(cd examples/leptos-save && trunk build --release --locked)
cd tests/browser
npm ci
npx playwright install chromium firefox webkit
npm test
```

카탈로그 데이터를 수정한 뒤에는 `--check`를 빼고 같은 스크립트를 실행하면 SVG와 오프라인 HTML을 다시 생성합니다.

Chromium·Firefox·WebKit에서 오프라인 미리보기, Leptos 저장 예제, MCP로 애니메이션을 적용한 SVG의 재생 및 정지 상태를 검증합니다. Chromium에서는 20개 아이콘의 프레임 간격과 애니메이션으로 추가되는 JS·Wasm 전송량도 검사합니다. [2단계 검증 결과](docs/STAGE_2.md) · [1단계 검증 결과](docs/STAGE_1.md) · [전체 기획서](docs/PROJECT_PLAN.md)

모션그래픽 성능만 재현하려면 `tests/browser`에서 `npx playwright test kinetic-performance.spec.js --project=chromium`을 실행합니다. 24px SVG 24개를 동시에 띄워 기존 도안과 새 도안을 번갈아 5회씩 측정합니다. 60Hz 환경의 목표는 프레임 간격 95백분위가 20ms 이하인 것입니다.
