use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    view! {
        <nav class="glass sticky top-0 z-50 px-6 py-3 flex items-center justify-between">
            <div class="flex items-center gap-6">
                <span class="text-xl font-bold text-white">"STEAM"</span>
                <span class="text-steam-text-secondary text-sm">"Store"</span>
            </div>
            <div class="flex items-center gap-4">
                <span class="text-steam-text-secondary text-sm">"🔍 Search"</span>
                <span class="text-steam-text-secondary text-sm">"♡ Wishlist (0)"</span>
            </div>
        </nav>
    }
}
