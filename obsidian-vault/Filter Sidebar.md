---
title: "Filter Sidebar"
tags: [community, graph, steam-store]
---

# Filter Sidebar

> [!note] Community 3
> 11 nodes in this community.

## Nodes

### filter_sidebar.rs
- **Source:** `A:\web-rust\src\components\filter_sidebar.rs`
- **Type:** code

### FilterState
- **Source:** `A:\web-rust\src\components\filter_sidebar.rs`
- **Type:** code

### .default()
- **Source:** `A:\web-rust\src\components\filter_sidebar.rs`
- **Type:** code

### FilterSidebar()
- **Source:** `A:\web-rust\src\components\filter_sidebar.rs`
- **Type:** code

### Game
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### .sale_price()
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### .display_price()
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### .original_price_display()
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### search.rs
- **Source:** `A:\web-rust\src\pages\search.rs`
- **Type:** code

### SearchPage()
- **Source:** `A:\web-rust\src\pages\search.rs`
- **Type:** code

### get_category_games()
- **Source:** `A:\web-rust\src\server\functions.rs`
- **Type:** code

## Internal Relationships

- `filter_sidebar.rs` --contains--> `FilterState` [EXTRACTED]
- `filter_sidebar.rs` --contains--> `FilterSidebar()` [EXTRACTED]
- `FilterState` --method--> `.default()` [EXTRACTED]
- `.default()` --calls--> `SearchPage()` [INFERRED]
- `Game` --method--> `.sale_price()` [EXTRACTED]
- `Game` --method--> `.display_price()` [EXTRACTED]
- `Game` --method--> `.original_price_display()` [EXTRACTED]
- `.sale_price()` --calls--> `SearchPage()` [INFERRED]
- `.sale_price()` --calls--> `get_category_games()` [INFERRED]
- `search.rs` --contains--> `SearchPage()` [EXTRACTED]

## Cross-Community Connections

- `games_for_category()` → `get_category_games()` (crosses into [[Category Pages]])
- `all_games()` → `SearchPage()` (crosses into [[Game Detail Page]])
- `all_games()` → `get_category_games()` (crosses into [[Game Detail Page]])
- `model.rs` → `Game` (crosses into [[Data Model Types]])
- `functions.rs` → `get_category_games()` (crosses into [[Cart System]])
