use leptos::prelude::*;
use crate::components::icons::*;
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
    view! {
        <aside class="w-64 flex-shrink-0 space-y-6">
            // Genre filters
            <div>
                <h3 class="text-white font-bold text-sm mb-3">"Genres"</h3>
                <div class="space-y-2">
                    {GENRES.iter().map(|genre| {
                        let genre = genre.to_string();
                        let genre_for_check = genre.clone();
                        let genre_for_change = genre.clone();
                        let is_checked = move || filters.get().genres.contains(&genre_for_check);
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
                                                f.genres.push(genre_for_change.clone());
                                            } else {
                                                f.genres.retain(|g| g != &genre_for_change);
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
                    {[Platform::Windows, Platform::Mac, Platform::Linux]
                        .into_iter()
                        .map(|platform| {
                            let platform_clone = platform.clone();
                            let platform_clone2 = platform.clone();
                            let platform_clone3 = platform.clone();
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
                                    <span class="text-steam-text-secondary text-sm">
                                        {match platform_clone3 {
                                            Platform::Windows => view! { <><IconWindows class="w-4 h-4 inline".to_string() /> " Windows"</> }.into_any(),
                                            Platform::Mac => view! { <><IconApple class="w-4 h-4 inline".to_string() /> " macOS"</> }.into_any(),
                                            Platform::Linux => view! { <><IconLinux class="w-4 h-4 inline".to_string() /> " Linux"</> }.into_any(),
                                        }}
                                    </span>
                                </label>
                            }
                        }).collect_view()
                    }
                </div>
            </div>
        </aside>
    }
}
