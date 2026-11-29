use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;

const NOTE_KEY: &str = "rust-motion-icons.note";
const PRISM_SIZES: &[(u16, u16)] = &[
    (64, 64),
    (192, 192),
    (512, 512),
    (1024, 1024),
    (160, 48),
    (320, 96),
];

#[derive(Clone, Copy, PartialEq)]
enum SaveState {
    Ready,
    Saving,
    Saved,
    Failed,
}

fn storage() -> Result<web_sys::Storage, ()> {
    window().local_storage().ok().flatten().ok_or(())
}

#[component]
fn StatusIcon(src: &'static str) -> impl IntoView {
    view! {
        <picture>
            <source media="(prefers-reduced-motion: reduce)" srcset=format!("{src}#still")/>
            <img src=src alt="" width="24" height="24"/>
        </picture>
    }
}

#[component]
fn MotionPreview(
    src: &'static str,
    label: &'static str,
    duration_ms: u16,
    #[prop(optional)] sizes: &'static [(u16, u16)],
    #[prop(optional)] detailed_src: Option<&'static str>,
) -> impl IntoView {
    let initial = sizes.first().copied().unwrap_or((80, 60));
    let (size, set_size) = signal(initial);
    let large_art = move || {
        let (width, height) = size.get();
        detailed_src.filter(|_| width.min(height) >= 96)
    };
    let artwork = move || large_art().unwrap_or(src);
    view! {
        <figure class:expanded=move || size.get() != initial style=move || {
            let (w, h) = size.get();
            format!("--preview-width:{w}px;--preview-ratio:{w}/{h}")
        }>
            <picture>
                <source media="(prefers-reduced-motion: reduce)" srcset=move || format!("{}?still#still", artwork())/>
                <img src=artwork alt="" width=move || size.get().0 height=move || size.get().1/>
            </picture>
            <figcaption>
                <strong>{label}</strong><small>{duration_ms}"ms 주기"
                    {detailed_src.map(|_| move || if large_art().is_some() { " · 상세 도안" } else { " · 소형 도안" })}
                </small>
                {(!sizes.is_empty()).then(|| view! {
                    <label class="size-picker">"표시 크기 (px)"
                        <select on:change=move |ev| {
                            let index = event_target::<web_sys::HtmlSelectElement>(&ev).selected_index();
                            if let Some(&next) = sizes.get(index as usize) {
                                set_size.set(next);
                            }
                        }>
                            {sizes.iter().map(|&(w, h)| {
                                let usage = if w == h { "" } else { " · 가로 로고" };
                                view! { <option value=format!("{w}x{h}")>{format!("{w} × {h}{usage}")}</option> }
                            }).collect_view()}
                        </select>
                    </label>
                })}
            </figcaption>
        </figure>
    }
}

#[component]
fn App() -> impl IntoView {
    let initial_note = storage()
        .ok()
        .and_then(|s| s.get_item(NOTE_KEY).ok().flatten())
        .unwrap_or_default();
    let (note, set_note) = signal(initial_note);
    let (state, set_state) = signal(SaveState::Ready);

    let save = move |_| {
        if state.get_untracked() == SaveState::Saving {
            return;
        }
        let value = note.get_untracked();
        set_state.set(SaveState::Saving);
        spawn_local(async move {
            // Keep the pending state visible while demonstrating a request.
            TimeoutFuture::new(1200).await;
            let result = storage().and_then(|s| s.set_item(NOTE_KEY, &value).map_err(|_| ()));
            set_state.set(if result.is_ok() {
                SaveState::Saved
            } else {
                SaveState::Failed
            });
        });
    };

    view! {
        <main>
            <header>
                <span class="mark" aria-hidden="true"></span>"Rust Motion Icons"
                <a href="preview.html">"아이콘 카탈로그"</a>
            </header>
            <div class="motion-previews">
                <MotionPreview src="icons/prism-split-800ms.svg" detailed_src="icons/prism-split-detailed-800ms.svg"
                    label="프리즘 분광" duration_ms=800 sizes=PRISM_SIZES/>
                <MotionPreview src="icons/pulse.svg" label="맥동 아이콘" duration_ms=800/>
            </div>
            <section aria-labelledby="title">
                <h1 id="title">"메모 저장"</h1>
                <p id="note-hint">"작성한 메모는 이 브라우저에 저장됩니다."</p>
                <label for="note">"메모 내용"</label>
                <textarea id="note" aria-describedby="note-hint" rows="5"
                    placeholder="메모를 입력하세요"
                    prop:value=move || note.get()
                    readonly=move || state.get() == SaveState::Saving
                    on:input=move |ev| {
                        set_note.set(event_target_value(&ev));
                        set_state.set(SaveState::Ready);
                    }
                ></textarea>
                <div class="actions">
                    <button type="button" on:click=save disabled=move || state.get() == SaveState::Saving>"저장"</button>
                    <span role="status" aria-atomic="true">
                        {move || match state.get() {
                            SaveState::Ready => ().into_any(),
                            SaveState::Saving => view! {
                                <StatusIcon src="icons/loader.svg"/>
                                "저장 중"
                            }.into_any(),
                            SaveState::Saved => view! {
                                <StatusIcon src="icons/check.svg"/>
                                "저장 완료"
                            }.into_any(),
                            SaveState::Failed => view! {
                                <StatusIcon src="icons/error.svg"/>
                                "저장 실패 · 브라우저 저장 공간을 확인하세요."
                            }.into_any(),
                        }}
                    </span>
                </div>
            </section>
        </main>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
