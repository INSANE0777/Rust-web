# Steam Store Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build an Awwwards-winning Steam store clone entirely in Rust using Leptos SSR + Axum + Tailwind CSS.

**Architecture:** Leptos SSR with Islands architecture — pages render as HTML on the server, 7 interactive components get WASM hydration. Axum serves the app with tower-http middleware. All game data lives in hardcoded Rust structs.

**Tech Stack:** Leptos 0.7, Axum 0.8, Tailwind CSS 4, cargo-leptos, tower-http, web-sys

**Spec:** `docs/superpowers/specs/2026-05-02-steam-store-design.md`

---

## File Structure

```
web-rust/
├── Cargo.toml
├── rust-toolchain.toml
├── tailwind.config.js
├── package.json
├── style/
│   └── tailwind.css
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── app.rs
│   ├── pages/
│   │   ├── mod.rs
│   │   ├── home.rs
│   │   ├── game_detail.rs
│   │   ├── search.rs
│   │   ├── category.rs
│   │   ├── wishlist.rs
│   │   └── cart.rs
│   ├── components/
│   │   ├── mod.rs
│   │   ├── navbar.rs
│   │   ├── game_card.rs
│   │   ├── hero_carousel.rs          (ISLAND)
│   │   ├── search_overlay.rs         (ISLAND)
│   │   ├── media_carousel.rs         (ISLAND)
│   │   ├── cart_drawer.rs            (ISLAND)
│   │   ├── wishlist_button.rs        (ISLAND)
│   │   ├── filter_sidebar.rs         (ISLAND)
│   │   ├── review_score.rs
│   │   ├── price_display.rs
│   │   ├── platform_icons.rs
│   │   ├── system_requirements.rs
│   │   ├── horizontal_scroller.rs
│   │   ├── section_header.rs
│   │   ├── footer.rs
│   │   └── loading_skeleton.rs
│   ├── data/
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── games.rs
│   │   └── categories.rs
│   ├── server/
│   │   ├── mod.rs
│   │   ├── functions.rs
│   │   └── state.rs
│   └── style/
│       └── animations.css
├── public/
│   └── favicon.ico
└── docs/
```

---

## Task 1: Project Scaffolding

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `tailwind.config.js`, `package.json`, `style/tailwind.css`
- Create: `src/lib.rs`, `src/main.rs`, `src/app.rs`
- Create: `src/pages/mod.rs`, `src/pages/home.rs`
- Create: `src/components/mod.rs`
- Create: `src/data/mod.rs`, `src/data/model.rs`
- Create: `src/server/mod.rs`, `src/server/state.rs`, `src/server/functions.rs`
- Create: `public/favicon.ico`

- [ ] **Step 1: Install toolchain prerequisites**

Run:
```bash
rustup toolchain install nightly
rustup default nightly
rustup target add wasm32-unknown-unknown
cargo install --locked cargo-leptos
```

Expected: All commands succeed. `cargo leptos --version` prints version.

- [ ] **Step 2: Create `rust-toolchain.toml`**

```toml
[toolchain]
channel = "nightly"
targets = ["wasm32-unknown-unknown"]
```

- [ ] **Step 3: Create `Cargo.toml`**

```toml
[package]
name = "steam-store"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
leptos = { version = "0.7", features = [] }
leptos_meta = { version = "0.7", features = [] }
leptos_router = { version = "0.7", features = [] }
leptos_axum = { version = "0.7", optional = true }
axum = { version = "0.8", optional = true }
tokio = { version = "1", features = ["rt-multi-thread", "macros"], optional = true }
tower = { version = "0.5", optional = true }
tower-http = { version = "0.6", features = ["fs", "compression", "cors"], optional = true }
console_error_panic_hook = "0.1"
wasm-bindgen = "=0.2.100"
serde = { version = "1", features = ["derive"] }
web-sys = { version = "0.3", features = [
    "Window", "Document", "Element", "HtmlElement",
    "IntersectionObserver", "IntersectionObserverEntry",
    "IntersectionObserverInit", "ScrollBehavior",
    "ScrollToOptions", "MediaQueryList",
], optional = true }

[features]
hydrate = ["leptos/hydrate", "web-sys"]
ssr = [
    "dep:axum", "dep:tokio", "dep:tower", "dep:tower-http",
    "dep:leptos_axum",
    "leptos/ssr",
    "leptos_meta/ssr",
    "leptos_router/ssr",
]

[package.metadata.leptos]
output-name = "steam-store"
site-root = "target/site"
site-pkg-dir = "pkg"
style-file = "style/tailwind.css"
tailwind-input-file = "style/tailwind.css"
tailwind-config-file = "tailwind.config.js"
watch = false
env = "DEV"
browserquery = "defaults"
reload = true
reload-port = 3001
site-addr = "127.0.0.1:3000"
```

- [ ] **Step 4: Create `package.json`**

```json
{
  "name": "steam-store",
  "private": true,
  "devDependencies": {
    "tailwindcss": "^4.0.0"
  }
}
```

Run: `npm install`

- [ ] **Step 5: Create `tailwind.config.js`**

```js
/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./src/**/*.rs", "./style/**/*.css"],
  theme: {
    extend: {
      colors: {
        steam: {
          deepest: "#0D1117",
          surface: "#1B2838",
          elevated: "#2A475E",
          accent: "#66C0F4",
          "accent-glow": "#66C0F480",
          green: "#4C6B22",
          "green-bright": "#A4D007",
          neon: "#00F0FF",
          purple: "#B800FF",
          "text-primary": "#C7D5E0",
          "text-secondary": "#8F98A0",
          "text-muted": "#556772",
          "review-positive": "#66C0F4",
          "review-mixed": "#B9A044",
          "review-negative": "#C35C2C",
        },
      },
      fontFamily: {
        sans: ["Inter", "system-ui", "sans-serif"],
        mono: ["JetBrains Mono", "monospace"],
      },
    },
  },
  plugins: [],
};
```

- [ ] **Step 6: Create `style/tailwind.css`**

```css
@import "tailwindcss";
@plugin "./tailwind.config.js";

@layer base {
  body {
    @apply bg-steam-deepest text-steam-text-primary font-sans antialiased;
  }
}

@layer utilities {
  .glass {
    background: rgba(27, 40, 56, 0.75);
    backdrop-filter: blur(12px) saturate(1.5);
    border: 1px solid rgba(255, 255, 255, 0.08);
  }
}
```

