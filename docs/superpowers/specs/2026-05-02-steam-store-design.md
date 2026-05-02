# Steam Store — Awwwards-Winning Rust Web Application

## Overview

A full-featured recreation of the Steam store (store.steampowered.com) built entirely in Rust using Leptos + Axum + Tailwind CSS. The design fuses Steam's dark, functional aesthetic with Awwwards-level visual flair — glassmorphism, neon glows, scroll animations, and gradient mesh backgrounds.

**Goal:** An Awwwards-worthy gaming store built with pure Rust — no JavaScript frameworks.

## Decisions

| Decision | Choice | Why |
|----------|--------|-----|
| Language | Pure Rust | Type safety, performance, single-language stack |
| Frontend | Leptos 0.7 SSR + Islands | Fastest first paint, smallest WASM bundle (~25-50KB), fine-grained reactivity |
| Backend | Axum 0.8 | Tower middleware ecosystem, first-class Leptos integration, best DX |
| Styling | Tailwind CSS 4 + custom CSS | Rapid prototyping + custom animations |
| Build Tool | cargo-leptos | Coordinates SSR server + WASM client build |
| Database | None (hardcoded data) | Focus on visual impact, not CRUD |
| Animations | CSS-driven only | No JS animation libraries; pure CSS @keyframes + Leptos intersection observer |
| Design Style | Steam-faithful + Awwwards cyberpunk | Recognizable Steam layout with glassmorphism, neon accents, scroll reveals |

## Tech Stack

```
BACKEND:        Axum 0.8 + tower-http (compression, static files, CORS)
FRONTEND:       Leptos 0.7 (SSR + Islands architecture)
STYLING:        Tailwind CSS 4 + custom CSS animations
BUILD:          cargo-leptos (dual build: native server + WASM client)
DATA:           In-memory Rust structs (~50 games with full metadata)
STATE:          Session-based cart + wishlist (cookie sessions)
DEPLOYMENT:     Docker container or standalone binary
```

## Architecture

### SSR + Islands

Pages render as HTML on the server (instant load, good SEO). Only 7 interactive islands get WASM hydration — the rest stays as static HTML.

```
Browser                          Axum Server
┌──────────────────────┐    ┌──────────────────────────────┐
│ SSR HTML (instant)   │    │ Leptos SSR Renderer          │
│  - Game cards        │◄───│  render_app_to_stream()      │
│  - Nav / footer      │    │                              │
│  - Reviews           │    │ #[server] Functions           │
│  - Descriptions      │    │  - search_games()             │
│                      │    │  - get_game_detail()          │
│ WASM Islands (async) │    │  - add_to_cart()              │
│  - Hero Carousel     │    │  - toggle_wishlist()          │
│  - Search Overlay    │    │  - filter_games()             │
│  - Media Carousel    │    │                              │
│  - Cart Drawer       │    │ In-Memory Store               │
│  - Filter Sidebar    │    │  - 50 games (Rust structs)    │
│  - Wishlist Button   │    │  - Cart state (per session)   │
└──────────────────────┘    │  - Wishlist state (per session)│
                            └──────────────────────────────┘
```

### Why Islands Over Full CSR

- SSR gives instant first paint (no blank screen while WASM loads)
- Only interactive components ship WASM — smallest possible bundle
- Game descriptions, reviews, and system requirements render as pure HTML
- Progressive enhancement: site works without JS, gets interactive with it

## Visual Design System

### Color Palette

Derived from Steam's official palette, deepened for Awwwards contrast.

**Backgrounds:**
| Token | Hex | Role |
|-------|-----|------|
| `--bg-deepest` | `#0D1117` | Page background (darker than Steam for more contrast) |
| `--bg-surface` | `#1B2838` | Cards, panels, nav bar |
| `--bg-elevated` | `#2A475E` | Hover states, dropdowns, modals |
| `--bg-glass` | `rgba(27, 40, 56, 0.7)` | Glassmorphism panels |

**Accents:**
| Token | Hex | Role |
|-------|-----|------|
| `--accent-blue` | `#66C0F4` | Links, active states, primary actions |
| `--accent-blue-glow` | `#66C0F480` | Glow effects (50% opacity) |
| `--accent-green` | `#4C6B22` | Discount badge background |
| `--accent-green-bright` | `#A4D007` | Discounted price text |
| `--accent-neon` | `#00F0FF` | Awwwards flair — hover glows |
| `--accent-purple` | `#B800FF` | Secondary gradient accent |

