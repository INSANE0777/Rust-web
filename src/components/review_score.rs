use leptos::prelude::*;
use crate::data::model::{ReviewLabel, ReviewScore};

#[component]
pub fn ReviewScoreBar(score: ReviewScore) -> impl IntoView {
    let pct = score.positive_percent;
    view! {
        <div class="flex items-center gap-2">
            <div class="flex-1 h-2 bg-steam-elevated rounded-full overflow-hidden">
                <div
                    class="h-full bg-steam-accent rounded-full transition-all duration-500"
                    style:width=format!("{}%", pct)
                />
            </div>
            <span class={move || format!("text-sm font-medium {}", score.label.color_class())}>
                {format!("{}%", pct)}
            </span>
        </div>
    }
}

#[component]
pub fn ReviewLabelDisplay(label: ReviewLabel, total: u32) -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <span class={move || format!("text-sm font-medium {}", label.color_class())}>
                {label.as_str()}
            </span>
            <span class="text-steam-text-muted text-xs">
                {format!("({})", total)}
            </span>
        </div>
    }
}
