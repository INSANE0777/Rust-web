# Graph Report - .  (2026-05-02)

## Corpus Check
- Corpus is ~24,523 words - fits in a single context window. You may not need a graph.

## Summary
- 135 nodes · 116 edges · 21 communities detected
- Extraction: 78% EXTRACTED · 22% INFERRED · 0% AMBIGUOUS · INFERRED: 26 edges (avg confidence: 0.8)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- [[_COMMUNITY_Cart System|Cart System]]
- [[_COMMUNITY_Game Detail Page|Game Detail Page]]
- [[_COMMUNITY_Category Pages|Category Pages]]
- [[_COMMUNITY_Filter Sidebar|Filter Sidebar]]
- [[_COMMUNITY_Data Model Types|Data Model Types]]
- [[_COMMUNITY_Implementation Plan|Implementation Plan]]
- [[_COMMUNITY_App Entry Points|App Entry Points]]
- [[_COMMUNITY_Design System + Animations|Design System + Animations]]
- [[_COMMUNITY_Server Functions|Server Functions]]
- [[_COMMUNITY_Carousel Components|Carousel Components]]
- [[_COMMUNITY_Game Data + Models|Game Data + Models]]
- [[_COMMUNITY_Module Group 24|Module Group 24]]
- [[_COMMUNITY_Module Group 30|Module Group 30]]
- [[_COMMUNITY_Module Group 31|Module Group 31]]
- [[_COMMUNITY_Module Group 32|Module Group 32]]
- [[_COMMUNITY_Module Group 33|Module Group 33]]
- [[_COMMUNITY_Module Group 34|Module Group 34]]
- [[_COMMUNITY_Module Group 35|Module Group 35]]
- [[_COMMUNITY_Module Group 36|Module Group 36]]
- [[_COMMUNITY_Module Group 37|Module Group 37]]
- [[_COMMUNITY_Module Group 38|Module Group 38]]

## God Nodes (most connected - your core abstractions)
1. `all_games()` - 10 edges
2. `CategoryPage()` - 5 edges
3. `games_for_category()` - 4 edges
4. `ReviewLabel` - 4 edges
5. `Game` - 4 edges
6. `HomePage()` - 4 edges
7. `SearchPage()` - 4 edges
8. `get_category_games()` - 4 edges
9. `Leptos SSR + Islands Architecture` - 4 edges
10. `CartDrawer()` - 3 edges

## Surprising Connections (you probably didn't know these)
- `get_featured()` --calls--> `all_games()`  [INFERRED]
  A:\web-rust\src\server\functions.rs → A:\web-rust\src\data\games.rs
- `HomePage()` --calls--> `all_categories()`  [INFERRED]
  A:\web-rust\src\pages\home.rs → A:\web-rust\src\data\categories.rs
- `get_category_games()` --calls--> `games_for_category()`  [INFERRED]
  A:\web-rust\src\server\functions.rs → A:\web-rust\src\data\categories.rs
- `CategoryPage()` --calls--> `all_games()`  [INFERRED]
  A:\web-rust\src\pages\category.rs → A:\web-rust\src\data\games.rs
- `SearchPage()` --calls--> `all_games()`  [INFERRED]
  A:\web-rust\src\pages\search.rs → A:\web-rust\src\data\games.rs

## Hyperedges (group relationships)
- **SSR + Islands Rendering Architecture** — spec_leptos_ssr, spec_axum_backend, spec_cargo_leptos, spec_component_lib [EXTRACTED 1.00]
- **Awwwards Visual Design System** — spec_color_palette, spec_glassmorphism, spec_neon_glow, spec_gradient_mesh [EXTRACTED 1.00]
- **Game Data and State Ecosystem** — spec_game_data_model, spec_in_memory_store, spec_session_state, spec_server_fns [EXTRACTED 1.00]

## Communities

### Community 0 - "Cart System"
Cohesion: 0.13
Nodes (10): CartDrawer(), get_cart(), get_featured(), get_wishlist(), remove_from_cart(), search_games(), toggle_wishlist(), SearchOverlay() (+2 more)

### Community 1 - "Game Detail Page"
Cohesion: 0.23
Nodes (7): get_game_detail(), GameDetailPage(), all_games(), get_featured_games(), get_game_by_id(), get_game_by_slug(), HomePage()

### Community 2 - "Category Pages"
Cohesion: 0.2
Nodes (7): all_categories(), Category, games_for_category(), has_tag(), CategoryPage(), make_review(), ReviewLabel

### Community 3 - "Filter Sidebar"
Cohesion: 0.18
Nodes (4): FilterState, get_category_games(), Game, SearchPage()

