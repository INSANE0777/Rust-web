---
title: "Category Pages"
tags: [community, graph, steam-store]
---

# Category Pages

> [!note] Community 2
> 12 nodes in this community.

## Nodes

### categories.rs
- **Source:** `A:\web-rust\src\data\categories.rs`
- **Type:** code

### Category
- **Source:** `A:\web-rust\src\data\categories.rs`
- **Type:** code

### all_categories()
- **Source:** `A:\web-rust\src\data\categories.rs`
- **Type:** code

### games_for_category()
- **Source:** `A:\web-rust\src\data\categories.rs`
- **Type:** code

### has_tag()
- **Source:** `A:\web-rust\src\data\categories.rs`
- **Type:** code

### make_review()
- **Source:** `A:\web-rust\src\data\games.rs`
- **Type:** code

### ReviewLabel
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### .from_score()
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### .as_str()
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### .color_class()
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### category.rs
- **Source:** `A:\web-rust\src\pages\category.rs`
- **Type:** code

### CategoryPage()
- **Source:** `A:\web-rust\src\pages\category.rs`
- **Type:** code

## Internal Relationships

- `categories.rs` --contains--> `Category` [EXTRACTED]
- `categories.rs` --contains--> `all_categories()` [EXTRACTED]
- `categories.rs` --contains--> `games_for_category()` [EXTRACTED]
- `categories.rs` --contains--> `has_tag()` [EXTRACTED]
- `all_categories()` --calls--> `CategoryPage()` [INFERRED]
- `games_for_category()` --calls--> `has_tag()` [EXTRACTED]
- `games_for_category()` --calls--> `CategoryPage()` [INFERRED]
- `make_review()` --calls--> `.from_score()` [INFERRED]
- `ReviewLabel` --method--> `.from_score()` [EXTRACTED]
- `ReviewLabel` --method--> `.as_str()` [EXTRACTED]
- `ReviewLabel` --method--> `.color_class()` [EXTRACTED]
- `.as_str()` --calls--> `CategoryPage()` [INFERRED]
- `category.rs` --contains--> `CategoryPage()` [EXTRACTED]

## Cross-Community Connections

- `all_categories()` → `HomePage()` (crosses into [[Game Detail Page]])
- `games_for_category()` → `get_category_games()` (crosses into [[Filter Sidebar]])
- `games.rs` → `make_review()` (crosses into [[Game Detail Page]])
- `all_games()` → `CategoryPage()` (crosses into [[Game Detail Page]])
- `model.rs` → `ReviewLabel` (crosses into [[Data Model Types]])
