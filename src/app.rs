use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, path};
use crate::components::navbar::NavBar;
use crate::components::footer::Footer;
use crate::pages::home::HomePage;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <NavBar />
        <Router>
            <Routes fallback=|| "Page not found.">
                <Route path=path!("/") view=HomePage />
            </Routes>
        </Router>
        <Footer />
    }
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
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
