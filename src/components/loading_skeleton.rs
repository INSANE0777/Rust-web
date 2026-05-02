use leptos::prelude::*;

#[component]
pub fn LoadingSkeleton() -> impl IntoView {
    view! {
        <div class="animate-pulse">
            <div class="bg-steam-elevated rounded h-48 w-full mb-4" />
            <div class="bg-steam-elevated rounded h-4 w-3/4 mb-2" />
            <div class="bg-steam-elevated rounded h-4 w-1/2" />
        </div>
    }
}
