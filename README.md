# Rust Motion Icons

Rust CLI로 움직이는 SVG를 생성해 웹 앱의 정적 자산으로 사용합니다. 첫 버전에는 로딩 원호(`loader`)와 성공 체크(`check`)가 들어 있습니다. Leptos 예제는 메모를 저장하는 동안 원호를 표시하고, 저장이 성공하면 체크로 바꿉니다.

| 프리셋 | 기본 동작 | 색상 | 동작 줄이기 |
| --- | --- | --- | --- |
| ![로딩 원호](examples/leptos-save/public/icons/loader.svg) `loader` | 900ms마다 한 바퀴 회전 | `#315EBD` | 정지한 원호 |
| ![저장 완료 체크](examples/leptos-save/public/icons/check.svg) `check` | 480ms 동안 한 번 나타난 뒤 유지 | `#167D52` | 완성된 체크 |

## 아이콘 생성

저장소 루트에서 실행합니다. Rust 도구 체인은 `rustup`의 안정 버전을 사용합니다.

```sh
cargo run --locked -- generate loader --out examples/leptos-save/public/icons/loader.svg
cargo run --locked -- generate check --out examples/leptos-save/public/icons/check.svg
```

다른 프로젝트에서도 명령을 사용하려면 `cargo install --locked --path .`로 설치합니다. 색상은 6자리 RGB, 재생 시간은 100~10,000ms이며 부모 폴더는 자동으로 생성됩니다.

```sh
rust-motion-icons generate check --color '#167D52' --duration-ms 650 --out public/icons/check.svg
```

## Leptos 예제 실행

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk --version 0.22.2
cd examples/leptos-save
trunk serve --locked --open
```

메모를 입력하고 **저장**을 누르면 1.2초 동안 ‘저장 중’ 원호가 보입니다. 예제는 대기를 마친 뒤 브라우저의 `localStorage`에 기록하고, 쓰기가 성공하면 ‘저장 완료’ 체크를 표시합니다. 새로고침하면 메모를 다시 읽습니다. 브라우저가 저장을 거부하면 실패 문구가 표시되며 다시 시도할 수 있습니다.

각 SVG에는 CSS 키프레임과 완성된 정지 도형이 함께 들어 있습니다. 예제는 아래처럼 `<picture>`에서 동작 줄이기 설정을 읽습니다. `#still`은 같은 파일의 정지 도형을 가리키므로 별도 이미지를 배포할 필요가 없습니다.

```html
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="icons/check.svg#still">
  <img src="icons/check.svg" width="24" height="24" alt="">
</picture>
```

상태 문구를 읽는 `role="status"` 영역은 첫 렌더링부터 유지하고, 같은 뜻을 갖는 이미지의 대체 텍스트는 비워 둡니다. [Leptos 예제 소스](examples/leptos-save/src/main.rs)

## 검증 재현

저장소 루트에서 시작합니다. 브라우저 검증에는 Node.js 20 이상과 Python 3가 필요합니다.

```sh
cargo test --locked
(cd examples/leptos-save && trunk build --release --locked)
cd tests/browser
npm ci
npx playwright install chromium firefox webkit
npm test
```

세 브라우저에서 키보드 저장과 새로고침, 외부 SVG의 재생과 정지를 확인합니다. Chromium에서는 20개 아이콘의 프레임 간격과 애니메이션으로 추가되는 JS·Wasm 전송량도 검사합니다. [1단계 검증 결과](docs/STAGE_1.md) · [전체 기획서와 출시 기준](docs/PROJECT_PLAN.md)