**Text:**
| Token | Hex | Role |
|-------|-----|------|
| `--text-primary` | `#C7D5E0` | Body text |
| `--text-secondary` | `#8F98A0` | Descriptions, metadata |
| `--text-muted` | `#556772` | Timestamps, less important |
| `--text-white` | `#FFFFFF` | Headings, emphasis |

**Review Scores:**
| Token | Hex | Role |
|-------|-----|------|
| `--review-positive` | `#66C0F4` | Blue — Positive tiers |
| `--review-mixed` | `#B9A044` | Yellow — Mixed |
| `--review-negative` | `#C35C2C` | Red — Negative tiers |

**UI Effects:**
| Token | Value |
|-------|-------|
| `--border-subtle` | `rgba(255, 255, 255, 0.1)` |
| `--border-glow` | `rgba(102, 192, 244, 0.3)` |
| `--shadow-card` | `0 8px 32px rgba(0, 0, 0, 0.4)` |
| `--shadow-hover` | `0 14px 40px rgba(0, 0, 0, 0.6)` |

### Typography

| Role | Font | Weight |
|------|------|--------|
| Headings | Inter | 700 / 800 |
| Body | Inter | 400 / 500 |
| Data (prices, specs) | JetBrains Mono | 400 / 500 |

### Awwwards Flair Elements

- **Glassmorphism cards** on hover: `backdrop-filter: blur(12px)` + subtle border glow
- **Neon hover glow** on CTAs: `box-shadow: 0 0 20px var(--accent-neon)`
- **Gradient mesh backgrounds** behind hero sections (CSS radial gradients)
- **Smooth scroll** via CSS `scroll-behavior: smooth` + Leptos intersection observer
- **Staggered fade-in** on card grids using CSS `@keyframes` with `animation-delay`
- **Parallax depth** on hero images using CSS `transform: translateZ()` with `perspective`
- **Discount badge pulse** animation on sale items

## Pages

### 1. Homepage (`/`)

The landing page. Hero carousel dominates, followed by horizontal game carousels.

**Sections:**
1. **NavBar** — Sticky glassmorphism bar with logo, Browse/Categories dropdowns, wishlist counter, search trigger
2. **Hero Carousel** (full-width, 70vh) — Auto-rotating featured games with large artwork (1232x706), title, discount badge, price, Add to Cart / Wishlist buttons. Dot indicators. Arrow navigation.
3. **Special Offers** — Horizontal scroll of game cards with discount badges, staggered fade-in on scroll
4. **Top Sellers** — Horizontal scroll with rank numbers
5. **Popular Upcoming** — Horizontal scroll with release dates and wishlist buttons
6. **Trending Free** — Horizontal scroll of free-to-play games
7. **Browse by Genre** — Row of clickable pill/chip buttons (Action, RPG, Strategy, Indie, etc.)
8. **Footer** — Links, social icons, language selector

**Islands:** Hero Carousel, Search Overlay

### 2. Game Detail Page (`/game/:slug`)

The most information-dense page. Faded game artwork as page background for immersion.

**Layout:**
- **Media Carousel** (65%) — Screenshot/trailer viewer with thumbnail strip. Three modes: inline, theater, fullscreen.
- **Sidebar** (35%) — Title, tags, platform icons, release date, dev/publisher, review summary (score bar + label + count), pricing block (discount badge, original/sale price, Add to Cart, Add to Wishlist)

**Content Sections:**
- **About This Game** — Rich text with embedded images, expandable "Read more"
- **DLC & Expansions** — Horizontal cards with individual pricing and Add to Cart
- **System Requirements** — Tabbed Minimum/Recommended (OS, CPU, RAM, GPU, Storage)
- **More Like This** — Horizontal scroll of recommended games

**Islands:** Media Carousel, Wishlist Button, Cart button

### 3. Search / Browse (`/search`, `/category/:name`)

Discovery page with sidebar filters and responsive game grid.

**Layout:**
- **Filter Sidebar** (250px) — Genres (checkboxes), Price range slider, On Sale toggle, Platform filters (Windows/Mac/Linux), Review score minimum, Feature filters (Controller, Co-op, etc.)
- **Results Grid** — Game cards in responsive grid, sort dropdown (Relevance, Name, Price, Reviews, Release Date), result count, load more / infinite scroll

**Islands:** Filter Sidebar, Search bar

### 4. Cart (slide-out drawer)

Animated slide-in panel from the right.

**Contents:**
- Item list with game image, title, discount, price, remove button
- Subtotal, discount total, grand total
- "Purchase as Gift" and "Checkout" buttons

**Island:** Full Cart Drawer

### 5. Wishlist (`/wishlist`)

User's saved games with sort options.

