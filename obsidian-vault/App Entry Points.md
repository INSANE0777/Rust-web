---
title: "App Entry Points"
tags: [community, graph, steam-store]
---

# App Entry Points

> [!note] Community 6
> 5 nodes in this community.

## Nodes

### app.rs
- **Source:** `A:\web-rust\src\app.rs`
- **Type:** code

### App()
- **Source:** `A:\web-rust\src\app.rs`
- **Type:** code

### shell()
- **Source:** `A:\web-rust\src\app.rs`
- **Type:** code

### main.rs
- **Source:** `A:\web-rust\src\main.rs`
- **Type:** code

### main()
- **Source:** `A:\web-rust\src\main.rs`
- **Type:** code

## Internal Relationships

- `app.rs` --contains--> `App()` [EXTRACTED]
- `app.rs` --contains--> `shell()` [EXTRACTED]
- `shell()` --calls--> `main()` [INFERRED]
- `main.rs` --contains--> `main()` [EXTRACTED]
