use leptos::prelude::*;
use crate::components::icons::*;

#[component]
pub fn NavBar(
    set_search_open: WriteSignal<bool>,
    set_cart_open: WriteSignal<bool>,
) -> impl IntoView {
    view! {
        <nav class="glass sticky top-0 z-50 px-6 py-3">
            <div class="max-w-7xl mx-auto flex items-center justify-between">
                <div class="flex items-center gap-8">
                    <a href="/" class="text-xl font-bold text-gradient tracking-wider">"STEAM"</a>
                    <div class="flex items-center gap-1">
                        <a href="/" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">"Store"</a>
                        <a href="/search" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">"Browse"</a>
                        <a href="/category/specials" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">"Specials"</a>
                    </div>
                </div>
                <div class="flex items-center gap-4">
                    <button
                        class="flex items-center gap-2 px-4 py-2 rounded-full glass border border-white/10 text-steam-text-secondary hover:text-steam-accent hover:border-steam-accent/30 transition-all text-sm"
                        on:click=move |_| set_search_open.set(true)
                    >
                        <IconSearch class="w-4 h-4".to_string() />
                        <span>"Search games..."</span>
                    </button>
                    <a href="/wishlist" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">
                        <IconHeartEmpty class="w-4 h-4".to_string() /> " Wishlist"
                    </a>
                    <button
                        class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors"
                        on:click=move |_| set_cart_open.set(true)
                    >
                        <IconCart class="w-4 h-4".to_string() /> " Cart"
                    </button>
                </div>
            </div>
        </nav>
    }
}
