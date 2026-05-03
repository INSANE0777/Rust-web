---
title: Steam Store - Knowledge Graph
tags: [graph, architecture, steam-store]
---

# Steam Store Knowledge Graph

> [!info] Project Overview
> Awwwards-winning Steam store clone built in pure Rust with Leptos + Axum + Tailwind CSS.
> **135 nodes** | **116 edges** | **39 communities**

## Communities

- [[Cart System|Cart System]] (16 nodes)
- [[Game Detail Page|Game Detail Page]] (12 nodes)
- [[Category Pages|Category Pages]] (12 nodes)
- [[Filter Sidebar|Filter Sidebar]] (11 nodes)
- [[Data Model Types|Data Model Types]] (11 nodes)
- [[Implementation Plan|Implementation Plan]] (7 nodes)
- [[App Entry Points|App Entry Points]] (5 nodes)
- [[Design System and Animations|Design System + Animations]] (5 nodes)
- [[Game Cards|Game Cards]] (4 nodes)
- [[Server Functions|Server Functions]] (4 nodes)
- [[Carousel Components|Carousel Components]] (4 nodes)
- [[Review Score Components|Review Score Components]] (3 nodes)
- [[Game Data and Models|Game Data + Models]] (3 nodes)
- [[WASM Hydration|WASM Hydration]] (2 nodes)
- [[Footer and Static Components|Footer + Static Components]] (2 nodes)
- [[Search System|Search System]] (2 nodes)
- [[Wishlist System|Wishlist System]] (2 nodes)
- [[Build Configuration|Build Configuration]] (2 nodes)
- [[SSR Architecture|SSR Architecture]] (2 nodes)
- [[Visual Design Spec|Visual Design Spec]] (2 nodes)
- [[Community 20|Community 20]] (2 nodes)
- [[Community 21|Community 21]] (2 nodes)
- [[Community 22|Community 22]] (2 nodes)
- [[Community 23|Community 23]] (2 nodes)
- [[Community 24|Community 24]] (2 nodes)
- [[Community 25|Community 25]] (1 nodes)
- [[Community 26|Community 26]] (1 nodes)
- [[Community 27|Community 27]] (1 nodes)
- [[Community 28|Community 28]] (1 nodes)
- [[Community 29|Community 29]] (1 nodes)
- [[Community 30|Community 30]] (1 nodes)
- [[Community 31|Community 31]] (1 nodes)
- [[Community 32|Community 32]] (1 nodes)
- [[Community 33|Community 33]] (1 nodes)
- [[Community 34|Community 34]] (1 nodes)
- [[Community 35|Community 35]] (1 nodes)
- [[Community 36|Community 36]] (1 nodes)
- [[Community 37|Community 37]] (1 nodes)
- [[Community 38|Community 38]] (1 nodes)

## Quick Links

- [[graph.canvas|Open Graph Canvas]]
- [[GRAPH_REPORT|Full Audit Report]]

## Architecture

> [!tip] Key Insight
> `all_games()` is the central god node connecting 5+ communities. Every page reads from this single data source.

| Layer | Technology |
|-------|-----------|
| Frontend | Leptos 0.7 SSR + Islands |
| Backend | Axum 0.7 + tower-http |
| Styling | Tailwind CSS 4 + custom animations |
| Build | cargo-leptos |
| Data | In-memory Rust structs (50 games) |