- [ ] **Step 7: Create data model (`src/data/model.rs`)**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Platform {
    Windows,
    Mac,
    Linux,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReviewLabel {
    OverwhelminglyPositive,
    VeryPositive,
    Positive,
    MostlyPositive,
    Mixed,
    MostlyNegative,
    Negative,
    VeryNegative,
    OverwhelminglyNegative,
}

impl ReviewLabel {
    pub fn from_score(positive_pct: u8, total: u32) -> Self {
        match (positive_pct, total) {
            (95..=100, 500..) => Self::OverwhelminglyPositive,
            (80..=100, 50..=499) => Self::VeryPositive,
            (80..=100, 10..=49) => Self::Positive,
            (70..=79, 10..) => Self::MostlyPositive,
            (40..=69, 10..) => Self::Mixed,
            (20..=39, 10..) => Self::MostlyNegative,
            (0..=19, 500..) => Self::OverwhelminglyNegative,
            (0..=19, 50..=499) => Self::VeryNegative,
            (0..=19, 10..=49) => Self::Negative,
            _ => Self::Mixed,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OverwhelminglyPositive => "Overwhelmingly Positive",
            Self::VeryPositive => "Very Positive",
            Self::Positive => "Positive",
            Self::MostlyPositive => "Mostly Positive",
            Self::Mixed => "Mixed",
            Self::MostlyNegative => "Mostly Negative",
            Self::Negative => "Negative",
            Self::VeryNegative => "Very Negative",
            Self::OverwhelminglyNegative => "Overwhelmingly Negative",
        }
    }

    pub fn color_class(&self) -> &'static str {
        match self {
            Self::Mixed => "text-steam-review-mixed",
            Self::MostlyNegative | Self::Negative | Self::VeryNegative | Self::OverwhelminglyNegative => {
                "text-steam-review-negative"
            }
            _ => "text-steam-review-positive",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewScore {
    pub positive_percent: u8,
    pub total_reviews: u32,
    pub label: ReviewLabel,
    pub recent_label: ReviewLabel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Requirements {
    pub os: &'static str,
    pub processor: &'static str,
    pub memory: &'static str,
    pub graphics: &'static str,
    pub storage: &'static str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemRequirements {
    pub minimum: Requirements,
    pub recommended: Requirements,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dlc {
    pub id: u32,
    pub title: String,
    pub image: &'static str,
    pub price: f64,
    pub discount_percent: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: u32,
    pub title: String,
    pub slug: String,
    pub header_capsule: &'static str,
    pub main_capsule: &'static str,
    pub small_capsule: &'static str,
    pub screenshots: Vec<&'static str>,
    pub trailer_url: Option<&'static str>,
    pub description: String,
    pub developer: String,
    pub publisher: String,
    pub release_date: String,
    pub tags: Vec<String>,
    pub platforms: Vec<Platform>,
    pub price: f64,
    pub discount_percent: Option<u8>,
    pub review_score: ReviewScore,
    pub system_requirements: SystemRequirements,
    pub dlcs: Vec<Dlc>,
    pub is_free: bool,
    pub is_early_access: bool,
    pub is_new_release: bool,
    pub is_top_seller: bool,
}

impl Game {
    pub fn sale_price(&self) -> f64 {
        match self.discount_percent {
            Some(pct) => self.price * (1.0 - pct as f64 / 100.0),
            None => self.price,
        }
    }

    pub fn display_price(&self) -> String {
        if self.is_free {
            "Free".to_string()
        } else {
            format!("${:.2}", self.sale_price())
        }
    }

    pub fn original_price_display(&self) -> Option<String> {
        if self.discount_percent.is_some() && !self.is_free {
            Some(format!("${:.2}", self.price))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSummary {
    pub id: u32,
    pub title: String,
    pub slug: String,
    pub small_capsule: &'static str,
    pub tags: Vec<String>,
    pub platforms: Vec<Platform>,
    pub price: f64,
    pub discount_percent: Option<u8>,
    pub is_free: bool,
    pub review_label: ReviewLabel,
    pub review_percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub game_id: u32,
    pub quantity: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WishlistItem {
    pub game_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Relevance,
    Name,
    PriceAsc,
    PriceDesc,
    ReleaseDate,
    Reviews,
}
```

- [ ] **Step 8: Create `src/data/mod.rs`**

```rust
pub mod model;
pub mod games;
pub mod categories;
```

- [ ] **Step 9: Create `src/components/mod.rs`**

```rust
pub mod navbar;
pub mod footer;
```

- [ ] **Step 10: Create `src/pages/mod.rs`**

```rust
pub mod home;
```

- [ ] **Step 11: Create `src/server/mod.rs`**

```rust
pub mod functions;
pub mod state;
```

- [ ] **Step 12: Create minimal `src/server/state.rs`**

```rust
use crate::data::model::{CartItem, WishlistItem};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub carts: Arc<Mutex<HashMap<String, Vec<CartItem>>>>,
    pub wishlists: Arc<Mutex<HashMap<String, Vec<WishlistItem>>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            carts: Arc::new(Mutex::new(HashMap::new())),
            wishlists: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}
```

- [ ] **Step 13: Create stub `src/server/functions.rs`**

```rust
use leptos::prelude::*;
use crate::data::model::GameSummary;

#[server(GetFeatured, "/api")]
pub async fn get_featured() -> Result<Vec<GameSummary>, ServerFnError> {
    Ok(vec![])
}
```

- [ ] **Step 14: Create `src/pages/home.rs`**

```rust
use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="min-h-screen bg-steam-deepest">
            <h1 class="text-4xl text-white p-8">"Steam Store — Loading..."</h1>
        </div>
    }
}
```

- [ ] **Step 15: Create `src/components/navbar.rs`**

```rust
use leptos::prelude::*;

#[component]
pub fn NavBar() -> impl IntoView {
    view! {
        <nav class="glass sticky top-0 z-50 px-6 py-3 flex items-center justify-between">
            <div class="flex items-center gap-6">
                <span class="text-xl font-bold text-white">"STEAM"</span>
                <span class="text-steam-text-secondary text-sm">"Store"</span>
            </div>
            <div class="flex items-center gap-4">
                <span class="text-steam-text-secondary text-sm">"🔍 Search"</span>
                <span class="text-steam-text-secondary text-sm">"♡ Wishlist (0)"</span>
            </div>
        </nav>
    }
}
```

- [ ] **Step 16: Create `src/components/footer.rs`**

```rust
use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="bg-steam-surface border-t border-white/10 px-8 py-12 mt-16">
            <div class="max-w-6xl mx-auto grid grid-cols-3 gap-8">
                <div>
                    <h3 class="text-white font-bold mb-4">"About Steam"</h3>
                    <p class="text-steam-text-secondary text-sm">"The ultimate destination for playing, discussing, and creating games."</p>
                </div>
                <div>
                    <h3 class="text-white font-bold mb-4">"Quick Links"</h3>
                    <ul class="text-steam-text-secondary text-sm space-y-2">
                        <li>"About"</li>
                        <li>"Jobs"</li>
                        <li>"Steamworks"</li>
                    </ul>
                </div>
                <div>
                    <h3 class="text-white font-bold mb-4">"Community"</h3>
                    <ul class="text-steam-text-secondary text-sm space-y-2">
                        <li>"Discussions"</li>
                        <li>"Workshop"</li>
                        <li>"Market"</li>
                    </ul>
                </div>
            </div>
            <div class="text-center text-steam-text-muted text-xs mt-8">"© 2026 Valve Corporation. All rights reserved."</div>
        </footer>
    }
}
```

- [ ] **Step 17: Create `src/app.rs`**

```rust
use leptos::prelude::*;
use leptos_meta::provide_meta_context;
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
```

- [ ] **Step 18: Create `src/lib.rs`**

```rust
pub mod app;
pub mod components;
pub mod data;
pub mod pages;
pub mod server;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(|| leptos::view! { <app::App /> });
}
```

- [ ] **Step 19: Create `src/main.rs`**

```rust
#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use steam_store::app::App;
    use steam_store::server::state::AppState;
    use tower_http::compression::CompressionLayer;
    use tower_http::services::ServeDir;

    let state = AppState::new();
    let options = get_configuration(None).unwrap().leptos_options;
    let leptos_options = options.clone();
    let routes = generate_route_list(|| view! { <App /> });

    let app = Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            move || {},
            move || view! { <App /> },
        )
        .fallback(leptos_axum::file_and_error_handler::<AppState>)
        .nest_service("/static", ServeDir::new("static"))
        .nest_service("/media", ServeDir::new("public/media"))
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
```

- [ ] **Step 20: Verify it compiles and runs**

Run:
```bash
cargo leptos watch
```

Expected: Compiles successfully. Visit `http://127.0.0.1:3000` — see "Steam Store — Loading..." with the sticky NavBar and Footer.

- [ ] **Step 21: Commit**

```bash
git init
git add .
git commit -m "feat: scaffold Leptos + Axum + Tailwind project"
```

---

## Task 2: Game Data

**Files:**
- Create: `src/data/games.rs` (the largest file — ~50 games)
- Create: `src/data/categories.rs`

- [ ] **Step 1: Create `src/data/games.rs` with first 5 games**

```rust
use crate::data::model::*;

pub fn all_games() -> Vec<Game> {
    vec![
        Game {
            id: 1,
            title: "Cyberpunk 2077".into(),
            slug: "cyberpunk-2077".into(),
            header_capsule: "https://placehold.co/920x430/1B2838/66C0F4?text=Cyberpunk+2077",
            main_capsule: "https://placehold.co/1232x706/0D1117/66C0F4?text=Cyberpunk+2077",
            small_capsule: "https://placehold.co/462x174/1B2838/C7D5E0?text=Cyberpunk+2077",
            screenshots: vec![
                "https://placehold.co/1920x1080/1B2838/66C0F4?text=Screenshot+1",
                "https://placehold.co/1920x1080/2A475E/C7D5E0?text=Screenshot+2",
                "https://placehold.co/1920x1080/0D1117/A4D007?text=Screenshot+3",
            ],
            trailer_url: None,
            description: "<p>Cyberpunk 2077 is an open-world action-adventure RPG set in the megalopolis of Night City.</p><p>You play as V, a mercenary outlaw going after a one-of-a-kind implant that is the key to immortality.</p>".into(),
            developer: "CD PROJEKT RED".into(),
            publisher: "CD PROJEKT RED".into(),
            release_date: "Dec 10, 2020".into(),
            tags: vec!["RPG".into(), "Open World".into(), "Cyberpunk".into(), "Story Rich".into(), "Sci-fi".into()],
            platforms: vec![Platform::Windows],
            price: 59.99,
            discount_percent: Some(75),
            review_score: ReviewScore {
                positive_percent: 95,
                total_reviews: 42891,
                label: ReviewLabel::OverwhelminglyPositive,
                recent_label: ReviewLabel::OverwhelminglyPositive,
            },
            system_requirements: SystemRequirements {
                minimum: Requirements {
                    os: "Windows 10 64-bit",
                    processor: "Intel Core i7-6700 or AMD Ryzen 3 3200G",
                    memory: "12 GB RAM",
                    graphics: "GeForce GTX 1060 6GB or Radeon RX 580",
                    storage: "70 GB available space",
                },
                recommended: Requirements {
                    os: "Windows 10 64-bit",
                    processor: "Intel Core i7-12700 or AMD Ryzen 7 7800X",
                    memory: "16 GB RAM",
                    graphics: "GeForce RTX 2060 or Radeon RX 6800 XT",
                    storage: "70 GB SSD",
                },
            },
            dlcs: vec![
                Dlc { id: 101, title: "Phantom Liberty".into(), image: "https://placehold.co/184x69/2A475E/C7D5E0?text=Phantom+Liberty", price: 29.99, discount_percent: None },
            ],
            is_free: false,
            is_early_access: false,
            is_new_release: false,
            is_top_seller: true,
        },
        Game {
            id: 2,
            title: "Elden Ring".into(),
            slug: "elden-ring".into(),
            header_capsule: "https://placehold.co/920x430/1B2838/A4D007?text=Elden+Ring",
            main_capsule: "https://placehold.co/1232x706/0D1117/A4D007?text=Elden+Ring",
            small_capsule: "https://placehold.co/462x174/1B2838/C7D5E0?text=Elden+Ring",
            screenshots: vec![
                "https://placehold.co/1920x1080/1B2838/A4D007?text=ER+Screenshot+1",
                "https://placehold.co/1920x1080/2A475E/C7D5E0?text=ER+Screenshot+2",
            ],
            trailer_url: None,
            description: "<p>THE NEW FANTASY ACTION RPG. Rise, Tarnished, and be guided by grace to brandish the power of the Elden Ring.</p>".into(),
            developer: "FromSoftware Inc.".into(),
            publisher: "Bandai Namco Entertainment".into(),
            release_date: "Feb 25, 2022".into(),
            tags: vec!["Souls-like".into(), "RPG".into(), "Open World".into(), "Dark Fantasy".into(), "Difficult".into()],
            platforms: vec![Platform::Windows],
            price: 59.99,
            discount_percent: None,
            review_score: ReviewScore {
                positive_percent: 92,
                total_reviews: 612000,
                label: ReviewLabel::OverwhelminglyPositive,
                recent_label: ReviewLabel::VeryPositive,
            },
            system_requirements: SystemRequirements {
                minimum: Requirements { os: "Windows 10", processor: "Intel Core i5-8400 or AMD Ryzen 3 3300X", memory: "12 GB RAM", graphics: "NVIDIA GeForce GTX 1060 3GB", storage: "60 GB" },
                recommended: Requirements { os: "Windows 10/11", processor: "Intel Core i7-8700K or AMD Ryzen 5 3600X", memory: "16 GB RAM", graphics: "NVIDIA GeForce GTX 1070 8GB", storage: "60 GB SSD" },
            },
            dlcs: vec![
                Dlc { id: 201, title: "Shadow of the Erdtree".into(), image: "https://placehold.co/184x69/2A475E/A4D007?text=Erdtree", price: 39.99, discount_percent: None },
            ],
            is_free: false,
            is_early_access: false,
            is_new_release: false,
            is_top_seller: true,
        },
        Game {
            id: 3,
            title: "Hades".into(),
            slug: "hades".into(),
            header_capsule: "https://placehold.co/920x430/1B2838/C35C2C?text=Hades",
            main_capsule: "https://placehold.co/1232x706/0D1117/C35C2C?text=Hades",
            small_capsule: "https://placehold.co/462x174/1B2838/C7D5E0?text=Hades",
            screenshots: vec![
                "https://placehold.co/1920x1080/1B2838/C35C2C?text=Hades+1",
                "https://placehold.co/1920x1080/2A475E/C7D5E0?text=Hades+2",
            ],
            trailer_url: None,
            description: "<p>Defy the god of the dead as you hack and slash out of the Underworld in this rogue-like dungeon crawler.</p>".into(),
            developer: "Supergiant Games".into(),
            publisher: "Supergiant Games".into(),
            release_date: "Sep 17, 2020".into(),
            tags: vec!["Roguelike".into(), "Action".into(), "Indie".into(), "Mythology".into(), "Isometric".into()],
            platforms: vec![Platform::Windows, Platform::Mac],
            price: 24.99,
            discount_percent: Some(40),
            review_score: ReviewScore {
                positive_percent: 98,
                total_reviews: 245000,
                label: ReviewLabel::OverwhelminglyPositive,
                recent_label: ReviewLabel::OverwhelminglyPositive,
            },
            system_requirements: SystemRequirements {
                minimum: Requirements { os: "Windows 7 SP1", processor: "Dual Core 2.4 GHz", memory: "4 GB RAM", graphics: "1GB VRAM / DirectX 10+", storage: "15 GB" },
                recommended: Requirements { os: "Windows 10", processor: "Dual Core 3.0 GHz+", memory: "8 GB RAM", graphics: "2GB VRAM", storage: "20 GB SSD" },
            },
            dlcs: vec![],
            is_free: false,
            is_early_access: false,
            is_new_release: false,
            is_top_seller: true,
        },
        Game {
            id: 4,
            title: "Counter-Strike 2".into(),
            slug: "counter-strike-2".into(),
            header_capsule: "https://placehold.co/920x430/1B2838/66C0F4?text=Counter-Strike+2",
            main_capsule: "https://placehold.co/1232x706/0D1117/66C0F4?text=Counter-Strike+2",
            small_capsule: "https://placehold.co/462x174/1B2838/C7D5E0?text=CS2",
            screenshots: vec![
                "https://placehold.co/1920x1080/1B2838/66C0F4?text=CS2+1",
            ],
            trailer_url: None,
            description: "<p>Counter-Strike 2 is the largest technical leap forward in CS history, ensuring new features and updates for years to come.</p>".into(),
            developer: "Valve".into(),
            publisher: "Valve".into(),
            release_date: "Sep 27, 2023".into(),
            tags: vec!["FPS".into(), "Shooter".into(), "Competitive".into(), "Multiplayer".into(), "Tactical".into()],
            platforms: vec![Platform::Windows, Platform::Linux],
            price: 0.0,
            discount_percent: None,
            review_score: ReviewScore {
                positive_percent: 86,
                total_reviews: 7500000,
                label: ReviewLabel::VeryPositive,
                recent_label: ReviewLabel::VeryPositive,
            },
            system_requirements: SystemRequirements {
                minimum: Requirements { os: "Windows 10", processor: "Intel Core i5-750", memory: "8 GB RAM", graphics: "GT 730 / Radeon HD 7730", storage: "85 GB" },
                recommended: Requirements { os: "Windows 10", processor: "Intel Core i5-9400F", memory: "16 GB RAM", graphics: "GTX 1060 / RX 580", storage: "85 GB SSD" },
            },
            dlcs: vec![],
            is_free: true,
            is_early_access: false,
            is_new_release: false,
            is_top_seller: true,
        },
        Game {
            id: 5,
            title: "Baldur's Gate 3".into(),
            slug: "baldurs-gate-3".into(),
            header_capsule: "https://placehold.co/920x430/1B2838/B800FF?text=Baldurs+Gate+3",
            main_capsule: "https://placehold.co/1232x706/0D1117/B800FF?text=Baldurs+Gate+3",
            small_capsule: "https://placehold.co/462x174/1B2838/C7D5E0?text=BG3",
            screenshots: vec![
                "https://placehold.co/1920x1080/1B2838/B800FF?text=BG3+1",
                "https://placehold.co/1920x1080/2A475E/C7D5E0?text=BG3+2",
            ],
            trailer_url: None,
            description: "<p>Gather your party and return to the Forgotten Realms in a tale of fellowship and betrayal, sacrifice and survival.</p>".into(),
            developer: "Larian Studios".into(),
            publisher: "Larian Studios".into(),
            release_date: "Aug 3, 2023".into(),
            tags: vec!["RPG".into(), "Story Rich".into(), "Turn-Based".into(), "Co-op".into(), "Fantasy".into()],
            platforms: vec![Platform::Windows, Platform::Mac],
            price: 59.99,
            discount_percent: None,
            review_score: ReviewScore {
                positive_percent: 96,
                total_reviews: 530000,
                label: ReviewLabel::OverwhelminglyPositive,
                recent_label: ReviewLabel::OverwhelminglyPositive,
            },
            system_requirements: SystemRequirements {
                minimum: Requirements { os: "Windows 10 64-bit", processor: "Intel i5 4690 / AMD FX 8350", memory: "8 GB RAM", graphics: "Nvidia GTX 970 / RX 480", storage: "150 GB SSD" },
                recommended: Requirements { os: "Windows 10 64-bit", processor: "Intel i7 8700K / AMD r5 3600", memory: "16 GB RAM", graphics: "Nvidia 2060 / RX 5700 XT", storage: "150 GB SSD" },
            },
            dlcs: vec![],
            is_free: false,
            is_early_access: false,
            is_new_release: false,
            is_top_seller: true,
        },
    ]
}

pub fn get_game_by_slug(slug: &str) -> Option<Game> {
    all_games().into_iter().find(|g| g.slug == slug)
}

pub fn get_game_by_id(id: u32) -> Option<Game> {
    all_games().into_iter().find(|g| g.id == id)
}

pub fn get_featured_games() -> Vec<Game> {
    all_games().into_iter().filter(|g| g.is_top_seller).collect()
}
```

- [ ] **Step 2: Add 15 more games (IDs 6-20)**

Add games spanning genres: Hollow Knight, Stardew Valley, The Witcher 3, Red Dead Redemption 2, Terraria, Hades II (early access), Palworld, Lethal Company, Valheim, Deep Rock Galactic, Disco Elysium, Divinity: Original Sin 2, Celeste, Outer Wilds, Slay the Spire. Use the same struct pattern with `placehold.co` images. Mix: free games, discounted games, early access, new releases, different platforms.

- [ ] **Step 3: Add 30 more games (IDs 21-50)**

Cover remaining genres and categories: shooters, strategy, simulation, racing, horror, indie, VR titles. Ensure each category has at least 3 games. Include variety in discounts (0%, 25%, 50%, 75%, 90%) and review scores (Overwhelmingly Positive through Mostly Negative).

- [ ] **Step 4: Create `src/data/categories.rs`**

```rust
use crate::data::model::Game;
use leptos_router::components::A;

pub struct Category {
    pub name: &'static str,
    pub slug: &'static str,
    pub description: &'static str,
}

pub fn all_categories() -> Vec<Category> {
    vec![
        Category { name: "Top Sellers", slug: "top-sellers", description: "The most popular games on Steam right now" },
        Category { name: "New Releases", slug: "new-releases", description: "Recently launched games" },
        Category { name: "Upcoming", slug: "upcoming", description: "Coming soon to Steam" },
        Category { name: "Specials", slug: "specials", description: "Games currently on sale" },
        Category { name: "Free to Play", slug: "free-to-play", description: "Free games on Steam" },
        Category { name: "Early Access", slug: "early-access", description: "Games in development" },
        Category { name: "Action", slug: "action", description: "Action games" },
        Category { name: "RPG", slug: "rpg", description: "Role-playing games" },
        Category { name: "Strategy", slug: "strategy", description: "Strategy games" },
        Category { name: "Indie", slug: "indie", description: "Independent games" },
        Category { name: "Adventure", slug: "adventure", description: "Adventure games" },
        Category { name: "Simulation", slug: "simulation", description: "Simulation games" },
        Category { name: "Horror", slug: "horror", description: "Horror games" },
        Category { name: "FPS", slug: "fps", description: "First-person shooters" },
    ]
}

pub fn games_for_category(games: &[Game], slug: &str) -> Vec<&Game> {
    match slug {
        "top-sellers" => games.iter().filter(|g| g.is_top_seller).collect(),
        "new-releases" => games.iter().filter(|g| g.is_new_release).collect(),
        "specials" => games.iter().filter(|g| g.discount_percent.is_some()).collect(),
        "free-to-play" => games.iter().filter(|g| g.is_free).collect(),
        "early-access" => games.iter().filter(|g| g.is_early_access).collect(),
        tag => games.iter().filter(|g| g.tags.iter().any(|t| t.to_lowercase() == tag)).collect(),
    }
}
```

- [ ] **Step 5: Verify data module compiles**

Run:
```bash
cargo check --features ssr
```

Expected: No errors. All game structs compile with correct types.

- [ ] **Step 6: Commit**

```bash
git add src/data/
git commit -m "feat: add 50 games data with full metadata and categories"
```

---

## Task 3: Server Functions

**Files:**
- Modify: `src/server/functions.rs`
- Modify: `src/server/state.rs`

- [ ] **Step 1: Implement `get_featured` server function**

Replace `src/server/functions.rs`:

```rust
use leptos::prelude::*;
use crate::data::model::*;
use crate::data::games;

#[server(GetFeatured, "/api")]
pub async fn get_featured() -> Result<Vec<GameSummary>, ServerFnError> {
    let all = games::all_games();
    let featured: Vec<GameSummary> = all.into_iter().take(5).map(|g| GameSummary {
        id: g.id,
        title: g.title,
        slug: g.slug,
        small_capsule: g.small_capsule,
        tags: g.tags,
        platforms: g.platforms,
        price: g.price,
        discount_percent: g.discount_percent,
        is_free: g.is_free,
        review_label: g.review_score.label,
        review_percent: g.review_score.positive_percent,
    }).collect();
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
        .map(|g| GameSummary {
            id: g.id,
            title: g.title,
            slug: g.slug,
            small_capsule: g.small_capsule,
            tags: g.tags,
            platforms: g.platforms,
            price: g.price,
            discount_percent: g.discount_percent,
            is_free: g.is_free,
            review_label: g.review_score.label,
            review_percent: g.review_score.positive_percent,
        })
        .collect();
    Ok(results)
}

#[server(GetCategoryGames, "/api")]
pub async fn get_category_games(slug: String, sort: SortBy) -> Result<Vec<GameSummary>, ServerFnError> {
    use crate::data::categories::games_for_category;
    let all = games::all_games();
    let mut filtered: Vec<Game> = games_for_category(&all, &slug).into_iter().cloned().collect();

    match sort {
        SortBy::Name => filtered.sort_by(|a, b| a.title.cmp(&b.title)),
        SortBy::PriceAsc => filtered.sort_by(|a, b| a.sale_price().partial_cmp(&b.sale_price()).unwrap()),
        SortBy::PriceDesc => filtered.sort_by(|a, b| b.sale_price().partial_cmp(&a.sale_price()).unwrap()),
        SortBy::Reviews => filtered.sort_by(|a, b| b.review_score.positive_percent.cmp(&a.review_score.positive_percent)),
        SortBy::Relevance | _ => {}
    }

    Ok(filtered.into_iter().map(|g| GameSummary {
        id: g.id,
        title: g.title,
        slug: g.slug,
        small_capsule: g.small_capsule,
        tags: g.tags,
        platforms: g.platforms,
        price: g.price,
        discount_percent: g.discount_percent,
        is_free: g.is_free,
        review_label: g.review_score.label,
        review_percent: g.review_score.positive_percent,
    }).collect())
}
```

- [ ] **Step 2: Implement cart server functions**

Append to `src/server/functions.rs`:

```rust
use crate::server::state::AppState;

#[server(AddToCart, "/api")]
pub async fn add_to_cart(game_id: u32) -> Result<Vec<CartItem>, ServerFnError> {
    let state = use_context::<AppState>()
        .ok_or_else(|| ServerFnError::new("No state"))?;
    let session_id = "demo-session".to_string();
    let mut carts = state.carts.lock().unwrap();
    let cart = carts.entry(session_id).or_insert_with(Vec::new);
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
    let wishlist = wishlists.entry(session_id).or_insert_with(Vec::new);
    if let Some(pos) = wishlist.iter().position(|item| item.game_id == game_id) {
        wishlist.remove(pos);
        Ok(false)
    } else {
        wishlist.push(WishlistItem { game_id });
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
```

- [ ] **Step 3: Verify server functions compile**

Run:
```bash
cargo check --features ssr
```

Expected: No errors. All server functions compile.

- [ ] **Step 4: Commit**

```bash
git add src/server/
git commit -m "feat: implement search, cart, and wishlist server functions"
```

---

## Task 4: Shared UI Components

**Files:**
- Create: `src/components/review_score.rs`
- Create: `src/components/price_display.rs`
- Create: `src/components/platform_icons.rs`
- Create: `src/components/section_header.rs`
- Create: `src/components/horizontal_scroller.rs`
- Create: `src/components/system_requirements.rs`
- Create: `src/components/loading_skeleton.rs`
- Modify: `src/components/mod.rs`

- [ ] **Step 1: Create `src/components/review_score.rs`**

```rust
use leptos::prelude::*;
use crate::data::model::{ReviewLabel, ReviewScore};

#[component]
pub fn ReviewScoreBar(score: ReviewScore) -> impl IntoView {
    let pct = score.positive_percent;
    view! {
        <div class="flex items-center gap-2">
            <div class="flex-1 h-2 bg-steam-elevated rounded-full overflow-hidden">
                <div
                    class="h-full bg-steam-accent rounded-full transition-all duration-500"
                    style:width=format!("{}%", pct)
                />
            </div>
            <span class={move || format!("text-sm font-medium {}", score.label.color_class())}>
                {format!("{}%", pct)}
            </span>
        </div>
    }
}

#[component]
pub fn ReviewLabelDisplay(label: ReviewLabel, total: u32) -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <span class={move || format!("text-sm font-medium {}", label.color_class())}>
                {label.as_str()}
            </span>
            <span class="text-steam-text-muted text-xs">
                {format!("({})", total)}
            </span>
        </div>
    }
}
```

- [ ] **Step 2: Create `src/components/price_display.rs`**

```rust
use leptos::prelude::*;

#[component]
pub fn PriceDisplay(
    price: f64,
    discount_percent: Option<u8>,
    is_free: bool,
) -> impl IntoView {
    if is_free {
        return view! {
            <span class="text-steam-green-bright font-bold text-lg">"Free"</span>
        }.into_any();
    }

    match discount_percent {
        Some(pct) => {
            let sale = price * (1.0 - pct as f64 / 100.0);
            view! {
                <div class="flex items-center gap-2">
                    <span class="bg-steam-green text-white text-xs font-bold px-2 py-0.5 rounded">
                        {format!("-{}%", pct)}
                    </span>
                    <span class="text-steam-text-muted line-through text-sm">
                        {format!("${:.2}", price)}
                    </span>
                    <span class="text-steam-green-bright font-bold">
                        {format!("${:.2}", sale)}
                    </span>
                </div>
            }.into_any()
        }
        None => {
            view! {
                <span class="text-steam-text-primary font-medium">
                    {format!("${:.2}", price)}
                </span>
            }.into_any()
        }
    }
}
```

- [ ] **Step 3: Create `src/components/platform_icons.rs`**

```rust
use leptos::prelude::*;
use crate::data::model::Platform;

#[component]
pub fn PlatformIcons(platforms: Vec<Platform>) -> impl IntoView {
    view! {
        <div class="flex items-center gap-1">
            {platforms.into_iter().map(|p| {
                let (icon, title) = match p {
                    Platform::Windows => ("🪟", "Windows"),
                    Platform::Mac => ("🍎", "macOS"),
                    Platform::Linux => ("🐧", "Linux"),
                };
                view! {
                    <span class="text-sm opacity-70" title=title>{icon}</span>
                }
            }).collect_view()}
        </div>
    }
}
```

- [ ] **Step 4: Create `src/components/section_header.rs`**

```rust
use leptos::prelude::*;

#[component]
pub fn SectionHeader(title: &'static str, href: Option<&'static str>) -> impl IntoView {
    view! {
        <div class="flex items-center justify-between mb-4 px-8">
            <h2 class="text-2xl font-bold text-white">{title}</h2>
            {href.map(|h| {
                view! {
                    <a href=h class="text-steam-accent text-sm hover:text-steam-neon transition-colors">
                        "See more →"
                    </a>
                }
            })}
        </div>
    }
}
```

- [ ] **Step 5: Create `src/components/horizontal_scroller.rs`**

```rust
use leptos::prelude::*;

#[component]
pub fn HorizontalScroller(children: Children) -> impl IntoView {
    view! {
        <div class="relative group">
            <div class="overflow-x-auto scrollbar-hide px-8 pb-4">
                <div class="flex gap-4">
                    {children()}
                </div>
            </div>
        </div>
    }
}
```

- [ ] **Step 6: Create `src/components/system_requirements.rs`**

```rust
use leptos::prelude::*;
use crate::data::model::SystemRequirements;

#[component]
pub fn SystemRequirementsDisplay(reqs: SystemRequirements) -> impl IntoView {
    let (active_tab, set_active_tab) = signal(true); // true = minimum

    let render_req = move |r: &crate::data::model::Requirements| {
        view! {
            <div class="grid grid-cols-2 gap-2 text-sm">
                <span class="text-steam-text-muted">"OS:"</span>
                <span class="text-steam-text-primary">{r.os}</span>
                <span class="text-steam-text-muted">"Processor:"</span>
                <span class="text-steam-text-primary">{r.processor}</span>
                <span class="text-steam-text-muted">"Memory:"</span>
                <span class="text-steam-text-primary">{r.memory}</span>
                <span class="text-steam-text-muted">"Graphics:"</span>
                <span class="text-steam-text-primary">{r.graphics}</span>
                <span class="text-steam-text-muted">"Storage:"</span>
                <span class="text-steam-text-primary">{r.storage}</span>
            </div>
        }
    };

    view! {
        <div>
            <div class="flex gap-2 mb-4">
                <button
                    class=move || if active_tab.get() { "px-4 py-1 bg-steam-accent text-white rounded text-sm" } else { "px-4 py-1 bg-steam-elevated text-steam-text-secondary rounded text-sm" }
                    on:click=move |_| set_active_tab.set(true)
                >
                    "Minimum"
                </button>
                <button
                    class=move || if !active_tab.get() { "px-4 py-1 bg-steam-accent text-white rounded text-sm" } else { "px-4 py-1 bg-steam-elevated text-steam-text-secondary rounded text-sm" }
                    on:click=move |_| set_active_tab.set(false)
                >
                    "Recommended"
                </button>
            </div>
            {move || if active_tab.get() {
                render_req(&reqs.minimum)
            } else {
                render_req(&reqs.recommended)
            }}
        </div>
    }
}
```

- [ ] **Step 7: Create `src/components/loading_skeleton.rs`**

```rust
use leptos::prelude::*;

#[component]
pub fn LoadingSkeleton() -> impl IntoView {
    view! {
        <div class="animate-pulse">
            <div class="bg-steam-elevated rounded h-48 w-full mb-4" />
            <div class="bg-steam-elevated rounded h-4 w-3/4 mb-2" />
            <div class="bg-steam-elevated rounded h-4 w-1/2" />
        </div>
    }
}
```

- [ ] **Step 8: Update `src/components/mod.rs`**

```rust
pub mod navbar;
pub mod footer;
pub mod review_score;
pub mod price_display;
pub mod platform_icons;
pub mod section_header;
pub mod horizontal_scroller;
pub mod system_requirements;
pub mod loading_skeleton;
pub mod game_card;
pub mod hero_carousel;
pub mod search_overlay;
pub mod media_carousel;
pub mod cart_drawer;
pub mod wishlist_button;
pub mod filter_sidebar;
```

Create stub files for the island components (empty module declarations) so the mod.rs compiles:

```rust
// src/components/game_card.rs
// src/components/hero_carousel.rs
// src/components/search_overlay.rs
// src/components/media_carousel.rs
// src/components/cart_drawer.rs
// src/components/wishlist_button.rs
// src/components/filter_sidebar.rs
```

Each stub:
```rust
use leptos::prelude::*;

#[component]
pub fn Placeholder() -> impl IntoView {
    view! { <div /> }
}
```

- [ ] **Step 9: Verify compilation**

Run:
```bash
cargo check --features ssr
```

Expected: No errors.

- [ ] **Step 10: Commit**

```bash
git add src/components/
git commit -m "feat: add shared UI components (review, price, platform, scroller)"
```

---

## Task 5: Game Cards + Tailwind Animations

**Files:**
- Create: `src/style/animations.css`
- Create: `src/components/game_card.rs`
- Modify: `style/tailwind.css`

- [ ] **Step 1: Create `src/style/animations.css`**

```css
@keyframes fadeSlideUp {
  from { opacity: 0; transform: translateY(20px); }
  to   { opacity: 1; transform: translateY(0); }
}

@keyframes badgePulse {
  0%, 100% { transform: scale(1); }
  50%      { transform: scale(1.05); }
}

@keyframes shimmer {
  0%   { background-position: -200% 0; }
  100% { background-position: 200% 0; }
}

.animate-fade-slide-up {
  animation: fadeSlideUp 0.5s ease-out both;
}

.animate-badge-pulse {
  animation: badgePulse 2s ease-in-out infinite;
}

.animate-shimmer {
  background: linear-gradient(90deg, #1B2838 25%, #2A475E 50%, #1B2838 75%);
  background-size: 200% 100%;
  animation: shimmer 1.5s infinite;
}

.stagger-1 { animation-delay: 0.0s; }
.stagger-2 { animation-delay: 0.08s; }
.stagger-3 { animation-delay: 0.16s; }
.stagger-4 { animation-delay: 0.24s; }
.stagger-5 { animation-delay: 0.32s; }
.stagger-6 { animation-delay: 0.40s; }
.stagger-7 { animation-delay: 0.48s; }
.stagger-8 { animation-delay: 0.56s; }

.game-card {
  transition: transform 0.3s cubic-bezier(0.25, 0.46, 0.45, 0.94),
              box-shadow 0.3s cubic-bezier(0.25, 0.46, 0.45, 0.94);
}

.game-card:hover {
  transform: scale(1.02) translateY(-4px);
  box-shadow: 0 0 20px rgba(0, 240, 255, 0.12),
              0 14px 40px rgba(0, 0, 0, 0.6);
}

.btn-primary {
  transition: box-shadow 0.3s ease, background-color 0.2s ease;
}

.btn-primary:hover {
  box-shadow: 0 0 15px rgba(102, 192, 244, 0.4),
              0 0 30px rgba(102, 192, 244, 0.2);
}

.hero-bg {
  background:
    radial-gradient(ellipse at 20% 50%, rgba(102, 192, 244, 0.08) 0%, transparent 50%),
    radial-gradient(ellipse at 80% 20%, rgba(184, 0, 255, 0.06) 0%, transparent 50%),
    radial-gradient(ellipse at 50% 80%, rgba(0, 240, 255, 0.04) 0%, transparent 50%);
}

.scrollbar-hide::-webkit-scrollbar { display: none; }
.scrollbar-hide { -ms-overflow-style: none; scrollbar-width: none; }
```

- [ ] **Step 2: Add animations CSS import to `style/tailwind.css`**

Append:
```css
@import "./src/style/animations.css";
```

(Or reference it in the HTML head via Leptos.)

- [ ] **Step 3: Create `src/components/game_card.rs`**

```rust
use leptos::prelude::*;
use leptos_router::components::A;
use crate::components::price_display::PriceDisplay;
use crate::components::review_score::ReviewScoreBar;
use crate::components::platform_icons::PlatformIcons;
use crate::data::model::*;

#[component]
pub fn GameCardLarge(game: Game) -> impl IntoView {
    let discount_badge = game.discount_percent.map(|pct| {
        view! {
            <span class="absolute top-3 right-3 bg-steam-green text-white text-xs font-bold px-2 py-1 rounded animate-badge-pulse">
                {format!("-{}%", pct)}
            </span>
        }
    });

    view! {
        <A href=format!("/game/{}", game.slug)>
            <div class="relative game-card rounded-lg overflow-hidden cursor-pointer group">
                <img
                    src=game.main_capsule
                    alt=&game.title
                    class="w-full h-auto object-cover"
                    loading="lazy"
                />
                {discount_badge}
                <div class="absolute inset-0 bg-gradient-to-t from-black/80 via-black/20 to-transparent" />
                <div class="absolute bottom-0 left-0 right-0 p-6">
                    <h3 class="text-2xl font-bold text-white mb-1">{&game.title}</h3>
                    <div class="text-steam-text-secondary text-sm mb-2">
                        {game.tags.iter().take(3).cloned().collect::<Vec<_>>().join(", ")}
                    </div>
                    <ReviewScoreBar score=game.review_score.clone() />
                    <div class="mt-2">
                        <PriceDisplay
                            price=game.price
                            discount_percent=game.discount_percent
                            is_free=game.is_free
                        />
                    </div>
                </div>
            </div>
        </A>
    }
}

#[component]
pub fn GameCardMedium(game: GameSummary) -> impl IntoView {
    view! {
        <A href=format!("/game/{}", game.slug)>
            <div class="game-card bg-steam-surface rounded-lg overflow-hidden cursor-pointer w-64 flex-shrink-0">
                <img
                    src=game.small_capsule
                    alt=&game.title
                    class="w-full h-auto object-cover"
                    loading="lazy"
                />
                <div class="p-3">
                    <h3 class="text-white font-medium text-sm truncate mb-1">{&game.title}</h3>
                    <div class="flex items-center gap-2 mb-2">
                        <PlatformIcons platforms=game.platforms.clone() />
                    </div>
                    <PriceDisplay
                        price=game.price
                        discount_percent=game.discount_percent
                        is_free=game.is_free
                    />
                </div>
            </div>
        </A>
    }
}

#[component]
pub fn GameCardSmall(game: GameSummary) -> impl IntoView {
    view! {
        <A href=format!("/game/{}", game.slug)>
            <div class="game-card flex items-center gap-3 bg-steam-surface rounded-lg overflow-hidden cursor-pointer p-2">
                <img
                    src=game.small_capsule
                    alt=&game.title
                    class="w-20 h-8 object-cover rounded flex-shrink-0"
                    loading="lazy"
                />
                <div class="flex-1 min-w-0">
                    <h3 class="text-white text-sm truncate">{&game.title}</h3>
                    <PriceDisplay
                        price=game.price
                        discount_percent=game.discount_percent
                        is_free=game.is_free
                    />
                </div>
            </div>
        </A>
    }
}
```

- [ ] **Step 4: Verify compilation**

Run:
```bash
cargo check --features ssr
```

Expected: No errors.

- [ ] **Step 5: Commit**

```bash
git add src/style/ src/components/game_card.rs style/
git commit -m "feat: add game cards with hover animations and CSS effects"
```

---

## Task 6: Hero Carousel (Island)

**Files:**
- Create/Replace: `src/components/hero_carousel.rs`

- [ ] **Step 1: Implement Hero Carousel island**

```rust
use leptos::prelude::*;
use leptos_router::components::A;
use crate::components::price_display::PriceDisplay;
use crate::data::model::Game;

#[component]
pub fn HeroCarousel(games: Vec<Game>) -> impl IntoView {
    let (current, set_current) = signal(0usize);
    let len = games.len();

    // Auto-rotate every 6 seconds
    let _ = set_interval(
        move || {
            set_current.update(|c| *c = (*c + 1) % len);
        },
        std::time::Duration::from_secs(6),
    );

    let go_to = move |idx: usize| {
        set_current.set(idx);
    };
    let go_prev = move |_| {
        set_current.update(|c| *c = if *c == 0 { len - 1 } else { *c - 1 });
    };
    let go_next = move |_| {
        set_current.update(|c| *c = (*c + 1) % len);
    };

    view! {
        <div class="relative w-full h-[70vh] overflow-hidden hero-bg">
            // Slides
            <div class="relative w-full h-full">
                {games.iter().enumerate().map(|(i, game)| {
                    let is_active = move || current.get() == i;
                    view! {
                        <div
                            class="absolute inset-0 transition-opacity duration-700 ease-in-out"
                            class:opacity-100=is_active
                            class:opacity-0=move || !is_active()
                            class:z-10=is_active
                        >
                            <img
                                src=game.main_capsule
                                alt=&game.title
                                class="w-full h-full object-cover"
                            />
                            <div class="absolute inset-0 bg-gradient-to-t from-steam-deepest via-steam-deepest/40 to-transparent" />
                            <div class="absolute bottom-12 left-12 right-12 max-w-2xl">
                                <h2 class="text-4xl font-bold text-white mb-2">{&game.title}</h2>
                                <div class="text-steam-text-secondary text-sm mb-3">
                                    {game.tags.iter().take(4).cloned().collect::<Vec<_>>().join(", ")}
                                </div>
                                <div class="mb-4">
                                    <PriceDisplay
                                        price=game.price
                                        discount_percent=game.discount_percent
                                        is_free=game.is_free
                                    />
                                </div>
                                <div class="flex gap-3">
                                    <A href=format!("/game/{}", game.slug)>
                                        <button class="btn-primary bg-steam-accent text-white px-6 py-2 rounded font-medium">
                                            "View Details"
                                        </button>
                                    </A>
                                </div>
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>

            // Navigation arrows
            <button
                class="absolute left-4 top-1/2 -translate-y-1/2 z-20 bg-black/40 hover:bg-black/60 text-white p-3 rounded-full transition-colors"
                on:click=go_prev
            >
                "←"
            </button>
            <button
                class="absolute right-4 top-1/2 -translate-y-1/2 z-20 bg-black/40 hover:bg-black/60 text-white p-3 rounded-full transition-colors"
                on:click=go_next
            >
                "→"
            </button>

            // Dot indicators
            <div class="absolute bottom-6 left-1/2 -translate-x-1/2 z-20 flex gap-2">
                {(0..len).map(|i| {
                    let is_active = move || current.get() == i;
                    view! {
                        <button
                            class="w-3 h-3 rounded-full transition-all duration-300"
                            class:bg-steam-accent=is_active
                            class:bg-white/30=move || !is_active()
                            class:scale-125=is_active
                            on:click=move |_| go_to(i)
                        />
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
```

- [ ] **Step 2: Verify compilation**

Run:
```bash
cargo check --features ssr
```

Expected: No errors.

- [ ] **Step 3: Commit**

```bash
git add src/components/hero_carousel.rs
git commit -m "feat: add hero carousel island with auto-rotate and navigation"
```

---

## Task 7: Search Overlay (Island)

**Files:**
- Create/Replace: `src/components/search_overlay.rs`

- [ ] **Step 1: Implement Search Overlay island**

```rust
use leptos::prelude::*;
use leptos_router::components::A;
use crate::data::model::GameSummary;

#[component]
pub fn SearchOverlay(
    is_open: ReadSignal<bool>,
    set_is_open: WriteSignal<bool>,
) -> impl IntoView {
    let (query, set_query) = signal(String::new());
    let (results, set_results) = signal(Vec::<GameSummary>::new());

    // Debounced search - trigger on query change
    let search_action = Action::new(move |query: &String| {
        let query = query.clone();
        async move {
            if query.len() < 2 {
                return Ok(Vec::<GameSummary>::new());
            }
            crate::server::functions::search_games(query).await
        }
    });

    // Trigger search when query changes
    Effect::new(move |_| {
        let q = query.get();
        if q.len() >= 2 {
            search_action.dispatch(q);
        }
    });

    view! {
        <div
            class="fixed inset-0 z-50 transition-all duration-300"
            class:opacity-100-pointer-events-auto=is_open
            class:opacity-0-pointer-events-none=move || !is_open.get()
        >
            // Backdrop
            <div
                class="absolute inset-0 bg-black/60 backdrop-blur-sm"
                on:click=move |_| set_is_open.set(false)
            />

            // Search panel
            <div class="relative max-w-3xl mx-auto mt-20 glass rounded-xl overflow-hidden">
                <div class="flex items-center gap-3 px-6 py-4 border-b border-white/10">
                    <span class="text-steam-text-secondary">"🔍"</span>
                    <input
                        type="text"
                        class="flex-1 bg-transparent text-white text-lg outline-none placeholder-steam-text-muted"
                        placeholder="Search games, genres, or developers..."
                        prop:value=query
                        on:input=move |ev| set_query.set(event_target_value(&ev))
                        node_ref=search_input
                    />
                    <button
                        class="text-steam-text-secondary hover:text-white"
                        on:click=move |_| set_is_open.set(false)
                    >
                        "✕"
                    </button>
                </div>
                <div class="max-h-96 overflow-y-auto p-4">
                    {move || {
                        let r = results.get();
                        if r.is_empty() && query.get().len() >= 2 {
                            view! { <p class="text-steam-text-muted text-center py-8">"No results found"</p> }.into_any()
                        } else if r.is_empty() {
                            view! { <p class="text-steam-text-muted text-center py-8">"Type to search..."</p> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-2">
                                    {r.into_iter().map(|game| {
                                        view! {
                                            <A href=format!("/game/{}", game.slug)>
                                                <div class="flex items-center gap-3 p-2 rounded hover:bg-steam-elevated transition-colors"
                                                     on:click=move |_| set_is_open.set(false)>
                                                    <img src=game.small_capsule alt=&game.title class="w-16 h-6 object-cover rounded" />
                                                    <div class="flex-1">
                                                        <span class="text-white text-sm">{&game.title}</span>
                                                        <span class="text-steam-text-muted text-xs ml-2">
                                                            {game.tags.first().cloned().unwrap_or_default()}
                                                        </span>
                                                    </div>
                                                </div>
                                            </A>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </div>
    }
}
```

- [ ] **Step 2: Verify compilation**

Run: `cargo check --features ssr`
Expected: No errors.

- [ ] **Step 3: Commit**

```bash
git add src/components/search_overlay.rs
git commit -m "feat: add search overlay island with live search results"
```

---

## Task 8: Homepage

**Files:**
- Create/Replace: `src/pages/home.rs`
- Modify: `src/app.rs`

- [ ] **Step 1: Build the full HomePage component**

```rust
use leptos::prelude::*;
use crate::components::hero_carousel::HeroCarousel;
use crate::components::game_card::GameCardMedium;
use crate::components::section_header::SectionHeader;
use crate::components::horizontal_scroller::HorizontalScroller;
use crate::data::games;
use crate::data::categories::all_categories;

#[component]
pub fn HomePage() -> impl IntoView {
    let featured = games::get_featured_games();
    let all = games::all_games();
    let specials: Vec<_> = all.iter().filter(|g| g.discount_percent.is_some()).take(10).collect();
    let upcoming: Vec<_> = all.iter().filter(|g| g.is_new_release).take(10).collect();
    let free: Vec<_> = all.iter().filter(|g| g.is_free).take(10).collect();
    let categories = all_categories();

    // Staggered reveal animation classes
    let reveal_class = "animate-fade-slide-up";

    view! {
        <div class="min-h-screen bg-steam-deepest">
            // Hero Carousel
            <HeroCarousel games=featured />

            // Special Offers
            <section class={format!("py-8 {}", reveal_class)}>
                <SectionHeader title="Special Offers" href=Some("/category/specials") />
                <HorizontalScroller>
                    {specials.into_iter().enumerate().map(|(i, game)| {
                        view! {
                            <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                                <GameCardMedium game=(*game).clone().into() />
                            </div>
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Top Sellers
            <section class={format!("py-8 {}", reveal_class)}>
                <SectionHeader title="Top Sellers" href=Some("/category/top-sellers") />
                <HorizontalScroller>
                    {all.iter().filter(|g| g.is_top_seller).take(10).enumerate().map(|(i, game)| {
                        view! {
                            <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                                <GameCardMedium game=game.clone().into() />
                            </div>
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Popular Upcoming
            <section class={format!("py-8 {}", reveal_class)}>
                <SectionHeader title="Popular Upcoming" href=Some("/category/upcoming") />
                <HorizontalScroller>
                    {upcoming.into_iter().enumerate().map(|(i, game)| {
                        view! {
                            <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                                <GameCardMedium game=(*game).clone().into() />
                            </div>
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Trending Free
            <section class={format!("py-8 {}", reveal_class)}>
                <SectionHeader title="Trending Free" href=Some("/category/free-to-play") />
                <HorizontalScroller>
                    {free.into_iter().enumerate().map(|(i, game)| {
                        view! {
                            <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                                <GameCardMedium game=(*game).clone().into() />
                            </div>
                        }
                    }).collect_view()}
                </HorizontalScroller>
            </section>

            // Browse by Genre
            <section class="py-8 px-8">
                <SectionHeader title="Browse by Genre" href=None />
                <div class="flex flex-wrap gap-3 px-8">
                    {categories.iter().map(|cat| {
                        view! {
                            <a
                                href=format!("/category/{}", cat.slug)
                                class="px-4 py-2 bg-steam-surface hover:bg-steam-elevated text-steam-text-secondary hover:text-steam-accent rounded-full text-sm transition-colors border border-white/10"
                            >
                                {cat.name}
                            </a>
                        }
                    }).collect_view()}
                </div>
            </section>
        </div>
    }
}
```

- [ ] **Step 2: Add `From<Game>` impl for `GameSummary`**

Add to `src/data/model.rs`:

```rust
impl From<Game> for GameSummary {
    fn from(g: Game) -> Self {
        Self {
            id: g.id,
            title: g.title,
            slug: g.slug,
            small_capsule: g.small_capsule,
            tags: g.tags,
            platforms: g.platforms,
            price: g.price,
            discount_percent: g.discount_percent,
            is_free: g.is_free,
            review_label: g.review_score.label,
            review_percent: g.review_score.positive_percent,
        }
    }
}
```

- [ ] **Step 3: Verify homepage compiles and renders**

Run:
```bash
cargo leptos watch
```

Expected: Homepage renders with hero carousel, game carousels, genre pills, footer. Visit `http://127.0.0.1:3000`.

- [ ] **Step 4: Commit**

```bash
git add src/pages/home.rs src/data/model.rs
git commit -m "feat: build homepage with hero carousel, game sections, genre pills"
```

---

## Task 9: Game Detail Page

**Files:**
- Create: `src/components/media_carousel.rs` (ISLAND)
- Create: `src/components/wishlist_button.rs` (ISLAND)
- Create: `src/pages/game_detail.rs`
- Modify: `src/app.rs`

- [ ] **Step 1: Implement Media Carousel island**

```rust
use leptos::prelude::*;

#[component]
pub fn MediaCarousel(screenshots: Vec<&'static str>) -> impl IntoView {
    let (current, set_current) = signal(0usize);
    let len = screenshots.len();

    view! {
        <div class="space-y-3">
            // Main image
            <div class="rounded-lg overflow-hidden bg-steam-surface">
                <img
                    src=move || screenshots.get(current.get()).copied().unwrap_or("")
                    alt="Screenshot"
                    class="w-full h-auto object-cover transition-opacity duration-300"
                />
            </div>
            // Thumbnails
            <div class="flex gap-2 overflow-x-auto scrollbar-hide">
                {screenshots.iter().enumerate().map(|(i, src)| {
                    let is_active = move || current.get() == i;
                    view! {
                        <button
                            class="flex-shrink-0 w-24 h-14 rounded overflow-hidden border-2 transition-all"
                            class:border-steam-accent=is_active
                            class:border-transparent=move || !is_active()
                            class:opacity-100=is_active
                            class:opacity-60=move || !is_active()
                            on:click=move |_| set_current.set(i)
                        >
                            <img src=*src alt="Thumbnail" class="w-full h-full object-cover" />
                        </button>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
```

- [ ] **Step 2: Implement Wishlist Button island**

```rust
use leptos::prelude::*;

#[component]
pub fn WishlistButton(game_id: u32, initial_state: bool) -> impl IntoView {
    let (is_wishlisted, set_is_wishlisted) = signal(initial_state);

    let toggle = Action::new(move |&id: &u32| async move {
        crate::server::functions::toggle_wishlist(id).await
    });

    view! {
        <button
            class="flex items-center gap-2 px-4 py-2 rounded border transition-all"
            class:bg-steam-accent=is_wishlisted
            class:border-steam-accent=is_wishlisted
            class:text-white=is_wishlisted
            class:bg-transparent=move || !is_wishlisted.get()
            class:border-steam-text-secondary=move || !is_wishlisted.get()
            class:text-steam-text-secondary=move || !is_wishlisted.get()
            on:click=move |_| {
                toggle.dispatch(game_id);
                set_is_wishlisted.update(|v| *v = !*v);
            }
        >
            {move || if is_wishlisted.get() { "♥ In Wishlist" } else { "♡ Add to Wishlist" }}
        </button>
    }
}
```

- [ ] **Step 3: Build Game Detail page**

```rust
use leptos::prelude::*;
use leptos_router::components::A;
use crate::components::media_carousel::MediaCarousel;
use crate::components::wishlist_button::WishlistButton;
use crate::components::review_score::*;
use crate::components::price_display::PriceDisplay;
use crate::components::platform_icons::PlatformIcons;
use crate::components::system_requirements::SystemRequirementsDisplay;
use crate::components::game_card::GameCardMedium;
use crate::components::section_header::SectionHeader;
use crate::components::horizontal_scroller::HorizontalScroller;
use crate::data::model::*;
use crate::data::games;

#[component]
pub fn GameDetailPage(slug: String) -> impl IntoView {
    // Fetch game data via server function
    let game_resource = Resource::new(
        move || slug.clone(),
        |s| async move { crate::server::functions::get_game_detail(s).await },
    );

    view! {
        <Suspense fallback=|| view! { <div class="min-h-screen bg-steam-deepest" /> }>
            {move || Suspend::new(async move {
                let game = game_resource.await
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| games::get_game_by_slug("cyberpunk-2077").unwrap());

                view! {
                    <div class="min-h-screen bg-steam-deepest relative">
                        // Background artwork (faded)
                        <div
                            class="absolute inset-0 opacity-10 bg-cover bg-center blur-xl"
                            style:background-image=format!("url('{}')", game.header_capsule)
                        />
                        <div class="relative z-10 max-w-6xl mx-auto px-8 py-8">
                            // Two-column layout
                            <div class="grid grid-cols-1 lg:grid-cols-3 gap-8">
                                // Media carousel (2/3 width)
                                <div class="lg:col-span-2">
                                    <MediaCarousel screenshots=game.screenshots.clone() />
                                </div>

                                // Sidebar (1/3 width)
                                <div class="space-y-6">
                                    // Game info
                                    <div>
                                        <h1 class="text-3xl font-bold text-white mb-2">{&game.title}</h1>
                                        <div class="flex items-center gap-2 mb-3 text-sm text-steam-text-secondary">
                                            <span>{&game.developer}</span>
                                            <span>"•"</span>
                                            <span>{&game.publisher}</span>
                                        </div>
                                        <div class="flex flex-wrap gap-2 mb-3">
                                            {game.tags.iter().map(|tag| {
                                                view! {
                                                    <a href=format!("/category/{}", tag.to_lowercase())
                                                       class="px-2 py-0.5 bg-steam-elevated rounded text-xs text-steam-text-secondary hover:text-steam-accent transition-colors">
                                                        {tag}
                                                    </a>
                                                }
                                            }).collect_view()}
                                        </div>
                                        <PlatformIcons platforms=game.platforms.clone() />
                                    </div>

                                    // Review summary
                                    <div class="bg-steam-surface rounded-lg p-4 space-y-2">
                                        <ReviewScoreBar score=game.review_score.clone() />
                                        <ReviewLabelDisplay
                                            label=game.review_score.label
                                            total=game.review_score.total_reviews
                                        />
                                    </div>

                                    // Pricing
                                    <div class="bg-steam-surface rounded-lg p-4 space-y-3">
                                        <PriceDisplay
                                            price=game.price
                                            discount_percent=game.discount_percent
                                            is_free=game.is_free
                                        />
                                        <button class="btn-primary w-full bg-steam-accent text-white py-3 rounded font-bold text-lg">
                                            "Add to Cart"
                                        </button>
                                        <WishlistButton game_id=game.id initial_state=false />
                                    </div>
                                </div>
                            </div>

                            // About section
                            <section class="mt-12">
                                <h2 class="text-xl font-bold text-white mb-4">"About This Game"</h2>
                                <div class="text-steam-text-secondary leading-relaxed prose prose-invert max-w-none"
                                     inner_html=&game.description />
                            </section>

                            // DLC section
                            {if !game.dlcs.is_empty() {
                                view! {
                                    <section class="mt-12">
                                        <h2 class="text-xl font-bold text-white mb-4">"DLC & Expansions"</h2>
                                        <div class="flex gap-4 overflow-x-auto scrollbar-hide">
                                            {game.dlcs.iter().map(|dlc| {
                                                view! {
                                                    <div class="bg-steam-surface rounded-lg overflow-hidden flex-shrink-0 w-64">
                                                        <img src=dlc.image alt=&dlc.title class="w-full h-auto" />
                                                        <div class="p-3">
                                                            <h3 class="text-white text-sm font-medium mb-1">{&dlc.title}</h3>
                                                            <PriceDisplay
                                                                price=dlc.price
                                                                discount_percent=dlc.discount_percent
                                                                is_free=false
                                                            />
                                                        </div>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </section>
                                }.into_any()
                            } else {
                                view! { <div /> }.into_any()
                            }}

                            // System Requirements
                            <section class="mt-12">
                                <h2 class="text-xl font-bold text-white mb-4">"System Requirements"</h2>
                                <div class="bg-steam-surface rounded-lg p-6">
                                    <SystemRequirementsDisplay reqs=game.system_requirements.clone() />
                                </div>
                            </section>

                            // More Like This
                            <section class="mt-12">
                                <SectionHeader title="More Like This" href=None />
                                <HorizontalScroller>
                                    {games::all_games().into_iter().filter(|g| g.id != game.id).take(6).map(|g| {
                                        view! { <GameCardMedium game=g.into() /> }
                                    }).collect_view()}
                                </HorizontalScroller>
                            </section>
                        </div>
                    </div>
                }
            })}
        </Suspense>
    }
}
```

- [ ] **Step 4: Register the route in `src/app.rs`**

Add route:
```rust
<Route path=path!("/game/:slug") view=|params| {
    let slug = params.get("slug").cloned().unwrap_or_default();
    view! { <GameDetailPage slug /> }
} />
```

- [ ] **Step 5: Verify game detail page renders**

Run: `cargo leptos watch`. Visit `http://127.0.0.1:3000/game/cyberpunk-2077`.

Expected: Full game detail with media carousel, pricing, reviews, DLC, system requirements, recommendations.

- [ ] **Step 6: Commit**

```bash
git add src/components/media_carousel.rs src/components/wishlist_button.rs src/pages/game_detail.rs src/app.rs
git commit -m "feat: build game detail page with media carousel and wishlist"
```

---

## Task 10: Search & Browse Page + Filter Sidebar

**Files:**
- Create/Replace: `src/components/filter_sidebar.rs` (ISLAND)
- Create: `src/pages/search.rs`
- Modify: `src/app.rs`

- [ ] **Step 1: Implement Filter Sidebar island**

```rust
use leptos::prelude::*;
use crate::data::model::Platform;

#[derive(Clone, Debug)]
pub struct FilterState {
    pub genres: Vec<String>,
    pub max_price: f64,
    pub on_sale: bool,
    pub platforms: Vec<Platform>,
    pub min_review: u8,
}

impl Default for FilterState {
    fn default() -> Self {
        Self {
            genres: vec![],
            max_price: 60.0,
            on_sale: false,
            platforms: vec![],
            min_review: 0,
        }
    }
}

const GENRES: &[&str] = &[
    "Action", "RPG", "Strategy", "Indie", "Adventure", "Simulation",
    "Horror", "FPS", "Souls-like", "Roguelike", "Open World", "Co-op",
];

#[component]
pub fn FilterSidebar(filters: ReadSignal<FilterState>, set_filters: WriteSignal<FilterState>) -> impl IntoView {
    let (expanded, set_expanded) = signal(true);

    view! {
        <aside class="w-64 flex-shrink-0 space-y-6">
            // Genre filters
            <div>
                <h3 class="text-white font-bold text-sm mb-3">"Genres"</h3>
                <div class="space-y-2">
                    {GENRES.iter().map(|genre| {
                        let genre = genre.to_string();
                        let genre_clone = genre.clone();
                        let is_checked = move || filters.get().genres.contains(&genre_clone);
                        view! {
                            <label class="flex items-center gap-2 cursor-pointer">
                                <input
                                    type="checkbox"
                                    class="rounded border-steam-text-muted"
                                    prop:checked=is_checked
                                    on:change=move |ev| {
                                        let checked = event_target_checked(&ev);
                                        set_filters.update(|f| {
                                            if checked {
                                                f.genres.push(genre.clone());
                                            } else {
                                                f.genres.retain(|g| g != &genre);
                                            }
                                        });
                                    }
                                />
                                <span class="text-steam-text-secondary text-sm">{genre}</span>
                            </label>
                        }
                    }).collect_view()}
                </div>
            </div>

            // Price range
            <div>
                <h3 class="text-white font-bold text-sm mb-3">"Max Price"</h3>
                <input
                    type="range"
                    min="0"
                    max="60"
                    step="5"
                    class="w-full accent-steam-accent"
                    prop:value=move || filters.get().max_price as i32
                    on:input=move |ev| {
                        let val: f64 = event_target_value(&ev).parse().unwrap_or(60.0);
                        set_filters.update(|f| f.max_price = val);
                    }
                />
                <div class="flex justify-between text-steam-text-muted text-xs">
                    <span>"Free"</span>
                    <span>{move || format!("${:.0}", filters.get().max_price)}</span>
                </div>
            </div>

            // On Sale toggle
            <div>
                <label class="flex items-center gap-2 cursor-pointer">
                    <input
                        type="checkbox"
                        class="rounded border-steam-text-muted"
                        prop:checked=move || filters.get().on_sale
                        on:change=move |ev| {
                            let checked = event_target_checked(&ev);
                            set_filters.update(|f| f.on_sale = checked);
                        }
                    />
                    <span class="text-steam-text-secondary text-sm">"On Sale Only"</span>
                </label>
            </div>

            // Platform filters
            <div>
                <h3 class="text-white font-bold text-sm mb-3">"Platform"</h3>
                <div class="space-y-2">
                    {[(Platform::Windows, "🪟 Windows"), (Platform::Mac, "🍎 macOS"), (Platform::Linux, "🐧 Linux")]
                        .into_iter()
                        .map(|(platform, label)| {
                            let platform_clone = platform.clone();
                            let platform_clone2 = platform.clone();
                            let is_checked = move || filters.get().platforms.contains(&platform_clone);
                            view! {
                                <label class="flex items-center gap-2 cursor-pointer">
                                    <input
                                        type="checkbox"
                                        class="rounded border-steam-text-muted"
                                        prop:checked=is_checked
                                        on:change=move |ev| {
                                            let checked = event_target_checked(&ev);
                                            set_filters.update(|f| {
                                                if checked {
                                                    f.platforms.push(platform_clone2.clone());
                                                } else {
                                                    f.platforms.retain(|p| p != &platform_clone2);
                                                }
                                            });
                                        }
                                    />
                                    <span class="text-steam-text-secondary text-sm">{label}</span>
                                </label>
                            }
                        }).collect_view()
                    }
                </div>
            </div>
        </aside>
    }
}
```

- [ ] **Step 2: Build Search/Browse page**

```rust
use leptos::prelude::*;
use leptos_router::components::A;
use crate::components::filter_sidebar::*;
use crate::components::game_card::GameCardMedium;
use crate::data::model::*;
use crate::data::games;

#[component]
pub fn SearchPage() -> impl IntoView {
    let (filters, set_filters) = signal(FilterState::default());

    let all_games = games::all_games();

    let filtered_games = move || {
        let f = filters.get();
        all_games.iter().filter(|g| {
            // Genre filter
            if !f.genres.is_empty() && !g.tags.iter().any(|t| f.genres.contains(t)) {
                return false;
            }
            // Price filter
            if g.sale_price() > f.max_price {
                return false;
            }
            // Sale filter
            if f.on_sale && g.discount_percent.is_none() {
                return false;
            }
            // Platform filter
            if !f.platforms.is_empty() && !g.platforms.iter().any(|p| f.platforms.contains(p)) {
                return false;
            }
            // Review filter
            if g.review_score.positive_percent < f.min_review {
                return false;
            }
            true
        }).collect::<Vec<_>>()
    };

    view! {
        <div class="min-h-screen bg-steam-deepest">
            <div class="max-w-7xl mx-auto px-8 py-8">
                <div class="flex gap-8">
                    <FilterSidebar filters set_filters />
                    <div class="flex-1">
                        <div class="flex items-center justify-between mb-6">
                            <h1 class="text-2xl font-bold text-white">"Browse Games"</h1>
                            <span class="text-steam-text-muted text-sm">
                                {move || format!("{} games found", filtered_games().len())}
                            </span>
                        </div>
                        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
                            {move || filtered_games().into_iter().enumerate().map(|(i, game)| {
                                view! {
                                    <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                                        <GameCardMedium game=GameSummary::from((*game).clone()) />
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
```

- [ ] **Step 3: Register the route**

Add to `src/app.rs`:
```rust
<Route path=path!("/search") view=SearchPage />
```

- [ ] **Step 4: Verify search page renders with filters**

Run: `cargo leptos watch`. Visit `http://127.0.0.1:3000/search`. Toggle filters — games should update reactively.

- [ ] **Step 5: Commit**

```bash
git add src/components/filter_sidebar.rs src/pages/search.rs src/app.rs
git commit -m "feat: add search/browse page with reactive filter sidebar"
```

---

## Task 11: Wishlist + Cart Pages + Cart Drawer

**Files:**
- Create/Replace: `src/components/cart_drawer.rs` (ISLAND)
- Create: `src/pages/wishlist.rs`
- Create: `src/pages/cart.rs`
- Modify: `src/app.rs`

- [ ] **Step 1: Implement Cart Drawer island**

```rust
use leptos::prelude::*;
use crate::components::price_display::PriceDisplay;
use crate::data::model::*;
use crate::data::games;

#[component]
pub fn CartDrawer(is_open: ReadSignal<bool>, set_is_open: WriteSignal<bool>) -> impl IntoView {
    let cart_items = Resource::new(|| (), |_| async { crate::server::functions::get_cart().await });

    let remove = Action::new(move |&id: &u32| async move {
        crate::server::functions::remove_from_cart(id).await
    });

    view! {
        // Backdrop
        <div
            class="fixed inset-0 z-40 bg-black/50 transition-opacity"
            class:opacity-100-pointer-events-auto=is_open
            class:opacity-0-pointer-events-none=move || !is_open.get()
            on:click=move |_| set_is_open.set(false)
        />

        // Drawer
        <div
            class="fixed top-0 right-0 z-50 h-full w-96 bg-steam-surface border-l border-white/10 shadow-2xl transition-transform duration-350 ease-out"
            class:translate-x-0=is_open
            class:translate-x-full=move || !is_open.get()
        >
            <div class="flex items-center justify-between p-4 border-b border-white/10">
                <h2 class="text-lg font-bold text-white">"Your Cart"</h2>
                <button class="text-steam-text-secondary hover:text-white" on:click=move |_| set_is_open.set(false)>
                    "✕"
                </button>
            </div>

            <div class="flex-1 overflow-y-auto p-4 space-y-3" style="height: calc(100vh - 200px)">
                <Suspense fallback=|| view! { <div class="text-steam-text-muted">"Loading..."</div> }>
                    {move || Suspend::new(async move {
                        let items = cart_items.await.unwrap_or_default();
                        if items.is_empty() {
                            return view! { <p class="text-steam-text-muted text-center py-8">"Your cart is empty"</p> }.into_any();
                        }
                        view! {
                            {items.iter().filter_map(|item| {
                                let game = games::get_game_by_id(item.game_id)?;
                                Some(view! {
                                    <div class="flex items-center gap-3 bg-steam-elevated rounded-lg p-3">
                                        <img src=game.small_capsule alt=&game.title class="w-20 h-8 object-cover rounded" />
                                        <div class="flex-1">
                                            <h3 class="text-white text-sm">{&game.title}</h3>
                                            <PriceDisplay price=game.price discount_percent=game.discount_percent is_free=game.is_free />
                                        </div>
                                        <button
                                            class="text-steam-text-muted hover:text-red-400 text-sm"
                                            on:click=move |_| remove.dispatch(game.id)
                                        >
                                            "✕"
                                        </button>
                                    </div>
                                })
                            }).collect_view()}
                        }.into_any()
                    })}
                </Suspense>
            </div>

            <div class="p-4 border-t border-white/10">
                <button class="btn-primary w-full bg-steam-accent text-white py-3 rounded font-bold">
                    "Checkout"
                </button>
            </div>
        </div>
    }
}
```

- [ ] **Step 2: Build Wishlist page**

```rust
use leptos::prelude::*;
use crate::components::price_display::PriceDisplay;
use crate::components::platform_icons::PlatformIcons;
use crate::data::model::*;
use crate::data::games;

#[component]
pub fn WishlistPage() -> impl IntoView {
    let wishlist = Resource::new(|| (), |_| async { crate::server::functions::get_wishlist().await });

    view! {
        <div class="min-h-screen bg-steam-deepest max-w-4xl mx-auto px-8 py-8">
            <h1 class="text-3xl font-bold text-white mb-6">"Your Wishlist"</h1>
            <Suspense fallback=|| view! { <div class="text-steam-text-muted">"Loading..."</div> }>
                {move || Suspend::new(async move {
                    let ids = wishlist.await.unwrap_or_default();
                    if ids.is_empty() {
                        return view! { <p class="text-steam-text-muted">"Your wishlist is empty. Browse games to add some!"</p> }.into_any();
                    }
                    view! {
                        <div class="space-y-3">
                            {ids.iter().filter_map(|&id| {
                                let game = games::get_game_by_id(id)?;
                                let summary = GameSummary::from(game.clone());
                                Some(view! {
                                    <a href=format!("/game/{}", game.slug)>
                                        <div class="flex items-center gap-4 bg-steam-surface rounded-lg p-4 hover:bg-steam-elevated transition-colors">
                                            <img src=game.small_capsule alt=&game.title class="w-32 h-12 object-cover rounded" />
                                            <div class="flex-1">
                                                <h3 class="text-white font-medium">{&game.title}</h3>
                                                <div class="text-steam-text-secondary text-sm">{game.tags.iter().take(3).cloned().collect::<Vec<_>>().join(", ")}</div>
                                            </div>
                                            <PriceDisplay price=game.price discount_percent=game.discount_percent is_free=game.is_free />
                                        </div>
                                    </a>
                                })
                            }).collect_view()}
                        </div>
                    }.into_any()
                })}
            </Suspense>
        </div>
    }
}
```

- [ ] **Step 3: Register routes**

Add to `src/app.rs`:
```rust
<Route path=path!("/wishlist") view=WishlistPage />
<Route path=path!("/cart") view=CartPage />
```

- [ ] **Step 4: Wire Cart Drawer into App layout**

In `src/app.rs`, add the CartDrawer and a cart button to the NavBar area:

```rust
let (cart_open, set_cart_open) = signal(false);
// ...
<CartDrawer is_open=cart_open set_is_open=set_cart_open />
```

- [ ] **Step 5: Verify all pages render**

Run: `cargo leptos watch`. Visit `/wishlist`, `/cart`. Open/close cart drawer.

- [ ] **Step 6: Commit**

```bash
git add src/components/cart_drawer.rs src/pages/wishlist.rs src/pages/cart.rs src/app.rs
git commit -m "feat: add wishlist page, cart drawer island, and cart page"
```

---

## Task 12: Category Pages

**Files:**
- Create: `src/pages/category.rs`
- Modify: `src/app.rs`

- [ ] **Step 1: Build Category page**

```rust
use leptos::prelude::*;
use crate::components::game_card::GameCardMedium;
use crate::data::model::*;
use crate::data::{games, categories};

#[component]
pub fn CategoryPage(slug: String) -> impl IntoView {
    let all = games::all_games();
    let filtered: Vec<GameSummary> = categories::games_for_category(&all, &slug)
        .into_iter()
        .cloned()
        .map(GameSummary::from)
        .collect();

    let title = categories::all_categories()
        .into_iter()
        .find(|c| c.slug == slug.as_str())
        .map(|c| c.name.to_string())
        .unwrap_or_else(|| slug.clone());

    view! {
        <div class="min-h-screen bg-steam-deepest max-w-7xl mx-auto px-8 py-8">
            <h1 class="text-3xl font-bold text-white mb-6">{title}</h1>
            <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
                {filtered.into_iter().enumerate().map(|(i, game)| {
                    view! {
                        <div class={format!("animate-fade-slide-up stagger-{}", (i % 8) + 1)}>
                            <GameCardMedium game />
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
```

- [ ] **Step 2: Register the route**

Add to `src/app.rs`:
```rust
<Route path=path!("/category/:slug") view=|params| {
    let slug = params.get("slug").cloned().unwrap_or_default();
    view! { <CategoryPage slug /> }
} />
```

- [ ] **Step 3: Verify category pages work**

Run: `cargo leptos watch`. Visit `/category/action`, `/category/specials`, `/category/top-sellers`.

- [ ] **Step 4: Commit**

```bash
git add src/pages/category.rs src/app.rs
git commit -m "feat: add category pages with dynamic filtering"
```

---

## Task 13: Final Polish

**Files:**
- Modify: `src/components/navbar.rs`
- Modify: `src/app.rs`
- Modify: `style/tailwind.css`

- [ ] **Step 1: Wire NavBar with search trigger and cart button**

Update NavBar to include:
- Search button that opens the SearchOverlay
- Cart button that opens the CartDrawer
- Wishlist link with count
- Browse and Categories dropdown menus

```rust
use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn NavBar(
    set_search_open: WriteSignal<bool>,
    set_cart_open: WriteSignal<bool>,
) -> impl IntoView {
    view! {
        <nav class="glass sticky top-0 z-50 px-6 py-3">
            <div class="max-w-7xl mx-auto flex items-center justify-between">
                <div class="flex items-center gap-8">
                    <A href="/">
                        <span class="text-xl font-bold text-white tracking-wider">"STEAM"</span>
                    </A>
                    <div class="flex items-center gap-1">
                        <A href="/" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">"Store"</A>
                        <A href="/search" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">"Browse"</A>
                        <A href="/category/specials" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">"Specials"</A>
                    </div>
                </div>
                <div class="flex items-center gap-4">
                    <button
                        class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors"
                        on:click=move |_| set_search_open.set(true)
                    >
                        "🔍 Search"
                    </button>
                    <A href="/wishlist" class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors">
                        "♡ Wishlist"
                    </A>
                    <button
                        class="px-3 py-1 text-steam-text-secondary hover:text-white text-sm rounded hover:bg-steam-elevated transition-colors"
                        on:click=move |_| set_cart_open.set(true)
                    >
                        "🛒 Cart"
                    </button>
                </div>
            </div>
        </nav>
    }
}
```

- [ ] **Step 2: Update App component with all integrations**

Update `src/app.rs` to wire everything together:
- SearchOverlay (open/close state)
- CartDrawer (open/close state)
- NavBar with triggers
- All page routes

```rust
use leptos::prelude::*;
use leptos_meta::provide_meta_context;
use leptos_router::{components::*, path};
use crate::components::navbar::NavBar;
use crate::components::footer::Footer;
use crate::components::search_overlay::SearchOverlay;
use crate::components::cart_drawer::CartDrawer;
use crate::pages::home::HomePage;
use crate::pages::game_detail::GameDetailPage;
use crate::pages::search::SearchPage;
use crate::pages::category::CategoryPage;
use crate::pages::wishlist::WishlistPage;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let (search_open, set_search_open) = signal(false);
    let (cart_open, set_cart_open) = signal(false);

    view! {
        <NavBar set_search_open set_cart_open />
        <Router>
            <Routes fallback=|| "Page not found.">
                <Route path=path!("/") view=HomePage />
                <Route path=path!("/game/:slug") view=|params| {
                    let slug = params.get("slug").cloned().unwrap_or_default();
                    view! { <GameDetailPage slug /> }
                } />
                <Route path=path!("/search") view=SearchPage />
                <Route path=path!("/category/:slug") view=|params| {
                    let slug = params.get("slug").cloned().unwrap_or_default();
                    view! { <CategoryPage slug /> }
                } />
                <Route path=path!("/wishlist") view=WishlistPage />
            </Routes>
        </Router>
        <Footer />
        <SearchOverlay is_open=search_open set_is_open=set_search_open />
        <CartDrawer is_open=cart_open set_is_open=set_cart_open />
    }
}
```

- [ ] **Step 3: Full build and test**

Run:
```bash
cargo leptos build --release
```

Expected: Clean build. All pages render correctly.

- [ ] **Step 4: Final commit**

```bash
git add .
git commit -m "feat: wire all pages, navbar, search overlay, and cart drawer together"
```

---

## Verification Checklist

After completing all tasks:

- [ ] `cargo leptos build --release` succeeds
- [ ] Homepage: hero carousel auto-rotates, game cards render with prices/discounts
- [ ] Game Detail: media carousel works, pricing/sidebar displays, reviews show
- [ ] Search: filter sidebar toggles games reactively
- [ ] Category pages: `/category/action`, `/category/specials` show filtered results
- [ ] Wishlist: add/remove games, displays list
- [ ] Cart: add games, cart drawer opens/closes, shows items
- [ ] Animations: fade-in on scroll, hover glow on cards, smooth transitions
- [ ] NavBar: search opens overlay, cart button opens drawer, links work
- [ ] All pages have footer
