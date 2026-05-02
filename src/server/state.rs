use crate::data::model::{CartItem, WishlistItem};
use leptos::prelude::LeptosOptions;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, axum::extract::FromRef)]
pub struct AppState {
    pub leptos_options: LeptosOptions,
    pub carts: Arc<Mutex<HashMap<String, Vec<CartItem>>>>,
    pub wishlists: Arc<Mutex<HashMap<String, Vec<WishlistItem>>>>,
}
