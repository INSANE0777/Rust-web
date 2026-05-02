use leptos::prelude::*;

#[component]
pub fn MediaCarousel(screenshots: Vec<String>) -> impl IntoView {
    let (current, set_current) = signal(0usize);
    let screenshots_for_main = screenshots.clone();

    view! {
        <div class="space-y-3">
            // Main image
            <div class="rounded-lg overflow-hidden bg-steam-surface">
                {move || {
                    let src = screenshots_for_main
                        .get(current.get())
                        .cloned()
                        .unwrap_or_default();
                    view! {
                        <img
                            src=src
                            alt="Screenshot"
                            class="w-full h-auto object-cover transition-opacity duration-300"
                        />
                    }
                }}
            </div>
            // Thumbnails
            <div class="flex gap-2 overflow-x-auto scrollbar-hide">
                {screenshots.iter().enumerate().map(|(i, src)| {
                    let src = src.clone();
                    let is_active = move || current.get() == i;
                    view! {
                        <button
                            class="flex-shrink-0 w-24 h-14 rounded overflow-hidden border-2 transition-all"
                            class:border-steam-accent=is_active
                            class:border-transparent=move || !is_active()
                            class:opacity-100=is_active
                            class:opacity-60=move || !is_active()
                            on:click=move |_| set_current.set(i)
                        >
                            <img src=src alt="Thumbnail" class="w-full h-full object-cover" />
                        </button>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