**Contents:**
- Sort by: Price, Date Added, Name
- List rows: game image, title, tags, discount badge, price, Add to Cart button, Remove button
- Shows discounted items prominently

**Island:** Wishlist actions

### 6. Category Pages (`/category/:name`)

Same layout as Search/Browse, pre-filtered. Categories:
- Top Sellers, New Releases, Upcoming, Specials
- Free to Play, Early Access
- Genre pages: Action, RPG, Strategy, Indie, Horror, FPS, Simulation, etc.

## Component Library

### Game Cards (3 variants)

| Variant | Size | Usage | Elements |
|---------|------|-------|----------|
| Large | 1232x706 | Hero carousel | Full artwork, gradient overlay, title, tags, review bar, price, CTA buttons |
| Medium | ~300px wide | Grid listings | Artwork, title, tags, platform icons, price, review stars |
| Small | ~400px wide | Horizontal lists | Compact artwork + title + price |

### Shared Components

| Component | Type | Description |
|-----------|------|-------------|
| `NavBar` | Static | Sticky glassmorphism nav with logo, dropdowns, search trigger, wishlist counter |
| `NavDropdown` | Static | Animated dropdown with grouped links, chevron rotation |
| `SearchOverlay` | **Island** | Full-width search bar with autocomplete results |
| `DiscountBadge` | Static | Green rectangle with percentage, pulse animation |
| `PriceDisplay` | Static | Strikethrough original + highlighted sale price, or "Free" |
| `ReviewScoreBar` | Static | Horizontal bar (blue positive / dark negative) + percentage |
| `ReviewLabel` | Static | Colored text per tier (blue/yellow/red) |
| `PlatformIcons` | Static | Windows/macOS/Linux icon row |
| `TagPills` | Static | Clickable genre/tag chips |
| `SectionHeader` | Static | Title + "See more" link with fade-in |
| `HorizontalScroller` | Static | Scrollable row with arrow buttons, CSS snap scrolling |
| `Footer` | Static | Links, social icons, language selector |
| `CartDrawer` | **Island** | Slide-out panel with items, totals, checkout |
| `WishlistButton` | **Island** | Heart toggle with reactive state |
| `MediaCarousel` | **Island** | Screenshot/trailer viewer with thumbnail strip |
| `FilterSidebar` | **Island** | Collapsible filter groups, checkboxes, range sliders |
| `SystemRequirements` | Static | Tabbed Min/Recommended display |
| `GenrePillRow` | Static | Horizontal genre browsing chips |
| `LoadingSkeleton` | Static | Shimmer placeholder while WASM hydrates |

## Animations & Interactions

All CSS-driven. No JavaScript animation libraries.

| # | Animation | Trigger | CSS Technique |
|---|-----------|---------|---------------|
| 1 | Staggered fade-in | Card grids on scroll | `@keyframes fadeSlideUp` + `animation-delay` per nth-child |
| 2 | Hover glow | Game card hover | `transform: scale(1.02)` + `box-shadow` neon glow + `transition: 0.3s` |
| 3 | Glassmorphism | Nav, modals | `backdrop-filter: blur(12px) saturate(1.5)` + subtle border |
| 4 | Neon CTA glow | Button hover | `box-shadow: 0 0 15px rgba(102, 192, 244, 0.4)` |
| 5 | Parallax hero | Hero section | CSS `perspective` + `translateZ` depth layers |
| 6 | Badge pulse | Discount badges | `@keyframes badgePulse` scale(1) → scale(1.05) loop |
| 7 | Section reveal | Scroll into view | Leptos `IntersectionObserver` adds `.visible` class → CSS transition |
| 8 | Cart slide-in | Cart open/close | `transform: translateX(100%)` → `translateX(0)` with cubic-bezier |
| 9 | Nav dropdown | Hover | `opacity: 0, translateY(-8px)` → `opacity: 1, translateY(0)` |
| 10 | Gradient mesh | Hero background | Layered `radial-gradient` with blue/purple/cyan tints |

## Placeholder Assets

For the demo, game images are served from placeholder sources:
- **Game capsules**: Use `https://placehold.co/{width}x{height}/{bg}/{text}` or generated gradient SVGs with game titles
- **Screenshots**: Placeholder colored rectangles with game title overlays
- **Trailers**: No video files — media carousel shows screenshots only in demo mode
- **Platform icons**: Inline SVG icons (Windows, macOS, Linux) — no external dependencies
- All image paths are `&'static str` references pointing to `/media/` or placeholder URLs

## Data Model

All game data lives in Rust structs. No database.

