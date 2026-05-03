---
title: "Game Detail Page"
tags: [community, graph, steam-store]
---

# Game Detail Page

> [!note] Community 1
> 12 nodes in this community.

## Nodes

### games.rs
- **Source:** `A:\web-rust\src\data\games.rs`
- **Type:** code

### img()
- **Source:** `A:\web-rust\src\data\games.rs`
- **Type:** code

### make_req()
- **Source:** `A:\web-rust\src\data\games.rs`
- **Type:** code

### all_games()
- **Source:** `A:\web-rust\src\data\games.rs`
- **Type:** code

### get_game_by_slug()
- **Source:** `A:\web-rust\src\data\games.rs`
- **Type:** code

### get_game_by_id()
- **Source:** `A:\web-rust\src\data\games.rs`
- **Type:** code

### get_featured_games()
- **Source:** `A:\web-rust\src\data\games.rs`
- **Type:** code

### game_detail.rs
- **Source:** `A:\web-rust\src\pages\game_detail.rs`
- **Type:** code

### GameDetailPage()
- **Source:** `A:\web-rust\src\pages\game_detail.rs`
- **Type:** code

### home.rs
- **Source:** `A:\web-rust\src\pages\home.rs`
- **Type:** code

### HomePage()
- **Source:** `A:\web-rust\src\pages\home.rs`
- **Type:** code

### get_game_detail()
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

## Internal Relationships

- `games.rs` --contains--> `img()` [EXTRACTED]
- `games.rs` --contains--> `make_req()` [EXTRACTED]
- `games.rs` --contains--> `all_games()` [EXTRACTED]
- `games.rs` --contains--> `get_game_by_slug()` [EXTRACTED]
- `games.rs` --contains--> `get_game_by_id()` [EXTRACTED]
- `games.rs` --contains--> `get_featured_games()` [EXTRACTED]
- `all_games()` --calls--> `get_game_by_slug()` [EXTRACTED]
- `all_games()` --calls--> `get_game_by_id()` [EXTRACTED]
- `all_games()` --calls--> `get_featured_games()` [EXTRACTED]
- `all_games()` --calls--> `HomePage()` [INFERRED]
- `get_game_by_slug()` --calls--> `get_game_detail()` [INFERRED]
- `get_featured_games()` --calls--> `HomePage()` [INFERRED]
- `game_detail.rs` --contains--> `GameDetailPage()` [EXTRACTED]
- `GameDetailPage()` --calls--> `get_game_detail()` [INFERRED]
- `home.rs` --contains--> `HomePage()` [EXTRACTED]

## Cross-Community Connections

- `all_categories()` → `HomePage()` (crosses into [[Category Pages]])
- `games.rs` → `make_review()` (crosses into [[Category Pages]])
- `all_games()` → `CategoryPage()` (crosses into [[Category Pages]])
- `all_games()` → `SearchPage()` (crosses into [[Filter Sidebar]])
- `all_games()` → `get_featured()` (crosses into [[Cart System]])
- `all_games()` → `search_games()` (crosses into [[Cart System]])
- `all_games()` → `get_category_games()` (crosses into [[Filter Sidebar]])
- `functions.rs` → `get_game_detail()` (crosses into [[Cart System]])
