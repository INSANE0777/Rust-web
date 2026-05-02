use leptos::prelude::*;
use leptos_router::components::A;
use crate::components::price_display::PriceDisplay;
use crate::data::games;
use crate::server::functions::get_wishlist;

#[component]
pub fn WishlistPage() -> impl IntoView {
    let wishlist = Resource::new(|| (), |_| async move { get_wishlist().await.unwrap_or_default() });

    view! {
        <div class="min-h-screen bg-steam-deepest">
            <div class="max-w-4xl mx-auto px-6 py-8">
                <h1 class="text-3xl font-bold text-white mb-6">"Your Wishlist"</h1>

                <Transition
                    fallback=move || view! { <p class="text-steam-text-secondary">"Loading wishlist..."</p> }
                >
                    {move || Suspend::new(async move {
                        let game_ids: Vec<u32> = wishlist.await;
                        if game_ids.is_empty() {
                            return view! {
                                <p class="text-steam-text-secondary text-center py-12">
                                    "Your wishlist is empty. Browse games and add them to your wishlist!"
                                </p>
                            }.into_any();
                        }
                        game_ids.into_iter().filter_map(|id| {
                            games::get_game_by_id(id).map(|game| {
                                let slug = game.slug.clone();
                                let title = game.title.clone();
                                let alt_title = title.clone();
                                let image = game.small_capsule.clone();
                                let tags_str = game.tags.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
                                let price = game.price;
                                let discount = game.discount_percent;
                                let is_free = game.is_free;
                                view! {
                                    <A href=format!("/game/{slug}")>
                                        <div class="flex items-center gap-4 bg-steam-card rounded-lg p-4 hover:bg-steam-surface transition-colors cursor-pointer">
                                            <img
                                                src=image
                                                alt=alt_title
                                                class="w-32 h-12 object-cover rounded flex-shrink-0"
                                                loading="lazy"
                                            />
                                            <div class="flex-1 min-w-0">
                                                <h3 class="text-white font-medium truncate">{title}</h3>
                                                <p class="text-steam-text-secondary text-sm truncate">
                                                    {tags_str}
                                                </p>
                                            </div>
                                            <div class="flex-shrink-0">
                                                <PriceDisplay
                                                    price=price
                                                    discount_percent=discount
                                                    is_free=is_free
                                                />
                                            </div>
                                        </div>
                                    </A>
                                }
                            })
                        }).collect_view().into_any()
                    })}
                </Transition>
            </div>
        </div>
    }
}
