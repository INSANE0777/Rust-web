use leptos::prelude::*;
use crate::components::hero_carousel::HeroCarousel;
use crate::components::stats_bar::StatsBar;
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

    view! {
        <div class="min-h-screen bg-steam-deepest">
            // Hero Carousel
            <div data-animate="scale-in">
                <HeroCarousel games=featured />
            </div>

            // Special Offers
            <section class="py-8" data-animate="fade-up">
                <SectionHeader title="Special Offers" href=Some("/category/specials") />
                <HorizontalScroller animate="stagger-children".to_string()>
                    {specials.into_iter().map(|game| {
                        view! {
                            <GameCardMedium game=GameSummary::from(game) />
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Top Sellers
            <section class="py-8" data-animate="fade-up">
                <SectionHeader title="Top Sellers" href=Some("/category/top-sellers") />
                <HorizontalScroller animate="stagger-children".to_string()>
                    {top_sellers.into_iter().map(|game| {
                        view! {
                            <GameCardMedium game=GameSummary::from(game) />
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Popular Upcoming
            <section class="py-8" data-animate="fade-up">
                <SectionHeader title="Popular Upcoming" href=Some("/category/upcoming") />
                <HorizontalScroller animate="stagger-children".to_string()>
                    {upcoming.into_iter().map(|game| {
                        view! {
                            <GameCardMedium game=GameSummary::from(game) />
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Trending Free
            <section class="py-8" data-animate="fade-up">
                <SectionHeader title="Trending Free" href=Some("/category/free-to-play") />
                <HorizontalScroller animate="stagger-children".to_string()>
                    {free.into_iter().map(|game| {
                        view! {
                            <GameCardMedium game=GameSummary::from(game) />
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Platform Stats
            <StatsBar />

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
