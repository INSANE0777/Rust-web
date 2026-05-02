use leptos::prelude::*;
use crate::data::model::*;
#[cfg(feature = "ssr")]
use crate::data::games;
#[cfg(feature = "ssr")]
use crate::data::categories::games_for_category;
#[cfg(feature = "ssr")]
use crate::server::state::AppState;

#[server(GetFeatured, "/api")]
pub async fn get_featured() -> Result<Vec<GameSummary>, ServerFnError> {
    let all = games::all_games();
    let featured: Vec<GameSummary> = all
        .into_iter()
        .take(5)
        .map(GameSummary::from)
        .collect();
    Ok(featured)
}

#[server(GetGameDetail, "/api")]
pub async fn get_game_detail(slug: String) -> Result<Game, ServerFnError> {
    games::get_game_by_slug(&slug)
        .ok_or_else(|| ServerFnError::new("Game not found"))
}

#[server(SearchGames, "/api")]
pub async fn search_games(query: String) -> Result<Vec<GameSummary>, ServerFnError> {
    let q = query.to_lowercase();
    let results: Vec<GameSummary> = games::all_games()
        .into_iter()
        .filter(|g| {
            g.title.to_lowercase().contains(&q)
                || g.tags.iter().any(|t| t.to_lowercase().contains(&q))
                || g.developer.to_lowercase().contains(&q)
        })
        .map(GameSummary::from)
        .collect();
    Ok(results)
}

#[server(GetCategoryGames, "/api")]
pub async fn get_category_games(slug: String, sort: SortBy) -> Result<Vec<GameSummary>, ServerFnError> {
    let all = games::all_games();
    let mut filtered: Vec<Game> = games_for_category(&all, &slug)
        .into_iter()
        .cloned()
        .collect();

    match sort {
        SortBy::Name => filtered.sort_by(|a, b| a.title.cmp(&b.title)),
        SortBy::PriceAsc => {
            filtered.sort_by(|a, b| a.sale_price().partial_cmp(&b.sale_price()).unwrap())
        }
        SortBy::PriceDesc => {
            filtered.sort_by(|a, b| b.sale_price().partial_cmp(&a.sale_price()).unwrap())
        }
        SortBy::Reviews => {
            filtered.sort_by(|a, b| {
                b.review_score
                    .positive_percent
                    .cmp(&a.review_score.positive_percent)
            })
        }
        SortBy::Relevance | SortBy::ReleaseDate => {}
    }

    Ok(filtered.into_iter().map(GameSummary::from).collect())
}

#[server(AddToCart, "/api")]
pub async fn add_to_cart(game_id: u32) -> Result<Vec<CartItem>, ServerFnError> {
    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("No state"))?;
    let session_id = "demo-session".to_string();
    let mut carts = state.carts.lock().unwrap();
    let cart = carts.entry(session_id).or_default();
    if !cart.iter().any(|item| item.game_id == game_id) {
        cart.push(CartItem { game_id, quantity: 1 });
    }
    Ok(cart.clone())
}

#[server(RemoveFromCart, "/api")]
pub async fn remove_from_cart(game_id: u32) -> Result<Vec<CartItem>, ServerFnError> {
    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("No state"))?;
    let session_id = "demo-session".to_string();
    let mut carts = state.carts.lock().unwrap();
    if let Some(cart) = carts.get_mut(&session_id) {
        cart.retain(|item| item.game_id != game_id);
        Ok(cart.clone())
    } else {
        Ok(vec![])
    }
}

#[server(GetCart, "/api")]
pub async fn get_cart() -> Result<Vec<CartItem>, ServerFnError> {
    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("No state"))?;
    let session_id = "demo-session".to_string();
    let carts = state.carts.lock().unwrap();
    Ok(carts.get(&session_id).cloned().unwrap_or_default())
}

#[server(ToggleWishlist, "/api")]
pub async fn toggle_wishlist(game_id: u32) -> Result<bool, ServerFnError> {
    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("No state"))?;
    let session_id = "demo-session".to_string();
    let mut wishlists = state.wishlists.lock().unwrap();
    let wishlist = wishlists.entry(session_id).or_default();
    if let Some(pos) = wishlist.iter().position(|item| item.game_id == game_id) {
        wishlist.remove(pos);
        Ok(false)
    } else {
        wishlist.push(WishlistItem {
            game_id,
            added_date: "2026-05-02".to_string(),
        });
        Ok(true)
    }
}

#[server(GetWishlist, "/api")]
pub async fn get_wishlist() -> Result<Vec<u32>, ServerFnError> {
    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("No state"))?;
    let session_id = "demo-session".to_string();
    let wishlists = state.wishlists.lock().unwrap();
    Ok(wishlists
        .get(&session_id)
        .map(|w| w.iter().map(|item| item.game_id).collect())
        .unwrap_or_default())
}
