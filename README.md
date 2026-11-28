# Rust Motion Icons

Rust 웹 프론트엔드에서 로딩, 저장 완료, 오류 같은 상태를 표현하는 **경량 애니메이션 SVG 생성기**를 기획하는 프로젝트입니다.

개발자는 빌드 전에 Rust CLI에서 아이콘과 색상을 선택하고, 생성된 SVG를 앱의 정적 자산에 넣습니다. 브라우저는 SVG 안의 CSS로 움직임을 재생합니다. 첫 통합 대상은 Leptos이며, 아이콘을 추가할 때 애니메이션용 JavaScript와 WebAssembly의 전송량을 0바이트로 유지하는 것이 목표입니다.

## 첫 버전의 사용 모습

아래는 구현할 인터페이스의 예입니다. 개발자가 저장 완료 아이콘을 한 번 생성합니다.

```sh
rust-motion-icons generate check --color '#167D52' --out public/icons/check.svg
```

Leptos 화면에서는 저장 성공 여부를 담은 `saved` 시그널이 참이 될 때 아이콘과 문구를 표시합니다. 아이콘은 한 번 움직인 후 체크 표시로 남습니다.

```rust
view! {
    <span role="status">
        <Show when=move || saved.get()>
            <img src="/icons/check.svg" width="24" height="24" alt="" />
            "저장 완료"
        </Show>
    </span>
}
```

상태 변화 안내를 위해 앱은 빈 `role="status"` 영역을 먼저 렌더링하고 저장 결과가 도착하면 내용을 갱신합니다.

## 진행 상태

현재는 기획 단계입니다. 첫 개발 과제는 로딩과 저장 완료 아이콘을 실제 Leptos 앱에 넣어 파일 크기, 재생 동작, 운영체제의 동작 줄이기 설정을 검증하는 것입니다. [전체 기획서와 출시 기준](docs/PROJECT_PLAN.md)