```rust
struct Game {
    id: u32,
    title: String,
    slug: String,
    header_capsule: &'static str,
    main_capsule: &'static str,
    small_capsule: &'static str,
    screenshots: Vec<&'static str>,
    trailer_url: Option<&'static str>,
    description: String,
    developer: String,
    publisher: String,
    release_date: String,
    tags: Vec<String>,
    platforms: Vec<Platform>,
    price: f64,
    discount_percent: Option<u8>,
    review_score: ReviewScore,
    system_requirements: SystemRequirements,
    dlcs: Vec<Dlc>,
    is_free: bool,
    is_early_access: bool,
    is_new_release: bool,
    is_top_seller: bool,
}

struct ReviewScore {
    positive_percent: u8,
    total_reviews: u32,
    label: ReviewLabel,
    recent_label: ReviewLabel,
}

enum ReviewLabel {
    OverwhelminglyPositive, VeryPositive, Positive, MostlyPositive,
    Mixed,
    MostlyNegative, Negative, VeryNegative, OverwhelminglyNegative,
}

enum Platform { Windows, Mac, Linux }

struct SystemRequirements {
    minimum: Requirements,
    recommended: Requirements,
}

struct Requirements {
    os: &'static str,
    processor: &'static str,
    memory: &'static str,
    graphics: &'static str,
    storage: &'static str,
}

struct Dlc {
    id: u32,
    title: String,
    image: &'static str,
    price: f64,
    discount_percent: Option<u8>,
}

struct CartItem {
    game_id: u32,
    quantity: u8,
}

struct WishlistItem {
    game_id: u32,
    added_date: String,
}
```

## Server Functions

Type-safe `#[server]` functions that cross the client/server boundary:

| Function | Returns | Description |
|----------|---------|-------------|
| `search_games(query: String)` | `Vec<GameSummary>` | Full-text search across titles, tags, developers |
| `get_game(slug: String)` | `GameDetail` | Full game data for detail page |
| `get_games_by_category(category: String, sort: SortBy)` | `Vec<GameSummary>` | Category/filter browsing |
| `add_to_cart(game_id: u32)` | `Cart` | Add game to session cart |
| `remove_from_cart(game_id: u32)` | `Cart` | Remove game from session cart |
| `get_cart()` | `Cart` | Get current cart state |
| `toggle_wishlist(game_id: u32)` | `bool` | Add/remove from wishlist |
| `get_wishlist()` | `Vec<GameSummary>` | Get wishlist with current prices |
| `get_featured()` | `FeaturedData` | Homepage hero + sections data |

## File Structure

```
web-rust/
├── Cargo.toml
├── rust-toolchain.toml
├── tailwind.config.js
├── package.json
├── style/
│   └── tailwind.css
│
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── app.rs
│   │
│   ├── pages/
│   │   ├── mod.rs
│   │   ├── home.rs
│   │   ├── game_detail.rs
│   │   ├── search.rs
│   │   ├── category.rs
│   │   ├── wishlist.rs
│   │   └── cart.rs
│   │
│   ├── components/
│   │   ├── mod.rs
│   │   ├── navbar.rs
│   │   ├── game_card.rs
│   │   ├── hero_carousel.rs
│   │   ├── search_overlay.rs
│   │   ├── media_carousel.rs
│   │   ├── cart_drawer.rs
│   │   ├── wishlist_button.rs
│   │   ├── filter_sidebar.rs
│   │   ├── review_score.rs
│   │   ├── price_display.rs
│   │   ├── platform_icons.rs
│   │   ├── system_requirements.rs
│   │   ├── horizontal_scroller.rs
│   │   ├── section_header.rs
│   │   ├── footer.rs
│   │   └── loading_skeleton.rs
│   │
│   ├── data/
│   │   ├── mod.rs
│   │   ├── model.rs
│   │   ├── games.rs
│   │   └── categories.rs
│   │
│   ├── server/
│   │   ├── mod.rs
│   │   ├── functions.rs
│   │   └── state.rs
│   │
│   └── style/
│       └── animations.css
│
├── public/
│   ├── favicon.ico
│   └── media/
│       ├── capsules/
│       ├── screenshots/
│       └── trailers/
│
└── docs/
    └── superpowers/
        └── specs/
            └── 2026-05-02-steam-store-design.md
```

## Reference

- Steam store: https://store.steampowered.com
- Steam color palette: https://kulr.app/brands/steam
- Leptos book: https://book.leptos.dev
- Axum docs: https://docs.rs/axum
- Leptos + Axum starter: https://github.com/leptos-rs/start-axum
- Awwwards gaming sites: https://www.awwwards.com/websites/games-entertainment/
- Rust on the web (2026): https://www.youtube.com/watch?v=yeeEmnAnAVs
