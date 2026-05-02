use leptos::prelude::*;
use crate::components::hero_carousel::HeroCarousel;
use crate::components::game_card::GameCardMedium;
use crate::components::section_header::SectionHeader;
use crate::components::horizontal_scroller::HorizontalScroller;
use crate::data::games;
use crate::data::categories::all_categories;
use crate::data::model::GameSummary;

#[component]
pub fn HomePage() -> impl IntoView {
    let featured = games::get_featured_games();
    let all = games::all_games();
    let specials: Vec<_> = all.iter().filter(|g| g.discount_percent.is_some()).take(10).cloned().collect();
    let top_sellers: Vec<_> = all.iter().filter(|g| g.is_top_seller).take(10).cloned().collect();
    let upcoming: Vec<_> = all.iter().filter(|g| g.is_new_release).take(10).cloned().collect();
    let free: Vec<_> = all.iter().filter(|g| g.is_free).take(10).cloned().collect();
    let categories = all_categories();

    let reveal_class = "animate-fade-slide-up";

    view! {
        <div class="min-h-screen bg-steam-deepest">
            // Hero Carousel
            <HeroCarousel games=featured />

            // Special Offers
            <section class={format!("py-8 {}", reveal_class)}>
                <SectionHeader title="Special Offers" href=Some("/category/specials") />
                <HorizontalScroller>
                    {specials.into_iter().enumerate().map(|(i, game)| {
                        view! {
                            <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                                <GameCardMedium game=GameSummary::from(game) />
                            </div>
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Top Sellers
            <section class={format!("py-8 {}", reveal_class)}>
                <SectionHeader title="Top Sellers" href=Some("/category/top-sellers") />
                <HorizontalScroller>
                    {top_sellers.into_iter().enumerate().map(|(i, game)| {
                        view! {
                            <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                                <GameCardMedium game=GameSummary::from(game) />
                            </div>
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Popular Upcoming
            <section class={format!("py-8 {}", reveal_class)}>
                <SectionHeader title="Popular Upcoming" href=Some("/category/upcoming") />
                <HorizontalScroller>
                    {upcoming.into_iter().enumerate().map(|(i, game)| {
                        view! {
                            <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                                <GameCardMedium game=GameSummary::from(game) />
                            </div>
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Trending Free
            <section class={format!("py-8 {}", reveal_class)}>
                <SectionHeader title="Trending Free" href=Some("/category/free-to-play") />
                <HorizontalScroller>
                    {free.into_iter().enumerate().map(|(i, game)| {
                        view! {
                            <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                                <GameCardMedium game=GameSummary::from(game) />
                            </div>
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Browse by Genre
            <section class="py-8 px-8">
                <SectionHeader title="Browse by Genre" href=None />
                <div class="flex flex-wrap gap-3 px-8">
                    {categories.iter().map(|cat| {
                        let slug = cat.slug;
                        let name = cat.name;
                        view! {
                            <a
                                href=format!("/category/{}", slug)
                                class="px-4 py-2 bg-steam-surface hover:bg-steam-elevated text-steam-text-secondary hover:text-steam-accent rounded-full text-sm transition-colors border border-white/10"
                            >
                                {name}
                            </a>
                        }
                    }).collect_view()}
                </div>
            </section>
        </div>
    }
}
