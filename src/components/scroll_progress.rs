use leptos::prelude::*;

#[component]
pub fn ScrollProgress() -> impl IntoView {
    view! {
        <div
            id="scroll-progress"
            class="fixed top-0 left-0 h-[3px] z-[9999] transition-[width] duration-150"
            style="width: 0%; background: linear-gradient(90deg, #66C0F4, #00F0FF, #B800FF);"
        />
    }
}
