---
title: "Cart System"
tags: [community, graph, steam-store]
---

# Cart System

> [!note] Community 0
> 16 nodes in this community.

## Nodes

### cart_drawer.rs
- **Source:** `A:\web-rust\src\components\cart_drawer.rs`
- **Type:** code

### CartDrawer()
- **Source:** `A:\web-rust\src\components\cart_drawer.rs`
- **Type:** code

### search_overlay.rs
- **Source:** `A:\web-rust\src\components\search_overlay.rs`
- **Type:** code

### SearchOverlay()
- **Source:** `A:\web-rust\src\components\search_overlay.rs`
- **Type:** code

### wishlist_button.rs
- **Source:** `A:\web-rust\src\components\wishlist_button.rs`
- **Type:** code

### WishlistButton()
- **Source:** `A:\web-rust\src\components\wishlist_button.rs`
- **Type:** code

### wishlist.rs
- **Source:** `A:\web-rust\src\pages\wishlist.rs`
- **Type:** code

### WishlistPage()
- **Source:** `A:\web-rust\src\pages\wishlist.rs`
- **Type:** code

### functions.rs
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

### get_featured()
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

### search_games()
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

### add_to_cart()
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

### remove_from_cart()
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

### get_cart()
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

### toggle_wishlist()
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

### get_wishlist()
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

## Internal Relationships

- `cart_drawer.rs` --contains--> `CartDrawer()` [EXTRACTED]
- `CartDrawer()` --calls--> `get_cart()` [INFERRED]
- `CartDrawer()` --calls--> `remove_from_cart()` [INFERRED]
- `search_overlay.rs` --contains--> `SearchOverlay()` [EXTRACTED]
- `SearchOverlay()` --calls--> `search_games()` [INFERRED]
- `wishlist_button.rs` --contains--> `WishlistButton()` [EXTRACTED]
- `WishlistButton()` --calls--> `toggle_wishlist()` [INFERRED]
- `wishlist.rs` --contains--> `WishlistPage()` [EXTRACTED]
- `WishlistPage()` --calls--> `get_wishlist()` [INFERRED]
- `functions.rs` --contains--> `get_featured()` [EXTRACTED]
- `functions.rs` --contains--> `search_games()` [EXTRACTED]
- `functions.rs` --contains--> `add_to_cart()` [EXTRACTED]
- `functions.rs` --contains--> `remove_from_cart()` [EXTRACTED]
- `functions.rs` --contains--> `get_cart()` [EXTRACTED]
- `functions.rs` --contains--> `toggle_wishlist()` [EXTRACTED]
- `functions.rs` --contains--> `get_wishlist()` [EXTRACTED]

## Cross-Community Connections

- `all_games()` → `get_featured()` (crosses into [[Game Detail Page]])
- `all_games()` → `search_games()` (crosses into [[Game Detail Page]])
- `functions.rs` → `get_game_detail()` (crosses into [[Game Detail Page]])
- `functions.rs` → `get_category_games()` (crosses into [[Filter Sidebar]])
