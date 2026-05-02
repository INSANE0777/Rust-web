use leptos::prelude::*;

#[component]
pub fn NavBar(
    set_search_open: WriteSignal<bool>,
    set_cart_open: WriteSignal<bool>,
) -> impl IntoView {
    view! {
        <nav class="glass sticky top-0 z-50 px-6 py-3">
            <div class="max-w-7xl mx-auto flex items-center justify-between">
                <div class="flex items-center gap-8">
                    <a href="/" class="text-xl font-bold text-white tracking-wider">"STEAM"</a>
                    <div class="flex items-center gap-1">
                        <a href="/" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">"Store"</a>
                        <a href="/search" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">"Browse"</a>
                        <a href="/category/specials" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">"Specials"</a>
                    </div>
                </div>
                <div class="flex items-center gap-4">
                    <button
                        class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors"
                        on:click=move |_| set_search_open.set(true)
                    >
                        "🔍 Search"
                    </button>
                    <a href="/wishlist" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">
                        "♡ Wishlist"
                    </a>
                    <button
                        class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors"
                        on:click=move |_| set_cart_open.set(true)
                    >
                        "🛒 Cart"
                    </button>
                </div>
            </div>
        </nav>
    }
}
