use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::icons::*;
use crate::components::horizontal_scroller::HorizontalScroller;
use crate::components::media_carousel::MediaCarousel;
use crate::components::platform_icons::PlatformIcons;
use crate::components::price_display::PriceDisplay;
use crate::components::review_score::{ReviewLabelDisplay, ReviewScoreBar};
use crate::components::section_header::SectionHeader;
use crate::components::system_requirements::SystemRequirementsDisplay;
use crate::components::game_card::GameCardMedium;
use crate::components::wishlist_button::WishlistButton;
use crate::data::model::GameSummary;
use crate::data::games;

#[component]
pub fn GameDetailPage(slug: String) -> impl IntoView {
    let slug_for_resource = slug.clone();
    let game_resource = Resource::new(
        move || slug_for_resource.clone(),
        |s| async move { crate::server::functions::get_game_detail(s).await },
    );

    view! {
        <Suspense fallback=|| view! {
            <div class="min-h-screen bg-steam-deepest p-8">
                <div class="max-w-6xl mx-auto grid grid-cols-1 lg:grid-cols-3 gap-8">
                    <div class="lg:col-span-2">
                        <div class="animate-shimmer rounded-lg h-[400px]" />
                    </div>
                    <div class="space-y-4">
                        <div class="animate-shimmer rounded h-8 w-3/4" />
                        <div class="animate-shimmer rounded h-4 w-1/2" />
                        <div class="animate-shimmer rounded h-12 w-full" />
                    </div>
                </div>
            </div>
        }>
            {move || {
                let slug = slug.clone();
                Suspend::new(async move {
                    let game = game_resource.await
                        .ok()
                        .unwrap_or_else(|| games::get_game_by_slug(&slug).unwrap());

                    view! {
                        <div class="min-h-screen bg-steam-deepest relative">
                            // Background artwork (faded)
                            <div
                                class="absolute inset-0 opacity-10 bg-cover bg-center blur-xl"
                                style:background-image=format!("url('{}')", game.header_capsule)
                            />
                            <div class="relative z-10 max-w-6xl mx-auto px-8 py-8">
                                // Two-column layout
                                <div class="grid grid-cols-1 lg:grid-cols-3 gap-8">
                                    // Media carousel (2/3 width)
                                    <div class="lg:col-span-2" data-animate="fade-up">
                                        <MediaCarousel screenshots=game.screenshots.clone() />
                                    </div>

                                    // Sidebar (1/3 width)
                                    <div class="space-y-6" data-animate="slide-right">
                                        // Game info
                                        <div>
                                            <h1 class="text-3xl font-bold text-white mb-2">
                                                {game.title.clone()}
                                            </h1>
                                            <div class="flex items-center gap-2 mb-3 text-sm text-steam-text-secondary">
                                                <span>{game.developer.clone()}</span>
                                                <span><IconBullet class="w-2 h-2 inline".to_string() /></span>
                                                <span>{game.publisher.clone()}</span>
                                            </div>
                                            <div class="flex flex-wrap gap-2 mb-3">
                                                {game.tags.iter().map(|tag| {
                                                    let tag = tag.clone();
                                                    view! {
                                                        <A href=format!("/category/{}", tag.to_lowercase())>
                                                            <span class="px-2 py-0.5 bg-steam-elevated rounded text-xs text-steam-text-secondary hover:text-steam-accent transition-colors">
                                                                {tag}
                                                            </span>
                                                        </A>
                                                    }
                                                }).collect_view()}
                                            </div>
                                            <PlatformIcons platforms=game.platforms.clone() />
                                        </div>

                                        // Review summary
                                        <div class="bg-steam-surface rounded-lg p-4 space-y-2">
                                            <ReviewScoreBar score=game.review_score.clone() />
                                            <ReviewLabelDisplay
                                                label=game.review_score.label
                                                total=game.review_score.total_reviews
                                            />
                                        </div>

                                        // Pricing
                                        <div class="bg-steam-surface rounded-lg p-4 space-y-3">
                                            <PriceDisplay
                                                price=game.price
                                                discount_percent=game.discount_percent
                                                is_free=game.is_free
                                            />
                                            <button class="w-full bg-steam-accent text-white py-3 rounded font-bold text-lg hover:bg-steam-accent/80 transition-colors">
                                                "Add to Cart"
                                            </button>
                                            <WishlistButton game_id=game.id initial_state=false />
                                        </div>
                                    </div>
                                </div>

                                // About section
                                <section class="mt-12" data-animate="fade-up">
                                    <h2 class="text-xl font-bold text-white mb-4">"About This Game"</h2>
                                    <div
                                        class="text-steam-text-secondary leading-relaxed"
                                        inner_html=game.description.clone()
                                    />
                                </section>

                                // DLC section
                                {if !game.dlcs.is_empty() {
                                    view! {
                                        <section class="mt-12">
                                            <h2 class="text-xl font-bold text-white mb-4">"DLC & Expansions"</h2>
                                            <div class="flex gap-4 overflow-x-auto scrollbar-hide">
                                                {game.dlcs.iter().map(|dlc| {
                                                    let title = dlc.title.clone();
                                                    let image = dlc.image.clone();
                                                    let price = dlc.price;
                                                    let discount = dlc.discount_percent;
                                                    view! {
                                                        <div class="bg-steam-surface rounded-lg overflow-hidden flex-shrink-0 w-64">
                                                            <img src=image alt=title.clone() class="w-full h-auto" />
                                                            <div class="p-3">
                                                                <h3 class="text-white text-sm font-medium mb-1">{title}</h3>
                                                                <PriceDisplay
                                                                    price=price
                                                                    discount_percent=discount
                                                                    is_free=false
                                                                />
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </section>
                                    }.into_any()
                                } else {
                                    view! { <div /> }.into_any()
                                }}

                                // System Requirements
                                <section class="mt-12" data-animate="fade-up">
                                    <h2 class="text-xl font-bold text-white mb-4">"System Requirements"</h2>
                                    <div class="bg-steam-surface rounded-lg p-6">
                                        <SystemRequirementsDisplay reqs=game.system_requirements.clone() />
                                    </div>
                                </section>

                                // More Like This
                                <section class="mt-12" data-animate="fade-up">
                                    <SectionHeader title="More Like This" href=None />
                                    <HorizontalScroller animate="stagger-children".to_string()>
                                        {games::all_games()
                                            .into_iter()
                                            .filter(|g| g.id != game.id)
                                            .take(6)
                                            .map(|g| {
                                                view! { <GameCardMedium game=GameSummary::from(g) /> }
                                            })
                                            .collect_view()}
                                    </HorizontalScroller>
                                </section>
                            </div>
                        </div>
                    }
                })
            }}
        </Suspense>
    }
}
