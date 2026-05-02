#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use steam_store::app::{shell, App};
    use steam_store::server::state::AppState;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    use tower_http::compression::CompressionLayer;
    use tower_http::services::ServeDir;

    let conf = get_configuration(Some("Cargo.toml")).unwrap();
    let leptos_options = conf.leptos_options;
    let routes = generate_route_list(|| view! { <App /> });

    let state = AppState {
        leptos_options: leptos_options.clone(),
        carts: Arc::new(Mutex::new(HashMap::new())),
        wishlists: Arc::new(Mutex::new(HashMap::new())),
    };

    let app = Router::new()
        .leptos_routes_with_context(
            &state,
            routes,
            move || {},
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler::<AppState, _>(shell))
        .nest_service("/static", ServeDir::new("static"))
        .nest_service("/media", ServeDir::new("public/media"))
        .nest_service("/js", ServeDir::new("public/js"))
        .layer(CompressionLayer::new())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&leptos_options.site_addr)
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // no client-side main function
}
