use leptos::prelude::*;
use crate::components::game_card::GameCardMedium;
use crate::data::model::*;
use crate::data::{games, categories};

#[component]
pub fn CategoryPage(slug: String) -> impl IntoView {
    let all = games::all_games();
    let filtered: Vec<GameSummary> = categories::games_for_category(&all, &slug)
        .into_iter()
        .cloned()
        .map(GameSummary::from)
        .collect();

    let title = categories::all_categories()
        .into_iter()
        .find(|c| c.slug == slug.as_str())
        .map(|c| c.name.to_string())
        .unwrap_or_else(|| slug.clone());

    view! {
        <div class="min-h-screen bg-steam-deepest max-w-7xl mx-auto px-8 py-8">
            <h1 class="text-3xl font-bold text-white mb-6">{title}</h1>
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
                {filtered.into_iter().enumerate().map(|(i, game)| {
                    view! {
                        <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                            <GameCardMedium game />
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
