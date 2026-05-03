---
title: "Data Model Types"
tags: [community, graph, steam-store]
---

# Data Model Types

> [!note] Community 4
> 11 nodes in this community.

## Nodes

### model.rs
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### Platform
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### ReviewScore
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### Requirements
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### SystemRequirements
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### Dlc
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### GameSummary
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### CartItem
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### WishlistItem
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### SortBy
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

### .from()
- **Source:** `A:\web-rust\src\data\model.rs`
- **Type:** code

## Internal Relationships

- `model.rs` --contains--> `Platform` [EXTRACTED]
- `model.rs` --contains--> `ReviewScore` [EXTRACTED]
- `model.rs` --contains--> `Requirements` [EXTRACTED]
- `model.rs` --contains--> `SystemRequirements` [EXTRACTED]
- `model.rs` --contains--> `Dlc` [EXTRACTED]
- `model.rs` --contains--> `GameSummary` [EXTRACTED]
- `model.rs` --contains--> `CartItem` [EXTRACTED]
- `model.rs` --contains--> `WishlistItem` [EXTRACTED]
- `model.rs` --contains--> `SortBy` [EXTRACTED]
- `GameSummary` --method--> `.from()` [EXTRACTED]

## Cross-Community Connections

- `model.rs` → `ReviewLabel` (crosses into [[Category Pages]])
- `model.rs` → `Game` (crosses into [[Filter Sidebar]])
