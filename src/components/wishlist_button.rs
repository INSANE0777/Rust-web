use leptos::prelude::*;
use crate::components::icons::*;

#[component]
pub fn WishlistButton(game_id: u32, initial_state: bool) -> impl IntoView {
    let (is_wishlisted, set_is_wishlisted) = signal(initial_state);

    let toggle = Action::new(move |&id: &u32| async move {
        crate::server::functions::toggle_wishlist(id).await
    });

    view! {
        <button
            class="flex items-center gap-2 px-4 py-2 rounded border transition-all"
            class:bg-steam-accent=is_wishlisted
            class:border-steam-accent=is_wishlisted
            class:text-white=is_wishlisted
            class:bg-transparent=move || !is_wishlisted.get()
            class:border-steam-text-secondary=move || !is_wishlisted.get()
            class:text-steam-text-secondary=move || !is_wishlisted.get()
            on:click=move |_| {
                toggle.dispatch(game_id);
                set_is_wishlisted.update(|v| *v = !*v);
            }
        >
            {move || if is_wishlisted.get() {
                view! { <><IconHeartFilled class="w-4 h-4".to_string() /> " In Wishlist"</> }.into_any()
            } else {
                view! { <><IconHeartEmpty class="w-4 h-4".to_string() /> " Add to Wishlist"</> }.into_any()
            }}
        </button>
    }
}
