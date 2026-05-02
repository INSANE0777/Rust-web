use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::icons::*;
use crate::components::price_display::PriceDisplay;
use crate::data::model::Game;

#[component]
pub fn HeroCarousel(games: Vec<Game>) -> impl IntoView {
    let (current, set_current) = signal(0usize);
    let len = games.len();

    // Auto-rotate every 6 seconds (browser only — set_interval panics on server)
    #[cfg(feature = "hydrate")]
    {
        let _ = set_interval(
            move || {
                set_current.update(|c| *c = (*c + 1) % len);
            },
            std::time::Duration::from_secs(6),
        );
    }

    let go_to = move |idx: usize| {
        set_current.set(idx);
    };
    let go_prev = move |_| {
        set_current.update(|c| *c = if *c == 0 { len - 1 } else { *c - 1 });
    };
    let go_next = move |_| {
        set_current.update(|c| *c = (*c + 1) % len);
    };

    view! {
        <div class="relative w-full h-[70vh] overflow-hidden hero-gradient-bg">
            // Slides
            <div class="relative w-full h-full">
                {games.iter().enumerate().map(|(i, game)| {
                    let title = game.title.clone();
                    let tags_display = game.tags.iter().take(4).cloned().collect::<Vec<_>>().join(", ");
                    let slug = game.slug.clone();
                    let capsule = game.main_capsule.clone();
                    let price = game.price;
                    let discount = game.discount_percent;
                    let is_free = game.is_free;
                    let is_active = move || current.get() == i;
                    view! {
                        <div
                            class="absolute inset-0 transition-opacity duration-700 ease-in-out"
                            class:opacity-100=is_active
                            class:opacity-0=move || !is_active()
                            class:z-10=is_active
                        >
                            <img
                                src=capsule
                                alt=title.clone()
                                class="w-full h-full object-cover"
                            />
                            // Cinematic vignette
                            <div class="absolute inset-0 bg-gradient-to-r from-steam-deepest/80 via-transparent to-steam-deepest/80" />
                            <div class="absolute inset-0 bg-gradient-to-t from-steam-deepest via-steam-deepest/40 to-transparent" />
                            <div class="absolute bottom-12 left-12 right-12 max-w-2xl">
                                <h2 class="text-4xl font-bold text-white mb-2">{title}</h2>
                                <div class="text-steam-text-secondary text-sm mb-3">
                                    {tags_display}
                                </div>
                                <div class="mb-4">
                                    <PriceDisplay
                                        price=price
                                        discount_percent=discount
                                        is_free=is_free
                                    />
                                </div>
                                <div class="flex gap-3">
                                    <A href=format!("/game/{}", slug)>
                                        <button class="btn-primary bg-steam-accent text-white px-6 py-2 rounded font-medium">
                                            "View Details"
                                        </button>
                                    </A>
                                </div>
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>

            // Navigation arrows
            <button
                class="absolute left-4 top-1/2 -translate-y-1/2 z-20 bg-black/40 hover:bg-black/60 text-white p-3 rounded-full transition-colors"
                on:click=go_prev
            >
                <IconArrowLeft class="w-6 h-6 text-white".to_string() />
            </button>
            <button
                class="absolute right-4 top-1/2 -translate-y-1/2 z-20 bg-black/40 hover:bg-black/60 text-white p-3 rounded-full transition-colors"
                on:click=go_next
            >
                <IconArrowRight class="w-6 h-6 text-white".to_string() />
            </button>

            // Dot indicators
            <div class="absolute bottom-6 left-1/2 -translate-x-1/2 z-20 flex gap-2">
                {(0..len).map(|i| {
                    let is_active = move || current.get() == i;
                    view! {
                        <button
                            class=move || {
                                if is_active() {
                                    "w-3 h-3 rounded-full transition-all duration-300 bg-steam-accent scale-125".to_string()
                                } else {
                                    "w-3 h-3 rounded-full transition-all duration-300 bg-white/30".to_string()
                                }
                            }
                            on:click=move |_| go_to(i)
                        />
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