### Community 4 - "Data Model Types"
Cohesion: 0.18
Nodes (9): CartItem, Dlc, GameSummary, Platform, Requirements, ReviewScore, SortBy, SystemRequirements (+1 more)

### Community 5 - "Implementation Plan"
Cohesion: 0.33
Nodes (7): Implementation Plan, Task 4: Shared UI Components, Axum Backend, cargo-leptos Build Tool, Component Library, Leptos SSR + Islands Architecture, tower-http Middleware

### Community 6 - "App Entry Points"
Cohesion: 0.4
Nodes (2): shell(), main()

### Community 7 - "Design System + Animations"
Cohesion: 0.4
Nodes (5): Task 5: Game Cards + Animations, Visual Design System - Color Palette, CSS-Driven Animations, Glassmorphism, Neon Glow Effects

### Community 9 - "Server Functions"
Cohesion: 0.5
Nodes (4): Task 3: Server Functions, In-Memory Data Store, Server Functions, Session-Based Cart + Wishlist State

### Community 10 - "Carousel Components"
Cohesion: 0.5
Nodes (4): Game Detail Page, Hero Carousel, Homepage, Media Carousel

### Community 12 - "Game Data + Models"
Cohesion: 0.67
Nodes (3): Task 2: Game Data, Game Data Model, Review Score System

### Community 24 - "Module Group 24"
Cohesion: 1.0
Nodes (1): AppState

### Community 30 - "Module Group 30"
Cohesion: 1.0
Nodes (1): Tailwind CSS 4 + Custom CSS

### Community 31 - "Module Group 31"
Cohesion: 1.0
Nodes (1): Gradient Mesh Backgrounds

### Community 32 - "Module Group 32"
Cohesion: 1.0
Nodes (1): Search / Browse Page

### Community 33 - "Module Group 33"
Cohesion: 1.0
Nodes (1): Cart Drawer

### Community 34 - "Module Group 34"
Cohesion: 1.0
Nodes (1): Wishlist Page

### Community 35 - "Module Group 35"
Cohesion: 1.0
Nodes (1): Filter Sidebar

### Community 36 - "Module Group 36"
Cohesion: 1.0
Nodes (1): Search Overlay

### Community 37 - "Module Group 37"
Cohesion: 1.0
Nodes (1): Wishlist Button

### Community 38 - "Module Group 38"
Cohesion: 1.0
Nodes (1): Task 1: Project Scaffolding

## Knowledge Gaps
- **31 isolated node(s):** `Category`, `Platform`, `ReviewScore`, `Requirements`, `SystemRequirements` (+26 more)
  These have ≤1 connection - possible missing edges or undocumented components.
- **Thin community `App Entry Points`** (5 nodes): `App()`, `shell()`, `main()`, `app.rs`, `main.rs`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 24`** (2 nodes): `state.rs`, `AppState`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 30`** (1 nodes): `Tailwind CSS 4 + Custom CSS`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 31`** (1 nodes): `Gradient Mesh Backgrounds`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 32`** (1 nodes): `Search / Browse Page`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 33`** (1 nodes): `Cart Drawer`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 34`** (1 nodes): `Wishlist Page`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 35`** (1 nodes): `Filter Sidebar`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 36`** (1 nodes): `Search Overlay`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 37`** (1 nodes): `Wishlist Button`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.
- **Thin community `Module Group 38`** (1 nodes): `Task 1: Project Scaffolding`
  Too small to be a meaningful cluster - may be noise or needs more connections extracted.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `all_games()` connect `Game Detail Page` to `Cart System`, `Category Pages`, `Filter Sidebar`?**
  _High betweenness centrality (0.074) - this node is a cross-community bridge._
- **Why does `get_category_games()` connect `Filter Sidebar` to `Cart System`, `Game Detail Page`, `Category Pages`?**
  _High betweenness centrality (0.060) - this node is a cross-community bridge._
- **Why does `Game` connect `Filter Sidebar` to `Data Model Types`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `all_games()` (e.g. with `CategoryPage()` and `HomePage()`) actually correct?**
  _`all_games()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **Are the 4 inferred relationships involving `CategoryPage()` (e.g. with `all_games()` and `games_for_category()`) actually correct?**
  _`CategoryPage()` has 4 INFERRED edges - model-reasoned connections that need verification._
- **Are the 2 inferred relationships involving `games_for_category()` (e.g. with `CategoryPage()` and `get_category_games()`) actually correct?**
  _`games_for_category()` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Category`, `Platform`, `ReviewScore` to the rest of the system?**
  _31 weakly-connected nodes found - possible documentation gaps or missing edges._