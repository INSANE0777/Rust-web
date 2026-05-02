use leptos::prelude::*;
use crate::data::model::SystemRequirements;

#[component]
pub fn SystemRequirementsDisplay(reqs: SystemRequirements) -> impl IntoView {
    let (active_tab, set_active_tab) = signal(true); // true = minimum

    let render_req = |r: crate::data::model::Requirements| {
        view! {
            <div class="grid grid-cols-2 gap-2 text-sm">
                <span class="text-steam-text-muted">"OS:"</span>
                <span class="text-steam-text-primary">{r.os}</span>
                <span class="text-steam-text-muted">"Processor:"</span>
                <span class="text-steam-text-primary">{r.processor}</span>
                <span class="text-steam-text-muted">"Memory:"</span>
                <span class="text-steam-text-primary">{r.memory}</span>
                <span class="text-steam-text-muted">"Graphics:"</span>
                <span class="text-steam-text-primary">{r.graphics}</span>
                <span class="text-steam-text-muted">"Storage:"</span>
                <span class="text-steam-text-primary">{r.storage}</span>
            </div>
        }
    };

    view! {
        <div>
            <div class="flex gap-2 mb-4">
                <button
                    class=move || if active_tab.get() { "px-4 py-1 bg-steam-accent text-white rounded text-sm" } else { "px-4 py-1 bg-steam-elevated text-steam-text-secondary rounded text-sm" }
                    on:click=move |_| set_active_tab.set(true)
                >
                    "Minimum"
                </button>
                <button
                    class=move || if !active_tab.get() { "px-4 py-1 bg-steam-accent text-white rounded text-sm" } else { "px-4 py-1 bg-steam-elevated text-steam-text-secondary rounded text-sm" }
                    on:click=move |_| set_active_tab.set(false)
                >
                    "Recommended"
                </button>
            </div>
            {move || if active_tab.get() {
                render_req(reqs.minimum.clone())
            } else {
                render_req(reqs.recommended.clone())
            }}
        </div>
    }
}
