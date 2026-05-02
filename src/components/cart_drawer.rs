use leptos::prelude::*;
use leptos_router::components::A;
use crate::components::icons::*;
use crate::components::price_display::PriceDisplay;
use crate::data::games;
use crate::server::functions::{get_cart, remove_from_cart};

#[component]
pub fn CartDrawer(is_open: ReadSignal<bool>, set_is_open: WriteSignal<bool>) -> impl IntoView {
    let cart = Resource::new(
        move || is_open.get(),
        move |open| async move {
            if open {
                get_cart().await.unwrap_or_default()
            } else {
                vec![]
            }
        },
    );

    let remove_action = Action::new(move |&game_id: &u32| async move {
        remove_from_cart(game_id).await
    });

    view! {
        // Backdrop
        <div
            class="fixed inset-0 bg-black/50 z-40 transition-opacity duration-300"
            class:opacity-0=move || !is_open.get()
            class:pointer-events-none=move || !is_open.get()
            class:opacity-100=is_open
            on:click=move |_| set_is_open.set(false)
        />

        // Drawer
        <div
            class="fixed top-0 right-0 h-full w-96 bg-steam-surface z-50 flex flex-col shadow-2xl transition-transform duration-300"
            class:translate-x-0=is_open
            class:translate-x-full=move || !is_open.get()
        >
            // Header
            <div class="flex items-center justify-between p-4 border-b border-steam-border">
                <h2 class="text-xl font-bold text-white">"Your Cart"</h2>
                <button
                    class="text-steam-text-secondary hover:text-white text-2xl leading-none"
                    on:click=move |_| set_is_open.set(false)
                >
                    <IconClose class="w-4 h-4".to_string() />
                </button>
            </div>

            // Body
            <div class="flex-1 overflow-y-auto p-4 space-y-3">
                <Transition
                    fallback=move || view! { <p class="text-steam-text-secondary">"Loading cart..."</p> }
                >
                    {move || Suspend::new(async move {
                        let items: Vec<_> = cart.await;
                        if items.is_empty() {
                            return view! {
                                <p class="text-steam-text-secondary text-center py-8">"Your cart is empty."</p>
                            }.into_any();
                        }
                        items.into_iter().map(|item| {
                            let game_id = item.game_id;
                            let game = games::get_game_by_id(game_id);
                            let (title, image, price, discount, is_free) = match &game {
                                Some(g) => (
                                    g.title.clone(),
                                    g.small_capsule.clone(),
                                    g.price,
                                    g.discount_percent,
                                    g.is_free,
                                ),
                                None => (
                                    format!("Game #{}", game_id),
                                    String::new(),
                                    0.0,
                                    None,
                                    false,
                                ),
                            };
                            let slug = game.as_ref().map(|g| g.slug.clone()).unwrap_or_default();
                            let alt_title = title.clone();
                            let remove_title = title.clone();
                            view! {
                                <div class="flex items-center gap-3 bg-steam-card rounded-lg p-3">
                                    <A href=format!("/game/{slug}")>
                                        <img
                                            src=image
                                            alt=alt_title
                                            class="w-16 h-6 object-cover rounded flex-shrink-0"
                                        />
                                    </A>
                                    <div class="flex-1 min-w-0">
                                        <A href=format!("/game/{slug}")>
                                            <h3 class="text-white text-sm font-medium truncate">
                                                {title}
                                            </h3>
                                        </A>
                                        <PriceDisplay
                                            price=price
                                            discount_percent=discount
                                            is_free=is_free
                                        />
                                    </div>
                                    <button
                                        class="text-steam-text-secondary hover:text-red-400 text-lg flex-shrink-0"
                                        title=move || format!("Remove {}", remove_title)
                                        on:click=move |_| { remove_action.dispatch(game_id); }
                                    >
                                        <IconClose class="w-3 h-3".to_string() />
                                    </button>
                                </div>
                            }
                        }).collect_view().into_any()
                    })}
                </Transition>
            </div>

            // Footer
            <div class="p-4 border-t border-steam-border">
                <button
                    class="w-full py-3 bg-steam-accent hover:bg-steam-accent-hover text-white font-bold rounded transition-colors"
                    on:click=move |_| {}
                >
                    "Checkout"
                </button>
            </div>
        </div>
    }
}
