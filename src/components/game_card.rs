use leptos::prelude::*;
use leptos_router::components::A;
use crate::components::price_display::PriceDisplay;
use crate::components::review_score::ReviewScoreBar;
use crate::components::platform_icons::PlatformIcons;
use crate::data::model::*;

#[component]
pub fn GameCardLarge(game: Game) -> impl IntoView {
    let discount_badge = game.discount_percent.map(|pct| {
        view! {
            <span class="absolute top-3 right-3 bg-steam-green text-white text-xs font-bold px-2 py-1 rounded animate-badge-pulse">
                {format!("-{}%", pct)}
            </span>
        }
    });

    let slug = game.slug.clone();
    let main_capsule = game.main_capsule.clone();
    let title = game.title.clone();
    let tags_str = game.tags.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
    let review_score = game.review_score.clone();
    let price = game.price;
    let discount_percent = game.discount_percent;
    let is_free = game.is_free;

    view! {
        <A href=format!("/game/{slug}")>
            <div class="relative game-card rounded-lg overflow-hidden cursor-pointer group">
                <img
                    src=main_capsule
                    alt=title.clone()
                    class="w-full h-auto object-cover"
                    loading="lazy"
                />
                {discount_badge}
                <div class="absolute inset-0 bg-gradient-to-t from-black/80 via-black/20 to-transparent" />
                <div class="absolute bottom-0 left-0 right-0 p-6">
                    <h3 class="text-2xl font-bold text-white mb-1">{title}</h3>
                    <div class="text-steam-text-secondary text-sm mb-2">
                        {tags_str}
                    </div>
                    <ReviewScoreBar score=review_score />
                    <div class="mt-2">
                        <PriceDisplay
                            price=price
                            discount_percent=discount_percent
                            is_free=is_free
                        />
                    </div>
                </div>
            </div>
        </A>
    }
}

#[component]
pub fn GameCardMedium(game: GameSummary) -> impl IntoView {
    let slug = game.slug.clone();
    let small_capsule = game.small_capsule.clone();
    let title = game.title.clone();
    let platforms = game.platforms.clone();
    let price = game.price;
    let discount_percent = game.discount_percent;
    let is_free = game.is_free;

    let is_top_seller = game.is_top_seller;

    view! {
        <A href=format!("/game/{slug}")>
            <div class="game-card bg-steam-surface rounded-lg overflow-hidden cursor-pointer w-64 flex-shrink-0 relative">
                <img
                    src=small_capsule
                    alt=title.clone()
                    class="w-full h-auto object-cover"
                    loading="lazy"
                />
                {if is_top_seller {
                    view! {
                        <span class="absolute top-2 left-2 bg-steam-accent/90 text-white text-[10px] font-bold px-2 py-0.5 rounded-full uppercase tracking-wider backdrop-blur-sm">
                            "Top Seller"
                        </span>
                    }.into_any()
                } else if discount_percent.is_some() {
                    let pct = discount_percent.unwrap();
                    view! {
                        <span class="absolute top-2 right-2 bg-steam-green text-white text-[10px] font-bold px-2 py-0.5 rounded-full animate-badge-pulse">
                            {format!("-{}%", pct)}
                        </span>
                    }.into_any()
                } else {
                    view! { <span /> }.into_any()
                }}
                <div class="p-3">
                    <h3 class="text-white font-medium text-sm truncate mb-1">{title}</h3>
                    <div class="flex items-center gap-2 mb-2">
                        <PlatformIcons platforms=platforms />
                    </div>
                    <PriceDisplay
                        price=price
                        discount_percent=discount_percent
                        is_free=is_free
                    />
                </div>
            </div>
        </A>
    }
}

#[component]
pub fn GameCardSmall(game: GameSummary) -> impl IntoView {
    let slug = game.slug.clone();
    let small_capsule = game.small_capsule.clone();
    let title = game.title.clone();
    let price = game.price;
    let discount_percent = game.discount_percent;
    let is_free = game.is_free;

    view! {
        <A href=format!("/game/{slug}")>
            <div class="game-card flex items-center gap-3 bg-steam-surface rounded-lg overflow-hidden cursor-pointer p-2">
                <img
                    src=small_capsule
                    alt=title.clone()
                    class="w-20 h-8 object-cover rounded flex-shrink-0"
                    loading="lazy"
                />
                <div class="flex-1 min-w-0">
                    <h3 class="text-white text-sm truncate">{title}</h3>
                    <PriceDisplay
                        price=price
                        discount_percent=discount_percent
                        is_free=is_free
                    />
                </div>
            </div>
        </A>
    }
}
