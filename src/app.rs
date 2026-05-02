use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, hooks::use_params_map, path};
use crate::components::navbar::NavBar;
use crate::components::footer::Footer;
use crate::components::search_overlay::SearchOverlay;
use crate::components::cart_drawer::CartDrawer;
use crate::pages::home::HomePage;
use crate::pages::game_detail::GameDetailPage;
use crate::pages::search::SearchPage;
use crate::pages::category::CategoryPage;
use crate::pages::wishlist::WishlistPage;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let (search_open, set_search_open) = signal(false);
    let (cart_open, set_cart_open) = signal(false);

    view! {
        <NavBar set_search_open set_cart_open />
        <Router>
            <Routes fallback=|| "Page not found.">
                <Route path=path!("/") view=HomePage />
                <Route path=path!("/game/:slug") view=move || {
                    let params = use_params_map();
                    let slug = params.get().get("slug").unwrap_or_default();
                    view! { <GameDetailPage slug /> }
                } />
                <Route path=path!("/search") view=SearchPage />
                <Route path=path!("/category/:slug") view=move || {
                    let params = use_params_map();
                    let slug = params.get().get("slug").unwrap_or_default();
                    view! { <CategoryPage slug /> }
                } />
                <Route path=path!("/wishlist") view=WishlistPage />
            </Routes>
        </Router>
        <Footer />
        <SearchOverlay is_open=search_open set_is_open=set_search_open />
        <CartDrawer is_open=cart_open set_is_open=set_cart_open />
    }
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                // GSAP + ScrollTrigger
                <script src="https://cdn.jsdelivr.net/npm/gsap@3/dist/gsap.min.js"></script>
                <script src="https://cdn.jsdelivr.net/npm/gsap@3/dist/ScrollTrigger.min.js"></script>
                // Lenis smooth scroll
                <script src="https://cdn.jsdelivr.net/npm/lenis@1/dist/lenis.min.js"></script>
                <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/lenis@1/dist/lenis.css"/>
                // Animation initialization
                <script src="/js/animations.js" defer></script>
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <link rel="stylesheet" href="/pkg/steam-store.css"/>
                <title>"Steam Store"</title>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}
