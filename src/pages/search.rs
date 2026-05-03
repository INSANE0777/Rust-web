use leptos::prelude::*;
use crate::components::filter_sidebar::*;
use crate::components::game_card::GameCardMedium;
use crate::data::model::*;
use crate::data::games;

#[component]
pub fn SearchPage() -> impl IntoView {
    let (filters, set_filters) = signal(FilterState::default());

    let all_games = games::all_games();

    let filtered_games = Memo::new(move |_| {
        let f = filters.get();
        all_games.iter().filter(|g| {
            // Genre filter
            if !f.genres.is_empty() && !g.tags.iter().any(|t| f.genres.contains(t)) {
                return false;
            }
            // Price filter
            if g.sale_price() > f.max_price {
                return false;
            }
            // Sale filter
            if f.on_sale && g.discount_percent.is_none() {
                return false;
            }
            // Platform filter
            if !f.platforms.is_empty() && !g.platforms.iter().any(|p| f.platforms.contains(p)) {
                return false;
            }
            // Review filter
            if g.review_score.positive_percent < f.min_review {
                return false;
            }
            true
        }).cloned().collect::<Vec<_>>()
    });

    let sidebar = view! {
        <div data-animate="slide-left">
            <FilterSidebar filters set_filters />
        </div>
    }.into_any();

    let game_grid = view! {
        <div class="flex-1">
            <div class="flex items-center justify-between mb-6">
                <h1 class="text-2xl font-bold text-white">"Browse Games"</h1>
                <span class="text-steam-text-muted text-sm">
                    {move || format!("{} games found", filtered_games.read().len())}
                </span>
            </div>
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4" data-animate="stagger-children">
                {move || filtered_games.read().iter().map(|game| {
                    view! {
                        <GameCardMedium game=GameSummary::from(game.clone()) />
                    }
                }).collect_view()}
            </div>
        </div>
    }.into_any();

    view! {
        <div class="min-h-screen bg-steam-deepest">
            <div class="max-w-7xl mx-auto px-8 py-8">
                <div class="flex gap-8">
                    {sidebar}
                    {game_grid}
                    <div class="flex-1">
                        <div class="flex items-center justify-between mb-6">
                            <h1 class="text-2xl font-bold text-white">"Browse Games"</h1>
                            <span class="text-steam-text-muted text-sm">
                                {move || format!("{} games found", filtered_games.read().len())}
                            </span>
                        </div>
                        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4" data-animate="stagger-children">
                            {move || filtered_games.read().iter().map(|game| {
                                view! {
                                    <GameCardMedium game=GameSummary::from(game.clone()) />
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
