# MCP에서 애니메이션 SVG 만들기

[English](MCP.md) · **한국어** · [日本語](MCP.ja.md)

[한국어 사용 설명서](../README.ko.md)

Codex 등 표준 입출력(stdio)을 지원하는 MCP 클라이언트에서 프리셋, SVG 파일 또는 Figma 레이어 하나로 애니메이션 아이콘을 만듭니다. 생성 도구는 독립적인 SVG 마크업을 반환합니다. 클라이언트에 파일을 쓸 권한이 있으면 원하는 저장 경로도 함께 요청할 수 있습니다.

## Codex에 연결하기

MCP 서버는 `main` 브랜치에 있습니다. 안정 버전 CLI만 설치했다면 다음 명령으로 MCP를 포함한 버전을 설치합니다.

```sh
git clone --branch main https://github.com/mooyeon-choi/rust-motion-icons.git
cd rust-motion-icons
cargo install --locked --path .
command -v rust-motion-icons
```

`~/.codex/config.toml`에 다음 항목을 추가합니다. `command`에는 마지막 명령이 출력한 절대 경로를 넣습니다. Figma 링크를 가져올 때만 `env_vars` 줄을 추가합니다.

```toml
[mcp_servers.rust-motion-icons]
command = "/absolute/path/to/rust-motion-icons"
args = ["mcp"]
env_vars = ["FIGMA_ACCESS_TOKEN"]
```

새 Codex 세션에서 “rust-motion-icons에서 장바구니 아이콘을 찾아줘”라고 요청합니다. `list_presets`는 기본 아이콘 334종을 제공합니다. `query`로 영문 이름과 한국어 용도를 검색하거나 `category`에 `동물`과 같은 한국어 분류 이름을 입력해 결과를 좁힐 수 있습니다. Figma 링크가 없어도 프리셋과 직접 내보낸 SVG를 사용할 수 있습니다. [Codex MCP 설정](https://developers.openai.com/codex/mcp/)

## 요청 예시

| 사용하려는 입력 | 클라이언트에 할 요청 | MCP 도구 |
| --- | --- | --- |
| 기본 아이콘 | “어떤 상태 아이콘이 있는지 기본 재생 시간과 함께 보여줘.” | `list_presets` |
| 동물 | “동물 분류에서 고양이를 찾아, 1초 주기로 움직이는 보라색 SVG로 만들어줘.” | `list_presets` → `generate_icon` |
| 색과 속도를 바꾼 프리셋 | “동기화 아이콘을 `#2255CC` 색상으로 만들고, 한 바퀴에 1초가 걸리게 해줘. `public/icons/sync.svg`에 저장해줘.” | `generate_icon` |
| 직접 만든 SVG | “`tests/fixtures/figma-icon.svg`를 읽어서 800ms 주기로 맥동하게 만들고 `public/icons/pulse.svg`에 저장해줘.” | `animate_svg` |
| Figma에서 선택한 레이어 | “이 Figma 링크의 레이어가 700ms 동안 한 번 위로 이동하는 SVG를 만들어 `public/icons/rise.svg`에 저장해줘.”와 함께 링크를 붙여 넣습니다. | `animate_figma_node` |

| 예시 벡터 | MCP로 만든 800ms 맥동 |
| --- | --- |
| ![원본 벡터](../tests/fixtures/figma-icon.svg) | ![맥동하는 벡터](figma-pulse.svg) |

`animate_svg`는 `svg`에 원본 마크업을, `animate_figma_node`는 `url`에 선택 링크를 받습니다. 두 도구 모두 `motion`으로 레이어 전체에 적용할 동작을 선택합니다. `spin`(회전, 1,200ms)과 `pulse`(맥동, 1,000ms)는 반복합니다. `rise`(위로 이동)와 `fall`(아래로 이동)은 기본 540ms 동안 한 번 재생한 뒤 원본 위치에서 멈춥니다. `duration_ms`로 100~10,000ms를 지정할 수 있습니다.

## SVG 크기 지정하기

`generate_icon`, `edit_icon_motion`, `animate_svg`, `animate_figma_node`에서 선택 인수 `size`를 문자열로 받습니다. 512×512px 정사각형은 `"512"`, 헤더용 가로 로고는 `"320x96"`처럼 지정하세요. 그림은 원래 비율을 유지한 채 가운데에 놓입니다. 생략하면 프리셋이나 가져온 SVG의 원래 크기를 사용합니다.

320×96px 로고에서 프리즘의 빛이 800ms마다 갈라지게 하려면 아래 인수로 `edit_icon_motion`을 호출하세요.

```json
{"preset":"prism-split","detail":"detailed","duration_ms":800,"size":"320x96"}
```

`list_presets`에 `{"detail":"detailed"}`를 전달하면 두 도안이 있는 아이콘을 찾을 수 있습니다. 내장 아이콘의 `detail`은 `compact`, `detailed`, `auto` 중에서 고릅니다. 자동 모드는 출력의 짧은 변이 96px 이상이고 상세 도안이 있을 때 그 도안을 사용합니다. 상세 도안의 움직임을 편집하려면 `get_icon_motion`에 `detail`을 지정하고 받은 설정을 `edit_icon_motion`에 전달하세요. 가져온 SVG와 Figma 레이어는 사용자가 제공한 그림을 사용합니다.

와이드 장면은 `list_presets`에 `{"wide":true}`를 전달해 찾습니다. `generate_icon`에 `{"preset":"aurora-ribbons","size":"3840x2160","duration_ms":3200}`를 전달하면 3.2초 주기의 4K 오로라 SVG를 생성합니다.

## 프리셋의 동작 편집하기

MCP 클라이언트에 “고양이 꼬리의 원래 움직임을 읽고, 몸은 그대로 둔 채 800ms 동안 꼬리를 두 번 까딱하게 해줘. 결과를 `cat.svg`로 저장해줘.”라고 요청할 수 있습니다.

1. `get_icon_motion`에 `{"preset":"cat"}`을 보내면 프리셋 ID, 재생 시간·방식·방향, 가속도 곡선, 회전 중심, 원래 키프레임을 돌려줍니다.
2. 받은 구조화 결과를 `edit_icon_motion`에 그대로 넣고 원하는 값만 고칩니다. 속도만 바꾸려면 `{"preset":"cat","duration_ms":800}`이면 됩니다. 원래 회전 중심과 키프레임을 사용합니다.
3. 반환된 SVG를 저장합니다. 나중에 같은 변형을 이어서 편집하려면 호출에 쓴 JSON도 보관하세요. 각 호출은 지정한 기본 프리셋에서 시작합니다.

`edit_icon_motion`에 `{"preset":"domino-wave","duration_ms":800}`을 보내면 도미노가 더 빠르게 넘어집니다. 도미노 사이의 시간 간격도 재생 주기에 맞춰 줄어듭니다.

아래 인수로 `edit_icon_motion`을 호출하면 꼬리가 두 번 움직인 뒤 마지막 20% 구간에서 잠시 멈춥니다. [원래 고양이](https://github.com/mooyeon-choi/rust-motion-icons/blob/main/references/cat.svg) · [편집한 SVG](cat-tail-flick.svg)

```json
{
  "preset": "cat",
  "duration_ms": 800,
  "keyframes": [
    {"at": 0,   "transform": "rotate(0deg)"},
    {"at": 20,  "transform": "rotate(-24deg)"},
    {"at": 40,  "transform": "rotate(0deg)"},
    {"at": 60,  "transform": "rotate(-24deg)"},
    {"at": 80,  "transform": "rotate(0deg)"},
    {"at": 100, "transform": "rotate(0deg)"}
  ]
}
```

`at`은 한 주기의 진행률(%)입니다. 키프레임은 1~32개를 오름차순으로 지정하고 각 프레임에 `transform`이나 `opacity`(0~1), 또는 둘 다 넣습니다. `keyframes`를 보내면 배열 전체가 교체됩니다. 한 시점만 고치려면 원래 배열을 복사해 해당 항목을 수정하세요. 생략한 시작점과 끝점에는 기본 자세의 값이 적용됩니다.

- **움직임**에는 이동 `translate`, `translateX/Y`(px 또는 %), 회전 `rotate`와 기울이기 `skewX/Y`(deg), 크기 `scale`, `scaleX/Y`(배수)를 순서대로 쓰거나 `none`을 사용합니다. 한 프레임에 변환을 최대 8개까지 넣을 수 있습니다. 이동 범위는 ±96px 또는 ±400%, 각도는 ±3,600도, 크기 배수는 ±16입니다. `origin`은 각 축을 0~24로 환산한 `[x,y]` 좌표이며 `[12,12]`가 중앙입니다.
- **타이밍**은 `duration_ms`(100~10,000)와 `easing`(`linear`, `ease`, `ease-in`, `ease-out`, `ease-in-out`)으로 정합니다.
- **재생 방식**은 `playback`에 `loop` 또는 `once`를 지정합니다. 한 번 재생하면 마지막 자세에서 멈춥니다. `direction`은 `normal`, `reverse`, `alternate`, `alternate-reverse` 중 하나입니다. 동작 줄이기 설정에서는 원래 정지 자세를 표시합니다.

`animate_svg`와 `animate_figma_node`에도 원본과 기본 `motion`에 같은 편집 인수를 더할 수 있습니다. 가져온 그림은 전체가 함께 움직입니다. 예를 들어 `"motion":"pulse"`, `"duration_ms":800`, `"playback":"once"`를 주면 한 번만 맥동합니다.

## Figma 레이어 가져오기

1. Figma에서 가져올 아이콘의 레이어나 프레임을 선택하고 **선택 항목 링크 복사(Copy link to selection)** 를 누릅니다. 예시 형식은 `https://www.figma.com/design/AbCdEf123/Icons?node-id=12-34`입니다. 도구는 `node-id`로 내보낼 대상을 찾습니다.
2. 파일을 열 수 있는 Figma 계정에서 `file_content:read` 권한의 개인 액세스 토큰을 발급합니다. Codex를 시작하는 프로세스의 환경 변수 `FIGMA_ACCESS_TOKEN`으로 설정하고 새 세션을 엽니다. 위의 `env_vars` 설정은 변수 이름만 저장합니다. [Figma 인증 문서](https://developers.figma.com/docs/rest-api/authentication/) · [Figma 권한 목록](https://developers.figma.com/docs/rest-api/scopes/)
3. 링크와 원하는 동작을 함께 요청합니다. 서버는 선택한 노드만 SVG로 내보내고 그 SVG에 움직임을 입힙니다. Figma에서 내보내는 글자는 윤곽선으로 처리합니다. [Figma SVG 내보내기 API](https://developers.figma.com/docs/rest-api/file-endpoints/)

벡터 도형, 그룹, 변환, 그라디언트, 내부 클리핑 및 마스크가 있는 아이콘을 사용할 수 있습니다. 가져올 SVG는 최대 1MiB입니다. 비트맵이나 외부 이미지를 포함한 레이어는 벡터 부분을 선택해 내보내세요. 직접 내보낸 SVG에 텍스트가 있다면 먼저 윤곽선으로 변환하세요.

## 웹 앱에서 표시하기

동작 줄이기 설정을 켰을 때 같은 SVG의 원본 도형을 표시하려면 다음처럼 사용합니다. `?still`은 WebKit이 재생 중인 이미지를 캐시에서 다시 쓰지 않도록 정지 화면에 별도 URL을 부여하고, `#still`은 그 안의 정지 도형을 선택합니다.

```html
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="icons/pulse.svg?still#still">
  <img src="icons/pulse.svg" width="32" height="24" alt="">
</picture>
```

옆에 같은 뜻의 텍스트가 있으면 위 예시처럼 대체 텍스트를 비워 둡니다. 아이콘만 의미를 전달한다면 `alt`에 용도를 적습니다.
